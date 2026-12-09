use tempfile::tempdir;
use wingman_core::schedule::propose;
use wingman_core::{
    CompanionInput, CoreError, Engine, MemoryInput, MemoryKind, Role, Settings, now,
};

#[test]
fn blocked_outcome_and_local_lateness_record_without_duplicates() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("health.sqlite3");
    let mut engine = Engine::open(&path).unwrap();
    let base = 1_800_000_000_i64;

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 8 * 60,
            timezone: "UTC".into(),
            quiet_start_hour: 0,
            quiet_end_hour: 0,
            daily_notification_limit: 10,
            ..Settings::default()
        })
        .unwrap();

    // Schedule two reminders and a daily brief.
    let p1 = propose("Remind me in 5 minutes to drink water", "UTC", base).unwrap();
    let t1 = engine.save_task(p1).unwrap();
    let due1 = t1.next_run_at.unwrap();

    let p2 = propose("Remind me in 10 minutes to call clinic", "UTC", base).unwrap();
    let t2 = engine.save_task(p2).unwrap();
    let due2 = t2.next_run_at.unwrap();

    let c1 = engine.run_due(due1 + 30).unwrap();
    assert_eq!(c1.len(), 1);
    let n1 = &c1[0];
    // Delivered 90 seconds after scheduled occurrence -> within 2m bucket.
    engine
        .record_notification_outcome(&n1.id, "posted", None, due1 + 90)
        .unwrap();
    // Idempotent replay with same outcome succeeds without duplicating stats.
    engine
        .record_notification_outcome(&n1.id, "posted", None, due1 + 500)
        .unwrap();
    // Conflicting replay fails closed.
    assert!(matches!(
        engine.record_notification_outcome(&n1.id, "blocked", Some("channel_blocked"), due1 + 500),
        Err(CoreError::Conflict)
    ));

    let c2 = engine.run_due(due2 + 200).unwrap();
    assert_eq!(c2.len(), 1);
    let n2 = &c2[0];
    // Blocked with arbitrary non-allowlisted reason must normalize to "unknown".
    engine
        .record_notification_outcome(&n2.id, "blocked", Some("sensitive user text"), due2 + 210)
        .unwrap();

    // Another late reminder (>15m bucket)
    let p3 = propose("Remind me in 15 minutes to stretch", "UTC", base).unwrap();
    let t3 = engine.save_task(p3).unwrap();
    let due3 = t3.next_run_at.unwrap();
    let c3 = engine.run_due(due3 + 1200).unwrap();
    assert_eq!(c3.len(), 1);
    engine
        .record_notification_outcome(&c3[0].id, "posted", None, due3 + 1205)
        .unwrap();

    let health = engine.reminder_health().unwrap();
    assert_eq!(health.active_reminder_count, 0);
    assert_eq!(health.pending_notification_count, 0);
    assert_eq!(health.posted_count, 2);
    assert_eq!(health.blocked_count, 1);
    assert_eq!(health.suppressed_count, 0);
    assert_eq!(health.last_blocked_reason.as_deref(), Some("unknown"));
    assert_eq!(health.lateness_sample_count, 2);
    assert_eq!(health.within_2m_count, 1);
    assert_eq!(health.within_15m_count, 0);
    assert_eq!(health.over_15m_count, 1);
    assert_eq!(health.last_lateness_seconds, Some(1205));
    assert_eq!(health.max_lateness_seconds, Some(1205));
    assert_eq!(health.avg_lateness_seconds, Some(648));

    // Blocked reminder surfaces in deterministic daily brief so user sees it was blocked.
    let brief = engine.compose_brief_at(due3 + 1300).unwrap().unwrap();
    assert!(brief.body.contains("call clinic"));
    assert!(
        brief
            .body
            .contains("blocked: notification permission denied")
    );
}

#[test]
fn redacted_diagnostics_canary_excludes_all_user_text() {
    let mut engine = Engine::open(":memory:").unwrap();
    let companion_canary = "CANARY_COMPANION_SECRET_444";
    let conv_canary = "CANARY_CONV_SECRET_111";
    let mem_canary = "CANARY_MEM_SECRET_222";
    let reminder_canary = "CANARY_REMINDER_SECRET_TRIPLE";

    engine
        .save_companion(CompanionInput {
            name: companion_canary.into(),
            personality: format!("Private {companion_canary}"),
            instructions: format!("Never reveal {companion_canary}"),
            expected_version: None,
        })
        .unwrap();
    let conv = engine.create_conversation(conv_canary).unwrap();
    engine
        .append_message(
            &conv.id,
            Role::User,
            &format!("Secret message {conv_canary}"),
            "complete",
            None,
        )
        .unwrap();
    engine
        .save_memory(MemoryInput {
            id: None,
            expected_version: None,
            kind: MemoryKind::Semantic,
            content: format!("Secret memory {mem_canary}"),
            source: "user".into(),
            confidence: 1.0,
            confirmed: true,
            sensitive: true,
            pinned: false,
            expires_at: None,
            archived: false,
        })
        .unwrap();

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            quiet_start_hour: 0,
            quiet_end_hour: 0,
            ..Settings::default()
        })
        .unwrap();

    let base = now();
    let proposal = propose(
        &format!("Remind me in 1 minute to {reminder_canary}"),
        "UTC",
        base,
    )
    .unwrap();
    let task = engine.save_task(proposal).unwrap();
    let due = task.next_run_at.unwrap();
    let candidates = engine.run_due(due + 5).unwrap();
    assert_eq!(candidates.len(), 1);
    engine
        .record_notification_outcome(
            &candidates[0].id,
            "blocked",
            Some(reminder_canary),
            due + 10,
        )
        .unwrap();

    let diag = engine.redacted_diagnostics().unwrap();
    let diag_json = serde_json::to_string(&diag).unwrap();
    for canary in [companion_canary, conv_canary, mem_canary, reminder_canary] {
        assert!(
            !diag_json.contains(canary),
            "redacted diagnostics leaked canary {canary}: {diag_json}"
        );
    }
    assert_eq!(diag.schema_version, 2);
    assert_eq!(diag.memory_count, 1);
    assert_eq!(diag.conversation_count, 1);
    assert_eq!(diag.reminder_health.blocked_count, 1);
    assert_eq!(
        diag.reminder_health.last_blocked_reason.as_deref(),
        Some("unknown")
    );
}
