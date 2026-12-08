use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tempfile::tempdir;
use wingman_core::migrate::{
    MIGRATIONS, MigrationConfig, MigrationStep, SCHEMA_VERSION, step_sha256,
};
use wingman_core::{CoreError, Engine};

const V3_ADDITIVE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS upgrade_matrix_v3_marker (
    id INTEGER PRIMARY KEY,
    note TEXT NOT NULL
);
INSERT INTO upgrade_matrix_v3_marker(id, note) VALUES (1, 'v3 additive ok');
"#;

fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn copy_fixture(dir: &Path, fixture_name: &str, dest_name: &str) -> PathBuf {
    let dest = dir.join(dest_name);
    std::fs::copy(fixture_path(fixture_name), &dest)
        .unwrap_or_else(|e| panic!("failed to copy {fixture_name}: {e}"));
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

fn assert_integrity_and_migration_records(db_path: &Path, expected_steps: &[MigrationStep<'_>]) {
    let conn = Connection::open(db_path).expect("open sqlite for verification");
    let user_version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        user_version,
        expected_steps.last().expect("non-empty steps").version
    );

    let integrity: Vec<String> = conn
        .prepare("PRAGMA integrity_check")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(integrity, vec!["ok"]);

    let fk_violations = conn
        .prepare("PRAGMA foreign_key_check")
        .unwrap()
        .query([])
        .unwrap()
        .next()
        .unwrap()
        .is_some();
    assert!(!fk_violations, "foreign_key_check must pass");

    let mut stmt = conn
        .prepare("SELECT version, sha256 FROM _wingman_migrations ORDER BY version")
        .unwrap();
    let recorded: Vec<(i64, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(recorded.len(), expected_steps.len());
    for (idx, step) in expected_steps.iter().enumerate() {
        assert_eq!(recorded[idx].0, step.version);
        assert_eq!(recorded[idx].1, step_sha256(step.sql));
    }
}

fn list_files(dir: &Path) -> Vec<PathBuf> {
    if !dir.exists() {
        return Vec::new();
    }
    std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect()
}

#[test]
fn upgrade_matrix_prior_schemas_to_current() {
    struct PriorFixture {
        file: &'static str,
        companion_name: &'static str,
        expected_conversations: usize,
        search_term: &'static str,
        expected_posted: u64,
        expected_blocked: u64,
    }

    let cases = [
        PriorFixture {
            file: "v1.sqlite",
            companion_name: "Aster",
            expected_conversations: 2,
            search_term: "concise",
            expected_posted: 1,
            expected_blocked: 0,
        },
        PriorFixture {
            file: "v2.sqlite",
            companion_name: "Kiran",
            expected_conversations: 2,
            search_term: "Hinglish",
            expected_posted: 1,
            expected_blocked: 1,
        },
    ];

    for case in cases {
        let dir = tempdir().unwrap();
        let db_path = copy_fixture(dir.path(), case.file, &format!("copy-{}", case.file));
        let backup_dir = dir.path().join("noBackupFilesDir");

        let engine = Engine::open_with_backup_dir(&db_path, &backup_dir)
            .unwrap_or_else(|e| panic!("{} upgrade failed: {e}", case.file));

        let snap = engine.snapshot().unwrap();
        assert_eq!(snap.schema_version, SCHEMA_VERSION as u32);
        assert_eq!(
            snap.companion.as_ref().map(|c| c.name.as_str()),
            Some(case.companion_name)
        );
        assert_eq!(snap.conversations.len(), case.expected_conversations);

        let memories = engine
            .search_memories(case.search_term, 10, 0, false, 1_750_000_000)
            .unwrap();
        assert_eq!(
            memories.len(),
            1,
            "FTS should preserve non-sensitive memory"
        );

        let health = engine.reminder_health().unwrap();
        assert_eq!(health.posted_count, case.expected_posted);
        assert_eq!(health.blocked_count, case.expected_blocked);

        let (export_a, sha_a) = normalized_export_and_sha256(&engine);
        let (export_b, sha_b) = normalized_export_and_sha256(&engine);
        assert_eq!(export_a, export_b);
        assert_eq!(
            sha_a, sha_b,
            "export must be deterministic for {}",
            case.file
        );
        drop(engine);

        assert!(
            list_files(&backup_dir).is_empty(),
            "temporary migration backup must be cleaned up for {}",
            case.file
        );
        assert_integrity_and_migration_records(&db_path, MIGRATIONS);
    }
}

#[test]
fn v2_fixture_preserves_v2_notification_metrics_and_upgrades_to_v3() {
    let dir = tempdir().unwrap();
    let db_path = copy_fixture(dir.path(), "v2.sqlite", "wingman-v2.sqlite3");
    let backup_dir = dir.path().join("noBackupFilesDir");

    let (v2_export, v2_sha) = {
        let engine = Engine::open_with_backup_dir(&db_path, &backup_dir).unwrap();
        assert_eq!(engine.snapshot().unwrap().schema_version, 2);
        assert_eq!(engine.companion().unwrap().unwrap().name, "Kiran");
        assert_eq!(engine.tasks().unwrap().len(), 2);

        let health = engine.reminder_health().unwrap();
        assert_eq!(health.posted_count, 1);
        assert_eq!(health.blocked_count, 1);
        assert_eq!(
            health.last_blocked_reason.as_deref(),
            Some("post_notifications_denied")
        );
        assert_eq!(health.lateness_sample_count, 1);
        assert_eq!(health.last_lateness_seconds, Some(18));

        // Sensitive memory must stay hidden when include_sensitive is false.
        assert!(
            engine
                .search_memories("Indiranagar", 10, 0, false, 1_750_000_000)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            engine
                .search_memories("Indiranagar", 10, 0, true, 1_750_000_000)
                .unwrap()
                .len(),
            1
        );

        normalized_export_and_sha256(&engine)
    };

    let steps_v3 = [
        MIGRATIONS[0],
        MIGRATIONS[1],
        MigrationStep {
            version: 3,
            sql: V3_ADDITIVE_SQL,
        },
    ];
    let upgraded = Engine::open_with_config(
        &db_path,
        MigrationConfig {
            steps: Some(&steps_v3),
            backup_dir: Some(&backup_dir),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(upgraded.snapshot().unwrap().schema_version, 3);
    let (v3_export, v3_sha) = normalized_export_and_sha256(&upgraded);
    assert_eq!(v3_export, v2_export);
    assert_eq!(v3_sha, v2_sha);
    assert_eq!(
        upgraded.reminder_health().unwrap().last_lateness_seconds,
        Some(18)
    );
    drop(upgraded);

    assert!(list_files(&backup_dir).is_empty());
    assert_integrity_and_migration_records(&db_path, &steps_v3);
}

#[test]
fn newer_schema_refusal_on_v3_plus_for_all_fixtures() {
    for fixture in ["v1.sqlite", "v2.sqlite"] {
        for future_version in [3_i64, 4, 99] {
            let dir = tempdir().unwrap();
            let db_path =
                copy_fixture(dir.path(), fixture, &format!("v{future_version}-{fixture}"));
            let backup_dir = dir.path().join("noBackupFilesDir");

            {
                let conn = Connection::open(&db_path).unwrap();
                conn.execute_batch(&format!("PRAGMA user_version={future_version};"))
                    .unwrap();
            }

            let err = Engine::open_with_backup_dir(&db_path, &backup_dir)
                .err()
                .expect("future schema version must be refused");
            assert!(
                matches!(err, CoreError::NewerSchema),
                "expected NewerSchema for {fixture} at v{future_version}, got {err:?}"
            );
            assert!(!backup_dir.exists());

            let conn = Connection::open(&db_path).unwrap();
            let version_after: i64 = conn
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap();
            assert_eq!(version_after, future_version);
        }
    }
}

#[test]
fn v2_fixture_refuses_tampered_checksum_and_is_closed_and_clean() {
    let raw_v2 = fixture_path("v2.sqlite");
    assert!(raw_v2.is_file(), "v2.sqlite fixture must exist");
    for suffix in ["-wal", "-shm", "-journal"] {
        let sidecar = PathBuf::from(format!("{}{}", raw_v2.display(), suffix));
        assert!(
            !sidecar.exists(),
            "checked-in v2.sqlite must be closed without {suffix}"
        );
    }

    let dir = tempdir().unwrap();
    let db_path = copy_fixture(dir.path(), "v2.sqlite", "tamper-v2.sqlite3");
    {
        let conn = Connection::open(&db_path).unwrap();
        conn.execute(
            "UPDATE _wingman_migrations SET sha256='deadbeef0000' WHERE version=2",
            [],
        )
        .unwrap();
    }
    let err = Engine::open(&db_path)
        .err()
        .expect("tampered v2 checksum must fail closed");
    assert!(matches!(err, CoreError::Invalid(_)));
}
