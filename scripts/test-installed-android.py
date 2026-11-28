#!/usr/bin/env python3
"""Install actual packaged development APKs and require real instrumentation results."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time
import xml.etree.ElementTree as ET

parser = argparse.ArgumentParser()
parser.add_argument("--artifact-dir", type=Path, required=True)
parser.add_argument("--output", type=Path, required=True)
parser.add_argument("--serial", default=os.environ.get("ANDROID_SERIAL"), help="Explicit disposable emulator serial")
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
if not args.serial or not re.fullmatch(r"emulator-\d+", args.serial):
    raise SystemExit("An explicit disposable emulator serial is required; physical device data must not be cleared")
devices = subprocess.check_output(["adb", "devices"], text=True)
online = re.findall(r"^(\S+)\s+device$", devices, re.MULTILINE)
if online != [args.serial]:
    raise SystemExit("Require exactly the selected disposable emulator and no other connected device")

def adb(*arguments, timeout=120, check=True):
    return subprocess.run(["adb", "-s", args.serial, *arguments], capture_output=True, text=True, timeout=timeout, check=check)

try:
    for name in ("app-debug.apk", "app-debug-androidTest.apk"):
        found = list(args.artifact_dir.rglob(name))
        if len(found) != 1:
            raise RuntimeError("Require exactly one packaged " + name)
        adb("install", "-r", str(found[0]))
    adb("logcat", "-c")
    result = adb("shell", "am", "instrument", "-w", "-r", "io.wingman.app.dev.test/androidx.test.runner.AndroidJUnitRunner", timeout=600, check=False)
    text = result.stdout + result.stderr
    (args.output / "instrumentation.txt").write_text(text)
    passed = re.search(r"OK \((\d+) tests?\)", text)
    if result.returncode != 0 or not passed or int(passed.group(1)) < 7 or re.search(r"FAILURES|INSTRUMENTATION_FAILED|Process crashed", text):
        raise RuntimeError("Android instrumentation failed or did not execute the required suite")
    measurement = adb("shell", "run-as", "io.wingman.app.dev", "cat", "files/native-boundary-measurement.json")
    json.loads(measurement.stdout)
    (args.output / "native-boundary-measurement.json").write_text(measurement.stdout)
    # Capture the real first-launch surface after the isolated fixture run.
    adb("shell", "pm", "clear", "io.wingman.app.dev")
    launched = adb("shell", "am", "start", "-W", "-n", "io.wingman.app.dev/io.wingman.app.MainActivity")
    (args.output / "launch.txt").write_text(launched.stdout + launched.stderr)
    if not re.search(r"^Status: ok$", launched.stdout, re.MULTILINE):
        raise RuntimeError("Activity launch did not report success")
    # Activity launch can finish while the local snapshot is still loading.
    # Require the actual first-use surface before calling this a UI observation.
    ready = False
    deadline = time.monotonic() + 120
    while time.monotonic() < deadline:
        try:
            dumped = adb("shell", "uiautomator", "dump", "/sdcard/wingman-first-launch.xml", timeout=20, check=False)
            if dumped.returncode == 0:
                hierarchy = adb("shell", "cat", "/sdcard/wingman-first-launch.xml", timeout=10, check=False)
                if hierarchy.returncode == 0:
                    (args.output / "first-launch.xml").write_text(hierarchy.stdout)
                    root = ET.fromstring(hierarchy.stdout)
                    ready = any(" ".join(node.attrib.get("text", "").split()) == "One companion. On your terms." for node in root.iter("node"))
                    if ready:
                        break
        except (subprocess.TimeoutExpired, ET.ParseError):
            pass
        time.sleep(0.5)
    screenshot = subprocess.check_output(["adb", "-s", args.serial, "exec-out", "screencap", "-p"], timeout=30)
    (args.output / "first-launch.png").write_bytes(screenshot)
    if not ready:
        raise RuntimeError("Onboarding did not become visible within the bounded first-launch check")
    metadata = {"scope": "emulator_correctness_only", "tests_passed": int(passed.group(1)),
                "first_launch_onboarding_observed": ready,
                "physical_performance_gate": False,
                "device": adb("shell", "getprop", "ro.build.fingerprint").stdout.strip()}
    (args.output / "result.json").write_text(json.dumps(metadata, indent=2) + "\n")
    print("Packaged JNI, persistence, Keystore and WorkManager tests passed: " + passed.group(1))
finally:
    log = adb("logcat", "-d", timeout=30, check=False)
    (args.output / "logcat.txt").write_text(log.stdout + log.stderr)
