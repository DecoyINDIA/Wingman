use jiff::Timestamp;
use rusqlite::Connection;
use std::path::Path;
use tempfile::tempdir;
use wingman_core::brief::BriefLanguage;
use wingman_core::schedule::{Trigger, day_key, propose_daily_brief};
use wingman_core::{CoreError, Engine, Settings, now};

fn ts(iso: &str) -> i64 {
    iso.parse::<Timestamp>().unwrap().as_second()
}

fn acknowledge_at(engine: &mut Engine, path: &Path, id: &str, outcome: &str, at: i64) {
    engine.acknowledge_notification(id, outcome).unwrap();
    let conn = Connection::open(path).unwrap();
    conn.execute(
        "UPDATE notifications SET acknowledged_at = ?1 WHERE id = ?2",
        rusqlite::params![at, id],
    )
    .unwrap();
}

fn insert_task_at(
    path: &Path,
    title: &str,
    action: &str,
    trigger: Trigger,
    next_run_at: Option<i64>,
    state: &str,
    updated_at: i64,
) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    let task = wingman_core::tasks::Task {
        id: id.clone(),
        title: title.into(),
        instructions: title.into(),
        timezone: "Asia/Kolkata".into(),
        trigger,
        next_run_at,
        action: action.into(),
        execution_authority: "device".into(),
        interpretation: title.into(),
        state: state.into(),
        version: 1,
        created_at: updated_at,
        updated_at,
        last_result: None,
    };
    let conn = Connection::open(path).unwrap();
    conn.execute(
        "INSERT INTO tasks(id,state,next_run_at,body,version,authority) VALUES(?1,?2,?3,?4,?5,'device')",
        rusqlite::params![
            task.id,
            task.state,
            task.next_run_at,
            serde_json::to_string(&task).unwrap(),
            task.version
        ],
    )
    .unwrap();
    id
}

#[test]
fn settings_json_defaults_brief_fields_and_language() {
    let legacy_json = r#"{
        "memory_enabled": true,
        "proactive_enabled": true,
        "timezone": "Asia/Kolkata",
        "quiet_start_hour": 22,
        "quiet_end_hour": 8,
        "daily_notification_limit": 3,
        "paused_until": null,
        "share_sensitive": false,
        "remote_ai_enabled": false,
        "free_only": true,
        "autonomy": "manual"
    }"#;
    let parsed: Settings = serde_json::from_str(legacy_json).unwrap();
    assert!(!parsed.brief_enabled);
    assert_eq!(parsed.brief_time_minutes, 480);
    assert_eq!(parsed.language, "en");

    let mut engine = Engine::open(":memory:").unwrap();
    let saved = engine
        .save_settings(Settings {
            brief_enabled: true,
            brief_time_minutes: 7 * 60 + 30,
            language: "hinglish".into(),
            timezone: "Asia/Kolkata".into(),
            ..Settings::default()
        })
        .unwrap();
    let reloaded = engine.settings().unwrap();
    assert!(reloaded.brief_enabled);
    assert_eq!(reloaded.brief_time_minutes, 450);
    assert_eq!(reloaded.language, "hinglish");
    assert_eq!(saved.brief_time_minutes, reloaded.brief_time_minutes);
}

#[test]
fn save_task_allows_device_brief_and_rejects_cloud_or_unknown_actions() {
    let mut engine = Engine::open(":memory:").unwrap();
    let current = now();
    let brief_proposal = propose_daily_brief("Asia/Kolkata", 8 * 60, current).unwrap();
    assert_eq!(brief_proposal.action, "brief");
    assert_eq!(brief_proposal.execution_authority, "device");

    let saved = engine.save_task(brief_proposal.clone()).unwrap();
    assert_eq!(saved.action, "brief");
    assert_eq!(saved.execution_authority, "device");

    let mut cloud_brief = propose_daily_brief("Asia/Kolkata", 9 * 60, current).unwrap();
    cloud_brief.execution_authority = "cloud".into();
    assert!(matches!(
        engine.save_task(cloud_brief),
        Err(CoreError::Denied(_))
    ));

    let mut unknown = propose_daily_brief("Asia/Kolkata", 10 * 60, current).unwrap();
    unknown.action = "email.send".into();
    assert!(matches!(
        engine.save_task(unknown),
        Err(CoreError::Denied(_))
    ));
}

#[test]
fn brief_composes_all_four_sources_in_english_hindi_and_hinglish() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("brief_compose.sqlite3");
    let mut engine = Engine::open(&path).unwrap();
    let base = ts("2026-12-08T02:00:00Z"); // 07:30 IST
    let brief_at = ts("2026-12-08T02:30:00Z"); // 08:00 IST

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 8 * 60,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 22,
            quiet_end_hour: 8,
            daily_notification_limit: 5,
            language: "en".into(),
            ..Settings::default()
        })
        .unwrap();

    // 1. Completed work since last brief + unacknowledged/blocked notification:
    let completed_id = insert_task_at(
        &path,
        "Pay electricity bill",
        "reminder",
        Trigger::Once { at: base - 1800 },
        Some(base - 1800),
        "scheduled",
        base - 1900,
    );
    let lease = engine.claim_due(base - 1800).unwrap().unwrap();
    assert_eq!(lease.task.id, completed_id);
    let completed_notif = engine.finish_reminder(&lease, base - 1800).unwrap();
    acknowledge_at(
        &mut engine,
        &path,
        &completed_notif.id,
        "permission_denied",
        base - 1800,
    );

    // 2. Unacknowledged eligible notification:
    insert_task_at(
        &path,
        "Take morning medicine",
        "reminder",
        Trigger::Once { at: base - 600 },
        Some(base - 600),
        "scheduled",
        base - 700,
    );
    let lease2 = engine.claim_due(base - 600).unwrap().unwrap();
    engine.finish_reminder(&lease2, base - 600).unwrap();

    // 3. Today's upcoming reminder:
    insert_task_at(
        &path,
        "Call Mummy",
        "reminder",
        Trigger::Once {
            at: brief_at + 3600,
        },
        Some(brief_at + 3600),
        "scheduled",
        base,
    );

    // Tomorrow's reminder must NOT be included in today's reminders:
    insert_task_at(
        &path,
        "Tomorrow dentist",
        "reminder",
        Trigger::Once {
            at: brief_at + 86_400,
        },
        Some(brief_at + 86_400),
        "scheduled",
        base,
    );

    // 4. Paused task and failed task:
    let paused_id = insert_task_at(
        &path,
        "Renew metro card",
        "reminder",
        Trigger::Once {
            at: brief_at + 7200,
        },
        Some(brief_at + 7200),
        "scheduled",
        base,
    );
    engine.set_task_state(&paused_id, "paused").unwrap();

    insert_task_at(
        &path,
        "Submit tax form",
        "reminder",
        Trigger::Once { at: base - 3600 },
        Some(base - 3600),
        "failed",
        base - 100,
    );

    // Verify English, Hindi, Hinglish, and fallback:
    let en = engine.compose_brief_at(brief_at).unwrap().unwrap();
    assert_eq!(en.language, "en");
    assert_eq!(en.title, "Daily brief");
    assert!(en.body.contains("Today's reminders:"));
    assert!(en.body.contains("Call Mummy"));
    assert!(!en.body.contains("Tomorrow dentist"));
    assert!(en.body.contains("Notifications needing attention:"));
    assert!(en.body.contains("Take morning medicine"));
    assert!(en.body.contains("Paused or failed tasks:"));
    assert!(en.body.contains("Renew metro card"));
    assert!(en.body.contains("Submit tax form"));
    assert!(en.body.contains("Completed since last brief:"));
    assert!(en.body.contains("Pay electricity bill"));

    let current_settings = engine.settings().unwrap();
    engine
        .save_settings(Settings {
            language: "hi".into(),
            ..current_settings.clone()
        })
        .unwrap();
    let hi = engine.compose_brief_at(brief_at).unwrap().unwrap();
    assert_eq!(hi.language, "hi");
    assert_eq!(hi.title, "दैनिक ब्रीफ");
    assert!(hi.body.contains("आज के रिमाइंडर:"));
    assert!(hi.body.contains("Call Mummy"));
    assert!(hi.body.contains("रुके या असफल कार्य:"));
    assert!(hi.body.contains("पिछले ब्रीफ के बाद पूरा हुआ काम:"));

    engine
        .save_settings(Settings {
            language: "hinglish".into(),
            ..current_settings.clone()
        })
        .unwrap();
    let hinglish = engine.compose_brief_at(brief_at).unwrap().unwrap();
    assert_eq!(hinglish.language, "hinglish");
    assert_eq!(hinglish.title, "Aaj ka daily brief");
    assert!(hinglish.body.contains("Aaj ke reminders:"));
    assert!(hinglish.body.contains("Paused ya failed tasks:"));
    assert!(hinglish.body.contains("Pichhle brief ke baad poora kaam:"));

    engine
        .save_settings(Settings {
            language: "unknown-locale".into(),
            ..current_settings
        })
        .unwrap();
    let fallback = engine.compose_brief_at(brief_at).unwrap().unwrap();
    assert_eq!(fallback.language, "en");
    assert_eq!(fallback.body, en.body);

    // Now run the scheduled brief task and verify task_runs.result stores the brief text:
    let brief_task = engine.sync_brief_task(base).unwrap().unwrap();
    assert_eq!(brief_task.action, "brief");
    let pending = engine.run_due(brief_at).unwrap();
    assert!(
        pending
            .iter()
            .any(|n| n.task_id == brief_task.id && n.body == en.body)
    );

    let conn = Connection::open(&path).unwrap();
    let stored_result: String = conn
        .query_row(
            "SELECT result FROM task_runs WHERE task_id = ?1",
            [&brief_task.id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(stored_result.contains("Call Mummy"));
    let latest = engine.latest_brief().unwrap().unwrap();
    assert_eq!(latest.body, en.body);
}

#[test]
fn one_brief_per_local_day_including_ist_midnight_boundary() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("one_per_day.sqlite3");
    let mut engine = Engine::open(&path).unwrap();

    // 2026-12-08 23:30 IST = 2026-12-08T18:00:00Z
    // 2026-12-09 00:05 IST = 2026-12-08T18:35:00Z (same UTC date, next local date!)
    let day1_setup = ts("2026-12-08T17:30:00Z"); // 23:00 IST on 2026-12-08
    let day1_brief = ts("2026-12-08T18:00:00Z"); // 23:30 IST on 2026-12-08
    let day1_later = ts("2026-12-08T18:15:00Z"); // 23:45 IST on 2026-12-08
    let day2_brief = ts("2026-12-08T18:35:00Z"); // 00:05 IST on 2026-12-09

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 23 * 60 + 30,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 0,
            quiet_end_hour: 0,
            daily_notification_limit: 5,
            ..Settings::default()
        })
        .unwrap();

    // Add a due reminder later today (23:55 IST) so there is always something to report:
    insert_task_at(
        &path,
        "Check gas cylinder",
        "reminder",
        Trigger::Daily {
            hour: 23,
            minute: 55,
        },
        Some(day1_brief + 1500),
        "scheduled",
        day1_setup,
    );

    engine.sync_brief_task(day1_setup).unwrap().unwrap();
    let day1_pending = engine.run_due(day1_brief).unwrap();
    assert_eq!(day1_pending.len(), 1);
    acknowledge_at(
        &mut engine,
        &path,
        &day1_pending[0].id,
        "posted",
        day1_brief,
    );

    // Changing brief time later on the SAME local day does NOT run a second brief today:
    let mut s = engine.settings().unwrap();
    s.brief_time_minutes = 23 * 60 + 45;
    engine.save_settings(s).unwrap();
    let rescheduled = engine.sync_brief_task(day1_brief + 60).unwrap().unwrap();
    assert_eq!(
        day_key(rescheduled.next_run_at.unwrap(), "Asia/Kolkata").unwrap(),
        "2026-12-09"
    );

    // Even if a rogue second brief task is forced due on the same local day, finish_brief blocks it as duplicate:
    let rogue_id = insert_task_at(
        &path,
        "Daily brief",
        "brief",
        Trigger::Once { at: day1_later },
        Some(day1_later),
        "scheduled",
        day1_brief + 60,
    );
    let second_same_day = engine.run_due(day1_later).unwrap();
    assert!(second_same_day.is_empty());

    let conn = Connection::open(&path).unwrap();
    let rogue_reason: String = conn
        .query_row(
            "SELECT reason FROM notifications WHERE task_id = ?1",
            [&rogue_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rogue_reason, "duplicate");

    // Cross IST midnight (still same UTC day 2026-12-08, new local day 2026-12-09):
    let mut s2 = engine.settings().unwrap();
    s2.brief_time_minutes = 5;
    engine.save_settings(s2).unwrap();
    let day2_task = engine.sync_brief_task(day2_brief - 60).unwrap().unwrap();
    let day2_pending = engine.run_due(day2_brief).unwrap();
    assert_eq!(
        day2_pending
            .iter()
            .filter(|n| n.task_id == day2_task.id)
            .count(),
        1
    );
}

#[test]
fn brief_respects_quiet_hours() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("quiet_hours.sqlite3");
    let mut engine = Engine::open(&path).unwrap();

    let setup_at = ts("2026-12-08T01:00:00Z"); // 06:30 IST
    let quiet_at = ts("2026-12-08T02:00:00Z"); // 07:30 IST (quiet 22..08)

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 7 * 60 + 30,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 22,
            quiet_end_hour: 8,
            daily_notification_limit: 3,
            ..Settings::default()
        })
        .unwrap();

    insert_task_at(
        &path,
        "Morning stretch",
        "reminder",
        Trigger::Once {
            at: quiet_at + 3600,
        },
        Some(quiet_at + 3600),
        "scheduled",
        setup_at,
    );

    let task = engine.sync_brief_task(setup_at).unwrap().unwrap();
    let pending = engine.run_due(quiet_at).unwrap();
    assert!(pending.is_empty());

    let conn = Connection::open(&path).unwrap();
    let (eligible, reason): (bool, String) = conn
        .query_row(
            "SELECT eligible, reason FROM notifications WHERE task_id = ?1",
            [&task.id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert!(!eligible);
    assert_eq!(reason, "quiet_hours");
    // Brief text is still stored in task_runs.result for the Resting Card / UI:
    assert!(
        engine
            .latest_brief()
            .unwrap()
            .unwrap()
            .body
            .contains("Morning stretch")
    );
}

#[test]
fn brief_respects_daily_notification_cap() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("daily_cap.sqlite3");
    let mut engine = Engine::open(&path).unwrap();

    let setup_at = ts("2026-12-08T02:00:00Z"); // 07:30 IST
    let reminder_at = ts("2026-12-08T02:15:00Z"); // 07:45 IST
    let brief_at = ts("2026-12-08T02:30:00Z"); // 08:00 IST

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 8 * 60,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 0,
            quiet_end_hour: 0,
            daily_notification_limit: 1,
            ..Settings::default()
        })
        .unwrap();

    // Case A: Reminder consumes the 1-notification daily cap before brief runs:
    insert_task_at(
        &path,
        "Drink water",
        "reminder",
        Trigger::Once { at: reminder_at },
        Some(reminder_at),
        "scheduled",
        setup_at,
    );
    let first_pending = engine.run_due(reminder_at).unwrap();
    assert_eq!(first_pending.len(), 1);
    acknowledge_at(
        &mut engine,
        &path,
        &first_pending[0].id,
        "posted",
        reminder_at,
    );

    let brief_task = engine.sync_brief_task(reminder_at).unwrap().unwrap();
    let after_brief = engine.run_due(brief_at).unwrap();
    assert!(after_brief.is_empty());

    let conn = Connection::open(&path).unwrap();
    let (eligible, reason): (bool, String) = conn
        .query_row(
            "SELECT eligible, reason FROM notifications WHERE task_id = ?1",
            [&brief_task.id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert!(!eligible);
    assert_eq!(reason, "daily_limit");

    // Case B: Brief consumes the 1-notification daily cap before a reminder on the next day:
    let next_setup = ts("2026-12-09T02:00:00Z");
    let next_brief_at = ts("2026-12-09T02:30:00Z"); // 08:00 IST
    let next_rem_at = ts("2026-12-09T03:00:00Z"); // 08:30 IST
    let rem_id = insert_task_at(
        &path,
        "Pay rent",
        "reminder",
        Trigger::Once { at: next_rem_at },
        Some(next_rem_at),
        "scheduled",
        next_setup,
    );
    let day2_pending = engine.run_due(next_brief_at).unwrap();
    assert_eq!(day2_pending.len(), 1);
    assert_eq!(day2_pending[0].task_id, brief_task.id);
    acknowledge_at(
        &mut engine,
        &path,
        &day2_pending[0].id,
        "posted",
        next_brief_at,
    );

    let after_rem = engine.run_due(next_rem_at).unwrap();
    assert!(after_rem.is_empty());
    let rem_reason: String = conn
        .query_row(
            "SELECT reason FROM notifications WHERE task_id = ?1",
            [&rem_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rem_reason, "daily_limit");
}

#[test]
fn brief_suppresses_output_when_nothing_due() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("empty_day.sqlite3");
    let mut engine = Engine::open(&path).unwrap();

    let setup_at = ts("2026-12-08T02:00:00Z");
    let brief_at = ts("2026-12-08T02:30:00Z");

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 8 * 60,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 22,
            quiet_end_hour: 8,
            daily_notification_limit: 3,
            ..Settings::default()
        })
        .unwrap();

    // A reminder scheduled for tomorrow must NOT trigger today's brief:
    insert_task_at(
        &path,
        "Tomorrow meeting",
        "reminder",
        Trigger::Once {
            at: brief_at + 86_400,
        },
        Some(brief_at + 86_400),
        "scheduled",
        setup_at,
    );

    assert!(engine.compose_brief_at(brief_at).unwrap().is_none());
    let brief_task = engine.sync_brief_task(setup_at).unwrap().unwrap();
    let pending = engine.run_due(brief_at).unwrap();
    assert!(pending.is_empty());
    assert!(engine.latest_brief().unwrap().is_none());

    let conn = Connection::open(&path).unwrap();
    let (result, reason, eligible): (Option<String>, String, bool) = conn
        .query_row(
            "SELECT r.result, n.reason, n.eligible
             FROM task_runs r
             JOIN notifications n ON n.id = r.id
             WHERE r.task_id = ?1",
            [&brief_task.id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert!(result.is_none());
    assert_eq!(reason, "nothing_due");
    assert!(!eligible);
}

#[test]
fn brief_does_not_duplicate_after_restart_or_lease_recovery() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("restart.sqlite3");
    let setup_at = ts("2026-12-08T02:00:00Z"); // 07:30 IST
    let brief_at = ts("2026-12-08T02:30:00Z"); // 08:00 IST

    {
        let mut engine = Engine::open(&path).unwrap();
        engine
            .save_settings(Settings {
                proactive_enabled: true,
                brief_enabled: true,
                brief_time_minutes: 8 * 60,
                timezone: "Asia/Kolkata".into(),
                quiet_start_hour: 22,
                quiet_end_hour: 8,
                daily_notification_limit: 3,
                ..Settings::default()
            })
            .unwrap();
        insert_task_at(
            &path,
            "Pay SIP",
            "reminder",
            Trigger::Once {
                at: brief_at + 3600,
            },
            Some(brief_at + 3600),
            "scheduled",
            setup_at,
        );
        engine.sync_brief_task(setup_at).unwrap().unwrap();

        // Simulate crash mid-run after claim_due before finish_brief:
        let first_lease = engine.claim_due(brief_at).unwrap().unwrap();
        assert_eq!(first_lease.task.action, "brief");
        drop(engine);

        let mut recovered = Engine::open(&path).unwrap();
        // Calling sync_brief_task on restart while a brief lease is running must preserve it for recovery:
        let preserved = recovered.sync_brief_task(brief_at + 10).unwrap().unwrap();
        assert_eq!(preserved.state, "running");
        let reclaimed = recovered
            .claim_due(first_lease.expires_at)
            .unwrap()
            .unwrap();
        assert_eq!(reclaimed.run_id, first_lease.run_id);
        assert_eq!(reclaimed.attempt, 2);
        assert!(matches!(
            recovered.finish_brief(&first_lease, first_lease.expires_at),
            Err(CoreError::Conflict)
        ));
        let candidate = recovered
            .finish_brief(&reclaimed, first_lease.expires_at)
            .unwrap()
            .unwrap();
        assert!(candidate.eligible);
        assert!(candidate.body.contains("Pay SIP"));
    }

    // Restart after completion: sync_brief_task + run_due must NOT duplicate:
    {
        let mut restarted = Engine::open(&path).unwrap();
        restarted.sync_brief_task(brief_at + 300).unwrap().unwrap();
        let pending = restarted.run_due(brief_at + 300).unwrap();
        assert_eq!(pending.len(), 1);
        acknowledge_at(
            &mut restarted,
            &path,
            &pending[0].id,
            "posted",
            brief_at + 300,
        );
    }

    {
        let mut restarted_again = Engine::open(&path).unwrap();
        restarted_again
            .sync_brief_task(brief_at + 600)
            .unwrap()
            .unwrap();
        assert!(restarted_again.run_due(brief_at + 600).unwrap().is_empty());
        let conn = Connection::open(&path).unwrap();
        let brief_notif_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM notifications n JOIN tasks t ON t.id = n.task_id WHERE json_extract(t.body, '$.action') = 'brief'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(brief_notif_count, 1);
    }
}

#[test]
fn daily_brief_makes_no_network_or_model_call() {
    // Structural check 1: no network client anywhere in wingman-core's resolved dependency
    // graph (direct, transitive, every target), read from the workspace lockfile.
    let graph = core_dependency_closure(include_str!("../../../Cargo.lock"));
    assert!(
        graph.contains("rusqlite"),
        "lockfile walk found no known dependency"
    );
    for forbidden in [
        "wingman-providers",
        "reqwest",
        "hyper",
        "h2",
        "tokio",
        "mio",
        "socket2",
        "rustls",
        "native-tls",
        "openssl",
        "ureq",
        "curl",
    ] {
        assert!(
            !graph.contains(forbidden),
            "wingman-core depends on network crate {forbidden}"
        );
    }
    // Structural check 2: no socket or HTTP use in wingman-core's own source.
    for (file, source) in [
        ("lib.rs", include_str!("../src/lib.rs")),
        ("brief.rs", include_str!("../src/brief.rs")),
        ("tasks.rs", include_str!("../src/tasks.rs")),
        ("store.rs", include_str!("../src/store.rs")),
        ("router.rs", include_str!("../src/router.rs")),
        ("context.rs", include_str!("../src/context.rs")),
        ("memory.rs", include_str!("../src/memory.rs")),
        ("migrate.rs", include_str!("../src/migrate.rs")),
    ] {
        for needle in [
            "std::net",
            "TcpStream",
            "UdpSocket",
            "ToSocketAddrs",
            "http://",
            "https://",
        ] {
            assert!(!source.contains(needle), "{file} contains {needle}");
        }
    }
    assert!(!include_str!("../src/brief.rs").contains("std::process"));

    // Runtime check: no companion, no provider, remote_ai_enabled = false, offline deterministic output.
    let dir = tempdir().unwrap();
    let path = dir.path().join("offline.sqlite3");
    let mut engine = Engine::open(&path).unwrap();
    assert!(engine.companion().unwrap().is_none());

    let setup_at = ts("2026-12-08T02:00:00Z");
    let brief_at = ts("2026-12-08T02:30:00Z");
    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            remote_ai_enabled: false,
            free_only: true,
            timezone: "Asia/Kolkata".into(),
            ..Settings::default()
        })
        .unwrap();

    insert_task_at(
        &path,
        "Offline task",
        "reminder",
        Trigger::Once {
            at: brief_at + 1800,
        },
        Some(brief_at + 1800),
        "scheduled",
        setup_at,
    );

    let first = engine.compose_brief_at(brief_at).unwrap().unwrap();
    let second = engine.compose_brief_at(brief_at).unwrap().unwrap();
    assert_eq!(first, second);

    engine.sync_brief_task(setup_at).unwrap().unwrap();
    let delivered = engine.run_due(brief_at).unwrap();
    assert_eq!(delivered.len(), 1);
    assert_eq!(delivered[0].body, first.body);
}

#[test]
fn brief_language_normalizes_and_defaults_cleanly() {
    assert_eq!(BriefLanguage::from_setting("en"), BriefLanguage::English);
    assert_eq!(BriefLanguage::from_setting("EN-IN"), BriefLanguage::English);
    assert_eq!(BriefLanguage::from_setting("hi"), BriefLanguage::Hindi);
    assert_eq!(BriefLanguage::from_setting("Hindi"), BriefLanguage::Hindi);
    assert_eq!(BriefLanguage::from_setting("हिन्दी"), BriefLanguage::Hindi);
    assert_eq!(
        BriefLanguage::from_setting("hinglish"),
        BriefLanguage::Hinglish
    );
    assert_eq!(
        BriefLanguage::from_setting("hi-Latn"),
        BriefLanguage::Hinglish
    );
    assert_eq!(BriefLanguage::from_setting(""), BriefLanguage::English);
    assert_eq!(BriefLanguage::from_setting("fr"), BriefLanguage::English);
}

#[test]
fn disabling_brief_setting_cancels_scheduled_brief_task_and_empty_next_day_is_suppressed() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("toggle_and_next_day.sqlite3");
    let mut engine = Engine::open(&path).unwrap();

    let day1_setup = ts("2026-12-08T02:30:00Z"); // 08:00 IST
    let day1_rem = ts("2026-12-08T02:45:00Z"); // 08:15 IST (outside quiet 22..08)
    let day1_brief = ts("2026-12-08T03:00:00Z"); // 08:30 IST
    let day2_brief = ts("2026-12-09T03:00:00Z"); // 08:30 IST next day

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 8 * 60 + 30,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 22,
            quiet_end_hour: 8,
            daily_notification_limit: 3,
            ..Settings::default()
        })
        .unwrap();

    insert_task_at(
        &path,
        "Morning check-in",
        "reminder",
        Trigger::Once { at: day1_rem },
        Some(day1_rem),
        "scheduled",
        day1_setup,
    );
    let rem_pending = engine.run_due(day1_rem).unwrap();
    assert_eq!(rem_pending.len(), 1);
    acknowledge_at(&mut engine, &path, &rem_pending[0].id, "posted", day1_rem);

    let brief_task = engine.sync_brief_task(day1_rem).unwrap().unwrap();
    let day1_pending = engine.run_due(day1_brief).unwrap();
    assert_eq!(day1_pending.len(), 1);
    assert!(day1_pending[0].body.contains("Morning check-in"));
    acknowledge_at(
        &mut engine,
        &path,
        &day1_pending[0].id,
        "posted",
        day1_brief,
    );

    // Day 2 has no reminders, no unacked/blocked notifications, no paused/failed tasks, and no new completed work:
    assert!(engine.compose_brief_at(day2_brief).unwrap().is_none());
    let day2_pending = engine.run_due(day2_brief).unwrap();
    assert!(day2_pending.is_empty());

    // Toggling brief_enabled = false cancels the active brief task cleanly:
    let mut s = engine.settings().unwrap();
    s.brief_enabled = false;
    engine.save_settings(s).unwrap();
    assert!(engine.sync_brief_task(day2_brief + 60).unwrap().is_none());
    assert_eq!(engine.task(&brief_task.id).unwrap().state, "cancelled");
}

#[test]
fn unacknowledged_prior_brief_does_not_trigger_empty_next_day_brief() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("unacked_prior_brief.sqlite3");
    let mut engine = Engine::open(&path).unwrap();

    let day1_setup = ts("2026-12-08T02:30:00Z"); // 08:00 IST
    let day1_rem = ts("2026-12-08T02:45:00Z"); // 08:15 IST
    let day1_brief = ts("2026-12-08T03:00:00Z"); // 08:30 IST
    let day2_brief = ts("2026-12-09T03:00:00Z"); // 08:30 IST next day

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 8 * 60 + 30,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 22,
            quiet_end_hour: 8,
            daily_notification_limit: 3,
            ..Settings::default()
        })
        .unwrap();

    insert_task_at(
        &path,
        "Day 1 chore",
        "reminder",
        Trigger::Once { at: day1_rem },
        Some(day1_rem),
        "scheduled",
        day1_setup,
    );
    let rem_pending = engine.run_due(day1_rem).unwrap();
    assert_eq!(rem_pending.len(), 1);
    acknowledge_at(&mut engine, &path, &rem_pending[0].id, "posted", day1_rem);

    let brief_task = engine.sync_brief_task(day1_rem).unwrap().unwrap();
    let day1_pending = engine.run_due(day1_brief).unwrap();
    assert_eq!(day1_pending.len(), 1);
    assert_eq!(day1_pending[0].task_id, brief_task.id);
    // Intentionally leave Day 1's brief notification unacknowledged!

    // Day 2 has nothing new due; an unacknowledged prior brief must NOT keep Day 2 non-empty:
    assert!(engine.compose_brief_at(day2_brief).unwrap().is_none());
    let day2_pending = engine.run_due(day2_brief).unwrap();
    assert_eq!(day2_pending.len(), 1);
    assert_eq!(day2_pending[0].id, day1_pending[0].id);

    let conn = Connection::open(&path).unwrap();
    let day2_reason: String = conn
        .query_row(
            "SELECT reason FROM notifications WHERE task_id = ?1 AND day_key = '2026-12-09'",
            [&brief_task.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(day2_reason, "nothing_due");
}

#[test]
fn finish_brief_guards_disabled_setting_without_sync() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("disabled_without_sync.sqlite3");
    let mut engine = Engine::open(&path).unwrap();

    let setup_at = ts("2026-12-08T02:30:00Z"); // 08:00 IST
    let brief_at = ts("2026-12-08T03:00:00Z"); // 08:30 IST

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 8 * 60 + 30,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 22,
            quiet_end_hour: 8,
            daily_notification_limit: 3,
            ..Settings::default()
        })
        .unwrap();

    let brief_task = engine.sync_brief_task(setup_at).unwrap().unwrap();
    insert_task_at(
        &path,
        "Afternoon errand",
        "reminder",
        Trigger::Once {
            at: brief_at + 3600,
        },
        Some(brief_at + 3600),
        "scheduled",
        setup_at,
    );

    // Disable brief_enabled directly via save_settings without calling sync_brief_task:
    let mut s = engine.settings().unwrap();
    s.brief_enabled = false;
    engine.save_settings(s).unwrap();

    let pending = engine.run_due(brief_at).unwrap();
    assert!(pending.is_empty());
    assert_eq!(engine.task(&brief_task.id).unwrap().state, "cancelled");
    assert!(engine.latest_brief().unwrap().is_none());

    let conn = Connection::open(&path).unwrap();
    let (result, reason, eligible): (Option<String>, String, bool) = conn
        .query_row(
            "SELECT r.result, n.reason, n.eligible
             FROM task_runs r
             JOIN notifications n ON n.id = r.id
             WHERE r.task_id = ?1",
            [&brief_task.id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert!(result.is_none());
    assert_eq!(reason, "disabled");
    assert!(!eligible);
}

#[test]
fn claim_due_retry_exhaustion_updates_timestamp_and_surfaces_in_brief() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("retry_exhaustion.sqlite3");
    let mut engine = Engine::open(&path).unwrap();

    let setup_at = ts("2026-12-08T02:30:00Z"); // 08:00 IST
    let day1_brief = ts("2026-12-08T03:00:00Z"); // 08:30 IST
    let rem_due = ts("2026-12-08T03:10:00Z"); // 08:40 IST
    let day2_brief = ts("2026-12-09T03:00:00Z"); // 08:30 IST next day

    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            brief_time_minutes: 8 * 60 + 30,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 22,
            quiet_end_hour: 8,
            daily_notification_limit: 5,
            ..Settings::default()
        })
        .unwrap();

    // Seed an earlier completed task so Day 1 brief runs and sets last_brief_at = day1_brief:
    insert_task_at(
        &path,
        "Morning pill",
        "reminder",
        Trigger::Once { at: setup_at },
        Some(setup_at),
        "scheduled",
        setup_at - 60,
    );
    let p0 = engine.run_due(setup_at).unwrap();
    acknowledge_at(&mut engine, &path, &p0[0].id, "posted", setup_at);

    // Create a reminder whose initial updated_at is BEFORE day1_brief, then runs Day 1 brief:
    let failing_id = insert_task_at(
        &path,
        "Flaky sync task",
        "reminder",
        Trigger::Once { at: rem_due },
        Some(rem_due),
        "scheduled",
        setup_at,
    );
    engine.sync_brief_task(setup_at).unwrap().unwrap();
    let day1_pending = engine.run_due(day1_brief).unwrap();
    assert_eq!(day1_pending.len(), 1);
    acknowledge_at(
        &mut engine,
        &path,
        &day1_pending[0].id,
        "posted",
        day1_brief,
    );

    // Exhaust all 3 attempts on failing_id via real claim_due leases after day1_brief:
    let l1 = engine.claim_due(rem_due).unwrap().unwrap();
    assert_eq!(l1.task.id, failing_id);
    assert_eq!(l1.attempt, 1);
    let l2 = engine.claim_due(l1.expires_at).unwrap().unwrap();
    assert_eq!(l2.attempt, 2);
    let l3 = engine.claim_due(l2.expires_at).unwrap().unwrap();
    assert_eq!(l3.attempt, 3);
    // 4th claim_due exhausts retries and transitions the task to "failed" with updated_at = l3.expires_at (> day1_brief):
    assert!(engine.claim_due(l3.expires_at).unwrap().is_none());
    let failed_task = engine.task(&failing_id).unwrap();
    assert_eq!(failed_task.state, "failed");
    assert_eq!(failed_task.updated_at, l3.expires_at);

    let day2_composed = engine.compose_brief_at(day2_brief).unwrap().unwrap();
    assert!(day2_composed.body.contains("Flaky sync task"));
    assert_eq!(day2_composed.paused_and_failed.len(), 1);
    assert_eq!(day2_composed.paused_and_failed[0].source_id, failing_id);
}

#[test]
fn save_settings_rejects_invalid_brief_time_minutes() {
    let mut engine = Engine::open(":memory:").unwrap();
    for bad in [1440_u16, 1500, u16::MAX] {
        let err = engine
            .save_settings(Settings {
                brief_time_minutes: bad,
                ..Settings::default()
            })
            .unwrap_err();
        assert!(
            matches!(err, CoreError::Invalid(_)),
            "expected Invalid for {bad}, got {err:?}"
        );
    }
    let saved = engine
        .save_settings(Settings {
            brief_time_minutes: 1439,
            ..Settings::default()
        })
        .unwrap();
    assert_eq!(saved.brief_time_minutes, 1439);
}

/// Package names reachable from `wingman-core` in a Cargo.lock (all targets and dev-deps).
fn core_dependency_closure(lock: &str) -> std::collections::BTreeSet<String> {
    let mut deps: std::collections::HashMap<String, Vec<String>> = Default::default();
    for block in lock.split("[[package]]").skip(1) {
        let mut name = None;
        let mut list = Vec::new();
        let mut in_deps = false;
        for line in block.lines().map(str::trim) {
            if let Some(v) = line.strip_prefix("name = ") {
                name = Some(v.trim_matches('"').to_owned());
            } else if line.starts_with("dependencies = [") {
                in_deps = true;
            } else if in_deps && line == "]" {
                in_deps = false;
            } else if in_deps {
                // `"name"` or `"name version"` or `"name version (source)"`.
                let entry = line.trim_end_matches(',').trim_matches('"');
                list.push(entry.split(' ').next().unwrap_or_default().to_owned());
            }
        }
        if let Some(name) = name {
            deps.entry(name).or_default().extend(list);
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut stack = vec!["wingman-core".to_owned()];
    while let Some(next) = stack.pop() {
        for dep in deps.get(&next).into_iter().flatten() {
            if seen.insert(dep.clone()) {
                stack.push(dep.clone());
            }
        }
    }
    seen
}
