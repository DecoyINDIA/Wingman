use crate::store::decode;
use crate::*;
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use uuid::Uuid;

impl Engine {
    pub fn create_conversation(&mut self, title: &str) -> Result<Conversation> {
        text_valid(title, 160, "Conversation title")?;
        let at = now();
        let c = Conversation {
            id: Uuid::new_v4().to_string(),
            title: title.trim().into(),
            created_at: at,
            updated_at: at,
        };
        self.conn.execute(
            "INSERT INTO conversations(id,title,created_at,updated_at) VALUES(?1,?2,?3,?3)",
            params![c.id, c.title, at],
        )?;
        Ok(c)
    }

    pub fn conversations(&self, limit: u32) -> Result<Vec<Conversation>> {
        let mut s = self.conn.prepare(
            "SELECT id,title,created_at,updated_at FROM conversations ORDER BY updated_at DESC,id LIMIT ?1",
        )?;
        let rows = s.query_map([limit.clamp(1, 100)], |r| {
            Ok(Conversation {
                id: r.get(0)?,
                title: r.get(1)?,
                created_at: r.get(2)?,
                updated_at: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn append_message(
        &mut self,
        conversation_id: &str,
        role: Role,
        content: &str,
        status: &str,
        id: Option<&str>,
    ) -> Result<Message> {
        if content.len() > 256 * 1024
            || !matches!(status, "complete" | "streaming" | "interrupted" | "failed")
        {
            return Err(CoreError::Invalid("Invalid message or status".into()));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM conversations WHERE id=?1)",
            [conversation_id],
            |r| r.get(0),
        )?;
        if !exists {
            return Err(CoreError::NotFound);
        }
        let mut message = Message {
            sequence: 0,
            id: id
                .map(str::to_owned)
                .unwrap_or_else(|| Uuid::new_v4().to_string()),
            conversation_id: conversation_id.into(),
            role,
            content: content.into(),
            status: status.into(),
            created_at: now(),
        };
        // Stable caller IDs make retried persistence idempotent, but cannot overwrite another payload.
        let prior: Option<String> = tx
            .query_row(
                "SELECT body FROM messages WHERE id=?1",
                [&message.id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(body) = prior {
            let old: Message = decode(body)?;
            if old.conversation_id == message.conversation_id
                && old.content == message.content
                && old.role == message.role
                && old.status == message.status
            {
                return Ok(old);
            }
            return Err(CoreError::Conflict);
        }
        tx.execute(
            "INSERT INTO messages(id,conversation_id,created_at,body) VALUES(?1,?2,?3,?4)",
            params![
                message.id,
                conversation_id,
                message.created_at,
                serde_json::to_string(&message)?
            ],
        )?;
        message.sequence = tx.last_insert_rowid();
        tx.execute(
            "UPDATE messages SET body=?1 WHERE id=?2",
            params![serde_json::to_string(&message)?, message.id],
        )?;
        tx.execute(
            "UPDATE conversations SET updated_at=?1 WHERE id=?2",
            params![message.created_at, conversation_id],
        )?;
        tx.commit()?;
        Ok(message)
    }

    pub fn messages(&self, conversation_id: &str, before: i64, limit: u32) -> Result<Vec<Message>> {
        let mut s = self.conn.prepare(
            "SELECT sequence,body FROM (SELECT rowid AS sequence,body FROM messages WHERE conversation_id=?1 AND (?2=0 OR rowid<?2) ORDER BY rowid DESC LIMIT ?3) ORDER BY sequence",
        )?;
        let rows = s.query_map(params![conversation_id, before, limit.clamp(1, 100)], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })?;
        rows.map(|r| {
            let (sequence, body) = r?;
            let mut message: Message = decode(body)?;
            message.sequence = sequence;
            Ok(message)
        })
        .collect()
    }

    pub fn update_assistant_message(
        &mut self,
        id: &str,
        content: &str,
        status: &str,
    ) -> Result<Message> {
        if content.len() > 256 * 1024
            || !matches!(status, "complete" | "streaming" | "interrupted" | "failed")
        {
            return Err(CoreError::Limit);
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let body: Option<String> = tx
            .query_row("SELECT body FROM messages WHERE id=?1", [id], |r| r.get(0))
            .optional()?;
        let mut message: Message = decode(body.ok_or(CoreError::NotFound)?)?;
        if message.role != Role::Assistant || message.status != "streaming" {
            return Err(CoreError::Conflict);
        }
        message.content = content.into();
        message.status = status.into();
        tx.execute(
            "UPDATE messages SET body=?1 WHERE id=?2",
            params![serde_json::to_string(&message)?, id],
        )?;
        tx.commit()?;
        Ok(message)
    }

    /// Called once by the Android bridge after a new process opens its store.
    pub fn recover_interrupted_messages(&mut self) -> Result<u32> {
        let mut query = self.conn.prepare(
            "SELECT id,body FROM messages WHERE json_extract(body,'$.status')='streaming'",
        )?;
        let rows: Vec<(String, String)> = query
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<std::result::Result<_, _>>()?;
        drop(query);
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for (id, body) in &rows {
            let mut message: Message = decode(body.clone())?;
            message.status = "interrupted".into();
            tx.execute(
                "UPDATE messages SET body=?1 WHERE id=?2",
                params![serde_json::to_string(&message)?, id],
            )?;
        }
        tx.commit()?;
        Ok(rows.len() as u32)
    }
}
