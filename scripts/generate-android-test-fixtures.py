#!/usr/bin/env python3
"""Create closed, synthetic SQLite fixtures for the packaged Android tests.

The app's Rust engine is the only runtime owner of its database. Seeding an
already-open Rust WAL database with Android's separate SQLite library does not
exercise that ownership model. Instead, build a complete v1 database from the
canonical migration, close it, and copy it before the first native call.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import sqlite3

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "crates/wingman-core/migrations/001.sql"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    output = parser.parse_args().output
    output.mkdir(parents=True, exist_ok=True)
    destination = output / "paging-v1.sqlite3"
    staging = output / "paging-v1.sqlite3.new"
    staging.unlink(missing_ok=True)
    schema = SCHEMA.read_bytes()
    conversation_id = "fixture-conversation"
    timestamp = 1_700_000_000
    count = 75
    database = sqlite3.connect(staging)
    try:
        database.execute("PRAGMA foreign_keys=ON")
        database.executescript(schema.decode("utf-8"))
        database.execute("PRAGMA user_version=1")
        database.execute(
            "INSERT INTO conversations(id,title,created_at,updated_at) VALUES(?,?,?,?)",
            (conversation_id, "Paging fixture", timestamp, timestamp),
        )
        for index in range(count):
            identifier = f"fixture-message-{index}"
            body = {
                "id": identifier,
                "sequence": 0,
                "conversation_id": conversation_id,
                "role": "user",
                "content": f"Fixture {index}",
                "status": "complete",
                "created_at": timestamp,
            }
            database.execute(
                "INSERT INTO messages(id,conversation_id,created_at,body) VALUES(?,?,?,?)",
                (identifier, conversation_id, timestamp, json.dumps(body, separators=(",", ":"))),
            )
        database.commit()
        if database.execute("PRAGMA integrity_check").fetchall() != [("ok",)]:
            raise RuntimeError("Generated fixture failed SQLite integrity_check")
        if database.execute("PRAGMA foreign_key_check").fetchall():
            raise RuntimeError("Generated fixture has an invalid foreign key")
        if database.execute("SELECT COUNT(*),COUNT(DISTINCT created_at) FROM messages").fetchone() != (count, 1):
            raise RuntimeError("Generated fixture does not have 75 same-time messages")
    finally:
        database.close()
    if any(Path(str(staging) + suffix).exists() for suffix in ("-wal", "-shm", "-journal")):
        raise RuntimeError("Fixture database was not fully closed and checkpointed")
    staging.replace(destination)
    manifest = {
        "schema_version": 1,
        "schema_sha256": hashlib.sha256(schema).hexdigest(),
        "database_sha256": hashlib.sha256(destination.read_bytes()).hexdigest(),
        "generator_sqlite_version": sqlite3.sqlite_version,
        "conversation_id": conversation_id,
        "message_count": count,
        "created_at": timestamp,
        "stored_message_sequence": 0,
        "scope": "synthetic instrumentation fixture; no provider or user data",
    }
    (output / "paging-v1.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(manifest))


if __name__ == "__main__":
    main()
