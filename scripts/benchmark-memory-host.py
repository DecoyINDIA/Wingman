#!/usr/bin/env python3
"""Prepare, then measure the exact-token host FTS microbenchmark.

Separate phases let Android builds/emulators finish before timed execution.
No Android startup, battery, semantic relevance or device gate is inferred.
"""
from __future__ import annotations
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
BUILD_RECORD = ROOT / "artifacts/benchmarks/memory-build.json"


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def source_identity() -> dict:
    files = [ROOT / name for name in ("Cargo.toml","Cargo.lock","rust-toolchain.toml")]
    for suffix in ("*.rs","*.toml","*.sql"):
        files.extend((ROOT / "crates/wingman-core").rglob(suffix))
    files.extend(path for path in (ROOT / ".cargo").glob("*") if path.is_file())
    records = {path.relative_to(ROOT).as_posix():sha(path.read_bytes()) for path in sorted(set(files))}
    return {"sha256":sha(json.dumps(records,sort_keys=True,separators=(",",":")).encode()),"files":records}


def prepare(cargo: str) -> None:
    before = source_identity()
    command = [cargo,"bench","--locked","-p","wingman-core","--bench","memory","--no-run","--jobs","1","--message-format=json"]
    result = subprocess.run(command,cwd=ROOT,stdout=subprocess.PIPE,check=True)
    artifacts = [json.loads(line) for line in result.stdout.splitlines() if line.strip()]
    candidates = [item["executable"] for item in artifacts if item.get("reason")=="compiler-artifact" and item.get("target",{}).get("name")=="memory" and "bench" in item.get("target",{}).get("kind",[]) and item.get("executable")]
    if len(candidates) != 1 or before != source_identity():
        raise SystemExit("Benchmark build identity is missing/ambiguous or source changed; prepare again after source freeze")
    binary = Path(candidates[0])
    record = {"schema_version":1,"prepared_at":datetime.now(timezone.utc).isoformat(),"source":before,"binary":str(binary),"binary_sha256":sha(binary.read_bytes()),"build_command":command,"profile":"bench optimized","rustc":subprocess.check_output([str(Path(cargo).with_name("rustc")),"-Vv"],text=True),"cargo":subprocess.check_output([cargo,"-V"],text=True).strip()}
    BUILD_RECORD.parent.mkdir(parents=True,exist_ok=True)
    BUILD_RECORD.write_text(json.dumps(record,indent=2)+"\n")
    print("Prepared benchmark executable; source hash " + before["sha256"],flush=True)


def read_optional(path: str) -> str | None:
    try:
        return Path(path).read_text().strip()
    except OSError:
        return None


def run(output: Path, quiet_window_note: str | None) -> None:
    if output.exists():
        raise SystemExit("Output exists; choose a new filename rather than overwrite a measurement")
    record = json.loads(BUILD_RECORD.read_text())
    binary = Path(record["binary"])
    if record["source"] != source_identity() or record["binary_sha256"] != sha(binary.read_bytes()):
        raise SystemExit("Benchmark source/binary changed after preparation; run --prepare again")
    work_parent = ROOT / "artifacts/benchmarks"
    if shutil.disk_usage(work_parent).free < 1024**3:
        raise SystemExit("Keep at least 1 GiB free for the disposable on-disk dataset and other build work")
    cpu = read_optional("/proc/cpuinfo") or ""
    cpu_model = next((line.split(":",1)[1].strip() for line in cpu.splitlines() if line.startswith("model name")),platform.processor())
    memory = read_optional("/proc/meminfo") or ""
    memory_kib = next((int(line.split()[1]) for line in memory.splitlines() if line.startswith("MemTotal:")),None)
    commit = subprocess.check_output(["git","rev-parse","HEAD"],cwd=ROOT,text=True).strip()
    dirty = bool(subprocess.check_output(["git","status","--porcelain","--untracked-files=normal"],cwd=ROOT))
    started = datetime.now(timezone.utc).isoformat()
    load_before = list(os.getloadavg()) if hasattr(os,"getloadavg") else None
    with tempfile.TemporaryDirectory(prefix="memory-dataset-",dir=work_parent) as directory:
        environment = os.environ.copy()
        environment["TMPDIR"] = directory
        filesystem = subprocess.check_output(["stat","--file-system","--format=%T",directory],text=True).strip()
        begin = time.monotonic()
        completed = subprocess.run([str(binary)],cwd=ROOT,env=environment,stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True)
        wall_seconds = time.monotonic()-begin
    if record["source"] != source_identity() or record["binary_sha256"] != sha(binary.read_bytes()):
        raise SystemExit("Source/binary changed during measurement; results are not published as a valid baseline")
    rows = [json.loads(line) for line in completed.stdout.splitlines() if line.strip()]
    datasets = [row for row in rows if row.get("kind")=="dataset"]
    if [row["memories"] for row in datasets] != [1000,10000,50000,100000] or not all(row.get("correctness_checked") is True and len(row.get("query_samples",[]))==300 for row in datasets):
        raise SystemExit("Benchmark output lacks the required data sets or correctness evidence")
    metadata = {
        "kind":"host_environment","schema_version":1,"started_at":started,"finished_at":datetime.now(timezone.utc).isoformat(),
        "scope":"exact-token FTS microbenchmark; shared Linux host only; not an Android/device or production performance gate",
        "source_commit":commit,"working_tree_dirty":dirty,"source_identity":record["source"],"executable_sha256":record["binary_sha256"],
        "measurement_script_sha256":sha(Path(__file__).read_bytes()),"compiler":record["rustc"],"cargo":record["cargo"],"profile":record["profile"],
        "os":platform.platform(),"machine":platform.machine(),"cpu_model":cpu_model,"logical_cpus":os.cpu_count(),
        "cpu_affinity_count":len(os.sched_getaffinity(0)) if hasattr(os,"sched_getaffinity") else None,
        "reported_host_ram_bytes":memory_kib*1024 if memory_kib else None,"cgroup_memory_max":read_optional("/sys/fs/cgroup/memory.max"),"cgroup_cpu_max":read_optional("/sys/fs/cgroup/cpu.max"),
        "storage":{"dataset_parent":"artifacts/benchmarks (temporary dataset removed after run)","filesystem":filesystem,"physical_storage_type":"unidentified virtual/shared host; not Android flash","tmpfs_default_avoided":filesystem not in {"tmpfs","ramfs"}},
        "load_average_before":load_before,"load_average_after":list(os.getloadavg()) if hasattr(os,"getloadavg") else None,
        "execution_wall_seconds_including_dataset_setup":wall_seconds,
        "resource_control":"Shared host; no exclusive-machine claim. See operator note and observed load averages.",
        "operator_resource_note":quiet_window_note,
        "measurement_limits":["one session","same-process caches allowed","exact unique-token/no-hit queries only","no broad-match ranking or semantic relevance workload","no cold storage cache control","no peak RSS/startup/UI/battery measurement"],
    }
    output.parent.mkdir(parents=True,exist_ok=True)
    with output.open("x") as file:
        for row in [metadata,*rows]:
            file.write(json.dumps(row,separators=(",",":"))+"\n")
    print("Recorded " + str(output.relative_to(ROOT)) + "; all 1,200 result assertions passed",flush=True)
    for row in datasets:
        print(f"{row['memories']:,} memories: p50={row['p50_ms']:.4f} ms p95={row['p95_ms']:.4f} ms p99={row['p99_ms']:.4f} ms; outcomes={row['expected_outcomes']}",flush=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    phases = parser.add_mutually_exclusive_group(required=True)
    phases.add_argument("--prepare",action="store_true")
    phases.add_argument("--run",action="store_true")
    parser.add_argument("--cargo",default=shutil.which("cargo") or str(Path.home()/".cargo/bin/cargo"))
    parser.add_argument("--output",type=Path,default=ROOT/"benchmarks/results/host-2026-11-28.jsonl")
    parser.add_argument("--quiet-window-note",help="Record actual resource coordination; omit when no such evidence exists")
    args = parser.parse_args()
    if args.prepare:
        prepare(args.cargo)
    else:
        run(args.output.resolve(), args.quiet_window_note)


if __name__ == "__main__":
    main()
