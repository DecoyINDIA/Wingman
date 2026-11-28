//! Run only against a disposable PostgreSQL database:
//! cargo test -p wingman-service --test postgres -- --ignored --test-threads=1
//! Missing configuration is a failure when these tests are explicitly selected.
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio_postgres::{Client, NoTls};
use tower::ServiceExt;
use uuid::Uuid;
use wingman_core::schedule::Trigger;
use wingman_service::{
    Auth, Completion, ServiceError, Store, TaskControl, TaskInput, TaskRecord, router,
};

struct Fixture {
    store: Arc<Store>,
    db: Client,
    url: String,
    schema: String,
}

impl Fixture {
    async fn new() -> Self {
        let url = std::env::var("WINGMAN_TEST_DATABASE_URL")
            .expect("Set WINGMAN_TEST_DATABASE_URL to a disposable PostgreSQL database, or use scripts/test-cloud-local.py");
        let schema = format!("wm_test_{}", Uuid::new_v4().simple());
        let store = Arc::new(Store::connect_in_schema(&url, &schema).await.unwrap());
        store.migrate().await.unwrap();
        let mut config: tokio_postgres::Config = url.parse().unwrap();
        config.options(format!("-c search_path={schema} -c statement_timeout=5000"));
        let (db, connection) = config.connect(NoTls).await.unwrap();
        tokio::spawn(async move {
            connection.await.unwrap();
        });
        Self {
            store,
            db,
            url,
            schema,
        }
    }

    async fn reopen(&self) -> Store {
        Store::connect_in_schema(&self.url, &self.schema)
            .await
            .unwrap()
    }

    async fn now(&self) -> i64 {
        self.db
            .query_one(
                "SELECT FLOOR(EXTRACT(EPOCH FROM clock_timestamp()))::BIGINT",
                &[],
            )
            .await
            .unwrap()
            .get(0)
    }

    async fn due_once(&self) -> TaskRecord {
        let record = self
            .store
            .create_task(Uuid::new_v4(), input())
            .await
            .unwrap();
        let past = self.now().await - 60;
        let trigger = json!({"kind":"once","at":past});
        self.db
            .execute(
                "UPDATE wm_tasks SET trigger=$2,next_occurrence_at=$3 WHERE id=$1",
                &[&record.id, &trigger, &past],
            )
            .await
            .unwrap();
        self.store.task(record.id).await.unwrap()
    }

    async fn expire(&self, run: Uuid) {
        self.db
            .execute(
                "UPDATE wm_runs SET lease_until=0 WHERE id=$1 AND state='running'",
                &[&run],
            )
            .await
            .unwrap();
    }

    async fn ready_retry(&self, run: Uuid) {
        self.db
            .execute(
                "UPDATE wm_runs SET available_at=0 WHERE id=$1 AND state='retrying'",
                &[&run],
            )
            .await
            .unwrap();
    }

    async fn count(&self, table: &str) -> i64 {
        // Test-only identifiers are constant call sites, never API input.
        self.db
            .query_one(&format!("SELECT COUNT(*) FROM {table}"), &[])
            .await
            .unwrap()
            .get(0)
    }
}

fn input() -> TaskInput {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    TaskInput {
        title: "Synthetic reminder".into(),
        body: "Synthetic private fixture text".into(),
        timezone: "UTC".into(),
        trigger: Trigger::Once { at: now + 3600 },
    }
}

fn app(store: Arc<Store>) -> Router {
    let digest: String = Sha256::digest("a".repeat(64).as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    router(store, Auth::from_sha256_hex(&digest).unwrap())
}

async fn call(app: &Router, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header("authorization", format!("Bearer {}", "a".repeat(64)))
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.headers().get("cache-control").unwrap(), "no-store");
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        },
    )
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn migration_checksum_constraints_and_readiness_are_real() {
    let f = Fixture::new().await;
    f.store.migrate().await.unwrap();
    assert_eq!(f.store.status().await.unwrap().schema_version, 1);
    let error = f.db.execute("INSERT INTO wm_request_keys(idempotency_key,task_id,payload_hash,deleted,created_at) VALUES($1,$2,NULL,FALSE,0)", &[&Uuid::new_v4(),&Uuid::new_v4()]).await.unwrap_err();
    assert_eq!(
        error.code(),
        Some(&tokio_postgres::error::SqlState::CHECK_VIOLATION)
    );
    f.db.execute("UPDATE wm_schema_migrations SET checksum='changed'", &[])
        .await
        .unwrap();
    assert!(matches!(f.store.migrate().await, Err(ServiceError::Schema)));
    assert!(matches!(f.store.status().await, Err(ServiceError::Schema)));
    assert_eq!(
        call(&app(f.store.clone()), "GET", "/health/ready", Value::Null)
            .await
            .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn creation_is_idempotent_and_survives_new_store() {
    let f = Fixture::new().await;
    let key = Uuid::new_v4();
    let value = input();
    let first = f.store.create_task(key, value.clone()).await.unwrap();
    let restarted = f.reopen().await;
    assert_eq!(
        restarted.create_task(key, value.clone()).await.unwrap().id,
        first.id
    );
    assert_eq!(restarted.task(first.id).await.unwrap().body, value.body);
    let mut changed = value;
    changed.body.push('!');
    assert!(matches!(
        restarted.create_task(key, changed.clone()).await,
        Err(ServiceError::Conflict)
    ));
    assert!(matches!(
        restarted.update_task(first.id, 99, changed).await,
        Err(ServiceError::Conflict)
    ));
    assert_eq!(f.count("wm_tasks").await, 1);
    assert_eq!(f.count("wm_changes").await, 1);
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn actual_http_json_create_edit_pause_delete_and_rejections() {
    let f = Fixture::new().await;
    let app = app(f.store.clone());
    let key = Uuid::new_v4();
    let value = json!({"idempotency_key":key,"task":input()});
    let (status, created) = call(&app, "POST", "/v1/tasks", value.clone()).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["execution_authority"], "cloud");
    let id = created["id"].as_str().unwrap();
    let path = format!("/v1/tasks/{id}");
    assert_eq!(
        call(&app, "POST", "/v1/tasks", value.clone()).await.1["id"],
        id
    );
    let mut injected = value.clone();
    injected["task"]["execution_authority"] = json!("device");
    assert_eq!(
        call(&app, "POST", "/v1/tasks", injected).await.0,
        StatusCode::BAD_REQUEST
    );
    let mut edit = input();
    edit.title = "Updated title".into();
    let (status, updated) = call(
        &app,
        "PATCH",
        &path,
        json!({"expected_version":1,"task":edit}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["title"], "Updated title");
    assert_eq!(updated["version"], 2);
    assert_eq!(
        call(
            &app,
            "PATCH",
            &path,
            json!({"expected_version":1,"task":input()})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        call(
            &app,
            "POST",
            &format!("{path}/pause"),
            json!({"expected_version":2})
        )
        .await
        .1["state"],
        "paused"
    );
    let edited_paused = call(
        &app,
        "PATCH",
        &path,
        json!({"expected_version":3,"task":input()}),
    )
    .await;
    assert_eq!(edited_paused.0, StatusCode::OK);
    assert_eq!(edited_paused.1["state"], "paused");
    assert_eq!(
        call(&app, "DELETE", &path, json!({"expected_version":4}))
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(&app, "POST", "/v1/tasks", value).await.0,
        StatusCode::GONE
    );
    assert_eq!(
        call(&app, "GET", &path, Value::Null).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "GET", "/health/ready", Value::Null).await.0,
        StatusCode::OK
    );
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn competing_workers_claim_once_and_receipt_uses_database_occurrence() {
    let f = Fixture::new().await;
    let task = f.due_once().await;
    let other = f.reopen().await;
    let (a, b) = tokio::join!(f.store.dispatch_due(), other.dispatch_due());
    assert_eq!(a.unwrap() + b.unwrap(), 1);
    let (a, b) = tokio::join!(f.store.claim_due(30), other.claim_due(30));
    let a = a.unwrap();
    let b = b.unwrap();
    assert_eq!(usize::from(a.is_some()) + usize::from(b.is_some()), 1);
    let mut lease = a.or(b).unwrap();
    lease.occurrence_at = i64::MAX; // never trust caller-owned receipt metadata
    assert_eq!(
        f.store.complete_reminder(&lease).await.unwrap(),
        Completion::Created
    );
    assert_eq!(
        other.complete_reminder(&lease).await.unwrap(),
        Completion::AlreadyCompleted
    );
    assert_eq!(f.count("wm_results").await, 1);
    assert_eq!(f.count("wm_runs").await, 1);
    let occurrence: i64 =
        f.db.query_one("SELECT occurrence_at FROM wm_results", &[])
            .await
            .unwrap()
            .get(0);
    assert_eq!(Some(occurrence), task.next_occurrence_at);
    assert_eq!(f.store.task(task.id).await.unwrap().state, "completed");
    assert!(matches!(
        f.store.update_task(task.id, task.version, input()).await,
        Err(ServiceError::Conflict)
    ));
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn expired_leases_are_fenced_and_retried_without_duplicate_effects() {
    let f = Fixture::new().await;
    f.due_once().await;
    f.store.dispatch_due().await.unwrap();
    let old = f.store.claim_due(30).await.unwrap().unwrap();
    f.expire(old.run_id).await;
    assert!(matches!(
        f.store.complete_reminder(&old).await,
        Err(ServiceError::Conflict)
    ));
    assert!(f.store.claim_due(30).await.unwrap().is_none()); // backoff applies
    f.ready_retry(old.run_id).await;
    let restarted = f.reopen().await;
    let new = restarted.claim_due(30).await.unwrap().unwrap();
    assert!(new.generation > old.generation);
    assert_ne!(new.token, old.token);
    assert!(matches!(
        f.store.complete_reminder(&old).await,
        Err(ServiceError::Conflict)
    ));
    restarted.complete_reminder(&new).await.unwrap();
    assert_eq!(f.count("wm_results").await, 1);
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn lease_expiration_is_checked_after_waiting_for_write_lock() {
    let mut f = Fixture::new().await;
    f.due_once().await;
    f.store.dispatch_due().await.unwrap();
    let lease = f.store.claim_due(30).await.unwrap().unwrap();
    let deadline = f.now().await + 1;
    f.db.execute(
        "UPDATE wm_runs SET lease_until=$2 WHERE id=$1",
        &[&lease.run_id, &deadline],
    )
    .await
    .unwrap();
    let other = f.reopen().await;
    let held = f.db.transaction().await.unwrap();
    held.query_one(
        "SELECT stopped FROM wm_meta WHERE singleton FOR UPDATE",
        &[],
    )
    .await
    .unwrap();
    let completing = tokio::spawn(async move { other.complete_reminder(&lease).await });
    held.query_one("SELECT pg_sleep(1.2)", &[]).await.unwrap();
    held.commit().await.unwrap();
    assert!(matches!(
        completing.await.unwrap(),
        Err(ServiceError::Conflict)
    ));
    assert_eq!(f.count("wm_results").await, 0);
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn retry_budget_stops_after_three_attempts() {
    let f = Fixture::new().await;
    let task = f.due_once().await;
    f.store.dispatch_due().await.unwrap();
    for attempt in 1..=3 {
        let lease = f.store.claim_due(30).await.unwrap().unwrap();
        assert_eq!(
            f.store.runs(task.id, 10).await.unwrap()[0].attempts,
            attempt
        );
        f.expire(lease.run_id).await;
        assert!(f.store.claim_due(30).await.unwrap().is_none());
        f.ready_retry(lease.run_id).await;
    }
    assert!(f.store.claim_due(30).await.unwrap().is_none());
    assert_eq!(f.store.runs(task.id, 10).await.unwrap()[0].state, "failed");
    assert_eq!(f.store.task(task.id).await.unwrap().state, "failed");
    assert_eq!(f.count("wm_results").await, 0);
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn pause_resume_cancel_and_emergency_stop_fence_running_work() {
    let f = Fixture::new().await;
    let task = f.due_once().await;
    f.store.dispatch_due().await.unwrap();
    let old = f.store.claim_due(30).await.unwrap().unwrap();
    let paused = f
        .store
        .control_task(task.id, task.version, TaskControl::Pause)
        .await
        .unwrap();
    assert!(f.store.claim_due(30).await.unwrap().is_none());
    assert!(matches!(
        f.store.complete_reminder(&old).await,
        Err(ServiceError::Conflict)
    ));
    let resumed = f
        .store
        .control_task(task.id, paused.version, TaskControl::Resume)
        .await
        .unwrap();
    let current = f.store.claim_due(30).await.unwrap().unwrap();
    assert_eq!(current.run_id, old.run_id);
    f.store.set_stopped(true).await.unwrap();
    assert_eq!(f.store.dispatch_due().await.unwrap(), 0);
    assert!(f.store.claim_due(30).await.unwrap().is_none());
    assert!(matches!(
        f.store.complete_reminder(&current).await,
        Err(ServiceError::Stopped)
    ));
    f.store.set_stopped(false).await.unwrap();
    let next = f.store.claim_due(30).await.unwrap().unwrap();
    assert_eq!(f.store.runs(task.id, 10).await.unwrap()[0].attempts, 1);
    let cancelled = f
        .store
        .control_task(task.id, resumed.version, TaskControl::Cancel)
        .await
        .unwrap();
    assert!(matches!(
        f.store.complete_reminder(&next).await,
        Err(ServiceError::Conflict)
    ));
    assert!(matches!(
        f.store
            .update_task(task.id, cancelled.version, input())
            .await,
        Err(ServiceError::Conflict)
    ));
    assert!(f.store.claim_due(30).await.unwrap().is_none());
    assert_eq!(f.count("wm_results").await, 0);
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn editing_fences_old_payload_and_paused_edit_stays_paused() {
    let f = Fixture::new().await;
    let task = f.due_once().await;
    f.store.dispatch_due().await.unwrap();
    let old = f.store.claim_due(30).await.unwrap().unwrap();
    let updated = f
        .store
        .update_task(task.id, task.version, input())
        .await
        .unwrap();
    assert!(matches!(
        f.store.complete_reminder(&old).await,
        Err(ServiceError::Conflict)
    ));
    assert_eq!(
        f.store.runs(task.id, 10).await.unwrap()[0].state,
        "cancelled"
    );
    let paused = f
        .store
        .control_task(task.id, updated.version, TaskControl::Pause)
        .await
        .unwrap();
    assert_eq!(
        f.store
            .update_task(task.id, paused.version, input())
            .await
            .unwrap()
            .state,
        "paused"
    );
    assert_eq!(f.count("wm_results").await, 0);
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn deletion_removes_payloads_results_journal_and_prevents_replay() {
    let f = Fixture::new().await;
    let key = Uuid::new_v4();
    let mut data = input();
    data.body = "unique-private-deletion-fixture".into();
    let task = f.store.create_task(key, data.clone()).await.unwrap();
    let past = f.now().await - 1;
    f.db.execute(
        "UPDATE wm_tasks SET trigger=$2,next_occurrence_at=$3 WHERE id=$1",
        &[&task.id, &json!({"kind":"once","at":past}), &past],
    )
    .await
    .unwrap();
    f.store.dispatch_due().await.unwrap();
    let lease = f.store.claim_due(30).await.unwrap().unwrap();
    f.store.complete_reminder(&lease).await.unwrap();
    let before = f.store.sync(None, 0, 200).await.unwrap();
    assert!(
        serde_json::to_string(&before)
            .unwrap()
            .contains("unique-private-deletion-fixture")
    );
    f.store.delete_task(task.id, task.version).await.unwrap();
    for table in ["wm_tasks", "wm_runs", "wm_results"] {
        assert_eq!(f.count(table).await, 0);
    }
    assert_eq!(f.count("wm_changes").await, 1);
    let after = f
        .store
        .sync(Some(before.epoch), before.next_cursor, 200)
        .await
        .unwrap();
    assert_eq!(after.changes.len(), 1);
    assert_eq!(after.changes[0].kind, "deleted");
    assert!(
        !serde_json::to_string(&f.store.sync(None, 0, 200).await.unwrap())
            .unwrap()
            .contains("unique-private-deletion-fixture")
    );
    let hash: Option<Vec<u8>> =
        f.db.query_one(
            "SELECT payload_hash FROM wm_request_keys WHERE idempotency_key=$1",
            &[&key],
        )
        .await
        .unwrap()
        .get(0);
    assert!(hash.is_none());
    assert!(matches!(
        f.store.create_task(key, data).await,
        Err(ServiceError::Gone)
    ));
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn concurrent_changes_have_ordered_cursor_and_restore_epoch() {
    let f = Fixture::new().await;
    let other = f.reopen().await;
    for _ in 0..5 {
        let (a, b) = tokio::join!(
            f.store.create_task(Uuid::new_v4(), input()),
            other.create_task(Uuid::new_v4(), input())
        );
        a.unwrap();
        b.unwrap();
    }
    let mut page = f.store.sync(None, 0, 3).await.unwrap();
    let epoch = page.epoch;
    let mut revisions = Vec::new();
    loop {
        revisions.extend(page.changes.iter().map(|c| c.revision));
        if !page.has_more {
            break;
        }
        page = f
            .store
            .sync(Some(epoch), page.next_cursor, 3)
            .await
            .unwrap();
    }
    assert_eq!(revisions, (1..=10).collect::<Vec<_>>());
    assert!(matches!(
        f.store.sync(None, page.next_cursor, 3).await,
        Err(ServiceError::Invalid)
    ));
    let changed = f.store.rotate_sync_epoch().await.unwrap();
    assert_ne!(changed, epoch);
    assert!(matches!(
        f.store.sync(Some(epoch), page.next_cursor, 3).await,
        Err(ServiceError::EpochMismatch)
    ));
    assert_eq!(f.store.sync(None, 0, 200).await.unwrap().epoch, changed);
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL"]
async fn missed_daily_occurrences_coalesce_and_keep_iana_time() {
    let f = Fixture::new().await;
    let mut data = input();
    data.timezone = "America/New_York".into();
    data.trigger = Trigger::Daily {
        hour: 9,
        minute: 15,
    };
    let task = f.store.create_task(Uuid::new_v4(), data).await.unwrap();
    let past = f.now().await - 7 * 86400;
    f.db.execute(
        "UPDATE wm_tasks SET next_occurrence_at=$2 WHERE id=$1",
        &[&task.id, &past],
    )
    .await
    .unwrap();
    assert_eq!(f.store.dispatch_due().await.unwrap(), 1);
    assert_eq!(f.store.dispatch_due().await.unwrap(), 0);
    let updated = f.store.task(task.id).await.unwrap();
    assert!(updated.next_occurrence_at.unwrap() > f.now().await);
    assert_eq!(updated.timezone, "America/New_York");
    let lease = f.store.claim_due(30).await.unwrap().unwrap();
    f.store.complete_reminder(&lease).await.unwrap();
    assert_eq!(f.store.task(task.id).await.unwrap().state, "scheduled");
    assert_eq!(f.count("wm_results").await, 1);
}
