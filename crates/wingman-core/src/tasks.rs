use crate::{
    CoreError, Engine, Result, Settings, brief, now, policy,
    schedule::{TaskProposal, Trigger, day_key, local_day_bounds},
    store::decode,
    text_valid,
};
use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub instructions: String,
    pub timezone: String,
    pub trigger: Trigger,
    pub next_run_at: Option<i64>,
    pub action: String,
    pub execution_authority: String,
    pub interpretation: String,
    pub state: String,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_result: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lease {
    pub run_id: String,
    pub task: Task,
    pub occurrence_at: i64,
    pub token: String,
    pub expires_at: i64,
    pub attempt: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NotificationCandidate {
    pub id: String,
    pub task_id: String,
    pub title: String,
    pub body: String,
    pub eligible: bool,
    pub reason: String,
}

impl Engine {
    pub fn save_task(&mut self, proposal: TaskProposal) -> Result<Task> {
        text_valid(&proposal.title, 256, "Task title")?;
        text_valid(&proposal.instructions, 4096, "Task instructions")?;
        if !matches!(proposal.action.as_str(), "reminder" | "brief")
            || proposal.execution_authority != "device"
        {
            return Err(CoreError::Denied(
                "Only device reminders and daily briefs can be scheduled in this build".into(),
            ));
        }
        let at = now();
        let next = proposal
            .trigger
            .next_after(at, &proposal.timezone)?
            .ok_or_else(|| {
                CoreError::Invalid("The proposed time has passed. Create a new proposal.".into())
            })?;
        if next != proposal.next_run_at {
            return Err(CoreError::Conflict);
        }
        let t = Task {
            id: Uuid::new_v4().to_string(),
            title: proposal.title,
            instructions: proposal.instructions,
            timezone: proposal.timezone,
            trigger: proposal.trigger,
            next_run_at: Some(next),
            action: proposal.action,
            execution_authority: proposal.execution_authority,
            interpretation: proposal.interpretation,
            state: "scheduled".into(),
            version: 1,
            created_at: at,
            updated_at: at,
            last_result: None,
        };
        self.conn.execute("INSERT INTO tasks(id,state,next_run_at,body,version,authority) VALUES(?1,?2,?3,?4,?5,?6)",params![t.id,t.state,t.next_run_at,serde_json::to_string(&t)?,t.version,t.execution_authority])?;
        let summary = if t.action == "brief" {
            "A local daily brief was scheduled; delivery is subject to Android background limits"
        } else {
            "A local reminder was scheduled; delivery is subject to Android background limits"
        };
        self.activity("task_scheduled", summary, Some(&t.id))?;
        Ok(t)
    }

    pub fn tasks(&self) -> Result<Vec<Task>> {
        let mut s=self.conn.prepare("SELECT body FROM tasks ORDER BY CASE WHEN next_run_at IS NULL THEN 1 ELSE 0 END,next_run_at,id LIMIT 1000")?;
        s.query_map([], |r| r.get::<_, String>(0))?
            .map(|r| decode(r?))
            .collect()
    }

    pub fn task(&self, id: &str) -> Result<Task> {
        let value: Option<String> = self
            .conn
            .query_row("SELECT body FROM tasks WHERE id=?1", [id], |r| r.get(0))
            .optional()?;
        decode(value.ok_or(CoreError::NotFound)?)
    }

    pub fn set_task_state(&mut self, id: &str, state: &str) -> Result<Task> {
        let target = match state {
            "paused" | "pause" => "paused",
            "cancelled" | "cancel" => "cancelled",
            "scheduled" | "resume" => "scheduled",
            _ => return Err(CoreError::Invalid("Choose pause, resume, or cancel".into())),
        };
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let body: Option<String> = tx
            .query_row("SELECT body FROM tasks WHERE id=?1", [id], |r| r.get(0))
            .optional()?;
        let mut task: Task = decode(body.ok_or(CoreError::NotFound)?)?;
        if matches!(task.state.as_str(), "completed" | "cancelled" | "failed") {
            return Err(CoreError::Conflict);
        }
        if target == "scheduled" {
            if task.state != "paused" {
                return Err(CoreError::Conflict);
            }
            task.next_run_at = match task.trigger {
                Trigger::Once { at } => Some(at.max(now() + 1)),
                _ => task.trigger.next_after(now(), &task.timezone)?,
            };
            if task.next_run_at.is_none() {
                return Err(CoreError::Conflict);
            }
        }
        if target == "cancelled" {
            task.next_run_at = None;
        }
        task.state = target.into();
        task.version += 1;
        task.updated_at = now();
        tx.execute(
            "UPDATE tasks SET state=?1,next_run_at=?2,version=?3,body=?4 WHERE id=?5",
            params![
                task.state,
                task.next_run_at,
                task.version,
                serde_json::to_string(&task)?,
                id
            ],
        )?;
        // A pause/cancel fences any worker that still holds an old token.
        tx.execute("UPDATE task_runs SET state='cancelled',lease_token=?1 WHERE task_id=?2 AND state='running'",params![Uuid::new_v4().to_string(),id])?;
        tx.commit()?;
        self.activity(
            "task_state_changed",
            &format!("Task is now {target}"),
            Some(id),
        )?;
        Ok(task)
    }

    pub fn claim_due(&mut self, at: i64) -> Result<Option<Lease>> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let stopped: i64 = tx.query_row(
            "SELECT value FROM metadata WHERE key='stop_epoch'",
            [],
            |r| r.get(0),
        )?;
        if stopped != 0 {
            return Ok(None);
        }
        let found:Option<String>=tx.query_row("SELECT body FROM tasks t WHERE authority='device' AND next_run_at<=?1 AND (state IN ('scheduled','retrying') OR (state='running' AND EXISTS(SELECT 1 FROM task_runs r WHERE r.task_id=t.id AND r.state='running' AND r.lease_expires_at<=?1))) ORDER BY next_run_at,id LIMIT 1",[at],|r|r.get(0)).optional()?;
        let Some(body) = found else { return Ok(None) };
        let mut task: Task = decode(body)?;
        let occurrence = task.next_run_at.ok_or(CoreError::Conflict)?;
        let prior: Option<(String, u32, String)> = tx
            .query_row(
                "SELECT id,attempts,state FROM task_runs WHERE task_id=?1 AND occurrence_at=?2",
                params![task.id, occurrence],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        if prior
            .as_ref()
            .is_some_and(|(_, attempts, state)| *attempts >= 3 || state == "completed")
        {
            task.state = "failed".into();
            task.last_result =
                Some("Retry budget exhausted or inconsistent occurrence. Review required.".into());
            task.version += 1;
            task.updated_at = at;
            tx.execute(
                "UPDATE tasks SET state='failed',body=?1,version=?2 WHERE id=?3",
                params![serde_json::to_string(&task)?, task.version, task.id],
            )?;
            tx.commit()?;
            return Ok(None);
        }
        let run_id = prior
            .as_ref()
            .map(|(id, _, _)| id.clone())
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let attempt = prior.as_ref().map_or(1, |(_, attempts, _)| attempts + 1);
        let token = Uuid::new_v4().to_string();
        let expires = at.checked_add(60).ok_or(CoreError::Limit)?;
        tx.execute("INSERT INTO task_runs(id,task_id,occurrence_at,state,lease_token,lease_expires_at,attempts) VALUES(?1,?2,?3,'running',?4,?5,?6) ON CONFLICT(task_id,occurrence_at) DO UPDATE SET state='running',lease_token=excluded.lease_token,lease_expires_at=excluded.lease_expires_at,attempts=excluded.attempts",params![run_id,task.id,occurrence,token,expires,attempt])?;
        task.state = "running".into();
        task.version += 1;
        task.updated_at = at;
        tx.execute(
            "UPDATE tasks SET state='running',body=?1,version=?2 WHERE id=?3",
            params![serde_json::to_string(&task)?, task.version, task.id],
        )?;
        tx.commit()?;
        Ok(Some(Lease {
            run_id,
            task,
            occurrence_at: occurrence,
            token,
            expires_at: expires,
            attempt,
        }))
    }

    pub fn finish_reminder(&mut self, lease: &Lease, at: i64) -> Result<NotificationCandidate> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut task = load_active_lease_task(&tx, lease, at, "reminder")?;
        let settings = load_settings_tx(&tx)?;
        let day = day_key(at, &settings.timezone)?;
        let count: u32 = tx.query_row(
            "SELECT COUNT(*) FROM notifications WHERE day_key=?1 AND eligible=1",
            [&day],
            |r| r.get(0),
        )?;
        let duplicate: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM notifications WHERE id=?1)",
            [&lease.run_id],
            |r| r.get(0),
        )?;
        let reason = policy::notification_reason(&settings, at, count, duplicate)?;
        let candidate = NotificationCandidate {
            id: lease.run_id.clone(),
            task_id: task.id.clone(),
            title: "A reminder from Wingman".into(),
            body: task.title.clone(),
            eligible: reason == "eligible",
            reason: reason.into(),
        };
        task.last_result = Some(task.title.clone());
        advance_and_persist_task(&tx, &mut task, at, at.max(lease.occurrence_at))?;
        tx.execute(
            "UPDATE task_runs SET state='completed',result=?1,completed_at=?2 WHERE id=?3 AND lease_token=?4",
            params![
                serde_json::to_string(&candidate)?,
                at,
                lease.run_id,
                lease.token
            ],
        )?;
        tx.execute(
            "INSERT INTO notifications(id,task_id,day_key,eligible,reason,created_at) VALUES(?1,?2,?3,?4,?5,?6)",
            params![candidate.id, task.id, day, candidate.eligible, reason, at],
        )?;
        tx.execute(
            "INSERT INTO activity(id,kind,summary,created_at,entity_id) VALUES(?1,'reminder_completed',?2,?3,?4)",
            params![
                Uuid::new_v4().to_string(),
                format!("Reminder ready; notification policy: {reason}"),
                at,
                task.id
            ],
        )?;
        tx.commit()?;
        Ok(candidate)
    }

    pub fn finish_brief(
        &mut self,
        lease: &Lease,
        at: i64,
    ) -> Result<Option<NotificationCandidate>> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut task = load_active_lease_task(&tx, lease, at, "brief")?;
        let settings = load_settings_tx(&tx)?;
        let day = day_key(at, &settings.timezone)?;
        if !settings.brief_enabled {
            task.state = "cancelled".into();
            task.next_run_at = None;
            task.version += 1;
            task.updated_at = at;
            tx.execute(
                "UPDATE tasks SET state='cancelled',next_run_at=NULL,body=?1,version=?2 WHERE id=?3",
                params![serde_json::to_string(&task)?, task.version, task.id],
            )?;
            record_brief_skip_tx(
                &tx,
                &task.id,
                lease,
                &day,
                at,
                "disabled",
                "Daily brief skipped; daily brief is disabled in settings",
            )?;
            tx.commit()?;
            return Ok(None);
        }

        let duplicate_id: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM notifications WHERE id=?1)",
            [&lease.run_id],
            |r| r.get(0),
        )?;
        let already_brief_today =
            duplicate_id || brief::has_brief_for_day_conn(&tx, &day, Some(&lease.run_id))?;

        if already_brief_today {
            advance_and_persist_task(&tx, &mut task, at, at.max(lease.occurrence_at))?;
            record_brief_skip_tx(
                &tx,
                &task.id,
                lease,
                &day,
                at,
                "duplicate",
                "Daily brief skipped; already recorded for this local day",
            )?;
            tx.commit()?;
            return Ok(None);
        }

        let Some(composed) = brief::compose_from_conn(&tx, &settings, at, Some(&lease.run_id))?
        else {
            advance_and_persist_task(&tx, &mut task, at, at.max(lease.occurrence_at))?;
            record_brief_skip_tx(
                &tx,
                &task.id,
                lease,
                &day,
                at,
                "nothing_due",
                "Daily brief skipped; nothing due or to report",
            )?;
            tx.commit()?;
            return Ok(None);
        };

        let count: u32 = tx.query_row(
            "SELECT COUNT(*) FROM notifications WHERE day_key=?1 AND eligible=1",
            [&day],
            |r| r.get(0),
        )?;
        let reason = policy::notification_reason(&settings, at, count, false)?;
        let candidate = NotificationCandidate {
            id: lease.run_id.clone(),
            task_id: task.id.clone(),
            title: composed.title,
            body: composed.body.clone(),
            eligible: reason == "eligible",
            reason: reason.into(),
        };
        task.last_result = Some(composed.body);
        advance_and_persist_task(&tx, &mut task, at, at.max(lease.occurrence_at))?;
        tx.execute(
            "UPDATE task_runs SET state='completed',result=?1,completed_at=?2 WHERE id=?3 AND lease_token=?4",
            params![
                serde_json::to_string(&candidate)?,
                at,
                lease.run_id,
                lease.token
            ],
        )?;
        tx.execute(
            "INSERT INTO notifications(id,task_id,day_key,eligible,reason,created_at) VALUES(?1,?2,?3,?4,?5,?6)",
            params![candidate.id, task.id, day, candidate.eligible, reason, at],
        )?;
        tx.execute(
            "INSERT INTO activity(id,kind,summary,created_at,entity_id) VALUES(?1,'brief_completed',?2,?3,?4)",
            params![
                Uuid::new_v4().to_string(),
                format!("Daily brief ready; notification policy: {reason}"),
                at,
                task.id
            ],
        )?;
        tx.commit()?;
        Ok(Some(candidate))
    }

    pub fn run_due(&mut self, at: i64) -> Result<Vec<NotificationCandidate>> {
        for _ in 0..20 {
            let Some(lease) = self.claim_due(at)? else {
                break;
            };
            match lease.task.action.as_str() {
                "reminder" => {
                    self.finish_reminder(&lease, at)?;
                }
                "brief" => {
                    self.finish_brief(&lease, at)?;
                }
                _ => {
                    return Err(CoreError::Denied(
                        "Lease does not match its trusted task".into(),
                    ));
                }
            }
        }
        self.pending_notifications_at(at)
    }

    pub fn pending_notifications(&self) -> Result<Vec<NotificationCandidate>> {
        self.pending_notifications_at(now())
    }

    pub fn pending_notifications_at(&self, at: i64) -> Result<Vec<NotificationCandidate>> {
        let tx = self.conn.unchecked_transaction()?;
        let settings = self.settings()?;
        let stopped: i64 = tx.query_row(
            "SELECT value FROM metadata WHERE key='stop_epoch'",
            [],
            |r| r.get(0),
        )?;
        let (start, end) = local_day_bounds(at, &settings.timezone)?;
        // Eligibility at creation is not a delivery-day quota. Old outbox items,
        // a changed time zone, or a reduced limit must share today's actual allowance.
        let delivered: u32 = tx.query_row(
            "SELECT COUNT(*) FROM notifications WHERE delivery_outcome='posted' AND acknowledged_at>=?1 AND acknowledged_at<?2",
            params![start, end], |r| r.get(0))?;
        if stopped != 0
            || policy::notification_reason(&settings, at, delivered, false)? != "eligible"
        {
            return Ok(Vec::new());
        }
        let remaining = settings.daily_notification_limit.saturating_sub(delivered);
        let result = {
            let mut statement = tx.prepare("SELECT r.result FROM notifications n JOIN task_runs r ON r.id=n.id WHERE n.eligible=1 AND n.acknowledged_at IS NULL ORDER BY n.created_at,n.id LIMIT ?1")?;
            statement
                .query_map([remaining], |r| r.get::<_, String>(0))?
                .map(|r| decode(r?))
                .collect::<Result<Vec<_>>>()?
        };
        tx.commit()?;
        Ok(result)
    }

    pub fn acknowledge_notification(&mut self, id: &str, outcome: &str) -> Result<()> {
        if !matches!(outcome, "posted" | "permission_denied") {
            return Err(CoreError::Invalid("Invalid notification outcome".into()));
        }
        let changed=self.conn.execute("UPDATE notifications SET acknowledged_at=?1,delivery_outcome=?2 WHERE id=?3 AND acknowledged_at IS NULL",params![now(),outcome,id])?;
        if changed == 0 {
            let exists: bool = self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM notifications WHERE id=?1 AND delivery_outcome=?2)",
                params![id, outcome],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(CoreError::Conflict);
            }
        }
        Ok(())
    }

    pub fn emergency_stop(&mut self, stopped: bool) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE metadata SET value=?1 WHERE key='stop_epoch'",
            [i64::from(stopped)],
        )?;
        if stopped {
            tx.execute(
                "UPDATE task_runs SET lease_expires_at=0,lease_token=?1 WHERE state='running'",
                [Uuid::new_v4().to_string()],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// A single authoritative store owns each billing account. No implied phone/cloud aggregate cap.
    pub fn configure_budget(&mut self, account: &str, authority: &str, limit: i64) -> Result<()> {
        text_valid(account, 128, "Billing account")?;
        if !matches!(authority, "device" | "cloud") || limit < 0 {
            return Err(CoreError::Invalid(
                "Invalid budget authority or limit".into(),
            ));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let prior: Option<(String, i64)> = tx
            .query_row(
                "SELECT authority,used_microusd+reserved_microusd FROM budgets WHERE account_id=?1",
                [account],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if prior
            .as_ref()
            .is_some_and(|(old, spent)| old != authority || *spent > limit)
        {
            return Err(CoreError::Conflict);
        }
        tx.execute("INSERT INTO budgets(account_id,authority,limit_microusd) VALUES(?1,?2,?3) ON CONFLICT(account_id) DO UPDATE SET limit_microusd=excluded.limit_microusd",params![account,authority,limit])?;
        tx.commit()?;
        Ok(())
    }

    pub fn reserve_budget(
        &mut self,
        account: &str,
        reservation_id: &str,
        amount: i64,
        authority: &str,
    ) -> Result<()> {
        text_valid(reservation_id, 128, "Reservation ID")?;
        if amount < 0 {
            return Err(CoreError::Invalid(
                "Budget amount must be nonnegative".into(),
            ));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let row:Option<(String,i64,i64,i64,bool)>=tx.query_row("SELECT authority,limit_microusd,used_microusd,reserved_microusd,frozen FROM budgets WHERE account_id=?1",[account],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).optional()?;
        let (owner, limit, used, reserved, frozen) =
            row.ok_or_else(|| CoreError::Denied("No approved account budget".into()))?;
        if owner != authority {
            return Err(CoreError::Denied(
                "Contact the account's budget authority before spending".into(),
            ));
        }
        if frozen {
            return Err(CoreError::Denied(
                "Account spending is frozen pending usage reconciliation".into(),
            ));
        }
        let prior: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM reservations WHERE id=?1)",
            [reservation_id],
            |r| r.get(0),
        )?;
        if prior {
            return Err(CoreError::Conflict);
        }
        let total = used
            .checked_add(reserved)
            .and_then(|n| n.checked_add(amount))
            .ok_or(CoreError::Limit)?;
        if total > limit {
            return Err(CoreError::Denied("The account budget is exhausted".into()));
        }
        tx.execute(
            "UPDATE budgets SET reserved_microusd=reserved_microusd+?1 WHERE account_id=?2",
            params![amount, account],
        )?;
        tx.execute("INSERT INTO reservations(id,account_id,amount_microusd,state) VALUES(?1,?2,?3,'reserved')",params![reservation_id,account,amount])?;
        tx.commit()?;
        Ok(())
    }

    pub fn settle_budget(&mut self, id: &str, actual: i64) -> Result<()> {
        if actual < 0 {
            return Err(CoreError::Invalid("Actual cost must be nonnegative".into()));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let prior:Option<(String,i64,String,Option<i64>)>=tx.query_row("SELECT account_id,amount_microusd,state,actual_microusd FROM reservations WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional()?;
        let (account, reserved, state, old_actual) = prior.ok_or(CoreError::NotFound)?;
        if state == "settled" {
            return if old_actual == Some(actual) {
                Ok(())
            } else {
                Err(CoreError::Conflict)
            };
        }
        if actual > reserved {
            tx.execute(
                "UPDATE budgets SET frozen=1 WHERE account_id=?1",
                [&account],
            )?;
            tx.commit()?;
            return Err(CoreError::Denied(
                "Actual usage exceeds the reservation; spending is frozen pending reconciliation"
                    .into(),
            ));
        }
        tx.execute("UPDATE budgets SET reserved_microusd=reserved_microusd-?1,used_microusd=used_microusd+?2 WHERE account_id=?3",params![reserved,actual,account])?;
        tx.execute(
            "UPDATE reservations SET state='settled',actual_microusd=?1 WHERE id=?2",
            params![actual, id],
        )?;
        tx.commit()?;
        Ok(())
    }
}

fn load_active_lease_task(
    tx: &Transaction<'_>,
    lease: &Lease,
    at: i64,
    expected_action: &str,
) -> Result<Task> {
    let active: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM task_runs r JOIN tasks t ON t.id=r.task_id WHERE r.id=?1 AND r.lease_token=?2 AND r.state='running' AND r.lease_expires_at>?3 AND t.state='running' AND t.authority='device' AND (SELECT value FROM metadata WHERE key='stop_epoch')=0)",
        params![lease.run_id, lease.token, at],
        |r| r.get(0),
    )?;
    if !active {
        return Err(CoreError::Conflict);
    }
    let current: String = tx.query_row(
        "SELECT t.body FROM tasks t JOIN task_runs r ON r.task_id=t.id WHERE r.id=?1 AND r.lease_token=?2 AND r.occurrence_at=?3",
        params![lease.run_id, lease.token, lease.occurrence_at],
        |r| r.get(0),
    )?;
    let task: Task = decode(current)?;
    if task.id != lease.task.id || task.action != expected_action {
        return Err(CoreError::Denied(
            "Lease does not match its trusted task".into(),
        ));
    }
    Ok(task)
}

fn load_settings_tx(tx: &Transaction<'_>) -> Result<Settings> {
    Ok(tx
        .query_row("SELECT body FROM settings WHERE id=1", [], |r| {
            r.get::<_, String>(0)
        })
        .optional()?
        .map(decode::<Settings>)
        .transpose()?
        .unwrap_or_default())
}

fn advance_and_persist_task(
    tx: &Transaction<'_>,
    task: &mut Task,
    at: i64,
    search_after: i64,
) -> Result<()> {
    task.trigger.consume_occurrence();
    task.next_run_at = task.trigger.next_after(search_after, &task.timezone)?;
    task.state = if task.next_run_at.is_some() {
        "scheduled"
    } else {
        "completed"
    }
    .into();
    task.version += 1;
    task.updated_at = at;
    tx.execute(
        "UPDATE tasks SET state=?1,next_run_at=?2,body=?3,version=?4 WHERE id=?5",
        params![
            task.state,
            task.next_run_at,
            serde_json::to_string(task)?,
            task.version,
            task.id
        ],
    )?;
    Ok(())
}

fn record_brief_skip_tx(
    tx: &Transaction<'_>,
    task_id: &str,
    lease: &Lease,
    day: &str,
    at: i64,
    reason: &str,
    summary: &str,
) -> Result<()> {
    tx.execute(
        "UPDATE task_runs SET state='completed',result=NULL,completed_at=?1 WHERE id=?2 AND lease_token=?3",
        params![at, lease.run_id, lease.token],
    )?;
    tx.execute(
        "INSERT INTO notifications(id,task_id,day_key,eligible,reason,created_at) VALUES(?1,?2,?3,0,?4,?5)",
        params![lease.run_id, task_id, day, reason, at],
    )?;
    tx.execute(
        "INSERT INTO activity(id,kind,summary,created_at,entity_id) VALUES(?1,'brief_skipped',?2,?3,?4)",
        params![Uuid::new_v4().to_string(), summary, at, task_id],
    )?;
    Ok(())
}
