use wingman_core::*;

fn identity() -> CompanionInput {
    CompanionInput {
        name: "Aster".into(),
        personality: "calm and direct".into(),
        instructions: "Keep useful context".into(),
        expected_version: None,
    }
}
fn memory(content: &str) -> MemoryInput {
    MemoryInput {
        id: None,
        expected_version: None,
        kind: MemoryKind::Semantic,
        content: content.into(),
        source: "explicit user instruction".into(),
        confidence: 1.0,
        confirmed: true,
        sensitive: false,
        pinned: false,
        expires_at: None,
        archived: false,
    }
}

#[test]
fn identity_history_and_memory_survive_restart_without_provider_state() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    let mut core = Engine::open(&path).unwrap();
    let person = core.save_companion(identity()).unwrap();
    let c = core.create_conversation("First conversation").unwrap();
    core.append_message(
        &c.id,
        Role::User,
        "I prefer concise updates",
        "complete",
        Some("request-1"),
    )
    .unwrap();
    let fact = core
        .save_memory(memory("I prefer concise updates"))
        .unwrap();
    drop(core);
    let core = Engine::open(&path).unwrap();
    assert_eq!(core.companion().unwrap().unwrap(), person);
    assert_eq!(core.messages(&c.id, 0, 20).unwrap().len(), 1);
    assert_eq!(
        core.search_memories("concise", 10, 0, false, now())
            .unwrap()[0]
            .id,
        fact.id
    );
    let export = core.export().unwrap();
    assert_eq!(export["credentials_included"], false);
    assert!(export.get("api_key").is_none());
}

#[test]
fn correction_conflicts_and_deletion_remove_retrieval_representation() {
    let mut core = Engine::open(":memory:").unwrap();
    let first = core
        .save_memory(memory("Home city is Bhubaneswar"))
        .unwrap();
    let mut edit = memory("Home city is Phulbani");
    edit.id = Some(first.id.clone());
    edit.expected_version = Some(first.version);
    let changed = core.save_memory(edit.clone()).unwrap();
    assert!(matches!(core.save_memory(edit), Err(CoreError::Conflict)));
    assert!(
        core.search_memories("Bhubaneswar", 10, 0, false, now())
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        core.search_memories("Phulbani", 10, 0, false, now())
            .unwrap()
            .len(),
        1
    );
    core.delete_memory(&changed.id, changed.version).unwrap();
    assert!(
        core.search_memories("Phulbani", 10, 0, false, now())
            .unwrap()
            .is_empty()
    );
    assert!(
        core.export().unwrap()["memories"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        core.export().unwrap()["tombstones"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn context_does_not_send_sensitive_expired_or_unrelated_entire_history() {
    let mut core = Engine::open(":memory:").unwrap();
    core.save_companion(identity()).unwrap();
    let c = core.create_conversation("Context").unwrap();
    core.save_memory(memory("Project orchard needs planning"))
        .unwrap();
    let mut private = memory("Project orchard secret account code");
    private.sensitive = true;
    core.save_memory(private).unwrap();
    let mut expired = memory("Project orchard previous deadline");
    expired.expires_at = Some(now() - 1);
    core.save_memory(expired).unwrap();
    core.save_memory(memory("Unrelated astronomy preferences"))
        .unwrap();
    let ctx = core.assemble_context(&c.id, "orchard", 8192).unwrap();
    assert_eq!(ctx.memories.len(), 1);
    assert!(!ctx.memories[0].sensitive);
    let hostile = core
        .search_memories("\" OR * NEAR( SELECT ' injection", 10, 0, false, now())
        .unwrap();
    assert!(hostile.is_empty());
}

#[test]
fn assistant_progress_is_recovered_as_interrupted_and_message_replay_is_not_duplicate() {
    let mut core = Engine::open(":memory:").unwrap();
    let c = core.create_conversation("Recovery").unwrap();
    core.append_message(&c.id, Role::User, "hello", "complete", Some("same-request"))
        .unwrap();
    core.append_message(&c.id, Role::User, "hello", "complete", Some("same-request"))
        .unwrap();
    assert_eq!(core.messages(&c.id, 0, 10).unwrap().len(), 1);
    let m = core
        .append_message(&c.id, Role::Assistant, "Partial text", "streaming", None)
        .unwrap();
    assert_eq!(core.recover_interrupted_messages().unwrap(), 1);
    let messages = core.messages(&c.id, 0, 10).unwrap();
    assert_eq!(messages.last().unwrap().status, "interrupted");
    assert!(
        core.update_assistant_message(&m.id, "overwritten", "complete")
            .is_err()
    );
}

#[test]
fn newer_database_is_not_destroyed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new.db");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch("PRAGMA user_version=999; CREATE TABLE owner_data(value TEXT); INSERT INTO owner_data VALUES('preserve');").unwrap();
    drop(db);
    assert!(matches!(Engine::open(&path), Err(CoreError::NewerSchema)));
    let db = rusqlite::Connection::open(&path).unwrap();
    assert_eq!(
        db.query_row("SELECT value FROM owner_data", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "preserve"
    );
}

#[test]
fn automatic_memory_capture_cannot_promote_or_replace_confirmed_fact() {
    let mut core = Engine::open(":memory:").unwrap();
    let first = core.save_memory(memory("I live in Odisha")).unwrap();
    let mut proposal = memory("I live elsewhere");
    proposal.id = Some(first.id);
    proposal.expected_version = Some(1);
    assert!(matches!(
        core.propose_memory(proposal),
        Err(CoreError::Denied(_))
    ));
    let mut settings = core.settings().unwrap();
    settings.memory_enabled = false;
    core.save_settings(settings).unwrap();
    assert!(core.propose_memory(memory("An inferred habit")).is_err());
}
