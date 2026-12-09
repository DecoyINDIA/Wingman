use crate::*;
use rusqlite::Connection;

impl Engine {
    pub fn export(&self) -> Result<serde_json::Value> {
        let count: i64 = self.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM memories)+(SELECT COUNT(*) FROM messages)+(SELECT COUNT(*) FROM conversations)+(SELECT COUNT(*) FROM tasks)+(SELECT COUNT(*) FROM activity)+(SELECT COUNT(*) FROM task_runs)",
            [],
            |r| r.get(0),
        )?;
        if count > 100_000 {
            return Err(CoreError::Limit);
        }
        fn all(conn: &Connection, sql: &str) -> Result<Vec<serde_json::Value>> {
            let mut s = conn.prepare(sql)?;
            let rows = s.query_map([], |r| r.get::<_, String>(0))?;
            let mut total = 0usize;
            let mut values = Vec::new();
            for row in rows {
                let body = row?;
                total += body.len();
                if total > 32 * 1024 * 1024 {
                    return Err(CoreError::Limit);
                }
                values.push(serde_json::from_str(&body)?);
            }
            Ok(values)
        }
        let export = serde_json::json!({
            "schema_version": 1,
            "exported_at": now(),
            "companion": self.companion()?,
            "settings": self.settings()?,
            "conversations": all(&self.conn, "SELECT json_object('id',id,'title',title,'created_at',created_at,'updated_at',updated_at) FROM conversations ORDER BY id")?,
            "messages": all(&self.conn, "SELECT body FROM messages ORDER BY rowid")?,
            "memories": all(&self.conn, "SELECT body FROM memories ORDER BY id")?,
            "tasks": all(&self.conn, "SELECT body FROM tasks ORDER BY id")?,
            "activity": all(&self.conn, "SELECT json_object('id',id,'kind',kind,'summary',summary,'created_at',created_at,'entity_id',entity_id) FROM activity ORDER BY rowid")?,
            "runs": all(&self.conn, "SELECT json_object('id',id,'task_id',task_id,'occurrence_at',occurrence_at,'state',state,'attempts',attempts,'result',result,'completed_at',completed_at) FROM task_runs ORDER BY id")?,
            "tombstones": all(&self.conn, "SELECT json_object('entity_type',entity_type,'entity_id',entity_id,'deleted_at',deleted_at,'version',version) FROM tombstones ORDER BY entity_type,entity_id")?,
            "credentials_included": false,
            "scope": "local device only; third-party retention and cloud copies are separate"
        });
        // Refuse here, while the user can still act, rather than write a backup that restore
        // would later reject. Kept below the restore cap to leave room for the app's own
        // JSON escaping of the same content.
        if serde_json::to_vec(&export)?.len() > crate::restore::MAX_EXPORT_BYTES {
            return Err(CoreError::Limit);
        }
        Ok(export)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::Trigger;
    use crate::tasks::Task;
    use rusqlite::params;
    use sha2::{Digest, Sha256};

    const PRESPLIT_EXPORT_JSON: &str = r#"{"activity":[{"created_at":1700000060,"entity_id":"mem-b","id":"act-1","kind":"memory_saved","summary":"Saved fact"}],"companion":{"created_at":1700000001,"id":"comp-1","instructions":"be helpful","name":"Aster","personality":"calm","updated_at":1700000002,"version":1},"conversations":[{"created_at":1700000005,"id":"conv-a","title":"First","updated_at":1700000015},{"created_at":1700000010,"id":"conv-b","title":"Second","updated_at":1700000020}],"credentials_included":false,"exported_at":1700000000,"memories":[{"archived":false,"confidence":0.9,"confirmed":true,"content":"Sensitive note","created_at":1700000031,"expires_at":1800000000,"id":"mem-a","kind":"episodic","pinned":false,"sensitive":true,"source":"user","updated_at":1700000031,"version":2},{"archived":false,"confidence":1.0,"confirmed":true,"content":"Lives in Bengaluru","created_at":1700000030,"expires_at":null,"id":"mem-b","kind":"semantic","pinned":true,"sensitive":false,"source":"user","updated_at":1700000030,"version":1}],"messages":[{"content":"Hello Wingman","conversation_id":"conv-a","created_at":1700000011,"id":"msg-1","role":"user","sequence":1,"status":"complete"},{"content":"Hello!","conversation_id":"conv-a","created_at":1700000012,"id":"msg-2","role":"assistant","sequence":2,"status":"complete"}],"runs":[{"attempts":1,"completed_at":1700000055,"id":"run-1","occurrence_at":1700000050,"result":"ok","state":"completed","task_id":"task-1"}],"schema_version":1,"scope":"local device only; third-party retention and cloud copies are separate","settings":{"autonomy":"manual","daily_notification_limit":5,"free_only":true,"memory_enabled":true,"paused_until":null,"proactive_enabled":true,"quiet_end_hour":7,"quiet_start_hour":22,"remote_ai_enabled":false,"share_sensitive":false,"timezone":"Asia/Kolkata"},"tasks":[{"action":"reminder","created_at":1700000040,"execution_authority":"device","id":"task-1","instructions":"Remind to call","interpretation":"Every day at 08:00","last_result":"delivered","next_run_at":1700036000,"state":"scheduled","timezone":"Asia/Kolkata","title":"Call home","trigger":{"hour":8,"kind":"daily","minute":0},"updated_at":1700000040,"version":1}],"tombstones":[{"deleted_at":1700000070,"entity_id":"mem-deleted","entity_type":"memory","version":3}]}"#;
    const PRESPLIT_EXPORT_SHA256: &str =
        "6224e958b8918cf9e9bc2a487eea6b9a393d998eff3de3d1ee503829d9ca7e91";
    const STEP1_EXPORT_JSON: &str = r#"{"activity":[{"created_at":1700000060,"entity_id":"mem-b","id":"act-1","kind":"memory_saved","summary":"Saved fact"}],"companion":{"created_at":1700000001,"id":"comp-1","instructions":"be helpful","name":"Aster","personality":"calm","updated_at":1700000002,"version":1},"conversations":[{"created_at":1700000005,"id":"conv-a","title":"First","updated_at":1700000015},{"created_at":1700000010,"id":"conv-b","title":"Second","updated_at":1700000020}],"credentials_included":false,"exported_at":1700000000,"memories":[{"archived":false,"confidence":0.9,"confirmed":true,"content":"Sensitive note","created_at":1700000031,"expires_at":1800000000,"id":"mem-a","kind":"episodic","pinned":false,"sensitive":true,"source":"user","updated_at":1700000031,"version":2},{"archived":false,"confidence":1.0,"confirmed":true,"content":"Lives in Bengaluru","created_at":1700000030,"expires_at":null,"id":"mem-b","kind":"semantic","pinned":true,"sensitive":false,"source":"user","updated_at":1700000030,"version":1}],"messages":[{"content":"Hello Wingman","conversation_id":"conv-a","created_at":1700000011,"id":"msg-1","role":"user","sequence":1,"status":"complete"},{"content":"Hello!","conversation_id":"conv-a","created_at":1700000012,"id":"msg-2","role":"assistant","sequence":2,"status":"complete"}],"runs":[{"attempts":1,"completed_at":1700000055,"id":"run-1","occurrence_at":1700000050,"result":"ok","state":"completed","task_id":"task-1"}],"schema_version":1,"scope":"local device only; third-party retention and cloud copies are separate","settings":{"autonomy":"manual","brief_enabled":false,"brief_time_minutes":480,"daily_notification_limit":5,"free_only":true,"language":"en","memory_enabled":true,"paused_until":null,"proactive_enabled":true,"quiet_end_hour":7,"quiet_start_hour":22,"remote_ai_enabled":false,"share_sensitive":false,"timezone":"Asia/Kolkata"},"tasks":[{"action":"reminder","created_at":1700000040,"execution_authority":"device","id":"task-1","instructions":"Remind to call","interpretation":"Every day at 08:00","last_result":"delivered","next_run_at":1700036000,"state":"scheduled","timezone":"Asia/Kolkata","title":"Call home","trigger":{"hour":8,"kind":"daily","minute":0},"updated_at":1700000040,"version":1}],"tombstones":[{"deleted_at":1700000070,"entity_id":"mem-deleted","entity_type":"memory","version":3}]}"#;
    const STEP1_EXPORT_SHA256: &str =
        "98ab91b3a3ddb0441f6d081b6f5952ebcdd9ee6f37c844a5861107e5d27f59b4";

    #[test]
    fn export_is_byte_and_sha256_identical_to_presplit_format() {
        let mut engine = Engine::open(":memory:").unwrap();
        let settings = Settings {
            memory_enabled: true,
            proactive_enabled: true,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 22,
            quiet_end_hour: 7,
            daily_notification_limit: 5,
            paused_until: None,
            share_sensitive: false,
            remote_ai_enabled: false,
            free_only: true,
            autonomy: "manual".into(),
            brief_enabled: false,
            brief_time_minutes: 480,
            language: "en".into(),
            keep_sensitive_local: false,
            prefer_on_device: true,
            auto_fallback_on_limit: false,
        };
        engine.save_settings(settings).unwrap();
        engine.conn.execute("DELETE FROM activity", []).unwrap();

        let companion = Companion {
            id: "comp-1".into(),
            name: "Aster".into(),
            personality: "calm".into(),
            instructions: "be helpful".into(),
            created_at: 1_700_000_001,
            updated_at: 1_700_000_002,
            version: 1,
        };
        engine
            .conn
            .execute(
                "INSERT INTO companion(singleton, body) VALUES(1, ?1)",
                [serde_json::to_string(&companion).unwrap()],
            )
            .unwrap();

        engine
            .conn
            .execute(
                "INSERT INTO conversations(id, title, created_at, updated_at) VALUES(?1, ?2, ?3, ?4)",
                params!["conv-b", "Second", 1_700_000_010_i64, 1_700_000_020_i64],
            )
            .unwrap();
        engine
            .conn
            .execute(
                "INSERT INTO conversations(id, title, created_at, updated_at) VALUES(?1, ?2, ?3, ?4)",
                params!["conv-a", "First", 1_700_000_005_i64, 1_700_000_015_i64],
            )
            .unwrap();

        let msg1 = Message {
            sequence: 1,
            id: "msg-1".into(),
            conversation_id: "conv-a".into(),
            role: Role::User,
            content: "Hello Wingman".into(),
            status: "complete".into(),
            created_at: 1_700_000_011,
        };
        let msg2 = Message {
            sequence: 2,
            id: "msg-2".into(),
            conversation_id: "conv-a".into(),
            role: Role::Assistant,
            content: "Hello!".into(),
            status: "complete".into(),
            created_at: 1_700_000_012,
        };
        for msg in [&msg1, &msg2] {
            engine
                .conn
                .execute(
                    "INSERT INTO messages(id, conversation_id, created_at, body) VALUES(?1, ?2, ?3, ?4)",
                    params![
                        msg.id,
                        msg.conversation_id,
                        msg.created_at,
                        serde_json::to_string(msg).unwrap()
                    ],
                )
                .unwrap();
        }

        let mem1 = Memory {
            id: "mem-b".into(),
            kind: MemoryKind::Semantic,
            content: "Lives in Bengaluru".into(),
            source: "user".into(),
            confidence: 1.0,
            confirmed: true,
            sensitive: false,
            pinned: true,
            created_at: 1_700_000_030,
            updated_at: 1_700_000_030,
            expires_at: None,
            archived: false,
            version: 1,
        };
        let mem2 = Memory {
            id: "mem-a".into(),
            kind: MemoryKind::Episodic,
            content: "Sensitive note".into(),
            source: "user".into(),
            confidence: 0.9,
            confirmed: true,
            sensitive: true,
            pinned: false,
            created_at: 1_700_000_031,
            updated_at: 1_700_000_031,
            expires_at: Some(1_800_000_000),
            archived: false,
            version: 2,
        };
        for mem in [&mem1, &mem2] {
            engine
                .conn
                .execute(
                    "INSERT INTO memories(id, content, body, fingerprint, sensitive, archived, expires_at, updated_at, version) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![
                        mem.id,
                        mem.content,
                        serde_json::to_string(mem).unwrap(),
                        format!("fp-{}", mem.id),
                        mem.sensitive,
                        mem.archived,
                        mem.expires_at,
                        mem.updated_at,
                        mem.version
                    ],
                )
                .unwrap();
        }

        let task = Task {
            id: "task-1".into(),
            title: "Call home".into(),
            instructions: "Remind to call".into(),
            timezone: "Asia/Kolkata".into(),
            trigger: Trigger::Daily { hour: 8, minute: 0 },
            next_run_at: Some(1_700_036_000),
            action: "reminder".into(),
            execution_authority: "device".into(),
            interpretation: "Every day at 08:00".into(),
            state: "scheduled".into(),
            version: 1,
            created_at: 1_700_000_040,
            updated_at: 1_700_000_040,
            last_result: Some("delivered".into()),
        };
        engine
            .conn
            .execute(
                "INSERT INTO tasks(id, state, next_run_at, body, version, authority) VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    task.id,
                    task.state,
                    task.next_run_at,
                    serde_json::to_string(&task).unwrap(),
                    task.version,
                    task.execution_authority
                ],
            )
            .unwrap();

        engine
            .conn
            .execute(
                "INSERT INTO task_runs(id, task_id, occurrence_at, state, lease_token, lease_expires_at, attempts, result, completed_at) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    "run-1",
                    "task-1",
                    1_700_000_050_i64,
                    "completed",
                    "lease-1",
                    1_700_000_110_i64,
                    1_i64,
                    Some("ok"),
                    Some(1_700_000_055_i64)
                ],
            )
            .unwrap();

        engine
            .conn
            .execute(
                "INSERT INTO activity(id, kind, summary, created_at, entity_id) VALUES(?1, ?2, ?3, ?4, ?5)",
                params![
                    "act-1",
                    "memory_saved",
                    "Saved fact",
                    1_700_000_060_i64,
                    Some("mem-b")
                ],
            )
            .unwrap();

        engine
            .conn
            .execute(
                "INSERT INTO tombstones(entity_type, entity_id, deleted_at, version) VALUES(?1, ?2, ?3, ?4)",
                params!["memory", "mem-deleted", 1_700_000_070_i64, 3_i64],
            )
            .unwrap();

        let mut doc = engine.export().unwrap();
        assert!(doc["exported_at"].as_i64().is_some());
        doc["exported_at"] = serde_json::json!(1_700_000_000_i64);

        // Removing I7's Settings additions restores byte-for-byte parity with Step 1 export.
        {
            let settings_obj = doc["settings"].as_object_mut().unwrap();
            assert_eq!(
                settings_obj.remove("keep_sensitive_local"),
                Some(serde_json::json!(false))
            );
            assert_eq!(
                settings_obj.remove("prefer_on_device"),
                Some(serde_json::json!(true))
            );
            assert_eq!(
                settings_obj.remove("auto_fallback_on_limit"),
                Some(serde_json::json!(false))
            );
        }

        let bytes = serde_json::to_vec(&doc).unwrap();
        let digest = format!("{:x}", Sha256::digest(&bytes));
        assert_eq!(bytes, STEP1_EXPORT_JSON.as_bytes());
        assert_eq!(digest, STEP1_EXPORT_SHA256);

        // Removing E1's Settings additions restores byte-for-byte parity with the pre-split I2 export.
        let settings_obj = doc["settings"].as_object_mut().unwrap();
        assert_eq!(
            settings_obj.remove("brief_enabled"),
            Some(serde_json::json!(false))
        );
        assert_eq!(
            settings_obj.remove("brief_time_minutes"),
            Some(serde_json::json!(480))
        );
        assert_eq!(
            settings_obj.remove("language"),
            Some(serde_json::json!("en"))
        );

        let presplit_bytes = serde_json::to_vec(&doc).unwrap();
        let presplit_digest = format!("{:x}", Sha256::digest(&presplit_bytes));
        assert_eq!(presplit_bytes, PRESPLIT_EXPORT_JSON.as_bytes());
        assert_eq!(presplit_digest, PRESPLIT_EXPORT_SHA256);
    }
}
