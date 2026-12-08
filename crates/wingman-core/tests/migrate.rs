use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Barrier};
use std::thread;
use tempfile::tempdir;
use wingman_core::migrate::{
    MIGRATIONS, MigrationConfig, MigrationStep, default_free_space_bytes, step_sha256,
};
use wingman_core::{CoreError, Engine, MemoryInput, MemoryKind, now};

const V3_ADDITIVE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS migration_v3_marker (
    id INTEGER PRIMARY KEY,
    note TEXT NOT NULL
);
INSERT INTO migration_v3_marker(id, note) VALUES (1, 'v3 applied');
"#;

const V3_FAILING_SQL: &str = r#"
CREATE TABLE partial_v3_artifact (
    id INTEGER PRIMARY KEY
);
INSERT INTO partial_v3_artifact(id) VALUES (42);
INSERT INTO nonexistent_v3_table(id) VALUES (99);
"#;

fn fixture_v1_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v1.sqlite")
}

fn copy_fixture_to(dir: &Path, filename: &str) -> PathBuf {
    let dest = dir.join(filename);
    std::fs::copy(fixture_v1_path(), &dest).expect("copy v1.sqlite fixture");
    dest
}

fn normalized_export_and_sha256(engine: &Engine) -> (serde_json::Value, String) {
    let mut doc = engine.export().expect("export engine state");
    assert!(doc["exported_at"].as_i64().is_some());
    doc["exported_at"] = serde_json::json!(1_700_000_000_i64);
    let bytes = serde_json::to_vec(&doc).expect("serialize normalized export");
    let digest = format!("{:x}", Sha256::digest(&bytes));
    (doc, digest)
}

fn list_files(dir: &Path) -> Vec<PathBuf> {
    if !dir.exists() {
        return Vec::new();
    }
    std::fs::read_dir(dir)
        .expect("read dir")
        .map(|e| e.expect("dir entry").path())
        .collect()
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

fn low_free_space(_dir: &Path) -> wingman_core::Result<Option<u64>> {
    Ok(Some(1024))
}

fn unknown_free_space(_dir: &Path) -> wingman_core::Result<Option<u64>> {
    Ok(None)
}

#[test]
fn v1_to_v2_export_hash_equality() {
    let dir = tempdir().unwrap();
    let db_path = copy_fixture_to(dir.path(), "wingman-v1.sqlite3");
    let backup_dir = dir.path().join("noBackupFilesDir");

    let (pre_export, pre_sha) = {
        let engine = Engine::open_with_config(
            &db_path,
            MigrationConfig {
                steps: Some(&MIGRATIONS[..1]),
                backup_dir: Some(&backup_dir),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(engine.snapshot().unwrap().schema_version, 1);
        assert_eq!(engine.conversations(10).unwrap().len(), 2);
        assert_eq!(
            engine
                .search_memories("concise", 10, 0, false, 1_750_000_000)
                .unwrap()
                .len(),
            1
        );
        normalized_export_and_sha256(&engine)
    };

    {
        let conn = Connection::open(&db_path).unwrap();
        let user_version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(user_version, 1);
        let recorded_sha: String = conn
            .query_row(
                "SELECT sha256 FROM _wingman_migrations WHERE version=1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(recorded_sha, step_sha256(MIGRATIONS[0].sql));
    }

    let migrated = Engine::open_with_backup_dir(&db_path, &backup_dir).unwrap();

    assert_eq!(migrated.snapshot().unwrap().schema_version, 2);
    let (post_export, post_sha) = normalized_export_and_sha256(&migrated);
    assert_eq!(post_export, pre_export);
    assert_eq!(post_sha, pre_sha);
    drop(migrated);

    // Pre-migration backup must be deleted only after integrity_check + reopen verification passed.
    assert!(
        list_files(&backup_dir).is_empty(),
        "temporary pre-migration backup should be cleaned up after verified migration"
    );

    let conn = Connection::open(&db_path).unwrap();
    let user_version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(user_version, 2);
    let has_blocked_reason: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('notifications') WHERE name='blocked_reason')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let has_lateness_seconds: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('notifications') WHERE name='lateness_seconds')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(has_blocked_reason);
    assert!(has_lateness_seconds);
    let v2_sha: String = conn
        .query_row(
            "SELECT sha256 FROM _wingman_migrations WHERE version=2",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(v2_sha, step_sha256(MIGRATIONS[1].sql));
}

#[test]
fn prerunner_v1_with_zero_user_version_upgrades_without_data_loss() {
    let dir = tempdir().unwrap();
    let db_path = copy_fixture_to(dir.path(), "legacy-zero.sqlite3");
    let backup_dir = dir.path().join("backups");

    // Simulate a pre-runner v1 database whose PRAGMA user_version is still 0.
    {
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch("PRAGMA user_version=0;").unwrap();
    }

    let upgraded = Engine::open_with_backup_dir(&db_path, &backup_dir).unwrap();
    assert_eq!(upgraded.snapshot().unwrap().schema_version, 2);
    assert_eq!(upgraded.companion().unwrap().unwrap().name, "Aster");
    assert_eq!(upgraded.conversations(10).unwrap().len(), 2);
    assert!(list_files(&backup_dir).is_empty());
}

#[test]
fn interrupted_migration_rolls_back_and_preserves_verified_backup() {
    let dir = tempdir().unwrap();
    let db_path = copy_fixture_to(dir.path(), "interrupted.sqlite3");
    let backup_dir = dir.path().join("noBackupFilesDir");

    let (pre_export, pre_sha) = {
        let engine = Engine::open(&db_path).unwrap();
        normalized_export_and_sha256(&engine)
    };

    let failing_steps = [
        MIGRATIONS[0],
        MIGRATIONS[1],
        MigrationStep {
            version: 3,
            sql: V3_FAILING_SQL,
        },
    ];
    let err = Engine::open_with_config(
        &db_path,
        MigrationConfig {
            steps: Some(&failing_steps),
            backup_dir: Some(&backup_dir),
            ..Default::default()
        },
    )
    .err()
    .expect("failing v3 step must abort migration");
    assert!(matches!(err, CoreError::Storage(_)));

    // Step transaction must roll back completely to v2 with no partial DDL left behind.
    {
        let conn = Connection::open(&db_path).unwrap();
        let user_version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(user_version, 2);
        let partial_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='partial_v3_artifact')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(!partial_exists);
        let integrity: String = conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
    }

    let reopened = Engine::open(&db_path).unwrap();
    let (post_export, post_sha) = normalized_export_and_sha256(&reopened);
    assert_eq!(post_export, pre_export);
    assert_eq!(post_sha, pre_sha);

    // Pre-migration backup must remain intact, valid, and restorable.
    let backups = list_files(&backup_dir);
    assert_eq!(backups.len(), 1);
    let backup_file = &backups[0];
    {
        let backup_conn = Connection::open(backup_file).unwrap();
        let integrity: String = backup_conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
        let backup_version: i64 = backup_conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(backup_version, 2);
    }

    let restored_path = dir.path().join("restored.sqlite3");
    std::fs::copy(backup_file, &restored_path).unwrap();
    let restored = Engine::open(&restored_path).unwrap();
    let (restored_export, restored_sha) = normalized_export_and_sha256(&restored);
    assert_eq!(restored_export, pre_export);
    assert_eq!(restored_sha, pre_sha);
}

#[test]
fn multistep_migration_commits_per_step_and_preserves_backup_on_later_failure() {
    let dir = tempdir().unwrap();
    let db_path = copy_fixture_to(dir.path(), "multistep.sqlite3");
    let backup_dir = dir.path().join("noBackupFilesDir");

    let steps = [
        MIGRATIONS[0],
        MIGRATIONS[1],
        MigrationStep {
            version: 3,
            sql: V3_FAILING_SQL,
        },
    ];
    let err = Engine::open_with_config(
        &db_path,
        MigrationConfig {
            steps: Some(&steps),
            backup_dir: Some(&backup_dir),
            ..Default::default()
        },
    )
    .err()
    .expect("step 3 failure must abort");
    assert!(matches!(err, CoreError::Storage(_)));

    // Step 2 committed in its own transaction, step 3 rolled back cleanly, and v1 backup survived.
    let conn = Connection::open(&db_path).unwrap();
    let user_version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(user_version, 2);
    let partial_exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='partial_v3_artifact')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(!partial_exists);
    let backups = list_files(&backup_dir);
    assert_eq!(backups.len(), 1);
}

#[test]
fn newer_schema_and_checksum_mismatch_refusals() {
    let dir = tempdir().unwrap();
    let db_path = copy_fixture_to(dir.path(), "newer.sqlite3");
    let backup_dir = dir.path().join("noBackupFilesDir");

    {
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch("PRAGMA user_version=3;").unwrap();
    }

    let err = Engine::open_with_backup_dir(&db_path, &backup_dir)
        .err()
        .expect("user_version > latest must fail");
    assert!(matches!(err, CoreError::NewerSchema));
    assert!(!backup_dir.exists());

    // Tampered checksum in _wingman_migrations must fail closed.
    let checksum_db = copy_fixture_to(dir.path(), "tampered-checksum.sqlite3");
    drop(Engine::open(&checksum_db).unwrap());
    {
        let conn = Connection::open(&checksum_db).unwrap();
        conn.execute(
            "UPDATE _wingman_migrations SET sha256='0000deadbeef' WHERE version=1",
            [],
        )
        .unwrap();
    }
    let checksum_err = Engine::open(&checksum_db)
        .err()
        .expect("checksum mismatch must fail closed");
    assert!(matches!(checksum_err, CoreError::Invalid(_)));
}

#[test]
fn low_disk_refusal_aborts_before_backup_or_modification() {
    let dir = tempdir().unwrap();
    let db_path = copy_fixture_to(dir.path(), "low-disk.sqlite3");
    let backup_dir = dir.path().join("noBackupFilesDir");

    let (_, pre_sha) = {
        let engine = Engine::open_with_config(
            &db_path,
            MigrationConfig {
                steps: Some(&MIGRATIONS[..1]),
                backup_dir: Some(&backup_dir),
                ..Default::default()
            },
        )
        .unwrap();
        normalized_export_and_sha256(&engine)
    };

    let err = Engine::open_with_config(
        &db_path,
        MigrationConfig {
            steps: Some(MIGRATIONS),
            backup_dir: Some(&backup_dir),
            available_free_bytes: None,
            free_space_checker: Some(low_free_space),
        },
    )
    .err()
    .expect("low disk check must refuse migration");
    assert!(matches!(err, CoreError::Limit));
    assert!(!backup_dir.exists());

    // Explicit available_free_bytes (e.g. Android StatFs over FFI) also enforces the floor without probing.
    let err_direct = Engine::open_with_config(
        &db_path,
        MigrationConfig {
            steps: Some(MIGRATIONS),
            backup_dir: Some(&backup_dir),
            available_free_bytes: Some(1024),
            free_space_checker: None,
        },
    )
    .err()
    .expect("low available_free_bytes must refuse migration");
    assert!(matches!(err_direct, CoreError::Limit));
    assert!(!backup_dir.exists());

    // Unknown free space (probe returns None) must fail closed rather than silently bypassing.
    let err_unknown = Engine::open_with_config(
        &db_path,
        MigrationConfig {
            steps: Some(MIGRATIONS),
            backup_dir: Some(&backup_dir),
            available_free_bytes: None,
            free_space_checker: Some(unknown_free_space),
        },
    )
    .err()
    .expect("unknown free space must fail closed");
    assert!(matches!(err_unknown, CoreError::Invalid(_)));
    assert!(!backup_dir.exists());

    let conn = Connection::open(&db_path).unwrap();
    let user_version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(user_version, 1);
    drop(conn);

    let reopened = Engine::open_with_config(
        &db_path,
        MigrationConfig {
            steps: Some(&MIGRATIONS[..1]),
            backup_dir: Some(&backup_dir),
            ..Default::default()
        },
    )
    .unwrap();
    let (_, post_sha) = normalized_export_and_sha256(&reopened);
    assert_eq!(post_sha, pre_sha);
    drop(reopened);

    // Explicit sufficient available_free_bytes succeeds even if OS probe would return None.
    let migrated_with_override = Engine::open_with_config(
        &db_path,
        MigrationConfig {
            steps: Some(MIGRATIONS),
            backup_dir: Some(&backup_dir),
            available_free_bytes: Some(10 * 1024 * 1024),
            free_space_checker: Some(unknown_free_space),
        },
    )
    .unwrap();
    assert_eq!(migrated_with_override.snapshot().unwrap().schema_version, 2);
    assert!(list_files(&backup_dir).is_empty());

    // Host free-space probe should return a positive byte count for a real directory.
    let available = default_free_space_bytes(dir.path()).unwrap();
    assert!(available.is_some_and(|bytes| bytes > 0));
}

#[test]
fn delete_migrate_canary_scan() {
    let dir = tempdir().unwrap();
    let db_path = copy_fixture_to(dir.path(), "canary.sqlite3");
    let backup_dir = dir.path().join("noBackupFilesDir");
    let canary = "CANARY_DELETED_MEMORY_TOKEN_7391";

    let deleted_id = {
        let mut engine = Engine::open_with_config(
            &db_path,
            MigrationConfig {
                steps: Some(&MIGRATIONS[..1]),
                backup_dir: Some(&backup_dir),
                ..Default::default()
            },
        )
        .unwrap();
        let mem = engine
            .save_memory(MemoryInput {
                id: None,
                expected_version: None,
                kind: MemoryKind::Semantic,
                content: format!("Temporary note {canary}"),
                source: "user".into(),
                confidence: 1.0,
                confirmed: true,
                sensitive: false,
                pinned: false,
                expires_at: None,
                archived: false,
            })
            .unwrap();
        assert_eq!(
            engine
                .search_memories(canary, 10, 0, true, now() + 10)
                .unwrap()
                .len(),
            1
        );
        engine.delete_memory(&mem.id, mem.version).unwrap();
        mem.id
    };

    let steps = [
        MIGRATIONS[0],
        MIGRATIONS[1],
        MigrationStep {
            version: 3,
            sql: V3_ADDITIVE_SQL,
        },
    ];
    {
        let engine = Engine::open_with_config(
            &db_path,
            MigrationConfig {
                steps: Some(&steps),
                backup_dir: Some(&backup_dir),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(engine.snapshot().unwrap().schema_version, 3);
        assert!(
            engine
                .search_memories(canary, 10, 0, true, now() + 10)
                .unwrap()
                .is_empty()
        );
        let exported = engine.export().unwrap();
        let export_json = serde_json::to_string(&exported).unwrap();
        assert!(!export_json.contains(canary));
        assert!(
            exported["tombstones"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["entity_id"] == deleted_id)
        );
    }

    assert!(list_files(&backup_dir).is_empty());
    let db_bytes = std::fs::read(&db_path).unwrap();
    assert!(
        !contains_bytes(&db_bytes, canary.as_bytes()),
        "deleted memory canary leaked into migrated sqlite file bytes"
    );
    let wal_path = PathBuf::from(format!("{}-wal", db_path.display()));
    if wal_path.exists() {
        let wal_bytes = std::fs::read(&wal_path).unwrap();
        assert!(
            !contains_bytes(&wal_bytes, canary.as_bytes()),
            "deleted memory canary leaked into WAL bytes"
        );
    }
}

#[test]
fn android_must_not_open_core_file() {
    let android_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/android");
    assert!(android_dir.exists(), "apps/android directory missing");

    let gradle = std::fs::read_to_string(android_dir.join("app/build.gradle.kts")).unwrap();
    for forbidden_dep in ["androidx.room", "androidx.sqlite", "sqlcipher", "zetetic"] {
        assert!(
            !gradle.contains(forbidden_dep),
            "unexpected direct SQLite dependency {forbidden_dep} in build.gradle.kts"
        );
    }

    let main_src = android_dir.join("app/src/main");
    let mut stack = vec![main_src];
    let mut checked_files = 0usize;
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str());
            if !matches!(ext, Some("kt") | Some("java")) {
                continue;
            }
            checked_files += 1;
            let content = std::fs::read_to_string(&path).unwrap();
            for forbidden in [
                "android.database.sqlite",
                "androidx.sqlite",
                "androidx.room",
                "SQLiteOpenHelper",
                "openOrCreateDatabase",
                "openDatabase",
                "Room.databaseBuilder",
            ] {
                assert!(
                    !content.contains(forbidden),
                    "forbidden SQLite usage `{forbidden}` in {}",
                    path.display()
                );
            }
        }
    }
    assert!(checked_files > 0);

    let repo_kt = std::fs::read_to_string(
        android_dir.join("app/src/main/java/io/wingman/app/core/CompanionRepository.kt"),
    )
    .unwrap();
    assert!(repo_kt.contains("noBackupFilesDir.resolve(\"wingman.sqlite3\")"));
}

#[test]
fn concurrent_v1_to_v2_upgrade_succeeds_without_races() {
    let dir = tempdir().unwrap();
    let db_path = copy_fixture_to(dir.path(), "concurrent-v1.sqlite3");
    let backup_dir = dir.path().join("noBackupFilesDir");

    let start = Arc::new(Barrier::new(6));
    let workers: Vec<_> = (0..6)
        .map(|_| {
            let db_path = db_path.clone();
            let backup_dir = backup_dir.clone();
            let start = Arc::clone(&start);
            thread::spawn(move || {
                start.wait();
                let engine = Engine::open_with_backup_dir(&db_path, &backup_dir).unwrap();
                assert_eq!(engine.snapshot().unwrap().schema_version, 2);
                assert_eq!(engine.companion().unwrap().unwrap().name, "Aster");
            })
        })
        .collect();

    for worker in workers {
        worker.join().unwrap();
    }

    assert!(
        list_files(&backup_dir).is_empty(),
        "all temporary pre-migration backups must be cleaned up after concurrent upgrade"
    );
    let reopened = Engine::open_with_backup_dir(&db_path, &backup_dir).unwrap();
    assert_eq!(reopened.snapshot().unwrap().schema_version, 2);
    assert_eq!(reopened.conversations(10).unwrap().len(), 2);
}
