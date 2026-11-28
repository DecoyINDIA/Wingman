#!/usr/bin/env python3
"""Run PostgreSQL recovery tests and API/worker smoke in an isolated database.

Creates and removes its own temporary cluster. Never connects to an existing
user database. PostgreSQL and the tests stay in one process/network namespace.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import secrets
import shutil
import socket
import subprocess
import tempfile
import time
import urllib.request
import uuid


ROOT = Path(__file__).resolve().parents[1]


def unused_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def stop(process: subprocess.Popen) -> None:
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pg-bindir", default=os.environ.get("PG_BINDIR"))
    parser.add_argument("--cargo", default=shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo"))
    parser.add_argument("--skip-smoke", action="store_true", help="Only execute PostgreSQL Rust tests")
    args = parser.parse_args()
    default_bin = ROOT.parent / "toolchains/postgresql/usr/lib/postgresql/17/bin"
    bindir = Path(args.pg_bindir) if args.pg_bindir else default_bin
    for name in ("initdb", "postgres", "pg_isready", "createdb", "psql"):
        if not (bindir / name).is_file():
            parser.error(f"Missing {name}; set PG_BINDIR or --pg-bindir to installed PostgreSQL binaries")
    if os.geteuid() == 0:
        parser.error("Run as a non-root user; PostgreSQL refuses root-owned clusters")
    with tempfile.TemporaryDirectory(prefix="wingman-cloud-test-") as directory:
        temporary = Path(directory)
        port = unused_port()
        url = f"postgresql://wingman_test@127.0.0.1:{port}/wingman_test"
        environment = os.environ.copy()
        environment["WINGMAN_TEST_DATABASE_URL"] = url
        environment["WINGMAN_DATABASE_URL"] = url
        environment["WINGMAN_DATABASE_SCHEMA"] = "public"
        init = [str(bindir / "initdb"), "-D", str(temporary / "data"), "--username=wingman_test", "--auth=trust", "--no-locale", "--encoding=UTF8"]
        share = bindir.parents[3] / "share/postgresql" / bindir.parent.name
        if share.is_dir():
            init.extend(["-L", str(share)])
        subprocess.run(init, check=True, stdout=subprocess.DEVNULL, env=environment)
        processes: list[subprocess.Popen] = []
        logs = []
        try:
            pg_log = (temporary / "postgres.log").open("wb")
            logs.append(pg_log)
            postgres = subprocess.Popen([str(bindir / "postgres"), "-D", str(temporary / "data"), "-h", "127.0.0.1", "-p", str(port), "-c", "unix_socket_directories=", "-c", "fsync=on"], stdout=pg_log, stderr=subprocess.STDOUT, env=environment)
            processes.append(postgres)
            deadline = time.monotonic() + 15
            while time.monotonic() < deadline:
                ready = subprocess.run([str(bindir / "pg_isready"), "-h", "127.0.0.1", "-p", str(port), "-U", "wingman_test"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=environment)
                if ready.returncode == 0:
                    break
                if postgres.poll() is not None:
                    raise RuntimeError("Temporary PostgreSQL exited during startup")
                time.sleep(0.1)
            else:
                raise RuntimeError("Temporary PostgreSQL did not become ready")
            subprocess.run([str(bindir / "createdb"), "-h", "127.0.0.1", "-p", str(port), "-U", "wingman_test", "wingman_test"], check=True, env=environment)
            subprocess.run([args.cargo, "test", "--locked", "-p", "wingman-service", "--test", "postgres", "--", "--ignored", "--test-threads=1"], check=True, cwd=ROOT, env=environment)
            if not args.skip_smoke:
                subprocess.run([args.cargo, "build", "--locked", "-p", "wingman-service", "--bins"], check=True, cwd=ROOT, env=environment)
                metadata = json.loads(subprocess.check_output([args.cargo, "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT, env=environment))
                binaries = Path(metadata["target_directory"]) / "debug"
                token = secrets.token_hex(32)
                environment["WINGMAN_AUTH_TOKEN_SHA256"] = hashlib.sha256(token.encode()).hexdigest()
                api_port = unused_port()
                environment["WINGMAN_BIND"] = f"127.0.0.1:{api_port}"
                environment["WINGMAN_POLL_SECONDS"] = "1"
                base = f"http://127.0.0.1:{api_port}"

                def launch(name: str) -> subprocess.Popen:
                    log = (temporary / f"{name}-{len(processes)}.log").open("wb")
                    logs.append(log)
                    process = subprocess.Popen([str(binaries / name)], stdout=log, stderr=subprocess.STDOUT, env=environment)
                    processes.append(process)
                    return process

                def request(path: str, payload: dict | None = None) -> dict:
                    data = None if payload is None else json.dumps(payload).encode()
                    req = urllib.request.Request(base + path, data=data, headers={"Authorization": "Bearer " + token, "Content-Type": "application/json"})
                    with urllib.request.urlopen(req, timeout=3) as response:
                        return json.load(response)

                def await_api() -> None:
                    end = time.monotonic() + 10
                    while time.monotonic() < end:
                        try:
                            if request("/health/ready").get("ready"):
                                return
                        except (OSError, ValueError):
                            pass
                        time.sleep(0.1)
                    raise RuntimeError("API did not become ready")

                def result_count(task_id: str) -> int:
                    # task_id is parsed and regenerated as a UUID before SQL.
                    checked = str(uuid.UUID(task_id))
                    query = f"SELECT COUNT(*) FROM public.wm_results WHERE task_id='{checked}'::uuid"
                    return int(subprocess.check_output([str(bindir / "psql"), url, "-At", "-c", query], env=environment))

                api = launch("wingman-api")
                await_api()
                task = request("/v1/tasks", {"idempotency_key": str(uuid.uuid4()), "task": {"title": "Synthetic process restart check", "body": "Internal reminder result only", "timezone": "UTC", "trigger": {"kind": "once", "at": int(time.time()) + 3}}})
                stop(api)
                if api.returncode != 0:
                    raise RuntimeError("API did not shut down cleanly on SIGTERM")
                worker = launch("wingman-worker")
                end = time.monotonic() + 15
                while result_count(task["id"]) != 1:
                    if time.monotonic() >= end or worker.poll() is not None:
                        raise RuntimeError("Worker did not persist the reminder while API was stopped")
                    time.sleep(0.2)
                stop(worker)
                if worker.returncode != 0:
                    raise RuntimeError("Worker did not shut down cleanly on SIGTERM")
                api = launch("wingman-api")
                await_api()
                synchronized = request("/v1/sync")
                assert any(change["kind"] == "result" and change["task_id"] == task["id"] for change in synchronized["changes"])
                assert request("/v1/tasks/" + task["id"])["state"] == "completed"
                worker = launch("wingman-worker")
                time.sleep(1.5)
                assert result_count(task["id"]) == 1
                print("PASS: API/worker processes, API downtime, durable result synchronization, restart deduplication, SIGTERM shutdown.", flush=True)
            print("PASS: disposable PostgreSQL tests completed; no existing database was used.", flush=True)
        except BaseException:
            for log in logs:
                log.flush()
            for path in temporary.glob("*.log"):
                print(f"Test log {path.name}:\n{path.read_text(errors='replace')[-8000:]}")
            raise
        finally:
            for process in reversed(processes):
                stop(process)
            for log in logs:
                log.close()


if __name__ == "__main__":
    main()
