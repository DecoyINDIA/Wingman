#!/usr/bin/env python3
"""Install actual packaged development APKs and require real instrumentation results."""
import argparse
import hashlib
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
if args.output.exists() and (not args.output.is_dir() or any(args.output.iterdir())):
    raise SystemExit("Use a new empty evidence directory; previous results must remain separate")
args.output.mkdir(parents=True, exist_ok=True)
if not args.serial or not re.fullmatch(r"emulator-\d+", args.serial):
    raise SystemExit("An explicit disposable emulator serial is required; physical device data must not be cleared")
devices = subprocess.check_output(["adb", "devices"], text=True)
online = re.findall(r"^(\S+)\s+device$", devices, re.MULTILINE)
if online != [args.serial]:
    raise SystemExit("Require exactly the selected disposable emulator and no other connected device")

def adb(*arguments, timeout=120, check=True):
    return subprocess.run(["adb", "-s", args.serial, *arguments], capture_output=True, text=True, timeout=timeout, check=check)

def clear_test_data():
    cleared = adb("shell", "pm", "clear", "io.wingman.app.dev")
    if cleared.stdout.strip() != "Success":
        raise RuntimeError("Android did not confirm clearing the selected disposable test app")

def instrumentation(filename, minimum, *selection):
    try:
        result = adb("shell", "am", "instrument", "-w", "-r", *selection,
                     "io.wingman.app.dev.test/androidx.test.runner.AndroidJUnitRunner", timeout=600, check=False)
    except subprocess.TimeoutExpired as error:
        # TimeoutExpired can retain bytes even when the subprocess used text=True.
        # Preserve actual partial output; a timeout can never become a test pass.
        def decoded(value):
            return value.decode("utf-8", errors="replace") if isinstance(value, bytes) else value or ""
        partial = decoded(error.stdout) + decoded(error.stderr)
        (args.output / filename).write_text(partial + "\nHARNESS_TIMEOUT: instrumentation exceeded 600 seconds.\n")
        raise RuntimeError("Android instrumentation exceeded its deadline: " + filename) from error
    text = result.stdout + result.stderr
    (args.output / filename).write_text(text)
    passed = re.search(r"OK \((\d+) tests?\)", text)
    if (result.returncode != 0 or not passed or int(passed.group(1)) < minimum
            or re.search(r"FAILURES|INSTRUMENTATION_FAILED|Process crashed|INSTRUMENTATION_STATUS_CODE: -[34]", text)):
        raise RuntimeError("Android instrumentation failed, skipped a required test, or did not execute the required suite: " + filename)
    return int(passed.group(1))

def collect_journey():
    listing = adb("shell", "run-as", "io.wingman.app.dev", "ls", "-1", "files/ui-journey", check=False)
    if listing.returncode != 0:
        (args.output / "ui-journey-collection.txt").write_text(listing.stdout + listing.stderr)
        return []
    names = listing.stdout.splitlines()
    if len(names) > 30 or any(not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_.-]{0,127}", name) for name in names):
        raise RuntimeError("Unexpected UI evidence file names")
    destination = args.output / "ui-journey"
    destination.mkdir(exist_ok=True)
    total = 0
    for name in names:
        data = subprocess.check_output(["adb", "-s", args.serial, "exec-out", "run-as", "io.wingman.app.dev",
                                        "cat", "files/ui-journey/" + name], timeout=30)
        total += len(data)
        if total > 32 * 1024 * 1024:
            raise RuntimeError("UI evidence exceeds the collection limit")
        (destination / name).write_bytes(data)
    return names

try:
    packages = []
    for name in ("app-debug.apk", "app-debug-androidTest.apk"):
        found = list(args.artifact_dir.rglob(name))
        if len(found) != 1:
            raise RuntimeError("Require exactly one packaged " + name)
        digest = hashlib.sha256()
        with found[0].open("rb") as source:
            for chunk in iter(lambda: source.read(1024 * 1024), b""):
                digest.update(chunk)
        packages.append({"name": name, "sha256": digest.hexdigest(), "bytes": found[0].stat().st_size})
        adb("install", "-r", str(found[0]))
    (args.output / "tested-packages.json").write_text(json.dumps(packages, indent=2) + "\n")
    clear_test_data()
    # Log-buffer cleanup is diagnostic, not an application acceptance condition.
    # Preserve any refusal/timeout and still require every runtime assertion.
    logcat_cleared = False
    try:
        cleared = adb("logcat", "-c", timeout=15, check=False)
        logcat_cleared = cleared.returncode == 0
        (args.output / "logcat-clear.txt").write_text(cleared.stdout + cleared.stderr)
    except subprocess.TimeoutExpired:
        (args.output / "logcat-clear.txt").write_text("Timed out clearing diagnostic log buffers after 15 seconds.\n")
    foundation_passed = instrumentation("instrumentation.txt", 7,
                                       "-e", "notClass", "io.wingman.app.ui.CompanionJourneyTest")
    measurement = adb("shell", "run-as", "io.wingman.app.dev", "cat", "files/native-boundary-measurement.json")
    json.loads(measurement.stdout)
    (args.output / "native-boundary-measurement.json").write_text(measurement.stdout)
    # The actual UI journey owns fresh app data. A separate instrumentation
    # invocation closes the previous process and Rust handles before pm clear.
    clear_test_data()
    recording_path = "/sdcard/wingman-ui-journey.mp4"
    recorder = subprocess.Popen(
        ["adb", "-s", args.serial, "shell", "screenrecord", "--time-limit", "45",
         "--bit-rate", "3000000", recording_path],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    try:
        journey_passed = instrumentation("ui-instrumentation.txt", 1,
                                         "-e", "class", "io.wingman.app.ui.CompanionJourneyTest")
    except Exception:
        # Best-effort diagnostics must not replace the actual test failure.
        try:
            collect_journey()
        except Exception as error:
            (args.output / "ui-journey-collection-error.txt").write_text(type(error).__name__ + "\n")
        raise
    else:
        journey_files = collect_journey()
    finally:
        try:
            recorder.wait(timeout=50)
            if recorder.returncode == 0:
                adb("pull", recording_path, str(args.output / "ui-journey.mp4"), timeout=30)
            else:
                (args.output / "ui-recording-error.txt").write_text(
                    f"Android screenrecord exited with status {recorder.returncode}.\n")
        except (subprocess.SubprocessError, OSError) as error:
            if recorder.poll() is None:
                recorder.kill()
            (args.output / "ui-recording-error.txt").write_text(type(error).__name__ + "\n")
    if not any(name.endswith(".png") for name in journey_files):
        raise RuntimeError("The UI journey did not preserve screenshot evidence")
    # Capture the real first-launch surface after the isolated fixture run.
    clear_test_data()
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
    metadata = {"scope": "emulator_correctness_only", "tests_passed": foundation_passed + journey_passed,
                "foundation_tests_passed": foundation_passed, "ui_journey_tests_passed": journey_passed,
                "packages": packages, "ui_journey_files": journey_files,
                "runner_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                "github_source_commit": os.environ.get("GITHUB_SHA"),
                "first_launch_onboarding_observed": ready,
                "logcat_cleared": logcat_cleared,
                "physical_performance_gate": False,
                "device": adb("shell", "getprop", "ro.build.fingerprint").stdout.strip()}
    (args.output / "result.json").write_text(json.dumps(metadata, indent=2) + "\n")
    print("Packaged foundation tests passed: " + str(foundation_passed) + "; real UI journey passed: " + str(journey_passed))
finally:
    try:
        log = adb("logcat", "-d", timeout=30, check=False)
        (args.output / "logcat.txt").write_text(log.stdout + log.stderr)
    except (subprocess.TimeoutExpired, OSError) as error:
        (args.output / "logcat.txt").write_text("Diagnostic log collection unavailable: " + type(error).__name__ + "\n")
