use crate::{CoreError, Result, now};
use rusqlite::{Connection, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const SCHEMA_VERSION: i64 = 2;

const MIGRATIONS_TABLE_SQL: &str = "CREATE TABLE IF NOT EXISTS _wingman_migrations(\
    version INTEGER PRIMARY KEY,\
    sha256 TEXT NOT NULL,\
    applied_at INTEGER NOT NULL\
);";

const V1_CORE_TABLES: &[&str] = &[
    "companion",
    "settings",
    "metadata",
    "conversations",
    "messages",
    "memories",
    "tombstones",
    "tasks",
    "task_runs",
    "notifications",
    "activity",
    "budgets",
    "reservations",
    "memory_fts",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MigrationStep<'a> {
    pub version: i64,
    pub sql: &'a str,
}

pub const MIGRATIONS: &[MigrationStep<'static>] = &[
    MigrationStep {
        version: 1,
        sql: include_str!("../migrations/001.sql"),
    },
    MigrationStep {
        version: 2,
        sql: include_str!("../migrations/002.sql"),
    },
];

pub type FreeSpaceChecker = fn(&Path) -> Result<Option<u64>>;

#[derive(Clone, Copy, Debug, Default)]
pub struct MigrationConfig<'a> {
    pub steps: Option<&'a [MigrationStep<'a>]>,
    pub backup_dir: Option<&'a Path>,
    pub available_free_bytes: Option<u64>,
    pub free_space_checker: Option<FreeSpaceChecker>,
}

pub fn step_sha256(sql: &str) -> String {
    let normalized = sql.replace("\r\n", "\n");
    format!("{:x}", Sha256::digest(normalized.as_bytes()))
}

pub fn migrate(conn: &mut Connection) -> Result<()> {
    migrate_with_config(conn, None, MigrationConfig::default())?;
    Ok(())
}

pub fn migrate_with_config(
    conn: &mut Connection,
    db_path: Option<&Path>,
    config: MigrationConfig<'_>,
) -> Result<i64> {
    let steps = config.steps.unwrap_or(MIGRATIONS);
    let target_version = validate_steps(steps)?;

    let is_file = db_path.is_some_and(|p| is_file_backed(p, conn));
    let inspect = inspect_schema_locked(conn, steps, target_version)?;
    if !inspect.needs_migration {
        return Ok(target_version);
    }

    let pre_migration_backup = if inspect.has_existing_schema && is_file {
        let path = db_path.expect("checked is_some");
        let backup_dir = resolve_backup_dir(path, config.backup_dir);
        let space_probe_dir = nearest_existing_dir(&backup_dir);
        check_free_space(
            path,
            &space_probe_dir,
            config.available_free_bytes,
            config.free_space_checker,
        )?;
        std::fs::create_dir_all(&backup_dir)
            .map_err(|e| CoreError::Invalid(format!("Unable to prepare backup directory: {e}")))?;
        Some(create_pre_migration_backup(
            conn,
            path,
            &backup_dir,
            inspect.current_version,
            target_version,
        )?)
    } else {
        None
    };

    for step in steps {
        apply_or_verify_step(conn, steps, step, target_version)?;
    }

    if is_file {
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    }

    if let Some(backup_path) = pre_migration_backup {
        verify_integrity(conn)?;
        if let Some(path) = db_path.filter(|_| is_file) {
            verify_reopen(path, steps, target_version)?;
        }
        std::fs::remove_file(&backup_path).map_err(|e| {
            CoreError::Invalid(format!("Unable to delete verified migration backup: {e}"))
        })?;
    }

    Ok(target_version)
}

struct SchemaInspection {
    current_version: i64,
    has_existing_schema: bool,
    needs_migration: bool,
}

fn inspect_schema_locked(
    conn: &mut Connection,
    steps: &[MigrationStep<'_>],
    target_version: i64,
) -> Result<SchemaInspection> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current_version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if current_version < 0 {
        return Err(CoreError::Invalid("Negative schema version".into()));
    }
    if current_version > target_version {
        return Err(CoreError::NewerSchema);
    }

    let has_migrations_table = migrations_table_exists(&tx)?;
    let existing_tables = existing_user_tables(&tx)?;
    let has_existing_schema = !existing_tables.is_empty();

    let recorded_versions = if has_migrations_table {
        verify_recorded_checksums(&tx, steps, current_version, target_version)?
    } else {
        Vec::new()
    };

    if has_existing_schema && (current_version == 0 || !has_migrations_table) {
        verify_v1_schema_present(&existing_tables)?;
    }

    let needs_migration = current_version < target_version;
    if !needs_migration {
        for step in steps {
            if !recorded_versions.contains(&step.version) {
                if step.version == 1 && !has_migrations_table {
                    adopt_v1_metadata_tx(&tx, step)?;
                } else {
                    return Err(CoreError::Invalid(format!(
                        "Missing migration checksum record for version {}",
                        step.version
                    )));
                }
            }
        }
    }
    tx.commit()?;
    Ok(SchemaInspection {
        current_version,
        has_existing_schema,
        needs_migration,
    })
}

fn validate_steps(steps: &[MigrationStep<'_>]) -> Result<i64> {
    if steps.is_empty() {
        return Err(CoreError::Invalid("No migration steps configured".into()));
    }
    for (idx, step) in steps.iter().enumerate() {
        let expected = (idx as i64) + 1;
        if step.version != expected {
            return Err(CoreError::Invalid(
                "Migration versions must be contiguous starting at 1".into(),
            ));
        }
    }
    Ok(steps.last().expect("non-empty").version)
}

fn migrations_table_exists(conn: &Connection) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='_wingman_migrations')",
        [],
        |r| r.get(0),
    )?)
}

fn existing_user_tables(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name != '_wingman_migrations' ORDER BY name",
    )?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

fn verify_v1_schema_present(tables: &[String]) -> Result<()> {
    for required in V1_CORE_TABLES {
        if !tables.iter().any(|t| t == required) {
            return Err(CoreError::Invalid(
                "Database schema is incomplete or unrecognized".into(),
            ));
        }
    }
    Ok(())
}

fn verify_recorded_checksums(
    conn: &Connection,
    steps: &[MigrationStep<'_>],
    current_version: i64,
    target_version: i64,
) -> Result<Vec<i64>> {
    let mut stmt =
        conn.prepare("SELECT version, sha256 FROM _wingman_migrations ORDER BY version")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
    let mut versions = Vec::new();
    for row in rows {
        let (version, recorded_sha) = row?;
        if version > target_version {
            return Err(CoreError::NewerSchema);
        }
        if version < 1 || version > current_version {
            return Err(CoreError::Invalid(format!(
                "Invalid recorded migration version {version}"
            )));
        }
        let expected_sha = step_sha256(steps[(version - 1) as usize].sql);
        if recorded_sha != expected_sha {
            return Err(CoreError::Invalid(format!(
                "Migration checksum mismatch for version {version}"
            )));
        }
        versions.push(version);
    }
    Ok(versions)
}

fn adopt_v1_metadata_tx(tx: &rusqlite::Transaction<'_>, step: &MigrationStep<'_>) -> Result<()> {
    tx.execute_batch(MIGRATIONS_TABLE_SQL)?;
    let existing: Option<String> = tx
        .query_row(
            "SELECT sha256 FROM _wingman_migrations WHERE version=?1",
            [step.version],
            |r| r.get(0),
        )
        .ok();
    let expected = step_sha256(step.sql);
    match existing {
        Some(sha) if sha != expected => {
            return Err(CoreError::Invalid(
                "Migration checksum mismatch for version 1".into(),
            ));
        }
        Some(_) => {}
        None => {
            tx.execute(
                "INSERT INTO _wingman_migrations(version, sha256, applied_at) VALUES(?1, ?2, ?3)",
                params![step.version, expected, now()],
            )?;
        }
    }
    Ok(())
}

fn apply_or_verify_step(
    conn: &mut Connection,
    steps: &[MigrationStep<'_>],
    step: &MigrationStep<'_>,
    target_version: i64,
) -> Result<i64> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let locked_version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if locked_version > target_version {
        return Err(CoreError::NewerSchema);
    }

    let has_migrations_table = migrations_table_exists(&tx)?;
    if has_migrations_table {
        let _ = verify_recorded_checksums(&tx, steps, locked_version, target_version)?;
    }

    if locked_version >= step.version {
        if has_migrations_table {
            let recorded: Option<String> = tx
                .query_row(
                    "SELECT sha256 FROM _wingman_migrations WHERE version=?1",
                    [step.version],
                    |r| r.get(0),
                )
                .ok();
            match recorded {
                Some(sha) if sha != step_sha256(step.sql) => {
                    return Err(CoreError::Invalid(format!(
                        "Migration checksum mismatch for version {}",
                        step.version
                    )));
                }
                Some(_) => {}
                None if step.version == 1 => {
                    let existing_tables = existing_user_tables(&tx)?;
                    verify_v1_schema_present(&existing_tables)?;
                    adopt_v1_metadata_tx(&tx, step)?;
                }
                None => {
                    return Err(CoreError::Invalid(format!(
                        "Missing migration checksum record for version {}",
                        step.version
                    )));
                }
            }
        } else if step.version == 1 {
            let existing_tables = existing_user_tables(&tx)?;
            verify_v1_schema_present(&existing_tables)?;
            adopt_v1_metadata_tx(&tx, step)?;
        } else {
            return Err(CoreError::Invalid(format!(
                "Missing migration checksum record for version {}",
                step.version
            )));
        }
        tx.commit()?;
        return Ok(locked_version);
    }

    if step.version == 1 && locked_version == 0 {
        let existing_tables = existing_user_tables(&tx)?;
        if !existing_tables.is_empty() {
            verify_v1_schema_present(&existing_tables)?;
            tx.execute_batch(MIGRATIONS_TABLE_SQL)?;
            tx.execute(
                "INSERT OR IGNORE INTO _wingman_migrations(version, sha256, applied_at) VALUES(?1, ?2, ?3)",
                params![step.version, step_sha256(step.sql), now()],
            )?;
            tx.execute_batch("PRAGMA user_version=1;")?;
            tx.commit()?;
            return Ok(1);
        }
    }

    tx.execute_batch(MIGRATIONS_TABLE_SQL)?;
    tx.execute_batch(step.sql)?;
    if tx.is_autocommit() {
        return Err(CoreError::Invalid(format!(
            "Migration step {} committed or aborted its transaction",
            step.version
        )));
    }
    tx.execute(
        "INSERT INTO _wingman_migrations(version, sha256, applied_at) VALUES(?1, ?2, ?3)",
        params![step.version, step_sha256(step.sql), now()],
    )?;
    tx.execute_batch(&format!("PRAGMA user_version={};", step.version))?;
    tx.commit()?;
    Ok(step.version)
}

fn is_file_backed(path: &Path, conn: &Connection) -> bool {
    let raw = path.to_string_lossy();
    if raw.is_empty() || raw == ":memory:" || raw.starts_with("file::memory:") {
        return false;
    }
    conn.path().is_some_and(|p| !p.is_empty())
}

fn resolve_backup_dir(db_path: &Path, configured: Option<&Path>) -> PathBuf {
    if let Some(dir) = configured {
        return dir.to_path_buf();
    }
    db_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .join(".wingman-backups")
}

fn nearest_existing_dir(path: &Path) -> PathBuf {
    let mut current = path.to_path_buf();
    while !current.exists() {
        match current.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => current = parent.to_path_buf(),
            _ => return PathBuf::from("."),
        }
    }
    current
}

fn required_backup_bytes(db_path: &Path) -> Result<u64> {
    let db_len = std::fs::metadata(db_path)
        .map(|m| m.len())
        .map_err(|e| CoreError::Invalid(format!("Unable to stat database file: {e}")))?;
    let wal_path = PathBuf::from(format!("{}-wal", db_path.display()));
    let wal_len = std::fs::metadata(&wal_path).map(|m| m.len()).unwrap_or(0);
    Ok(db_len
        .saturating_add(wal_len)
        .saturating_mul(2)
        .max(64 * 1024))
}

fn check_free_space(
    db_path: &Path,
    backup_dir: &Path,
    available_free_bytes: Option<u64>,
    checker: Option<FreeSpaceChecker>,
) -> Result<()> {
    let required = required_backup_bytes(db_path)?;
    if let Some(available) = available_free_bytes {
        if available < required {
            return Err(CoreError::Limit);
        }
        return Ok(());
    }

    let probe = checker.unwrap_or(default_free_space_bytes);
    let db_parent = db_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    for target in [db_parent, backup_dir] {
        let Some(available) = probe(target)? else {
            return Err(CoreError::Invalid(
                "Unable to determine available disk space before migration".into(),
            ));
        };
        if available < required {
            return Err(CoreError::Limit);
        }
    }
    Ok(())
}

pub fn default_free_space_bytes(dir: &Path) -> Result<Option<u64>> {
    #[cfg(unix)]
    {
        let target = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        let output = match std::process::Command::new("df")
            .arg("-k")
            .arg(&target)
            .output()
        {
            Ok(out) if out.status.success() => out,
            _ => return Ok(None),
        };
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines().skip(1).rev() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if let Some(pct_idx) = cols.iter().position(|c| c.ends_with('%'))
                && pct_idx >= 1
                && let Ok(kib) = cols[pct_idx - 1].parse::<u64>()
            {
                return Ok(Some(kib.saturating_mul(1024)));
            }
        }
        Ok(None)
    }
    #[cfg(windows)]
    {
        let canonical = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        let path_str = canonical.to_string_lossy();
        let clean = path_str.strip_prefix(r"\\?\").unwrap_or(&path_str);
        let output = match std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "[System.IO.DriveInfo]::new($env:WINGMAN_FS_PATH).AvailableFreeSpace",
            ])
            .env("WINGMAN_FS_PATH", clean)
            .output()
        {
            Ok(out) if out.status.success() => out,
            _ => return Ok(None),
        };
        let text = String::from_utf8_lossy(&output.stdout);
        Ok(text.trim().parse::<u64>().ok())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = dir;
        Ok(None)
    }
}

fn create_pre_migration_backup(
    conn: &Connection,
    db_path: &Path,
    backup_dir: &Path,
    from_version: i64,
    to_version: i64,
) -> Result<PathBuf> {
    let stem = db_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("wingman");
    let backup_path = backup_dir.join(format!(
        "{stem}.pre-v{from_version}-to-v{to_version}-{}.sqlite3",
        Uuid::new_v4()
    ));
    let backup_str = backup_path
        .to_str()
        .ok_or_else(|| CoreError::Invalid("Backup path is not valid UTF-8".into()))?;
    conn.execute("VACUUM INTO ?1", [backup_str])?;
    let meta = std::fs::metadata(&backup_path).map_err(|e| {
        CoreError::Invalid(format!("Pre-migration backup file was not created: {e}"))
    })?;
    if meta.len() == 0 {
        return Err(CoreError::Invalid(
            "Pre-migration backup file is empty".into(),
        ));
    }
    Ok(backup_path)
}

fn verify_integrity(conn: &Connection) -> Result<()> {
    let mut stmt = conn.prepare("PRAGMA integrity_check")?;
    let rows: Vec<String> = stmt
        .query_map([], |r| r.get(0))?
        .collect::<std::result::Result<_, _>>()?;
    if rows.as_slice() != ["ok"] {
        return Err(CoreError::Invalid(
            "Database failed integrity check after migration".into(),
        ));
    }
    let mut fk_stmt = conn.prepare("PRAGMA foreign_key_check")?;
    let has_fk_violations = fk_stmt.query([])?.next()?.is_some();
    if has_fk_violations {
        return Err(CoreError::Invalid(
            "Database failed foreign key check after migration".into(),
        ));
    }
    Ok(())
}

fn verify_reopen(db_path: &Path, steps: &[MigrationStep<'_>], target_version: i64) -> Result<()> {
    let verify_conn = Connection::open(db_path)?;
    verify_conn.busy_timeout(std::time::Duration::from_secs(5))?;
    verify_conn.execute_batch("PRAGMA foreign_keys=ON;")?;
    let version: i64 = verify_conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version != target_version {
        return Err(CoreError::Invalid(
            "Database user_version mismatch after migration".into(),
        ));
    }
    verify_integrity(&verify_conn)?;
    verify_recorded_checksums(&verify_conn, steps, version, target_version)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_sha256_normalizes_crlf_and_lf() {
        assert_eq!(
            step_sha256("CREATE TABLE t(a INT);\r\nINSERT INTO t VALUES(1);\r\n"),
            step_sha256("CREATE TABLE t(a INT);\nINSERT INTO t VALUES(1);\n")
        );
    }

    #[test]
    fn validate_steps_requires_contiguous_versions_from_one() {
        assert!(matches!(validate_steps(&[]), Err(CoreError::Invalid(_))));
        assert!(matches!(
            validate_steps(&[MigrationStep {
                version: 2,
                sql: "SELECT 1;"
            }]),
            Err(CoreError::Invalid(_))
        ));
        assert!(matches!(
            validate_steps(&[
                MigrationStep {
                    version: 1,
                    sql: "SELECT 1;"
                },
                MigrationStep {
                    version: 3,
                    sql: "SELECT 1;"
                }
            ]),
            Err(CoreError::Invalid(_))
        ));
        assert_eq!(
            validate_steps(&[
                MigrationStep {
                    version: 1,
                    sql: "SELECT 1;"
                },
                MigrationStep {
                    version: 2,
                    sql: "SELECT 1;"
                }
            ])
            .unwrap(),
            2
        );
    }
}
