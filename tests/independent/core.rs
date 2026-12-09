use std::collections::HashSet;
use std::sync::{Arc, Barrier};
use std::thread;
use tempfile::tempdir;
use wingman_core::schedule::propose;
use wingman_core::{
    CompanionInput, CoreError, Engine, MemoryInput, MemoryKind, Role, Settings, now,
};

#[test]
fn concurrent_first_open_creates_one_usable_database() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("wingman.sqlite3");
    let start = Arc::new(Barrier::new(6));

    let workers: Vec<_> = (0..6)
        .map(|number| {
            let path = path.clone();
            let start = Arc::clone(&start);
            thread::spawn(move || {
                start.wait();
                let mut engine = Engine::open(path).unwrap();
                engine
                    .create_conversation(&format!("Conversation {number}"))
                    .unwrap();
            })
        })
        .collect();

    for worker in workers {
        worker.join().unwrap();
    }
    assert_eq!(
        Engine::open(path).unwrap().conversations(10).unwrap().len(),
        6
    );
}

#[test]
fn changing_memory_sensitivity_requires_an_explicit_versioned_edit() {
    let mut engine = Engine::open(":memory:").unwrap();
    engine
        .save_companion(CompanionInput {
            name: "Wingman".into(),
            personality: String::new(),
            instructions: String::new(),
            expected_version: None,
        })
        .unwrap();
    let conversation = engine.create_conversation("Memory privacy").unwrap();
    let original = MemoryInput {
        id: None,
        expected_version: None,
        kind: MemoryKind::Semantic,
        content: "My orchid flowers in February".into(),
        source: "User entry".into(),
        confidence: 1.0,
        confirmed: true,
        sensitive: false,
        pinned: false,
        expires_at: None,
        archived: false,
    };
    let memory = engine.save_memory(original.clone()).unwrap();
    let before = engine
        .assemble_context(&conversation.id, "orchid", 8192)
        .unwrap();
    assert_eq!(before.memories.len(), 1);

    let mut sensitive = MemoryInput {
        sensitive: true,
        ..original
    };
    assert!(matches!(
        engine.save_memory(sensitive.clone()),
        Err(CoreError::Conflict)
    ));
    sensitive.id = Some(memory.id);
    sensitive.expected_version = Some(memory.version);
    let updated = engine.save_memory(sensitive).unwrap();
    assert!(updated.sensitive);

    let after = engine
        .assemble_context(&conversation.id, "orchid", 8192)
        .unwrap();
    assert!(after.memory_epoch > before.memory_epoch);
    assert!(after.memories.is_empty());
    assert_eq!(
        engine
            .search_memories("orchid", 10, 0, true, now())
            .unwrap()
            .len(),
        1
    );

    engine.delete_memory(&updated.id, updated.version).unwrap();
    assert!(
        engine
            .search_memories("orchid", 10, 0, true, now())
            .unwrap()
            .is_empty()
    );
    assert!(
        engine.export().unwrap()["memories"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn conversation_pages_use_the_store_sequence_without_gaps_or_overlap() {
    let mut engine = Engine::open(":memory:").unwrap();
    let conversation = engine.create_conversation("Conversation history").unwrap();
    for number in 1..=105 {
        engine
            .append_message(
                &conversation.id,
                Role::User,
                &format!("Message {number}"),
                "complete",
                None,
            )
            .unwrap();
    }

    let latest = engine.messages(&conversation.id, 0, 50).unwrap();
    let middle = engine
        .messages(&conversation.id, latest[0].sequence, 50)
        .unwrap();
    let oldest = engine
        .messages(&conversation.id, middle[0].sequence, 50)
        .unwrap();
    assert_eq!((latest.len(), middle.len(), oldest.len()), (50, 50, 5));
    for (index, message) in oldest.iter().chain(&middle).chain(&latest).enumerate() {
        assert_eq!(message.content, format!("Message {}", index + 1));
    }
}

#[test]
fn export_includes_conversations_beyond_the_ui_page() {
    let mut engine = Engine::open(":memory:").unwrap();
    for number in 0..105 {
        let conversation = engine
            .create_conversation(&format!("Conversation {number}"))
            .unwrap();
        engine
            .append_message(
                &conversation.id,
                Role::User,
                "Fixture message",
                "complete",
                None,
            )
            .unwrap();
    }

    let document = engine.export().unwrap();
    let conversations = document["conversations"].as_array().unwrap();
    let messages = document["messages"].as_array().unwrap();
    let exported_ids: HashSet<_> = conversations
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();

    assert_eq!(exported_ids.len(), 105);
    assert_eq!(messages.len(), 105);
    assert!(
        messages
            .iter()
            .all(|row| exported_ids.contains(row["conversation_id"].as_str().unwrap()))
    );
}

#[test]
fn reclaimed_reminder_fences_the_old_lease_and_preserves_pending_delivery() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("wingman.sqlite3");
    let mut engine = Engine::open(&path).unwrap();
    engine
        .save_settings(Settings {
            proactive_enabled: true,
            quiet_start_hour: 0,
            quiet_end_hour: 0,
            ..Settings::default()
        })
        .unwrap();

    let proposal = propose("Remind me in 5 minutes to stretch", "UTC", now()).unwrap();
    let task = engine.save_task(proposal).unwrap();
    let first = engine
        .claim_due(task.next_run_at.unwrap())
        .unwrap()
        .unwrap();
    drop(engine);

    let mut recovered = Engine::open(&path).unwrap();
    let second = recovered.claim_due(first.expires_at).unwrap().unwrap();
    assert_eq!(second.run_id, first.run_id);
    assert_eq!(second.attempt, first.attempt + 1);
    assert!(matches!(
        recovered.finish_reminder(&first, first.expires_at),
        Err(CoreError::Conflict)
    ));
    let delivery = recovered
        .finish_reminder(&second, first.expires_at)
        .unwrap();
    assert!(delivery.eligible);
    drop(recovered);

    let mut after_restart = Engine::open(&path).unwrap();
    assert_eq!(after_restart.task(&task.id).unwrap().state, "completed");
    let pending = after_restart.pending_notifications().unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].id, delivery.id);
    after_restart
        .acknowledge_notification(&delivery.id, "posted")
        .unwrap();
    after_restart
        .acknowledge_notification(&delivery.id, "posted")
        .unwrap();
    assert!(after_restart.pending_notifications().unwrap().is_empty());
}

#[test]
fn notification_backlog_obeys_the_current_days_lowered_delivery_limit() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("wingman.sqlite3");
    let mut engine = Engine::open(&path).unwrap();
    let settings = Settings {
        proactive_enabled: true,
        quiet_start_hour: 0,
        quiet_end_hour: 0,
        daily_notification_limit: 10,
        ..Settings::default()
    };
    engine.save_settings(settings.clone()).unwrap();

    let start = now();
    for name in ["alpha", "bravo", "charlie", "delta", "echo"] {
        // Digits in a title fail closed to a clarification, so name the items with words.
        let prompt = format!("Remind me in 5 minutes to review item {name}");
        engine
            .save_task(propose(&prompt, "UTC", start).unwrap())
            .unwrap();
    }
    let due = start + 300;
    let backlog = engine.run_due(due).unwrap();
    assert_eq!(backlog.len(), 5);
    let tomorrow_at_noon = (due.div_euclid(86_400) + 1) * 86_400 + 43_200;
    engine
        .save_settings(Settings {
            daily_notification_limit: 2,
            ..settings
        })
        .unwrap();

    // Record outcomes through the normal API, then set their timestamps to the
    // same simulated clock used to process the scheduled occurrences.
    let database = rusqlite::Connection::open(&path).unwrap();
    let acknowledge_at = |engine: &mut Engine, id: &str, outcome: &str, at: i64| {
        engine.acknowledge_notification(id, outcome).unwrap();
        assert_eq!(
            database
                .execute(
                    "UPDATE notifications SET acknowledged_at=?1 WHERE id=?2",
                    rusqlite::params![at, id],
                )
                .unwrap(),
            1
        );
    };
    acknowledge_at(&mut engine, &backlog[0].id, "posted", due);
    acknowledge_at(
        &mut engine,
        &backlog[1].id,
        "permission_denied",
        tomorrow_at_noon - 1,
    );
    let eligible = engine.pending_notifications_at(tomorrow_at_noon).unwrap();
    assert_eq!(eligible.len(), 2);
    assert_eq!(eligible[0].id, backlog[2].id);

    acknowledge_at(&mut engine, &eligible[0].id, "posted", tomorrow_at_noon);
    let remaining = engine.pending_notifications_at(tomorrow_at_noon).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, eligible[1].id);

    acknowledge_at(&mut engine, &remaining[0].id, "posted", tomorrow_at_noon);
    assert!(
        engine
            .pending_notifications_at(tomorrow_at_noon)
            .unwrap()
            .is_empty()
    );
    let following_day = engine
        .pending_notifications_at(tomorrow_at_noon + 86_400)
        .unwrap();
    assert_eq!(following_day.len(), 1);
    assert_eq!(following_day[0].id, backlog[4].id);
}

#[test]
fn paid_reservation_is_single_dispatch_and_overshoot_freeze_survives_restart() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("wingman.sqlite3");
    let mut engine = Engine::open(&path).unwrap();
    engine
        .configure_budget("test-account", "device", 100)
        .unwrap();
    engine
        .reserve_budget("test-account", "test-request", 10, "device")
        .unwrap();

    assert!(matches!(
        engine.reserve_budget("test-account", "test-request", 10, "device"),
        Err(CoreError::Conflict)
    ));
    assert!(matches!(
        engine.reserve_budget("test-account", "test-request", 10, "cloud"),
        Err(CoreError::Denied(_))
    ));
    assert!(matches!(
        engine.settle_budget("test-request", 11),
        Err(CoreError::Denied(_))
    ));
    drop(engine);

    let mut recovered = Engine::open(&path).unwrap();
    assert!(matches!(
        recovered.reserve_budget("test-account", "next-request", 1, "device"),
        Err(CoreError::Denied(_))
    ));
}
