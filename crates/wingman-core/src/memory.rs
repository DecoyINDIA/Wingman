use crate::store::decode;
use crate::*;
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

impl Engine {
    pub fn memory(&self, id: &str) -> Result<Memory> {
        let body: Option<String> = self
            .conn
            .query_row("SELECT body FROM memories WHERE id=?1", [id], |r| r.get(0))
            .optional()?;
        decode(body.ok_or(CoreError::NotFound)?)
    }

    pub fn save_memory(&mut self, input: MemoryInput) -> Result<Memory> {
        self.save_memory_as(input, true)
    }

    pub fn propose_memory(&mut self, mut input: MemoryInput) -> Result<Memory> {
        if !self.settings()?.memory_enabled {
            return Err(CoreError::Denied("Memory collection is disabled".into()));
        }
        input.confirmed = false;
        self.save_memory_as(input, false)
    }

    fn save_memory_as(&mut self, input: MemoryInput, user: bool) -> Result<Memory> {
        validate_memory_fields(&input.content, &input.source, input.confidence)?;
        if !user && (input.id.is_some() || input.sensitive) {
            return Err(CoreError::Denied(
                "Automatic extraction cannot edit memories or store sensitive facts".into(),
            ));
        }
        let fingerprint = memory_fingerprint(&input.kind, &input.content);
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let old = if let Some(id) = &input.id {
            let body: Option<String> = tx
                .query_row("SELECT body FROM memories WHERE id=?1", [id], |r| r.get(0))
                .optional()?;
            Some(decode::<Memory>(body.ok_or(CoreError::NotFound)?)?)
        } else {
            None
        };
        if old.as_ref().map(|m| m.version) != input.expected_version {
            return Err(CoreError::Conflict);
        }
        if old.is_none() {
            let duplicate: Option<String> = tx
                .query_row(
                    "SELECT body FROM memories WHERE fingerprint=?1 AND archived=0 AND (expires_at IS NULL OR expires_at>?2) LIMIT 1",
                    params![fingerprint, now()],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(body) = duplicate {
                let existing: Memory = decode(body)?;
                if user
                    && existing.content == input.content.trim()
                    && existing.source == input.source
                    && existing.confidence == input.confidence
                    && existing.confirmed == input.confirmed
                    && existing.sensitive == input.sensitive
                    && existing.pinned == input.pinned
                    && existing.expires_at == input.expires_at
                    && existing.archived == input.archived
                {
                    return Ok(existing);
                }
                return Err(CoreError::Conflict);
            }
        }
        let at = now();
        let m = Memory {
            id: old
                .as_ref()
                .map(|m| m.id.clone())
                .unwrap_or_else(|| Uuid::new_v4().to_string()),
            kind: input.kind,
            content: input.content.trim().into(),
            source: input.source,
            confidence: input.confidence,
            confirmed: input.confirmed,
            sensitive: input.sensitive,
            pinned: input.pinned,
            created_at: old.as_ref().map_or(at, |m| m.created_at),
            updated_at: at,
            expires_at: input.expires_at,
            archived: input.archived,
            version: old.as_ref().map_or(1, |m| m.version + 1),
        };
        tx.execute(
            "INSERT INTO memories(id,content,body,fingerprint,sensitive,archived,expires_at,updated_at,version) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(id) DO UPDATE SET content=excluded.content,body=excluded.body,fingerprint=excluded.fingerprint,sensitive=excluded.sensitive,archived=excluded.archived,expires_at=excluded.expires_at,updated_at=excluded.updated_at,version=excluded.version",
            params![
                m.id,
                m.content,
                serde_json::to_string(&m)?,
                fingerprint,
                m.sensitive,
                m.archived,
                m.expires_at,
                m.updated_at,
                m.version
            ],
        )?;
        tx.execute(
            "UPDATE metadata SET value=value+1 WHERE key='memory_epoch'",
            [],
        )?;
        tx.commit()?;
        self.activity(
            "memory_saved",
            "Memory saved with source and version",
            Some(&m.id),
        )?;
        Ok(m)
    }

    pub fn search_memories(
        &self,
        query: &str,
        limit: u32,
        offset: u32,
        include_sensitive: bool,
        at: i64,
    ) -> Result<Vec<Memory>> {
        if query.len() > 4096 || offset > 1_000_000 {
            return Err(CoreError::Limit);
        }
        let terms = fts_query(query);
        if !query.trim().is_empty() && terms.is_empty() {
            return Ok(Vec::new());
        }
        let rows: Vec<String> = if terms.is_empty() {
            let mut s = self.conn.prepare(
                "SELECT body FROM memories WHERE archived=0 AND (expires_at IS NULL OR expires_at>?1) AND (?2 OR sensitive=0) ORDER BY updated_at DESC,id LIMIT ?3 OFFSET ?4",
            )?;
            s.query_map(
                params![at, include_sensitive, limit.clamp(1, 100), offset],
                |r| r.get(0),
            )?
            .collect::<std::result::Result<_, _>>()?
        } else {
            let mut s = self.conn.prepare(
                "SELECT m.body FROM memories m JOIN memory_fts f ON m.rowid=f.rowid WHERE memory_fts MATCH ?1 AND m.archived=0 AND (m.expires_at IS NULL OR m.expires_at>?2) AND (?3 OR m.sensitive=0) ORDER BY bm25(memory_fts),m.updated_at DESC LIMIT ?4 OFFSET ?5",
            )?;
            s.query_map(
                params![terms, at, include_sensitive, limit.clamp(1, 100), offset],
                |r| r.get(0),
            )?
            .collect::<std::result::Result<_, _>>()?
        };
        rows.into_iter().map(decode).collect()
    }

    pub fn delete_memory(&mut self, id: &str, expected_version: i64) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            "DELETE FROM memories WHERE id=?1 AND version=?2",
            params![id, expected_version],
        )?;
        if changed != 1 {
            return Err(CoreError::Conflict);
        }
        tx.execute(
            "INSERT INTO tombstones(entity_type,entity_id,deleted_at,version) VALUES('memory',?1,?2,?3) ON CONFLICT(entity_type,entity_id) DO UPDATE SET deleted_at=excluded.deleted_at,version=excluded.version",
            params![id, now(), expected_version + 1],
        )?;
        tx.execute(
            "UPDATE metadata SET value=value+1 WHERE key='memory_epoch'",
            [],
        )?;
        tx.commit()?;
        // Bound the residual WAL lifetime; logical indexes are already transactionally removed.
        self.conn
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        self.activity(
            "memory_deleted",
            "Memory and its search representation deleted locally",
            Some(id),
        )?;
        Ok(())
    }

    pub fn memory_epoch(&self) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT value FROM metadata WHERE key='memory_epoch'",
            [],
            |r| r.get(0),
        )?)
    }

    /// True when a live sensitive memory matches `query`, i.e. it would have been retrieved
    /// as context for this request had it not been marked sensitive. Unlike
    /// [`Engine::has_sensitive_memories`], unrelated sensitive memories do not count.
    pub fn has_sensitive_memories_matching(&self, query: &str, at: i64) -> Result<bool> {
        if !self.settings()?.memory_enabled || fts_query(query).is_empty() {
            return Ok(false);
        }
        Ok(self
            .search_memories(query, 10, 0, true, at)?
            .iter()
            .any(|m| m.sensitive))
    }

    pub fn has_sensitive_memories(&self, at: i64) -> Result<bool> {
        Ok(self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM memories WHERE sensitive=1 AND archived=0 AND (expires_at IS NULL OR expires_at>?1))",
            [at],
            |r| r.get::<_, i64>(0),
        )? != 0)
    }
}

/// Content, source and confidence limits shared by every path that stores a memory.
pub(crate) fn validate_memory_fields(content: &str, source: &str, confidence: f64) -> Result<()> {
    text_valid(content, 16 * 1024, "Memory")?;
    text_valid(source, 512, "Source")?;
    if !confidence.is_finite() || !(0.0..=1.0).contains(&confidence) {
        return Err(CoreError::Invalid(
            "Confidence must be between zero and one".into(),
        ));
    }
    Ok(())
}

/// Duplicate-detection fingerprint: memory kind plus whitespace/case-normalized content.
pub(crate) fn memory_fingerprint(kind: &MemoryKind, content: &str) -> String {
    let canonical = content
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    format!(
        "{:x}",
        Sha256::digest(format!("{kind:?}:{canonical}").as_bytes())
    )
}

pub(crate) fn fts_query(text: &str) -> String {
    let stop = [
        "the", "a", "an", "is", "are", "my", "me", "i", "do", "what", "where", "when", "how", "to",
        "and", "or", "of", "for", "in", "you",
    ];
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| s.chars().count() > 1 && !stop.contains(&s.to_lowercase().as_str()))
        .take(12)
        .map(|s| format!("\"{}\"*", s.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" OR ")
}
