use crate::{
    CoreError, Engine, Result, Settings, brief, now, policy,
    schedule::{TaskProposal, Trigger, day_key, local_day_bounds},
    store::decode,
    text_valid,
};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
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

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ReminderHealthSummary {
    pub active_reminder_count: u64,
    pub pending_notification_count: u64,
    pub posted_count: u64,
    pub blocked_count: u64,
    pub suppressed_count: u64,
    pub last_blocked_reason: Option<String>,
    pub lateness_sample_count: u64,
    pub within_2m_count: u64,
    pub within_15m_count: u64,
    pub over_15m_count: u64,
    pub last_lateness_seconds: Option<i64>,
    pub max_lateness_seconds: Option<i64>,
    pub avg_lateness_seconds: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RedactedDiagnosticsSummary {
    pub schema_version: u32,
    pub core_version: String,
    pub memory_count: u64,
    pub conversation_count: u64,
    pub proactive_enabled: bool,
    pub quiet_hours_configured: bool,
    pub daily_notification_limit: u32,
    pub brief_enabled: bool,
    pub remote_ai_enabled: bool,
    pub free_only: bool,
    pub reminder_health: ReminderHealthSummary,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NeedsYouKind {
    AwaitingAcceptance,
    BlockedReminder,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NeedsYouItem {
    pub id: String,
    pub kind: NeedsYouKind,
    pub source_table: String,
    pub source_id: String,
    pub task_id: String,
    pub title: String,
    pub detail: String,
    pub reason_code: Option<String>,
    pub created_at: i64,
}

pub fn normalize_blocked_reason(reason: Option<&str>) -> Option<&'static str> {
    let raw = reason?.trim();
    if raw.is_empty() {
        return None;
    }
    Some(match raw {
        "post_notifications_denied" => "post_notifications_denied",
        "notifications_disabled" => "notifications_disabled",
        "channel_blocked" => "channel_blocked",
        "security_exception" => "security_exception",
        "proactive_disabled" => "proactive_disabled",
        "permission_denied" => "permission_denied",
        "notifications_blocked" => "notifications_blocked",
        _ => "unknown",
    })
}

/// Task title/instruction limits shared by `save_task` and restore-from-export.
pub(crate) fn validate_task_text(title: &str, instructions: &str) -> Result<()> {
    text_valid(title, 256, "Task title")?;
    text_valid(instructions, 4096, "Task instructions")
}

impl Engine {
    pub fn save_task(&mut self, proposal: TaskProposal) -> Result<Task> {
        validate_task_text(&proposal.title, &proposal.instructions)?;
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
        if matches!(
            task.state.as_str(),
            "completed" | "cancelled" | "failed" | "awaiting_acceptance"
        ) && !(task.state == "awaiting_acceptance" && target == "cancelled")
        {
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
        tx.execute(
            "UPDATE task_runs SET state='reopened',completed_at=NULL,lease_token=?1 WHERE task_id=?2 AND state='awaiting_acceptance'",
            params![Uuid::new_v4().to_string(), id],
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

    /// Park a task in `awaiting_acceptance` with companion completion evidence.
    /// Non-deterministic tasks must land here instead of silently marking `completed`.
    pub fn propose_task_acceptance(&mut self, id: &str, evidence: &str) -> Result<Task> {
        text_valid(id, 128, "Task ID")?;
        text_valid(evidence, 2048, "Acceptance evidence")?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let body: Option<String> = tx
            .query_row("SELECT body FROM tasks WHERE id=?1", [id], |r| r.get(0))
            .optional()?;
        let mut task: Task = decode(body.ok_or(CoreError::NotFound)?)?;
        if matches!(
            task.state.as_str(),
            "completed" | "cancelled" | "failed" | "awaiting_acceptance"
        ) {
            return Err(CoreError::Conflict);
        }
        let at = now();
        let trimmed = evidence.trim().to_string();
        task.state = "awaiting_acceptance".into();
        task.next_run_at = None;
        task.last_result = Some(trimmed.clone());
        task.version += 1;
        task.updated_at = at;
        tx.execute(
            "UPDATE tasks SET state=?1,next_run_at=NULL,version=?2,body=?3 WHERE id=?4",
            params![task.state, task.version, serde_json::to_string(&task)?, id],
        )?;
        let updated_runs = tx.execute(
            "UPDATE task_runs SET state='awaiting_acceptance',result=?1,completed_at=NULL,lease_token=?2 WHERE task_id=?3 AND state='running'",
            params![trimmed, Uuid::new_v4().to_string(), id],
        )?;
        if updated_runs == 0 {
            tx.execute(
                "INSERT INTO task_runs(id,task_id,occurrence_at,state,lease_token,lease_expires_at,attempts,result,completed_at)
                 VALUES(?1,?2,?3,'awaiting_acceptance',?4,?5,1,?6,NULL)
                 ON CONFLICT(task_id,occurrence_at) DO UPDATE SET state='awaiting_acceptance',result=excluded.result,completed_at=NULL,lease_token=excluded.lease_token",
                params![
                    Uuid::new_v4().to_string(),
                    id,
                    at,
                    Uuid::new_v4().to_string(),
                    at,
                    trimmed
                ],
            )?;
        }
        tx.commit()?;
        self.activity(
            "task_awaiting_acceptance",
            "Task finished work and awaits user acceptance",
            Some(id),
        )?;
        Ok(task)
    }

    /// Complete a task only when a deterministic receipt is present for a deterministic action;
    /// otherwise park it in `awaiting_acceptance`.
    pub fn complete_task_with_receipt(
        &mut self,
        lease: &Lease,
        deterministic_receipt: Option<&str>,
        summary: &str,
        at: i64,
    ) -> Result<Task> {
        text_valid(summary, 2048, "Task summary")?;
        let has_deterministic_receipt = deterministic_receipt.is_some_and(|r| !r.trim().is_empty())
            && matches!(lease.task.action.as_str(), "reminder" | "brief");
        if !has_deterministic_receipt {
            let active: bool = self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM task_runs r JOIN tasks t ON t.id=r.task_id WHERE r.id=?1 AND r.lease_token=?2 AND r.state='running' AND r.lease_expires_at>?3 AND t.state='running' AND t.authority='device')",
                params![lease.run_id, lease.token, at],
                |r| r.get(0),
            )?;
            if !active {
                return Err(CoreError::Conflict);
            }
            return self.propose_task_acceptance(&lease.task.id, summary);
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut task = load_active_lease_task(&tx, lease, at, &lease.task.action)?;
        task.last_result = Some(summary.trim().to_string());
        advance_and_persist_task(&tx, &mut task, at, at.max(lease.occurrence_at))?;
        tx.execute(
            "UPDATE task_runs SET state='completed',result=?1,completed_at=?2 WHERE id=?3 AND lease_token=?4",
            params![
                deterministic_receipt.unwrap().trim(),
                at,
                lease.run_id,
                lease.token
            ],
        )?;
        tx.commit()?;
        self.activity(
            "task_completed_with_receipt",
            "Task completed with deterministic receipt",
            Some(&task.id),
        )?;
        Ok(task)
    }

    /// Accept a task that is currently `awaiting_acceptance`, transitioning it to `completed`.
    pub fn accept_task(&mut self, id: &str) -> Result<Task> {
        text_valid(id, 128, "Task ID")?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let body: Option<String> = tx
            .query_row("SELECT body FROM tasks WHERE id=?1", [id], |r| r.get(0))
            .optional()?;
        let mut task: Task = decode(body.ok_or(CoreError::NotFound)?)?;
        if task.state != "awaiting_acceptance" {
            return Err(CoreError::Conflict);
        }
        let at = now();
        task.state = "completed".into();
        task.next_run_at = None;
        task.version += 1;
        task.updated_at = at;
        tx.execute(
            "UPDATE tasks SET state='completed',next_run_at=NULL,version=?1,body=?2 WHERE id=?3",
            params![task.version, serde_json::to_string(&task)?, id],
        )?;
        tx.execute(
            "UPDATE task_runs SET state='completed',completed_at=?1 WHERE task_id=?2 AND state='awaiting_acceptance'",
            params![at, id],
        )?;
        tx.commit()?;
        self.activity(
            "task_accepted",
            "Task completion accepted by user",
            Some(id),
        )?;
        Ok(task)
    }

    /// Reopen an `awaiting_acceptance` task with an explicit user note.
    pub fn reopen_task(&mut self, id: &str, note: &str) -> Result<Task> {
        text_valid(id, 128, "Task ID")?;
        text_valid(note, 2048, "Reopen note")?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let body: Option<String> = tx
            .query_row("SELECT body FROM tasks WHERE id=?1", [id], |r| r.get(0))
            .optional()?;
        let mut task: Task = decode(body.ok_or(CoreError::NotFound)?)?;
        if task.state != "awaiting_acceptance" {
            return Err(CoreError::Conflict);
        }
        let at = now();
        let next = match task.trigger {
            Trigger::Once { at: orig } => Some(orig.max(at + 1)),
            _ => task.trigger.next_after(at, &task.timezone)?,
        };
        task.next_run_at = next;
        task.state = if next.is_some() {
            "scheduled"
        } else {
            "paused"
        }
        .into();
        let trimmed_note = note.trim();
        task.last_result = Some(format!("Reopened: {trimmed_note}"));
        task.version += 1;
        task.updated_at = at;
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
        tx.execute(
            "UPDATE task_runs SET state='reopened',completed_at=NULL,lease_token=?1 WHERE task_id=?2 AND state='awaiting_acceptance'",
            params![Uuid::new_v4().to_string(), id],
        )?;
        tx.commit()?;
        self.activity(
            "task_reopened",
            &truncate_utf8(&format!("Task reopened: {trimmed_note}"), 512),
            Some(id),
        )?;
        Ok(task)
    }

    /// Return linked items requiring user attention (`awaiting_acceptance` tasks and blocked reminders).
    pub fn needs_you_queue(&self) -> Result<Vec<NeedsYouItem>> {
        needs_you_queue_conn(&self.conn)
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
        self.record_notification_outcome(id, outcome, None, now())
    }

    pub fn record_notification_outcome(
        &mut self,
        id: &str,
        outcome: &str,
        blocked_reason: Option<&str>,
        delivered_at: i64,
    ) -> Result<()> {
        text_valid(id, 128, "Notification ID")?;
        if delivered_at < 0 {
            return Err(CoreError::Invalid(
                "Delivery timestamp must be nonnegative".into(),
            ));
        }
        if !matches!(outcome, "posted" | "permission_denied" | "blocked") {
            return Err(CoreError::Invalid("Invalid notification outcome".into()));
        }
        if let Some(reason) = blocked_reason
            && (reason.len() > 64 || reason.contains('\0'))
        {
            return Err(CoreError::Invalid("Invalid blocked reason".into()));
        }

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let occurrence_at: Option<i64> = tx
            .query_row(
                "SELECT occurrence_at FROM task_runs WHERE id=?1",
                [id],
                |r| r.get(0),
            )
            .optional()?;
        let lateness_seconds = if outcome == "posted" {
            occurrence_at.map(|due| delivered_at.saturating_sub(due).max(0))
        } else {
            None
        };
        let normalized_reason: Option<&'static str> = match outcome {
            "posted" => None,
            "permission_denied" => {
                Some(normalize_blocked_reason(blocked_reason).unwrap_or("permission_denied"))
            }
            "blocked" => {
                Some(normalize_blocked_reason(blocked_reason).unwrap_or("notifications_disabled"))
            }
            _ => None,
        };

        let changed = tx.execute(
            "UPDATE notifications
             SET acknowledged_at=?1, delivery_outcome=?2, blocked_reason=?3, lateness_seconds=?4
             WHERE id=?5 AND acknowledged_at IS NULL",
            params![
                delivered_at,
                outcome,
                normalized_reason,
                lateness_seconds,
                id
            ],
        )?;
        if changed == 0 {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM notifications WHERE id=?1 AND delivery_outcome=?2)",
                params![id, outcome],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(CoreError::Conflict);
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Aggregate local-only reminder delivery, blocked, and lateness metrics for Reminder health.
    pub fn reminder_health(&self) -> Result<ReminderHealthSummary> {
        let active_reminder_count = self.conn.query_row(
            "SELECT COUNT(*) FROM tasks
             WHERE json_extract(body, '$.action') = 'reminder'
               AND state NOT IN ('completed', 'failed', 'cancelled')",
            [],
            |r| r.get::<_, i64>(0),
        )? as u64;
        let pending_notification_count = self.conn.query_row(
            "SELECT COUNT(*) FROM notifications n
             JOIN tasks t ON t.id = n.task_id
             WHERE json_extract(t.body, '$.action') = 'reminder'
               AND n.eligible = 1
               AND n.acknowledged_at IS NULL",
            [],
            |r| r.get::<_, i64>(0),
        )? as u64;
        let (posted_count, blocked_count, suppressed_count): (i64, i64, i64) =
            self.conn.query_row(
                "SELECT
                    COALESCE(SUM(CASE WHEN n.delivery_outcome = 'posted' THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN n.delivery_outcome IN ('blocked', 'permission_denied') THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN n.eligible = 0 THEN 1 ELSE 0 END), 0)
                 FROM notifications n
                 JOIN tasks t ON t.id = n.task_id
                 WHERE json_extract(t.body, '$.action') = 'reminder'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
        let raw_last_blocked_reason: Option<String> = self
            .conn
            .query_row(
                "SELECT n.blocked_reason
                 FROM notifications n
                 JOIN tasks t ON t.id = n.task_id
                 WHERE json_extract(t.body, '$.action') = 'reminder'
                   AND n.delivery_outcome IN ('blocked', 'permission_denied')
                 ORDER BY COALESCE(n.acknowledged_at, n.created_at) DESC, n.rowid DESC
                 LIMIT 1",
                [],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten();
        let last_blocked_reason = normalize_blocked_reason(raw_last_blocked_reason.as_deref())
            .map(str::to_owned)
            .or_else(|| {
                if blocked_count > 0 {
                    Some("permission_denied".into())
                } else {
                    None
                }
            });

        let (
            lateness_sample_count,
            within_2m_count,
            within_15m_count,
            over_15m_count,
            max_lateness_seconds,
            avg_lateness_seconds,
        ): (i64, i64, i64, i64, Option<i64>, Option<i64>) = self.conn.query_row(
            "SELECT
                COUNT(n.lateness_seconds),
                COALESCE(SUM(CASE WHEN n.lateness_seconds <= 120 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN n.lateness_seconds > 120 AND n.lateness_seconds <= 900 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN n.lateness_seconds > 900 THEN 1 ELSE 0 END), 0),
                MAX(n.lateness_seconds),
                CAST(ROUND(AVG(n.lateness_seconds)) AS INTEGER)
             FROM notifications n
             JOIN tasks t ON t.id = n.task_id
             WHERE json_extract(t.body, '$.action') = 'reminder'
               AND n.delivery_outcome = 'posted'
               AND n.lateness_seconds IS NOT NULL",
            [],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            },
        )?;
        let last_lateness_seconds: Option<i64> = self
            .conn
            .query_row(
                "SELECT n.lateness_seconds
                 FROM notifications n
                 JOIN tasks t ON t.id = n.task_id
                 WHERE json_extract(t.body, '$.action') = 'reminder'
                   AND n.delivery_outcome = 'posted'
                   AND n.lateness_seconds IS NOT NULL
                 ORDER BY COALESCE(n.acknowledged_at, n.created_at) DESC, n.rowid DESC
                 LIMIT 1",
                [],
                |r| r.get(0),
            )
            .optional()?;

        Ok(ReminderHealthSummary {
            active_reminder_count,
            pending_notification_count,
            posted_count: posted_count as u64,
            blocked_count: blocked_count as u64,
            suppressed_count: suppressed_count as u64,
            last_blocked_reason,
            lateness_sample_count: lateness_sample_count as u64,
            within_2m_count: within_2m_count as u64,
            within_15m_count: within_15m_count as u64,
            over_15m_count: over_15m_count as u64,
            last_lateness_seconds,
            max_lateness_seconds,
            avg_lateness_seconds,
        })
    }

    /// Build a strictly redacted diagnostics summary containing only aggregate counts and policy flags.
    pub fn redacted_diagnostics(&self) -> Result<RedactedDiagnosticsSummary> {
        let settings = self.settings()?;
        let memory_count = self.conn.query_row(
            "SELECT COUNT(*) FROM memories WHERE archived=0 AND (expires_at IS NULL OR expires_at>?1)",
            [now()],
            |r| r.get::<_, i64>(0),
        )? as u64;
        let conversation_count =
            self.conn
                .query_row("SELECT COUNT(*) FROM conversations", [], |r| {
                    r.get::<_, i64>(0)
                })? as u64;
        let reminder_health = self.reminder_health()?;

        Ok(RedactedDiagnosticsSummary {
            schema_version: self.schema_version,
            core_version: env!("CARGO_PKG_VERSION").into(),
            memory_count,
            conversation_count,
            proactive_enabled: settings.proactive_enabled,
            quiet_hours_configured: settings.quiet_start_hour != settings.quiet_end_hour,
            daily_notification_limit: settings.daily_notification_limit,
            brief_enabled: settings.brief_enabled,
            remote_ai_enabled: settings.remote_ai_enabled,
            free_only: settings.free_only,
            reminder_health,
        })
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

pub(crate) fn needs_you_queue_conn(conn: &Connection) -> Result<Vec<NeedsYouItem>> {
    let mut items = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT body FROM tasks
             WHERE state = 'awaiting_acceptance'
             ORDER BY CAST(json_extract(body, '$.updated_at') AS INTEGER) DESC, id ASC
             LIMIT 50",
        )?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for raw in rows {
            let task: Task = decode(raw)?;
            let detail = task
                .last_result
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "Finished work awaiting your acceptance".into());
            items.push(NeedsYouItem {
                id: format!("task:{}", task.id),
                kind: NeedsYouKind::AwaitingAcceptance,
                source_table: "tasks".into(),
                source_id: task.id.clone(),
                task_id: task.id,
                title: task.title,
                detail,
                reason_code: None,
                created_at: task.updated_at,
            });
        }
    }

    {
        let mut stmt = conn.prepare(
            "SELECT n.id, n.task_id, t.body, n.delivery_outcome, n.blocked_reason, COALESCE(n.acknowledged_at, n.created_at)
             FROM notifications n
             JOIN tasks t ON t.id = n.task_id
             WHERE json_extract(t.body, '$.action') = 'reminder'
               AND n.delivery_outcome IN ('blocked', 'permission_denied')
               AND t.state != 'cancelled'
             ORDER BY COALESCE(n.acknowledged_at, n.created_at) DESC, n.rowid DESC
             LIMIT 50",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, i64>(5)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for (notif_id, task_id, body, outcome, blocked_reason, created_at) in rows {
            let task: Task = decode(body)?;
            let reason_code = normalize_blocked_reason(blocked_reason.as_deref())
                .unwrap_or(if outcome == "permission_denied" {
                    "permission_denied"
                } else {
                    "notifications_blocked"
                })
                .to_string();
            let detail = match reason_code.as_str() {
                "post_notifications_denied" | "permission_denied" => {
                    "Notification permission denied; open Reminder health to fix".into()
                }
                "channel_blocked" => {
                    "Reminder channel blocked in Android settings; open Reminder health".into()
                }
                _ => "Reminder alert blocked by device settings; open Reminder health".into(),
            };
            items.push(NeedsYouItem {
                id: format!("notification:{notif_id}"),
                kind: NeedsYouKind::BlockedReminder,
                source_table: "notifications".into(),
                source_id: notif_id,
                task_id,
                title: task.title,
                detail,
                reason_code: Some(reason_code),
                created_at,
            });
        }
    }

    items.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(items)
}

fn truncate_utf8(input: &str, max_bytes: usize) -> String {
    if input.len() <= max_bytes {
        return input.to_string();
    }
    let mut end = max_bytes.saturating_sub(3);
    while end > 0 && !input.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &input[..end])
}
