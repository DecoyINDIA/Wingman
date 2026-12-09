use crate::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{net::IpAddr, time::Duration};
use tokio::sync::{Mutex, MutexGuard};
use tokio_postgres::{Client, Config, IsolationLevel, NoTls, Row, Transaction, config::Host};
use uuid::Uuid;
use wingman_core::schedule::Trigger;

const MIGRATION: &str = include_str!("../migrations/001.sql");
const SCHEMA_VERSION: i32 = 1;
const TASK_LIMIT: i64 = 1_000;
const RUN_LIMIT: i64 = 100_000;

/// One connection per process, with short serialized transactions. Separate
/// API/worker processes use PostgreSQL locks and fencing for shared ownership.
/// Configuration contains a database password and intentionally has no Debug.
pub struct Store {
    config: Config,
    schema: String,
    client: Mutex<Option<Client>>,
}

struct Meta {
    now: i64,
    stopped: bool,
}

impl Store {
    pub async fn connect(database_url: &str) -> Result<Self> {
        Self::connect_in_schema(database_url, "public").await
    }

    /// A deployment schema is operator configuration, never an HTTP parameter.
    /// Tests use randomly named schemas in a disposable PostgreSQL instance.
    pub async fn connect_in_schema(database_url: &str, schema: &str) -> Result<Self> {
        if schema.is_empty()
            || schema.len() > 63
            || !schema.as_bytes()[0].is_ascii_lowercase()
            || !schema
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err(ServiceError::Config);
        }
        let mut config: Config = database_url.parse().map_err(|_| ServiceError::Config)?;
        // Never silently downgrade an operator's explicit TLS requirement.
        // The first deployment supports a private network transport only.
        if config.get_ssl_mode() == tokio_postgres::config::SslMode::Require {
            return Err(ServiceError::Config);
        }
        config.connect_timeout(Duration::from_secs(5));
        config.options(format!(
            "-c statement_timeout=5000 -c lock_timeout=3000 -c search_path={schema}"
        ));
        config.application_name("wingman-single-owner");
        config.ssl_mode(tokio_postgres::config::SslMode::Disable);
        let store = Self {
            config,
            schema: schema.to_owned(),
            client: Mutex::new(None),
        };
        drop(store.connection().await?);
        Ok(store)
    }

    pub async fn from_env() -> Result<Self> {
        let url = std::env::var("WINGMAN_DATABASE_URL").map_err(|_| ServiceError::Config)?;
        let schema = std::env::var("WINGMAN_DATABASE_SCHEMA").unwrap_or_else(|_| "public".into());
        Self::connect_in_schema(&url, &schema).await
    }

    async fn connection(&self) -> Result<MutexGuard<'_, Option<Client>>> {
        let mut guard = self.client.lock().await;
        if guard.as_ref().is_none_or(Client::is_closed) {
            let mut config = self.config.clone();
            // This first self-hosted transport deliberately supports only a
            // private/loopback database, not plaintext credentials over public
            // networks. Resolve and pin the private destination before connect.
            if config.get_hosts().len() != 1
                || config.get_ports().len() > 1
                || !config.get_hostaddrs().is_empty()
            {
                return Err(ServiceError::Config);
            }
            match &config.get_hosts()[0] {
                Host::Tcp(host) => {
                    let port = config.get_ports().first().copied().unwrap_or(5432);
                    let addresses: Vec<_> = tokio::net::lookup_host((host.as_str(), port))
                        .await
                        .map_err(|_| ServiceError::Database)?
                        .collect();
                    if addresses.is_empty()
                        || addresses.iter().any(|a| !private_database_ip(a.ip()))
                    {
                        return Err(ServiceError::Config);
                    }
                    config.hostaddr(addresses[0].ip());
                }
                #[cfg(unix)]
                Host::Unix(path) if path.is_absolute() => {}
                // On non-unix hosts `Host::Tcp` is the only variant, so this arm is unreachable there.
                #[cfg_attr(not(unix), allow(unreachable_patterns))]
                _ => return Err(ServiceError::Config),
            }
            let (client, connection) = config.connect(NoTls).await?;
            tokio::spawn(async move {
                if connection.await.is_err() {
                    tracing::warn!(
                        "PostgreSQL connection closed; the next operation will reconnect"
                    );
                }
            });
            *guard = Some(client);
        }
        Ok(guard)
    }

    pub async fn migrate(&self) -> Result<()> {
        let mut guard = self.connection().await?;
        let transaction = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        transaction
            .query_one("SELECT pg_advisory_xact_lock(1464421959)", &[])
            .await?;
        // schema has been restricted to a simple identifier above.
        transaction
            .batch_execute(&format!("CREATE SCHEMA IF NOT EXISTS {}", self.schema))
            .await?;
        let existing: Option<String> = transaction
            .query_one("SELECT to_regclass('wm_schema_migrations')::TEXT", &[])
            .await?
            .get(0);
        let checksum = hex_digest(MIGRATION.as_bytes());
        if existing.is_none() {
            transaction.batch_execute(MIGRATION).await?;
            transaction.execute("INSERT INTO wm_schema_migrations(version,checksum,applied_at) VALUES(1,$1,FLOOR(EXTRACT(EPOCH FROM clock_timestamp()))::BIGINT)", &[&checksum]).await?;
            transaction
                .execute(
                    "INSERT INTO wm_meta(singleton,epoch) VALUES(TRUE,$1)",
                    &[&Uuid::new_v4()],
                )
                .await?;
        } else {
            let versions = transaction
                .query(
                    "SELECT version,checksum FROM wm_schema_migrations ORDER BY version",
                    &[],
                )
                .await?;
            if versions.len() != 1
                || versions[0].get::<_, i32>(0) != SCHEMA_VERSION
                || versions[0].get::<_, String>(1) != checksum
            {
                return Err(ServiceError::Schema);
            }
        }
        transaction.commit().await?;
        Ok(())
    }

    pub async fn status(&self) -> Result<ServiceStatus> {
        let guard = self.connection().await?;
        let client = guard.as_ref().ok_or(ServiceError::Database)?;
        let version = client
            .query("SELECT version,checksum FROM wm_schema_migrations", &[])
            .await?;
        if version.len() != 1
            || version[0].get::<_, i32>(0) != SCHEMA_VERSION
            || version[0].get::<_, String>(1) != hex_digest(MIGRATION.as_bytes())
        {
            return Err(ServiceError::Schema);
        }
        client.query("SELECT t.id,r.id,c.revision,s.run_id FROM wm_tasks t,wm_runs r,wm_changes c,wm_results s WHERE FALSE", &[]).await?;
        let row = client
            .query_one(
                "SELECT epoch,stopped,revision FROM wm_meta WHERE singleton",
                &[],
            )
            .await?;
        Ok(ServiceStatus {
            schema_version: SCHEMA_VERSION,
            epoch: row.get(0),
            stopped: row.get(1),
            revision: row.get(2),
            mode: "single_owner_reminders",
        })
    }

    pub async fn create_task(&self, key: Uuid, input: TaskInput) -> Result<TaskRecord> {
        if key.is_nil() {
            return Err(ServiceError::Invalid);
        }
        let serialized = serde_json::to_vec(&input).map_err(|_| ServiceError::Invalid)?;
        let hash = Sha256::digest(&serialized).to_vec();
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        let meta = lock_meta(&tx).await?;
        if let Some(row) = tx
            .query_opt(
                "SELECT task_id,payload_hash,deleted FROM wm_request_keys WHERE idempotency_key=$1",
                &[&key],
            )
            .await?
        {
            if row.get::<_, bool>(2) {
                return Err(ServiceError::Gone);
            }
            if row.get::<_, Option<Vec<u8>>>(1).as_ref() != Some(&hash) {
                return Err(ServiceError::Conflict);
            }
            let task = task_query(&tx, row.get(0)).await?;
            tx.commit().await?;
            return Ok(task);
        }
        let next = input.validate(meta.now)?;
        let count: i64 = tx
            .query_one("SELECT COUNT(*) FROM wm_tasks", &[])
            .await?
            .get(0);
        if count >= TASK_LIMIT {
            return Err(ServiceError::Limit);
        }
        let id = Uuid::new_v4();
        let trigger = serde_json::to_value(&input.trigger).map_err(|_| ServiceError::Invalid)?;
        tx.execute("INSERT INTO wm_request_keys(idempotency_key,payload_hash,task_id,created_at) VALUES($1,$2,$3,$4)", &[&key,&hash,&id,&meta.now]).await?;
        tx.execute("INSERT INTO wm_tasks(id,idempotency_key,title,body,timezone,trigger,state,next_occurrence_at,created_at,updated_at) VALUES($1,$2,$3,$4,$5,$6,'scheduled',$7,$8,$8)", &[&id,&key,&input.title,&input.body,&input.timezone,&trigger,&next,&meta.now]).await?;
        let task = task_query(&tx, id).await?;
        task_change(&tx, &task, meta.now).await?;
        tx.commit().await?;
        Ok(task)
    }

    pub async fn task(&self, id: Uuid) -> Result<TaskRecord> {
        let guard = self.connection().await?;
        let row = guard
            .as_ref()
            .ok_or(ServiceError::Database)?
            .query_opt("SELECT * FROM wm_tasks WHERE id=$1", &[&id])
            .await?
            .ok_or(ServiceError::NotFound)?;
        task_from(&row)
    }

    pub async fn tasks(&self, after: Option<Uuid>, limit: u16) -> Result<TaskPage> {
        if !(1..=200).contains(&limit) {
            return Err(ServiceError::Invalid);
        }
        let guard = self.connection().await?;
        let rows = guard
            .as_ref()
            .ok_or(ServiceError::Database)?
            .query(
                "SELECT * FROM wm_tasks WHERE ($1::UUID IS NULL OR id>$1) ORDER BY id LIMIT $2",
                &[&after, &(i64::from(limit) + 1)],
            )
            .await?;
        let has_more = rows.len() > usize::from(limit);
        let tasks: Vec<_> = rows
            .iter()
            .take(usize::from(limit))
            .map(task_from)
            .collect::<Result<_>>()?;
        let next_after = if has_more {
            tasks.last().map(|t| t.id)
        } else {
            None
        };
        Ok(TaskPage { tasks, next_after })
    }

    pub async fn update_task(
        &self,
        id: Uuid,
        version: i64,
        input: TaskInput,
    ) -> Result<TaskRecord> {
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        let meta = lock_meta(&tx).await?;
        let current = require_version(&tx, id, version).await?;
        if !matches!(current.state.as_str(), "scheduled" | "paused") {
            return Err(ServiceError::Conflict);
        }
        let next = input.validate(meta.now)?;
        let trigger = serde_json::to_value(&input.trigger).map_err(|_| ServiceError::Invalid)?;
        fence_runs(&tx, id, "cancelled", "task_changed", meta.now).await?;
        tx.execute("UPDATE wm_tasks SET version=version+1,title=$2,body=$3,timezone=$4,trigger=$5,next_occurrence_at=$6,updated_at=$7 WHERE id=$1", &[&id,&input.title,&input.body,&input.timezone,&trigger,&next,&meta.now]).await?;
        let task = task_query(&tx, id).await?;
        task_change(&tx, &task, meta.now).await?;
        tx.commit().await?;
        Ok(task)
    }

    pub async fn control_task(
        &self,
        id: Uuid,
        version: i64,
        control: TaskControl,
    ) -> Result<TaskRecord> {
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        let meta = lock_meta(&tx).await?;
        let task = require_version(&tx, id, version).await?;
        let (state, next) = match control {
            TaskControl::Pause if task.state == "scheduled" => ("paused", task.next_occurrence_at),
            TaskControl::Resume if task.state == "paused" => ("scheduled", task.next_occurrence_at),
            TaskControl::Cancel if !matches!(task.state.as_str(), "completed" | "cancelled") => {
                ("cancelled", None)
            }
            _ => return Err(ServiceError::Conflict),
        };
        tx.execute("UPDATE wm_tasks SET state=$2,version=version+1,next_occurrence_at=$3,updated_at=$4 WHERE id=$1", &[&id,&state,&next,&meta.now]).await?;
        match control {
            TaskControl::Pause => {
                let rows = tx.query("UPDATE wm_runs SET state='paused',attempts=CASE WHEN state='running' THEN GREATEST(attempts-1,0) ELSE attempts END,task_version=$2,lease_generation=lease_generation+1,lease_token=NULL,lease_until=NULL,failure_code='user_paused' WHERE task_id=$1 AND state IN ('pending','running','retrying') RETURNING *", &[&id,&(version+1)]).await?;
                for row in rows {
                    run_change(&tx, &run_from(&row), meta.now).await?;
                }
            }
            TaskControl::Resume => {
                let rows = tx.query("UPDATE wm_runs SET state='pending',task_version=$2,available_at=$3,failure_code=NULL WHERE task_id=$1 AND state='paused' RETURNING *", &[&id,&(version+1),&meta.now]).await?;
                for row in rows {
                    run_change(&tx, &run_from(&row), meta.now).await?;
                }
            }
            TaskControl::Cancel => {
                fence_runs(&tx, id, "cancelled", "user_cancelled", meta.now).await?;
            }
        }
        let task = task_query(&tx, id).await?;
        task_change(&tx, &task, meta.now).await?;
        tx.commit().await?;
        Ok(task)
    }

    pub async fn delete_task(&self, id: Uuid, version: i64) -> Result<()> {
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        let meta = lock_meta(&tx).await?;
        require_version(&tx, id, version).await?;
        // Delete all service-controlled content copies, retaining only a
        // content-free tombstone and request ID to prevent resurrection.
        tx.execute("DELETE FROM wm_changes WHERE task_id=$1", &[&id])
            .await?;
        tx.execute("DELETE FROM wm_tasks WHERE id=$1", &[&id])
            .await?;
        tx.execute(
            "UPDATE wm_request_keys SET deleted=TRUE,payload_hash=NULL WHERE task_id=$1",
            &[&id],
        )
        .await?;
        change(&tx, Some(id), "deleted", json!({"id":id}), meta.now).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn runs(&self, task_id: Uuid, limit: u16) -> Result<Vec<RunRecord>> {
        if !(1..=200).contains(&limit) {
            return Err(ServiceError::Invalid);
        }
        let guard = self.connection().await?;
        let client = guard.as_ref().ok_or(ServiceError::Database)?;
        if client
            .query_opt("SELECT id FROM wm_tasks WHERE id=$1", &[&task_id])
            .await?
            .is_none()
        {
            return Err(ServiceError::NotFound);
        }
        let rows = client
            .query(
                "SELECT * FROM wm_runs WHERE task_id=$1 ORDER BY occurrence_at DESC,id LIMIT $2",
                &[&task_id, &i64::from(limit)],
            )
            .await?;
        Ok(rows.iter().map(run_from).collect())
    }

    pub async fn sync(&self, epoch: Option<Uuid>, after: i64, limit: u16) -> Result<SyncPage> {
        if after < 0 || !(1..=200).contains(&limit) || (after > 0 && epoch.is_none()) {
            return Err(ServiceError::Invalid);
        }
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .build_transaction()
            .isolation_level(IsolationLevel::RepeatableRead)
            .read_only(true)
            .start()
            .await?;
        let row = tx
            .query_one("SELECT epoch,revision FROM wm_meta WHERE singleton", &[])
            .await?;
        let current_epoch: Uuid = row.get(0);
        let watermark: i64 = row.get(1);
        if epoch.is_some_and(|e| e != current_epoch) {
            return Err(ServiceError::EpochMismatch);
        }
        if after > watermark {
            return Err(ServiceError::Invalid);
        }
        let rows = tx.query("SELECT * FROM wm_changes WHERE revision>$1 AND revision<=$2 ORDER BY revision LIMIT $3", &[&after,&watermark,&(i64::from(limit)+1)]).await?;
        let has_more = rows.len() > usize::from(limit);
        let changes: Vec<_> = rows
            .iter()
            .take(usize::from(limit))
            .map(|r| Change {
                revision: r.get("revision"),
                task_id: r.get("task_id"),
                kind: r.get("kind"),
                data: r.get("data"),
                changed_at: r.get("changed_at"),
            })
            .collect();
        let next_cursor = if has_more {
            changes.last().map_or(after, |c| c.revision)
        } else {
            watermark
        };
        tx.commit().await?;
        Ok(SyncPage {
            epoch: current_epoch,
            next_cursor,
            has_more,
            changes,
        })
    }

    /// Materializes at most 100 due occurrences. Missed daily runs coalesce into
    /// one catch-up result; the next run advances to the next future wall time.
    pub async fn dispatch_due(&self) -> Result<usize> {
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        let meta = lock_meta(&tx).await?;
        if meta.stopped {
            tx.commit().await?;
            return Ok(0);
        }
        let rows = tx.query("SELECT * FROM wm_tasks WHERE state='scheduled' AND next_occurrence_at<=$1 ORDER BY next_occurrence_at,id LIMIT 100 FOR UPDATE SKIP LOCKED", &[&meta.now]).await?;
        let count: i64 = tx
            .query_one("SELECT COUNT(*) FROM wm_runs", &[])
            .await?
            .get(0);
        if count.saturating_add(rows.len() as i64) > RUN_LIMIT {
            return Err(ServiceError::Limit);
        }
        let mut dispatched = 0;
        for row in rows {
            let task = task_from(&row)?;
            let occurrence = task.next_occurrence_at.ok_or(ServiceError::Schema)?;
            let id = Uuid::new_v4();
            let payload = json!({"title":task.title,"body":task.body});
            let inserted = tx.execute("INSERT INTO wm_runs(id,task_id,task_version,occurrence_at,state,payload,available_at,created_at) VALUES($1,$2,$3,$4,'pending',$5,$6,$6) ON CONFLICT(task_id,occurrence_at) DO NOTHING", &[&id,&task.id,&task.version,&occurrence,&payload,&meta.now]).await?;
            let next = task
                .trigger
                .next_after(meta.now, &task.timezone)
                .map_err(|_| ServiceError::Schema)?;
            tx.execute(
                "UPDATE wm_tasks SET next_occurrence_at=$2,updated_at=$3 WHERE id=$1",
                &[&task.id, &next, &meta.now],
            )
            .await?;
            let updated = task_query(&tx, task.id).await?;
            task_change(&tx, &updated, meta.now).await?;
            if inserted > 0 {
                dispatched += 1;
                let run = tx
                    .query_one("SELECT * FROM wm_runs WHERE id=$1", &[&id])
                    .await?;
                run_change(&tx, &run_from(&run), meta.now).await?;
            }
        }
        tx.commit().await?;
        Ok(dispatched)
    }

    pub async fn claim_due(&self, lease_seconds: i64) -> Result<Option<Lease>> {
        if !(5..=300).contains(&lease_seconds) {
            return Err(ServiceError::Invalid);
        }
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        let meta = lock_meta(&tx).await?;
        if meta.stopped {
            tx.commit().await?;
            return Ok(None);
        }
        let expired = tx.query("UPDATE wm_runs SET state=CASE WHEN attempts>=3 THEN 'failed' ELSE 'retrying' END,available_at=$1+CASE attempts WHEN 1 THEN 2 WHEN 2 THEN 4 ELSE 8 END,lease_generation=lease_generation+1,lease_token=NULL,lease_until=NULL,failure_code='lease_expired',finished_at=CASE WHEN attempts>=3 THEN $1 ELSE NULL END WHERE state='running' AND lease_until<=$1 RETURNING *", &[&meta.now]).await?;
        for row in expired {
            let run = run_from(&row);
            run_change(&tx, &run, meta.now).await?;
            if run.state == "failed" {
                tx.execute("UPDATE wm_tasks SET state='failed',updated_at=$2 WHERE id=$1 AND next_occurrence_at IS NULL AND state='scheduled'", &[&run.task_id,&meta.now]).await?;
                let task = task_query(&tx, run.task_id).await?;
                task_change(&tx, &task, meta.now).await?;
            }
        }
        let row = tx.query_opt("SELECT r.* FROM wm_runs r JOIN wm_tasks t ON t.id=r.task_id WHERE r.state IN ('pending','retrying') AND r.attempts<3 AND r.available_at<=$1 AND t.state='scheduled' AND t.version=r.task_version ORDER BY r.available_at,r.id LIMIT 1 FOR UPDATE OF r SKIP LOCKED", &[&meta.now]).await?;
        let Some(row) = row else {
            tx.commit().await?;
            return Ok(None);
        };
        let id: Uuid = row.get("id");
        let token = Uuid::new_v4();
        let expires_at = meta.now + lease_seconds;
        let claimed = tx.query_one("UPDATE wm_runs SET state='running',attempts=attempts+1,lease_generation=lease_generation+1,lease_token=$2,lease_until=$3,failure_code=NULL WHERE id=$1 RETURNING *", &[&id,&token,&expires_at]).await?;
        let run = run_from(&claimed);
        run_change(&tx, &run, meta.now).await?;
        let lease = Lease {
            run_id: id,
            task_id: run.task_id,
            task_version: run.task_version,
            generation: run.lease_generation,
            token,
            occurrence_at: run.occurrence_at,
            expires_at,
        };
        tx.commit().await?;
        Ok(Some(lease))
    }

    /// A reminder's only effect is this transactionally persisted result. The
    /// receipt and state commit atomically. No external notification is claimed.
    pub async fn complete_reminder(&self, lease: &Lease) -> Result<Completion> {
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        let meta = lock_meta(&tx).await?;
        let row = tx.query_opt("SELECT r.*,t.version AS current_task_version,t.state AS task_state FROM wm_runs r JOIN wm_tasks t ON t.id=r.task_id WHERE r.id=$1 FOR UPDATE OF r,t", &[&lease.run_id]).await?.ok_or(ServiceError::NotFound)?;
        if row.get::<_, String>("state") == "completed" {
            tx.commit().await?;
            return Ok(Completion::AlreadyCompleted);
        }
        if meta.stopped {
            return Err(ServiceError::Stopped);
        }
        if row.get::<_, String>("state") != "running"
            || row.get::<_, String>("task_state") != "scheduled"
            || row.get::<_, Uuid>("task_id") != lease.task_id
            || row.get::<_, i64>("task_version") != lease.task_version
            || row.get::<_, i64>("current_task_version") != lease.task_version
            || row.get::<_, i64>("lease_generation") != lease.generation
            || row.get::<_, Option<Uuid>>("lease_token") != Some(lease.token)
            || !row
                .get::<_, Option<i64>>("lease_until")
                .is_some_and(|until| until > meta.now)
        {
            return Err(ServiceError::Conflict);
        }
        let payload: Value = row.get("payload");
        let title = payload
            .get("title")
            .and_then(Value::as_str)
            .ok_or(ServiceError::Schema)?;
        let body = payload
            .get("body")
            .and_then(Value::as_str)
            .ok_or(ServiceError::Schema)?;
        let output = json!({"kind":"reminder","title":title,"text":body});
        let occurrence_at: i64 = row.get("occurrence_at");
        tx.execute("INSERT INTO wm_results(run_id,task_id,occurrence_at,completed_at,output) VALUES($1,$2,$3,$4,$5)", &[&lease.run_id,&lease.task_id,&occurrence_at,&meta.now,&output]).await?;
        tx.execute("UPDATE wm_runs SET state='completed',lease_token=NULL,lease_until=NULL,finished_at=$2 WHERE id=$1", &[&lease.run_id,&meta.now]).await?;
        change(&tx,Some(lease.task_id),"result",json!({"run_id":lease.run_id,"task_id":lease.task_id,"occurrence_at":occurrence_at,"completed_at":meta.now,"output":output}),meta.now).await?;
        let run = tx
            .query_one("SELECT * FROM wm_runs WHERE id=$1", &[&lease.run_id])
            .await?;
        run_change(&tx, &run_from(&run), meta.now).await?;
        tx.execute("UPDATE wm_tasks SET state='completed',updated_at=$2 WHERE id=$1 AND next_occurrence_at IS NULL AND state='scheduled'", &[&lease.task_id,&meta.now]).await?;
        let task = task_query(&tx, lease.task_id).await?;
        task_change(&tx, &task, meta.now).await?;
        tx.commit().await?;
        Ok(Completion::Created)
    }

    pub async fn set_stopped(&self, stopped: bool) -> Result<()> {
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        let meta = lock_meta(&tx).await?;
        tx.execute("UPDATE wm_meta SET stopped=$1 WHERE singleton", &[&stopped])
            .await?;
        if stopped {
            let rows = tx.query("UPDATE wm_runs SET state='pending',attempts=GREATEST(attempts-1,0),available_at=$1,lease_generation=lease_generation+1,lease_token=NULL,lease_until=NULL,failure_code='emergency_stop' WHERE state='running' RETURNING *", &[&meta.now]).await?;
            for row in rows {
                run_change(&tx, &run_from(&row), meta.now).await?;
            }
        }
        change(&tx, None, "control", json!({"stopped":stopped}), meta.now).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Operator recovery control; clients with the old epoch must restart sync.
    /// This does not itself erase content restored from an old backup.
    pub async fn rotate_sync_epoch(&self) -> Result<Uuid> {
        let mut guard = self.connection().await?;
        let tx = guard
            .as_mut()
            .ok_or(ServiceError::Database)?
            .transaction()
            .await?;
        let meta = lock_meta(&tx).await?;
        let epoch = Uuid::new_v4();
        tx.execute("UPDATE wm_meta SET epoch=$1 WHERE singleton", &[&epoch])
            .await?;
        change(
            &tx,
            None,
            "control",
            json!({"resync_required":true}),
            meta.now,
        )
        .await?;
        tx.commit().await?;
        Ok(epoch)
    }
}

async fn lock_meta(tx: &Transaction<'_>) -> Result<Meta> {
    let row = tx
        .query_one(
            "SELECT stopped FROM wm_meta WHERE singleton FOR UPDATE",
            &[],
        )
        .await?;
    // Read the clock after acquiring the serialized write lock. A timestamp
    // evaluated before a lock wait could accept an already-expired lease.
    let now = tx
        .query_one(
            "SELECT FLOOR(EXTRACT(EPOCH FROM clock_timestamp()))::BIGINT",
            &[],
        )
        .await?
        .get(0);
    Ok(Meta {
        stopped: row.get(0),
        now,
    })
}

async fn task_query(tx: &Transaction<'_>, id: Uuid) -> Result<TaskRecord> {
    let row = tx
        .query_opt("SELECT * FROM wm_tasks WHERE id=$1", &[&id])
        .await?
        .ok_or(ServiceError::NotFound)?;
    task_from(&row)
}

async fn require_version(tx: &Transaction<'_>, id: Uuid, version: i64) -> Result<TaskRecord> {
    let task = task_query(tx, id).await?;
    if version < 1 || task.version != version || version == i64::MAX {
        return Err(ServiceError::Conflict);
    }
    Ok(task)
}

fn task_from(row: &Row) -> Result<TaskRecord> {
    let trigger: Value = row.get("trigger");
    let trigger: Trigger = serde_json::from_value(trigger).map_err(|_| ServiceError::Schema)?;
    Ok(TaskRecord {
        id: row.get("id"),
        version: row.get("version"),
        title: row.get("title"),
        body: row.get("body"),
        timezone: row.get("timezone"),
        trigger,
        execution_authority: row.get("execution_authority"),
        state: row.get("state"),
        next_occurrence_at: row.get("next_occurrence_at"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    })
}

fn run_from(row: &Row) -> RunRecord {
    RunRecord {
        id: row.get("id"),
        task_id: row.get("task_id"),
        task_version: row.get("task_version"),
        occurrence_at: row.get("occurrence_at"),
        state: row.get("state"),
        attempts: row.get("attempts"),
        lease_generation: row.get("lease_generation"),
        lease_until: row.get("lease_until"),
        failure_code: row.get("failure_code"),
        finished_at: row.get("finished_at"),
    }
}

async fn change(
    tx: &Transaction<'_>,
    task_id: Option<Uuid>,
    kind: &str,
    data: Value,
    now: i64,
) -> Result<()> {
    let revision: i64 = tx
        .query_one(
            "UPDATE wm_meta SET revision=revision+1 WHERE singleton RETURNING revision",
            &[],
        )
        .await?
        .get(0);
    tx.execute(
        "INSERT INTO wm_changes(revision,task_id,kind,data,changed_at) VALUES($1,$2,$3,$4,$5)",
        &[&revision, &task_id, &kind, &data, &now],
    )
    .await?;
    Ok(())
}

async fn task_change(tx: &Transaction<'_>, task: &TaskRecord, now: i64) -> Result<()> {
    change(
        tx,
        Some(task.id),
        "task",
        serde_json::to_value(task).map_err(|_| ServiceError::Schema)?,
        now,
    )
    .await
}

async fn run_change(tx: &Transaction<'_>, run: &RunRecord, now: i64) -> Result<()> {
    change(
        tx,
        Some(run.task_id),
        "run",
        serde_json::to_value(run).map_err(|_| ServiceError::Schema)?,
        now,
    )
    .await
}

async fn fence_runs(
    tx: &Transaction<'_>,
    task_id: Uuid,
    state: &str,
    reason: &str,
    now: i64,
) -> Result<()> {
    let rows = tx.query("UPDATE wm_runs SET state=$2,lease_generation=lease_generation+1,lease_token=NULL,lease_until=NULL,failure_code=$3,finished_at=$4 WHERE task_id=$1 AND state IN ('pending','running','retrying','paused') RETURNING *", &[&task_id,&state,&reason,&now]).await?;
    for row in rows {
        run_change(tx, &run_from(&row), now).await?;
    }
    Ok(())
}

fn hex_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn private_database_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback(),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_database_transport_rejects_public_metadata_and_transition_addresses() {
        for ip in [
            "8.8.8.8",
            "169.254.169.254",
            "::ffff:127.0.0.1",
            "2002:7f00:1::",
            "2606:4700::1111",
        ] {
            assert!(!private_database_ip(ip.parse().unwrap()));
        }
        assert!(private_database_ip("127.0.0.1".parse().unwrap()));
        assert!(private_database_ip("10.0.0.1".parse().unwrap()));
        assert!(private_database_ip("fd00::1".parse().unwrap()));
    }

    #[tokio::test]
    async fn explicit_database_tls_is_not_silently_downgraded() {
        assert!(matches!(
            Store::connect("postgresql://owner@127.0.0.1/test?sslmode=require").await,
            Err(ServiceError::Config)
        ));
    }
}
