//! Restore-from-export (S19): round trip, idempotency, atomicity, merge rules and a seeded
//! generated test for the two safety invariants (no resurrection, nothing scheduled in the past).
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use tempfile::tempdir;
use wingman_core::restore::{MAX_RESTORE_BYTES, RestoreOptions};
use wingman_core::schedule::Trigger;
use wingman_core::tasks::Task;
use wingman_core::{
    CompanionInput, CoreError, Engine, MemoryInput, MemoryKind, Role, Settings, now,
};

const REPLACE: RestoreOptions = RestoreOptions {
    replace_profile: true,
};
const KEEP: RestoreOptions = RestoreOptions {
    replace_profile: false,
};

fn bytes(v: &Value) -> Vec<u8> {
    serde_json::to_vec(v).unwrap()
}

fn digest(b: &[u8]) -> String {
    wingman_core::restore::RestorePreview::digest_of(b)
}

fn restore_ok(
    e: &mut Engine,
    v: &Value,
    o: &RestoreOptions,
) -> wingman_core::restore::RestoreReport {
    let b = bytes(v);
    e.restore(&b, o, &digest(&b)).unwrap()
}

/// Export with the volatile timestamp removed, for before/after comparison.
fn stable_export(e: &Engine) -> Value {
    let mut v = e.export().unwrap();
    v.as_object_mut().unwrap().remove("exported_at");
    v
}

fn by_id(v: &Value, key: &str, id_key: &str) -> BTreeMap<String, Value> {
    v[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x[id_key].as_str().unwrap().to_string(), x.clone()))
        .collect()
}

fn memory_input(content: &str) -> MemoryInput {
    MemoryInput {
        id: None,
        expected_version: None,
        kind: MemoryKind::Semantic,
        content: content.into(),
        source: "user".into(),
        confidence: 0.9,
        confirmed: true,
        sensitive: false,
        pinned: false,
        expires_at: None,
        archived: false,
    }
}

fn raw_task(path: &Path, task: &Task) {
    let conn = Connection::open(path).unwrap();
    conn.execute(
        "INSERT INTO tasks(id,state,next_run_at,body,version,authority) VALUES(?1,?2,?3,?4,?5,?6)",
        params![
            task.id,
            task.state,
            task.next_run_at,
            serde_json::to_string(task).unwrap(),
            task.version,
            task.execution_authority
        ],
    )
    .unwrap();
}

fn mk_task(
    id: &str,
    state: &str,
    trigger: Trigger,
    next: Option<i64>,
    action: &str,
    auth: &str,
) -> Task {
    Task {
        id: id.into(),
        title: format!("Task {id}"),
        instructions: "Remind me".into(),
        timezone: "Asia/Kolkata".into(),
        trigger,
        next_run_at: next,
        action: action.into(),
        execution_authority: auth.into(),
        interpretation: "interp".into(),
        state: state.into(),
        version: 1,
        created_at: 1_700_000_000,
        updated_at: 1_700_000_000,
        last_result: None,
    }
}

fn raw_run(path: &Path, id: &str, task_id: &str, occ: i64, state: &str) {
    let conn = Connection::open(path).unwrap();
    conn.execute(
        "INSERT INTO task_runs(id,task_id,occurrence_at,state,lease_token,lease_expires_at,attempts,result,completed_at) VALUES(?1,?2,?3,?4,'tok',999,1,'ok',?5)",
        params![id, task_id, occ, state, 1_700_000_100_i64],
    )
    .unwrap();
}

/// Engine A with every kind of record the format carries.
fn populated(path: &Path) -> Engine {
    let mut a = Engine::open(path).unwrap();
    a.save_companion(CompanionInput {
        name: "Aster".into(),
        personality: "calm".into(),
        instructions: "be helpful".into(),
        expected_version: None,
    })
    .unwrap();
    a.save_settings(Settings {
        timezone: "Asia/Kolkata".into(),
        proactive_enabled: true,
        brief_enabled: true,
        brief_time_minutes: 7 * 60 + 30,
        daily_notification_limit: 7,
        ..Settings::default()
    })
    .unwrap();
    a.sync_brief_task(now()).unwrap();

    let c1 = a.create_conversation("First").unwrap();
    let c2 = a.create_conversation("Second").unwrap();
    a.append_message(&c1.id, Role::User, "Hello", "complete", None)
        .unwrap();
    a.append_message(&c1.id, Role::Assistant, "Hi!", "complete", None)
        .unwrap();
    a.append_message(&c2.id, Role::Assistant, "partial", "streaming", None)
        .unwrap();

    a.save_memory(memory_input("Lives in Bengaluru")).unwrap();
    let mut sensitive = memory_input("Takes medication X");
    sensitive.sensitive = true;
    a.save_memory(sensitive).unwrap();
    let mut expiring = memory_input("Parking spot is 12");
    expiring.expires_at = Some(now() + 3600);
    a.save_memory(expiring).unwrap();
    let mut expired = memory_input("Old fact");
    expired.expires_at = Some(now() - 10);
    a.save_memory(expired).unwrap();
    let gone = a.save_memory(memory_input("Delete me")).unwrap();
    a.delete_memory(&gone.id, gone.version).unwrap();

    let t = now();
    let daily = Trigger::Daily { hour: 8, minute: 0 };
    let next = daily.next_after(t, "Asia/Kolkata").unwrap().unwrap();
    raw_task(
        path,
        &mk_task(
            "t-daily",
            "scheduled",
            daily,
            Some(next),
            "reminder",
            "device",
        ),
    );
    raw_task(
        path,
        &mk_task(
            "t-once-future",
            "scheduled",
            Trigger::Once { at: t + 7200 },
            Some(t + 7200),
            "reminder",
            "device",
        ),
    );
    raw_task(
        path,
        &mk_task(
            "t-once-past",
            "scheduled",
            Trigger::Once { at: t - 7200 },
            Some(t - 7200),
            "reminder",
            "device",
        ),
    );
    raw_task(
        path,
        &mk_task(
            "t-cancelled",
            "cancelled",
            Trigger::Once { at: t + 99 },
            None,
            "reminder",
            "device",
        ),
    );
    raw_task(
        path,
        &mk_task(
            "t-cloud",
            "scheduled",
            Trigger::Once { at: t + 7200 },
            Some(t + 7200),
            "reminder",
            "cloud",
        ),
    );
    raw_run(path, "r-done", "t-daily", t - 86_400, "completed");
    raw_run(path, "r-running", "t-daily", t - 100, "running");
    raw_run(path, "r-cloud", "t-cloud", t - 100, "completed");
    a
}

#[test]
fn round_trip_into_fresh_engine_preserves_everything_except_documented_differences() {
    let dir = tempdir().unwrap();
    let a = populated(&dir.path().join("a.db"));
    let doc = a.export().unwrap();
    let file = bytes(&doc);
    let t0 = now();

    let mut b = Engine::open(dir.path().join("b.db")).unwrap();
    let preview = b.restore_preview(&file, &REPLACE).unwrap();
    assert_eq!(preview.digest, digest(&file));
    assert_eq!(preview.companion, "add");
    assert_eq!(preview.settings, "replace");
    assert_eq!(preview.memories.add, 3);
    assert_eq!(preview.memories.skip_expired, 1);
    assert_eq!(preview.conversations.add, 2);
    assert_eq!(preview.messages.add, 3);
    // daily, once-future, once-past, cancelled are restored; cloud and brief are unsupported.
    assert_eq!(preview.tasks.add, 4);
    assert_eq!(preview.tasks.skip_unsupported, 2);
    assert_eq!(preview.past_one_time_paused, 1);
    assert_eq!(preview.runs.add, 2);
    assert_eq!(preview.runs.skip_unsupported, 1);
    assert_eq!(preview.tombstones.add, 1);

    let report = b.restore(&file, &REPLACE, &preview.digest).unwrap();
    assert_eq!(report.memories, preview.memories);
    assert_eq!(report.conversations, preview.conversations);
    assert_eq!(report.messages, preview.messages);
    assert_eq!(report.tasks, preview.tasks);
    assert_eq!(report.runs, preview.runs);
    assert_eq!(report.activity, preview.activity);
    assert_eq!(report.tombstones, preview.tombstones);
    assert_eq!(report.past_one_time_paused, preview.past_one_time_paused);
    assert_eq!(report.deleted_by_tombstone, preview.deleted_by_tombstone);
    assert_eq!(report.companion, preview.companion);
    assert_eq!(report.settings, preview.settings);

    let eb = b.export().unwrap();
    assert_eq!(eb["companion"], doc["companion"]);
    assert_eq!(eb["settings"], doc["settings"]);
    assert_eq!(eb["conversations"], doc["conversations"]);
    assert_eq!(eb["tombstones"], doc["tombstones"]);

    // Messages: identical except an interrupted stream is stored as interrupted.
    let mut expect_msgs = doc["messages"].clone();
    for m in expect_msgs.as_array_mut().unwrap() {
        if m["status"] == "streaming" {
            m["status"] = json!("interrupted");
        }
    }
    assert_eq!(eb["messages"], expect_msgs);

    // Memories: identical except the expired one (sensitive flag and expiry preserved).
    let want: BTreeMap<_, _> = by_id(&doc, "memories", "id")
        .into_iter()
        .filter(|(_, m)| m["expires_at"].as_i64().is_none_or(|e| e > t0))
        .collect();
    assert_eq!(by_id(&eb, "memories", "id"), want);
    assert!(want.values().any(|m| m["sensitive"] == true));
    assert!(want.values().any(|m| m["expires_at"].is_i64()));

    // Tasks.
    let ta = by_id(&doc, "tasks", "id");
    let tb = by_id(&eb, "tasks", "id");
    assert_eq!(tb["t-daily"]["state"], "scheduled");
    assert_eq!(tb["t-daily"]["next_run_at"], ta["t-daily"]["next_run_at"]);
    assert_eq!(tb["t-once-future"], ta["t-once-future"]);
    assert_eq!(tb["t-cancelled"], ta["t-cancelled"]);
    assert_eq!(tb["t-once-past"]["state"], "paused");
    assert!(tb["t-once-past"]["next_run_at"].is_null());
    assert!(!tb.contains_key("t-cloud"));
    let briefs_a: Vec<_> = ta.values().filter(|t| t["action"] == "brief").collect();
    assert_eq!(briefs_a.len(), 1);
    // B's own brief task comes from sync_brief_task after the settings replace, not from the file.
    let briefs_b: Vec<_> = tb.values().filter(|t| t["action"] == "brief").collect();
    assert_eq!(briefs_b.len(), 1);
    assert_ne!(briefs_b[0]["id"], briefs_a[0]["id"]);
    for t in tb.values() {
        assert!(t["next_run_at"].as_i64().is_none_or(|n| n > t0));
    }

    // Runs.
    let rb = by_id(&eb, "runs", "id");
    assert_eq!(rb["r-done"]["state"], "completed");
    assert_eq!(rb["r-running"]["state"], "cancelled");
    assert!(!rb.contains_key("r-cloud"));

    // Activity: everything from A, plus exactly one data_restored row.
    let act_a = by_id(&doc, "activity", "id");
    let act_b = by_id(&eb, "activity", "id");
    for id in act_a.keys() {
        assert!(act_b.contains_key(id));
    }
    let restored: Vec<_> = act_b
        .values()
        .filter(|x| x["kind"] == "data_restored")
        .collect();
    assert_eq!(restored.len(), 1);
    let summary = restored[0]["summary"].as_str().unwrap();
    assert!(!summary.contains("Bengaluru") && !summary.contains("medication"));

    // Deleted memory never comes back, and search sees only live data.
    assert!(
        b.search_memories("Delete", 10, 0, true, now())
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        b.search_memories("Bengaluru", 10, 0, true, now())
            .unwrap()
            .len(),
        1
    );
    assert!(b.memory_epoch().unwrap() > 0);
}

#[test]
fn restoring_the_same_file_twice_changes_nothing() {
    let dir = tempdir().unwrap();
    let a = populated(&dir.path().join("a.db"));
    let doc = a.export().unwrap();
    for options in [REPLACE, KEEP] {
        let mut b = Engine::open(":memory:").unwrap();
        restore_ok(&mut b, &doc, &options);
        let before = stable_export(&b);
        let epoch = b.memory_epoch().unwrap();
        let again = restore_ok(&mut b, &doc, &options);
        assert_eq!(stable_export(&b), before);
        assert_eq!(b.memory_epoch().unwrap(), epoch);
        assert_eq!(again.memories.add + again.memories.replace, 0);
        assert_eq!(again.tasks.add, 0);
        assert_eq!(again.messages.add, 0);
        assert!(
            b.activities(200)
                .unwrap()
                .iter()
                .filter(|x| x.kind == "data_restored")
                .count()
                == 1
        );
    }
}

#[test]
fn digest_mismatch_is_a_conflict_and_changes_nothing() {
    let dir = tempdir().unwrap();
    let a = populated(&dir.path().join("a.db"));
    let file = bytes(&a.export().unwrap());
    let mut b = Engine::open(":memory:").unwrap();
    let before = stable_export(&b);
    let mut wrong = digest(&file);
    wrong.replace_range(0..1, if wrong.starts_with('0') { "1" } else { "0" });
    assert!(matches!(
        b.restore(&file, &REPLACE, &wrong),
        Err(CoreError::Conflict)
    ));
    assert!(matches!(
        b.restore(&file, &REPLACE, ""),
        Err(CoreError::Conflict)
    ));
    assert_eq!(stable_export(&b), before);
}

fn minimal() -> Value {
    json!({
        "schema_version": 1, "exported_at": 1, "companion": null,
        "settings": serde_json::to_value(Settings::default()).unwrap(),
        "conversations": [], "messages": [], "memories": [], "tasks": [], "activity": [],
        "runs": [], "tombstones": [], "credentials_included": false, "scope": "local"
    })
}

fn memory_json(id: &str, content: &str, version: i64) -> Value {
    json!({"id": id, "kind": "semantic", "content": content, "source": "user", "confidence": 0.9,
        "confirmed": true, "sensitive": false, "pinned": false, "created_at": 1, "updated_at": 1,
        "expires_at": null, "archived": false, "version": version})
}

fn assert_rejected_and_unchanged(e: &mut Engine, v: &Value, want: impl Fn(&CoreError) -> bool) {
    let before = stable_export(e);
    let b = bytes(v);
    let err = e.restore_preview(&b, &REPLACE).unwrap_err();
    assert!(want(&err), "unexpected preview error {err:?}");
    let err = e.restore(&b, &REPLACE, &digest(&b)).unwrap_err();
    assert!(want(&err), "unexpected restore error {err:?}");
    assert_eq!(stable_export(e), before);
}

#[test]
fn invalid_record_in_the_middle_leaves_the_database_unchanged() {
    let dir = tempdir().unwrap();
    let mut b = populated(&dir.path().join("b.db"));
    let any = |_: &CoreError| true;

    let mut v = minimal();
    v["memories"] = json!([
        memory_json("m1", "one", 1),
        memory_json("m2", "two", 1),
        {"id": "m3", "kind": "semantic", "content": "three", "source": "user", "confidence": 2.5,
         "confirmed": true, "sensitive": false, "pinned": false, "created_at": 1, "updated_at": 1,
         "expires_at": null, "archived": false, "version": 1},
        memory_json("m4", "four", 1),
    ]);
    v["conversations"] = json!([{"id": "c9", "title": "Valid", "created_at": 1, "updated_at": 1}]);
    assert_rejected_and_unchanged(&mut b, &v, any);

    // Passes parsing but fails while planning (orphan message): still all-or-nothing.
    let mut v = minimal();
    v["memories"] = json!([memory_json("m1", "one", 1)]);
    v["messages"] = json!([{"id":"m","conversation_id":"missing","role":"user","content":"x","status":"complete","created_at":1}]);
    assert_rejected_and_unchanged(&mut b, &v, any);

    // Invalid timezone / trigger / state in a task.
    let mut bad = serde_json::to_value(mk_task(
        "tx",
        "scheduled",
        Trigger::Daily { hour: 8, minute: 0 },
        Some(5),
        "reminder",
        "device",
    ))
    .unwrap();
    bad["timezone"] = json!("Mars/Phobos");
    let mut v = minimal();
    v["tasks"] = json!([bad]);
    assert_rejected_and_unchanged(&mut b, &v, any);
    let mut bad = serde_json::to_value(mk_task(
        "tx",
        "scheduled",
        Trigger::Daily { hour: 8, minute: 0 },
        Some(5),
        "reminder",
        "device",
    ))
    .unwrap();
    bad["trigger"] = json!({"kind": "daily", "hour": 99, "minute": 0});
    let mut v = minimal();
    v["tasks"] = json!([bad]);
    assert_rejected_and_unchanged(&mut b, &v, any);

    // Settings that normal writes refuse.
    for (k, val) in [
        ("share_sensitive", json!(true)),
        ("free_only", json!(false)),
        ("timezone", json!("Nope/Zone")),
        ("autonomy", json!("reckless")),
    ] {
        let mut v = minimal();
        v["settings"][k] = val;
        assert_rejected_and_unchanged(&mut b, &v, any);
    }
    // Companion limits.
    let mut v = minimal();
    v["companion"] = json!({"id": "c", "name": "  ", "personality": "", "instructions": "", "created_at": 1, "updated_at": 1, "version": 1});
    assert_rejected_and_unchanged(&mut b, &v, any);
}

#[test]
fn header_level_rejections() {
    let mut e = Engine::open(":memory:").unwrap();
    let mut v = minimal();
    v["schema_version"] = json!(2);
    assert_rejected_and_unchanged(&mut e, &v, |x| matches!(x, CoreError::NewerSchema));
    let mut v = minimal();
    v["schema_version"] = json!(0);
    assert_rejected_and_unchanged(&mut e, &v, |x| matches!(x, CoreError::Invalid(_)));
    let mut v = minimal();
    v["credentials_included"] = json!(true);
    assert_rejected_and_unchanged(&mut e, &v, |x| matches!(x, CoreError::Invalid(_)));
    let mut v = minimal();
    v["surprise"] = json!([]);
    assert_rejected_and_unchanged(&mut e, &v, |x| matches!(x, CoreError::Invalid(_)));
    let mut v = minimal();
    v.as_object_mut().unwrap().remove("runs");
    assert_rejected_and_unchanged(&mut e, &v, |x| matches!(x, CoreError::Invalid(_)));

    // Duplicate IDs within a kind.
    let mut v = minimal();
    v["memories"] = json!([memory_json("d", "a", 1), memory_json("d", "b", 1)]);
    assert_rejected_and_unchanged(&mut e, &v, |x| matches!(x, CoreError::Invalid(_)));
    let mut v = minimal();
    v["memories"] = json!([memory_json("", "a", 1)]);
    assert_rejected_and_unchanged(&mut e, &v, |x| matches!(x, CoreError::Invalid(_)));

    // Size limit.
    let big = vec![b' '; MAX_RESTORE_BYTES + 1];
    assert!(matches!(
        e.restore_preview(&big, &KEEP),
        Err(CoreError::Limit)
    ));
    assert!(matches!(
        e.restore(&big, &KEEP, &digest(&big)),
        Err(CoreError::Limit)
    ));
    // Not JSON / not UTF-8.
    assert!(e.restore_preview(&[0xff, 0xfe, 0x00], &KEEP).is_err());
    assert!(e.restore_preview(b"{", &KEEP).is_err());
}

#[test]
fn local_newer_memory_version_is_kept_and_older_is_replaced() {
    let mut e = Engine::open(":memory:").unwrap();
    // Build local v1 -> v2 via the real write path.
    let m = e.save_memory(memory_input("local text")).unwrap();
    let mut upd = memory_input("local text edited");
    upd.id = Some(m.id.clone());
    upd.expected_version = Some(m.version);
    let m2 = e.save_memory(upd).unwrap();
    assert_eq!(m2.version, 2);

    let mut older = minimal();
    older["memories"] = json!([
        memory_json(&m.id, "imported older", 1),
        memory_json("fresh", "new fact", 1)
    ]);
    let r = restore_ok(&mut e, &older, &KEEP);
    assert_eq!(r.memories.skip_existing, 1);
    assert_eq!(r.memories.add, 1);
    assert_eq!(e.memory(&m.id).unwrap().content, "local text edited");

    let mut newer = minimal();
    let mut imported_newer = memory_json(&m.id, "imported newer", 5);
    imported_newer["updated_at"] = json!(now() + 60);
    newer["memories"] = json!([imported_newer]);
    let r = restore_ok(&mut e, &newer, &KEEP);
    assert_eq!(r.memories.replace, 1);
    let got = e.memory(&m.id).unwrap();
    assert_eq!((got.content.as_str(), got.version), ("imported newer", 5));
    // FTS follows the replacement.
    assert!(
        e.search_memories("edited", 10, 0, true, now())
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        e.search_memories("imported", 10, 0, true, now())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn tombstone_deletes_older_local_memory_and_blocks_resurrection() {
    let mut e = Engine::open(":memory:").unwrap();
    let m = e.save_memory(memory_input("secret thing")).unwrap();
    let keep = e.save_memory(memory_input("other thing")).unwrap();
    let mut v = minimal();
    v["tombstones"] = json!([
        {"entity_type": "memory", "entity_id": m.id, "deleted_at": 5, "version": m.version + 1},
        {"entity_type": "memory", "entity_id": keep.id, "deleted_at": 5, "version": keep.version},
        {"entity_type": "memory", "entity_id": "blocked", "deleted_at": 5, "version": 2},
        {"entity_type": "widget", "entity_id": "w", "deleted_at": 5, "version": 2},
    ]);
    v["memories"] = json!([memory_json("blocked", "should not appear", 1)]);
    let r = restore_ok(&mut e, &v, &KEEP);
    assert_eq!(r.deleted_by_tombstone, 1);
    assert_eq!(r.memories.skip_tombstoned, 1);
    assert_eq!(r.tombstones.add, 2);
    assert_eq!(r.tombstones.skip_existing, 1);
    assert_eq!(r.tombstones.skip_unsupported, 1);
    assert!(matches!(e.memory(&m.id), Err(CoreError::NotFound)));
    assert!(e.memory(&keep.id).is_ok());
    assert!(
        e.search_memories("secret", 10, 0, true, now())
            .unwrap()
            .is_empty()
    );
    assert!(matches!(e.memory("blocked"), Err(CoreError::NotFound)));

    // A later file carrying the deleted memory (at any version) cannot bring it back.
    let mut v2 = minimal();
    v2["memories"] = json!([memory_json(&m.id, "secret thing", 99)]);
    let r = restore_ok(&mut e, &v2, &KEEP);
    assert_eq!(r.memories.skip_tombstoned, 1);
    assert!(matches!(e.memory(&m.id), Err(CoreError::NotFound)));
}

#[test]
fn duplicate_fingerprint_is_skipped_and_tasks_never_burst() {
    let mut e = Engine::open(":memory:").unwrap();
    e.save_memory(memory_input("Likes  Tea")).unwrap();
    let mut v = minimal();
    v["memories"] = json!([
        memory_json("x1", "likes tea", 1),
        memory_json("x2", "likes tea", 1),
        memory_json("x3", "coffee", 1),
        memory_json("x4", "COFFEE", 1)
    ]);
    let t = now();
    let mut tasks = vec![];
    for (i, state) in [
        "scheduled",
        "retrying",
        "running",
        "paused",
        "awaiting_acceptance",
        "failed",
        "completed",
    ]
    .iter()
    .enumerate()
    {
        tasks.push(
            serde_json::to_value(mk_task(
                &format!("t{i}"),
                state,
                Trigger::Daily { hour: 8, minute: 0 },
                Some(t - 1000),
                "reminder",
                "device",
            ))
            .unwrap(),
        );
    }
    v["tasks"] = json!(tasks);
    let r = restore_ok(&mut e, &v, &KEEP);
    assert_eq!(r.memories.skip_duplicate, 3);
    assert_eq!(r.memories.add, 1);
    for task in e.tasks().unwrap() {
        assert!(task.next_run_at.is_none_or(|n| n > t), "{task:?}");
    }
    assert!(e.claim_due(t + 1).unwrap().is_none());
}

// ---- Review fixes -------------------------------------------------------------------------

fn settings_without(keys: &[&str]) -> Value {
    let mut v = serde_json::to_value(Settings::default()).unwrap();
    for k in keys {
        v.as_object_mut().unwrap().remove(*k);
    }
    v
}

#[test]
fn old_export_without_newer_settings_keys_keeps_local_privacy_and_routing_settings() {
    let mut e = Engine::open(":memory:").unwrap();
    let s = Settings {
        keep_sensitive_local: true,
        auto_fallback_on_limit: true,
        prefer_on_device: true,
        ..Settings::default()
    };
    e.save_settings(s).unwrap();
    let mut v = minimal();
    let mut st = settings_without(&[
        "keep_sensitive_local",
        "prefer_on_device",
        "auto_fallback_on_limit",
    ]);
    st["remote_ai_enabled"] = json!(true);
    st["quiet_end_hour"] = json!(9);
    v["settings"] = st;
    let r = restore_ok(&mut e, &v, &REPLACE);
    assert_eq!(r.settings, "replace");
    let got = e.settings().unwrap();
    assert!(got.keep_sensitive_local, "privacy flag must survive");
    assert!(got.auto_fallback_on_limit, "missing key keeps local value");
    assert!(got.prefer_on_device);
    assert!(!got.remote_ai_enabled, "a file cannot switch remote AI on");
    assert_eq!(got.quiet_end_hour, 9, "present keys are still restored");
}

#[test]
fn explicit_file_values_cannot_loosen_privacy_but_can_tighten_it() {
    let mut e = Engine::open(":memory:").unwrap();
    let s = Settings {
        keep_sensitive_local: true,
        prefer_on_device: true,
        ..Settings::default()
    };
    e.save_settings(s).unwrap();
    let mut v = minimal();
    v["settings"]["keep_sensitive_local"] = json!(false);
    v["settings"]["prefer_on_device"] = json!(false);
    restore_ok(&mut e, &v, &REPLACE);
    let got = e.settings().unwrap();
    assert!(got.keep_sensitive_local && got.prefer_on_device);

    let mut fresh = Engine::open(":memory:").unwrap();
    let mut v = minimal();
    v["settings"]["keep_sensitive_local"] = json!(true);
    restore_ok(&mut fresh, &v, &REPLACE);
    assert!(fresh.settings().unwrap().keep_sensitive_local);
}

#[test]
fn replacement_does_not_overwrite_a_later_local_edit_and_expiry_is_honoured() {
    let mut e = Engine::open(":memory:").unwrap();
    let m = e.save_memory(memory_input("moved to Pune")).unwrap();
    // Imported copy has a higher counter but an older edit time and different text.
    let mut older_edit = memory_json(&m.id, "lives in Delhi", 3);
    older_edit["updated_at"] = json!(m.updated_at - 1000);
    let mut v = minimal();
    v["memories"] = json!([older_edit]);
    let r = restore_ok(&mut e, &v, &KEEP);
    assert_eq!((r.memories.replace, r.memories.skip_existing), (0, 1));
    assert_eq!(e.memory(&m.id).unwrap().content, "moved to Pune");

    // A newer version that has expired retires the older live local copy.
    let mut x = memory_json("x", "old live content", 1);
    x["updated_at"] = json!(1);
    let mut v = minimal();
    v["memories"] = json!([x]);
    restore_ok(&mut e, &v, &KEEP);
    let mut expired = memory_json("x", "new content", 2);
    expired["updated_at"] = json!(2);
    expired["expires_at"] = json!(now() - 10);
    let mut v = minimal();
    v["memories"] = json!([expired]);
    let r = restore_ok(&mut e, &v, &KEEP);
    assert_eq!(r.memories.skip_expired, 1);
    assert!(e.memory("x").is_err(), "stale live copy must be gone");
    assert!(
        e.search_memories("old", 10, 0, true, now())
            .unwrap()
            .is_empty()
    );
    // Second restore is a no-op.
    let before = stable_export(&e);
    restore_ok(&mut e, &v, &KEEP);
    assert_eq!(stable_export(&e), before);
}

#[test]
fn messages_never_merge_into_a_conversation_that_already_exists_locally() {
    let mut e = Engine::open(":memory:").unwrap();
    let c = e.create_conversation("Local").unwrap();
    e.append_message(&c.id, Role::User, "local newest", "complete", None)
        .unwrap();
    let mut v = minimal();
    v["conversations"] = json!([{"id": c.id, "title": "Local", "created_at": 1, "updated_at": 1}]);
    v["messages"] = json!([
        {"id":"old","conversation_id": c.id,"role":"user","content":"imported OLD from 2020","status":"complete","created_at":1_600_000_000_i64},
    ]);
    let r = restore_ok(&mut e, &v, &KEEP);
    assert_eq!((r.messages.add, r.messages.skip_existing), (0, 1));
    let msgs = e.messages(&c.id, 0, 50).unwrap();
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0].content, "local newest");
}

#[test]
fn imported_runs_at_or_after_the_rescheduled_occurrence_are_dropped() {
    let mut e = Engine::open(":memory:").unwrap();
    let t = now();
    let task = mk_task(
        "t1",
        "scheduled",
        Trigger::Once { at: t + 5 },
        Some(t + 5),
        "reminder",
        "device",
    );
    let mut v = minimal();
    v["tasks"] = json!([serde_json::to_value(&task).unwrap()]);
    v["runs"] = json!([{"id":"r1","task_id":"t1","occurrence_at":t + 5,"state":"completed","attempts":1,"result":"ok","completed_at":t}]);
    let r = restore_ok(&mut e, &v, &KEEP);
    assert_eq!((r.tasks.add, r.runs.add, r.runs.skip_duplicate), (1, 0, 1));
    let lease = e.claim_due(t + 6).unwrap();
    assert!(lease.is_some(), "the reminder must still be deliverable");
}

#[test]
fn exhausted_recurring_reminder_restores_as_completed_not_stuck_paused() {
    let mut e = Engine::open(":memory:").unwrap();
    let mut task = mk_task(
        "t1",
        "scheduled",
        Trigger::Weekly {
            weekday: 1,
            hour: 8,
            minute: 0,
            end_at: None,
            remaining_runs: Some(0),
        },
        Some(now() + 100),
        "reminder",
        "device",
    );
    task.version = 1;
    let mut v = minimal();
    v["tasks"] = json!([serde_json::to_value(&task).unwrap()]);
    let r = restore_ok(&mut e, &v, &KEEP);
    assert_eq!(r.past_one_time_paused, 0);
    let got = e
        .tasks()
        .unwrap()
        .into_iter()
        .find(|x| x.id == "t1")
        .unwrap();
    assert_eq!(got.state, "completed");
    assert!(got.next_run_at.is_none());
}

#[test]
fn tombstones_do_not_count_toward_the_record_cap_and_record_cap_is_enforced_while_parsing() {
    let e = Engine::open(":memory:").unwrap();
    // Exactly what export allows: 100_000 records plus a tombstone beyond it.
    let mut v = minimal();
    v["memories"] = json!([memory_json("m0", "only", 1)]);
    let tombs: Vec<Value> = (0..100_001)
        .map(|i| json!({"entity_type":"memory","entity_id":format!("g{i}"),"deleted_at":1,"version":1}))
        .collect();
    v["tombstones"] = json!(tombs);
    let b = bytes(&v);
    assert!(e.restore_preview(&b, &KEEP).is_ok());

    let convs: Vec<Value> = (0..100_001)
        .map(|i| json!({"id":format!("c{i}"),"title":"t","created_at":1,"updated_at":1}))
        .collect();
    let mut v = minimal();
    v["conversations"] = json!(convs);
    assert!(matches!(
        e.restore_preview(&bytes(&v), &KEEP),
        Err(CoreError::Limit)
    ));

    // A file that is mostly tiny junk elements is rejected at the first bad element.
    let mut junk = br#"{"schema_version":1,"exported_at":1,"companion":null,"settings":{},"conversations":[],"messages":["#.to_vec();
    while junk.len() < MAX_RESTORE_BYTES - 1000 {
        junk.extend_from_slice(b"[],");
    }
    junk.extend_from_slice(br#"[]],"memories":[],"tasks":[],"activity":[],"runs":[],"tombstones":[],"credentials_included":false,"scope":"x"}"#);
    assert!(junk.len() <= MAX_RESTORE_BYTES);
    assert!(e.restore_preview(&junk, &KEEP).is_err());
}

#[test]
fn export_refuses_a_file_that_restore_would_reject() {
    let mut e = Engine::open(":memory:").unwrap();
    let c = e.create_conversation("Big").unwrap();
    let body = "x".repeat(256 * 1024);
    for _ in 0..125 {
        e.append_message(&c.id, Role::User, &body, "complete", None)
            .unwrap();
    }
    assert!(matches!(e.export(), Err(CoreError::Limit)));
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

fn generated_file(rng: &mut Lcg, case: usize, at: i64) -> Value {
    let mut v = minimal();
    let contents = ["alpha", "beta", "Gamma  gamma", "delta", "alpha "];
    let mut memories = vec![];
    for i in 0..rng.next(7) {
        let id = format!("m{}", rng.next(8));
        if memories.iter().any(|m: &Value| m["id"] == id) {
            continue;
        }
        let mut m = memory_json(&id, contents[rng.next(5) as usize], 1 + rng.next(4) as i64);
        m["expires_at"] = match (rng.next(4), i) {
            (0, _) => json!(at - 5),
            (1, _) => json!(at + 3600),
            _ => Value::Null,
        };
        m["archived"] = json!(rng.next(6) == 0);
        memories.push(m);
    }
    v["memories"] = json!(memories);
    let mut tombs: Vec<Value> = vec![];
    for _ in 0..rng.next(4) {
        let id = format!("m{}", rng.next(8));
        if tombs.iter().any(|t| t["entity_id"] == id) {
            continue;
        }
        tombs.push(json!({"entity_type": "memory", "entity_id": id, "deleted_at": 100 + rng.next(5) as i64, "version": 1 + rng.next(5) as i64}));
    }
    v["tombstones"] = json!(tombs);
    let states = [
        "scheduled",
        "retrying",
        "running",
        "paused",
        "awaiting_acceptance",
        "failed",
        "completed",
        "cancelled",
    ];
    let mut tasks = vec![];
    for i in 0..rng.next(5) {
        let trigger = match rng.next(3) {
            0 => Trigger::Once {
                at: at - 1 - rng.next(100_000) as i64,
            },
            1 => Trigger::Once {
                at: at + 60 + rng.next(100_000) as i64,
            },
            _ => Trigger::Daily {
                hour: rng.next(24) as u8,
                minute: rng.next(60) as u8,
            },
        };
        let next = match rng.next(3) {
            0 => None,
            1 => Some(at - 1 - rng.next(100_000) as i64),
            _ => Some(at + 1 + rng.next(100_000) as i64),
        };
        tasks.push(
            serde_json::to_value(mk_task(
                &format!("g{case}-{i}"),
                states[rng.next(8) as usize],
                trigger,
                next,
                "reminder",
                "device",
            ))
            .unwrap(),
        );
    }
    v["tasks"] = json!(tasks);
    v
}

#[test]
fn generated_restores_never_resurrect_tombstoned_memories_or_schedule_the_past() {
    let mut rng = Lcg(0x5eed_1234_abcd);
    for case in 0..500 {
        let mut e = Engine::open(":memory:").unwrap();
        let at = now();
        // Local state comes through the same code path, so ids and versions are controlled.
        if rng.next(2) == 0 {
            let seed = generated_file(&mut rng, 10_000 + case, at);
            let _ = {
                let b = bytes(&seed);
                e.restore(&b, &KEEP, &digest(&b))
            };
        }
        let pre: BTreeMap<String, i64> = by_id(&e.export().unwrap(), "memories", "id")
            .into_iter()
            .map(|(k, m)| (k, m["version"].as_i64().unwrap()))
            .collect();
        let file = generated_file(&mut rng, case, at);
        let b = bytes(&file);
        let preview = e.restore_preview(&b, &KEEP).unwrap();
        let report = e.restore(&b, &KEEP, &preview.digest).unwrap();
        assert_eq!(preview.memories, report.memories, "case {case}");
        assert_eq!(preview.tasks, report.tasks, "case {case}");
        assert_eq!(preview.tombstones, report.tombstones, "case {case}");

        let after = e.export().unwrap();
        let mem = by_id(&after, "memories", "id");
        for t in after["tombstones"].as_array().unwrap() {
            if t["entity_type"] == "memory" {
                assert!(
                    !mem.contains_key(t["entity_id"].as_str().unwrap()),
                    "case {case}: tombstoned id present"
                );
            }
        }
        for t in file["tombstones"].as_array().unwrap() {
            let id = t["entity_id"].as_str().unwrap();
            let v = t["version"].as_i64().unwrap();
            if pre.get(id).is_none_or(|lv| v > *lv) {
                assert!(
                    !mem.contains_key(id),
                    "case {case}: {id} survived a tombstone"
                );
            }
        }
        for task in e.tasks().unwrap() {
            assert!(
                task.next_run_at.is_none_or(|n| n > at),
                "case {case}: {task:?}"
            );
        }
        // And a second pass is a no-op.
        let before = stable_export(&e);
        e.restore(&b, &KEEP, &preview.digest).unwrap();
        assert_eq!(stable_export(&e), before, "case {case}: not idempotent");
    }
}
