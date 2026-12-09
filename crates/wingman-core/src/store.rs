use crate::*;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::de::DeserializeOwned;
use std::path::Path;
use uuid::Uuid;

pub struct Engine {
    pub(crate) conn: Connection,
    pub(crate) schema_version: u32,
}

pub(crate) fn decode<T: DeserializeOwned>(value: String) -> Result<T> {
    Ok(serde_json::from_str(&value)?)
}

/// Settings validation shared by `save_settings` and restore-from-export.
pub(crate) fn validate_settings(settings: &Settings) -> Result<()> {
    if settings.share_sensitive {
        return Err(CoreError::Denied("Sensitive-memory sharing requires a separately verified provider and downstream data policy; it is disabled in this development build".into()));
    }
    jiff::tz::TimeZone::get(&settings.timezone)
        .map_err(|_| CoreError::Invalid("Use a valid IANA time zone".into()))?;
    if settings.quiet_start_hour > 23
        || settings.quiet_end_hour > 23
        || settings.daily_notification_limit > 100
        || settings.brief_time_minutes >= 24 * 60
        || !matches!(
            settings.autonomy.as_str(),
            "manual" | "supervised" | "autonomous"
        )
    {
        return Err(CoreError::Invalid(
            "Invalid attention or autonomy setting".into(),
        ));
    }
    if !settings.free_only {
        return Err(CoreError::Denied(
            "Paid inference is unavailable until an approved budget authority is connected".into(),
        ));
    }
    Ok(())
}

/// Companion limits shared by `save_companion` and restore-from-export.
pub(crate) fn validate_companion_fields(
    name: &str,
    personality: &str,
    instructions: &str,
) -> Result<()> {
    text_valid(name, 80, "Companion name")?;
    if personality.len() > 2048 || instructions.len() > 8192 {
        return Err(CoreError::Limit);
    }
    Ok(())
}

impl Engine {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_config(path, crate::migrate::MigrationConfig::default())
    }

    pub fn open_with_backup_dir(
        path: impl AsRef<Path>,
        backup_dir: impl AsRef<Path>,
    ) -> Result<Self> {
        Self::open_with_config(
            path,
            crate::migrate::MigrationConfig {
                backup_dir: Some(backup_dir.as_ref()),
                ..Default::default()
            },
        )
    }

    pub fn open_with_config(
        path: impl AsRef<Path>,
        config: crate::migrate::MigrationConfig<'_>,
    ) -> Result<Self> {
        let path_ref = path.as_ref();
        let mut conn = Self::open_connection(path_ref)?;
        let schema_version =
            crate::migrate::migrate_with_config(&mut conn, Some(path_ref), config)? as u32;
        Ok(Self {
            conn,
            schema_version,
        })
    }

    fn open_connection(path: &Path) -> Result<Connection> {
        let conn = Connection::open(path)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        for attempt in 0..8 {
            match conn.execute_batch(
                "PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA secure_delete=ON;",
            ) {
                Ok(()) => break,
                Err(rusqlite::Error::SqliteFailure(code, _))
                    if matches!(
                        code.code,
                        rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
                    ) && attempt < 7 =>
                {
                    std::thread::sleep(std::time::Duration::from_millis(5u64 << attempt))
                }
                Err(e) => return Err(e.into()),
            }
        }
        Ok(conn)
    }

    pub fn settings(&self) -> Result<Settings> {
        let body: Option<String> = self
            .conn
            .query_row("SELECT body FROM settings WHERE id=1", [], |r| r.get(0))
            .optional()?;
        body.map(decode).unwrap_or_else(|| Ok(Settings::default()))
    }

    pub fn save_settings(&mut self, settings: Settings) -> Result<Settings> {
        validate_settings(&settings)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO settings(id,body) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET body=excluded.body",
            [serde_json::to_string(&settings)?],
        )?;
        tx.execute(
            "UPDATE metadata SET value=value+1 WHERE key='memory_epoch'",
            [],
        )?;
        if !settings.proactive_enabled {
            tx.execute(
                "UPDATE notifications SET acknowledged_at=?1,delivery_outcome='disabled' WHERE acknowledged_at IS NULL",
                [now()],
            )?;
        }
        tx.commit()?;
        self.activity(
            "settings_changed",
            "Companion privacy and attention settings updated",
            None,
        )?;
        Ok(settings)
    }

    pub fn companion(&self) -> Result<Option<Companion>> {
        self.conn
            .query_row("SELECT body FROM companion WHERE singleton=1", [], |r| {
                r.get::<_, String>(0)
            })
            .optional()?
            .map(decode)
            .transpose()
    }

    pub fn save_companion(&mut self, input: CompanionInput) -> Result<Companion> {
        validate_companion_fields(&input.name, &input.personality, &input.instructions)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let old = tx
            .query_row("SELECT body FROM companion WHERE singleton=1", [], |r| {
                r.get::<_, String>(0)
            })
            .optional()?
            .map(decode::<Companion>)
            .transpose()?;
        if old.as_ref().map(|x| x.version) != input.expected_version {
            return Err(CoreError::Conflict);
        }
        let at = now();
        let companion = Companion {
            id: old
                .as_ref()
                .map(|c| c.id.clone())
                .unwrap_or_else(|| Uuid::new_v4().to_string()),
            name: input.name.trim().into(),
            personality: input.personality,
            instructions: input.instructions,
            created_at: old.as_ref().map_or(at, |c| c.created_at),
            updated_at: at,
            version: old.as_ref().map_or(1, |c| c.version + 1),
        };
        tx.execute(
            "INSERT INTO companion(singleton,body) VALUES(1,?1) ON CONFLICT(singleton) DO UPDATE SET body=excluded.body",
            [serde_json::to_string(&companion)?],
        )?;
        tx.commit()?;
        self.activity(
            "identity_changed",
            "Companion identity saved",
            Some(&companion.id),
        )?;
        Ok(companion)
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        let memory_count = self.conn.query_row(
            "SELECT COUNT(*) FROM memories WHERE archived=0 AND (expires_at IS NULL OR expires_at>?1)",
            [now()],
            |r| r.get::<_, i64>(0),
        )? as u64;
        let active_task_count = self.conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE state NOT IN ('completed','failed','cancelled')",
            [],
            |r| r.get::<_, i64>(0),
        )? as u64;
        let pending_notification_count = self.conn.query_row(
            "SELECT COUNT(*) FROM notifications WHERE eligible=1 AND acknowledged_at IS NULL",
            [],
            |r| r.get::<_, i64>(0),
        )? as u64;
        Ok(Snapshot {
            schema_version: self.schema_version,
            companion: self.companion()?,
            conversations: self.conversations(30)?,
            memory_count,
            active_task_count,
            pending_notification_count,
            settings: self.settings()?,
        })
    }

    pub fn activity(&self, kind: &str, summary: &str, entity_id: Option<&str>) -> Result<()> {
        text_valid(kind, 80, "Activity kind")?;
        text_valid(summary, 512, "Activity summary")?;
        self.conn.execute(
            "INSERT INTO activity(id,kind,summary,created_at,entity_id) VALUES(?1,?2,?3,?4,?5)",
            params![Uuid::new_v4().to_string(), kind, summary, now(), entity_id],
        )?;
        Ok(())
    }

    pub fn activities(&self, limit: u32) -> Result<Vec<Activity>> {
        let mut s = self.conn.prepare(
            "SELECT id,kind,summary,created_at,entity_id FROM activity ORDER BY rowid DESC LIMIT ?1",
        )?;
        Ok(s.query_map([limit.clamp(1, 200)], |r| {
            Ok(Activity {
                id: r.get(0)?,
                kind: r.get(1)?,
                summary: r.get(2)?,
                created_at: r.get(3)?,
                entity_id: r.get(4)?,
            })
        })?
        .collect::<std::result::Result<_, _>>()?)
    }
}
