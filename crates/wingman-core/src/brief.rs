use crate::{
    CoreError, Engine, Result, Settings,
    schedule::{TaskProposal, Trigger, day_key, local_day_bounds, propose_daily_brief},
    store::decode,
    tasks::{NeedsYouKind, NotificationCandidate, Task, needs_you_queue_conn},
};
use jiff::{Timestamp, tz::TimeZone};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BriefLanguage {
    English,
    Hindi,
    Hinglish,
}

impl BriefLanguage {
    /// Normalize a user language setting into English, Hindi, or Hinglish, defaulting to English.
    pub fn from_setting(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "hi" | "hindi" | "hi-in" | "hi_in" | "हिन्दी" | "हिंदी" => {
                Self::Hindi
            }
            "hinglish" | "hi-latn" | "hi_latn" => Self::Hinglish,
            _ => Self::English,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Hindi => "hi",
            Self::Hinglish => "hinglish",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BriefSectionItem {
    pub category: String,
    pub source_id: String,
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailyBrief {
    pub day_key: String,
    pub language: String,
    pub generated_at: i64,
    pub title: String,
    pub body: String,
    pub due_reminders: Vec<BriefSectionItem>,
    pub notifications: Vec<BriefSectionItem>,
    pub paused_and_failed: Vec<BriefSectionItem>,
    pub completed_work: Vec<BriefSectionItem>,
    #[serde(default)]
    pub needs_you_count: usize,
    #[serde(default)]
    pub needs_you: Vec<BriefSectionItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailyBriefRecord {
    pub run_id: String,
    pub task_id: String,
    pub completed_at: i64,
    pub title: String,
    pub body: String,
}

impl Engine {
    /// Compose today's deterministic brief from local state without touching network or models.
    pub fn compose_brief_at(&self, at: i64) -> Result<Option<DailyBrief>> {
        let settings = self.settings()?;
        compose_from_conn(&self.conn, &settings, at, None)
    }

    /// Return whether a non-empty brief has already been recorded for `at`'s local calendar day.
    pub fn has_brief_for_day(&self, at: i64, timezone: &str) -> Result<bool> {
        let day = day_key(at, timezone)?;
        has_brief_for_day_conn(&self.conn, &day, None)
    }

    /// Return the most recent completed daily brief run stored in `task_runs.result`.
    pub fn latest_brief(&self) -> Result<Option<DailyBriefRecord>> {
        let row: Option<(String, String, i64, String)> = self
            .conn
            .query_row(
                "SELECT r.id, r.task_id, r.completed_at, r.result
                 FROM task_runs r
                 JOIN tasks t ON t.id = r.task_id
                 WHERE json_extract(t.body, '$.action') = 'brief'
                   AND r.state = 'completed'
                   AND r.result IS NOT NULL
                   AND r.completed_at IS NOT NULL
                 ORDER BY r.completed_at DESC, r.id DESC
                 LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        let Some((run_id, task_id, completed_at, raw_result)) = row else {
            return Ok(None);
        };
        let (title, body) = match serde_json::from_str::<NotificationCandidate>(&raw_result) {
            Ok(candidate) => (candidate.title, candidate.body),
            Err(_) => (brief_title(BriefLanguage::English).into(), raw_result),
        };
        Ok(Some(DailyBriefRecord {
            run_id,
            task_id,
            completed_at,
            title,
            body,
        }))
    }

    /// Ensure the device-local `brief` daily task matches `settings.brief_enabled` and schedule.
    pub fn sync_brief_task(&mut self, at: i64) -> Result<Option<Task>> {
        let settings = self.settings()?;
        if settings.brief_time_minutes >= 24 * 60 {
            return Err(CoreError::Invalid(
                "Brief time must be within 00:00 to 23:59".into(),
            ));
        }
        TimeZone::get(&settings.timezone)
            .map_err(|_| CoreError::Invalid("Use a valid IANA time zone".into()))?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let active_rows: Vec<(String, String)> = {
            let mut stmt = tx.prepare(
                "SELECT id, body FROM tasks
                 WHERE json_extract(body, '$.action') = 'brief'
                   AND state IN ('scheduled', 'paused', 'retrying', 'running')
                 ORDER BY id",
            )?;
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<std::result::Result<Vec<_>, _>>()?
        };

        let mut existing: Vec<Task> = active_rows
            .into_iter()
            .map(|(_, body)| decode::<Task>(body))
            .collect::<Result<Vec<_>>>()?;

        if !settings.brief_enabled {
            cancel_tasks_tx(&tx, existing, at)?;
            tx.commit()?;
            return Ok(None);
        }

        let hour = (settings.brief_time_minutes / 60) as u8;
        let minute = (settings.brief_time_minutes % 60) as u8;
        let target_trigger = Trigger::Daily { hour, minute };

        if existing.len() == 1
            && matches!(
                existing[0].state.as_str(),
                "scheduled" | "running" | "retrying"
            )
            && existing[0].trigger == target_trigger
            && existing[0].timezone == settings.timezone
        {
            let kept = existing.pop().unwrap();
            tx.commit()?;
            return Ok(Some(kept));
        }

        cancel_tasks_tx(&tx, existing, at)?;

        let day = day_key(at, &settings.timezone)?;
        let (_, day_end) = local_day_bounds(at, &settings.timezone)?;
        let schedule_after = if has_brief_for_day_conn(&tx, &day, None)? {
            day_end.saturating_sub(1).max(at)
        } else {
            at
        };
        let proposal: TaskProposal = propose_daily_brief(
            &settings.timezone,
            settings.brief_time_minutes,
            schedule_after,
        )?;
        let task = Task {
            id: Uuid::new_v4().to_string(),
            title: proposal.title,
            instructions: proposal.instructions,
            timezone: proposal.timezone,
            trigger: proposal.trigger,
            next_run_at: Some(proposal.next_run_at),
            action: proposal.action,
            execution_authority: proposal.execution_authority,
            interpretation: proposal.interpretation,
            state: "scheduled".into(),
            version: 1,
            created_at: at,
            updated_at: at,
            last_result: None,
        };
        tx.execute(
            "INSERT INTO tasks(id,state,next_run_at,body,version,authority) VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                task.id,
                task.state,
                task.next_run_at,
                serde_json::to_string(&task)?,
                task.version,
                task.execution_authority
            ],
        )?;
        tx.execute(
            "INSERT INTO activity(id,kind,summary,created_at,entity_id) VALUES(?1,'task_scheduled',?2,?3,?4)",
            params![
                Uuid::new_v4().to_string(),
                "A local daily brief was scheduled; delivery is subject to Android background limits",
                at,
                task.id
            ],
        )?;
        tx.commit()?;
        Ok(Some(task))
    }
}

fn cancel_tasks_tx(tx: &Transaction<'_>, tasks: Vec<Task>, at: i64) -> Result<()> {
    for mut task in tasks {
        task.state = "cancelled".into();
        task.next_run_at = None;
        task.version += 1;
        task.updated_at = at;
        tx.execute(
            "UPDATE tasks SET state=?1,next_run_at=NULL,version=?2,body=?3 WHERE id=?4",
            params![
                task.state,
                task.version,
                serde_json::to_string(&task)?,
                task.id
            ],
        )?;
        tx.execute(
            "UPDATE task_runs SET state='cancelled',lease_token=?1 WHERE task_id=?2 AND state='running'",
            params![Uuid::new_v4().to_string(), task.id],
        )?;
    }
    Ok(())
}

pub(crate) fn has_brief_for_day_conn(
    conn: &Connection,
    day: &str,
    exclude_id: Option<&str>,
) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM notifications n
            JOIN tasks t ON t.id = n.task_id
            WHERE n.day_key = ?1
              AND json_extract(t.body, '$.action') = 'brief'
              AND (?2 IS NULL OR n.id != ?2)
              AND n.reason != 'nothing_due'
        )",
        params![day, exclude_id],
        |r| r.get(0),
    )?)
}

pub(crate) fn compose_from_conn(
    conn: &Connection,
    settings: &Settings,
    at: i64,
    exclude_run_id: Option<&str>,
) -> Result<Option<DailyBrief>> {
    let zone = TimeZone::get(&settings.timezone)
        .map_err(|_| CoreError::Invalid("Unknown time zone".into()))?;
    let (day_start, day_end) = local_day_bounds(at, &settings.timezone)?;
    let day = day_key(at, &settings.timezone)?;
    let lang = BriefLanguage::from_setting(&settings.language);

    let last_brief_at: Option<i64> = conn.query_row(
        "SELECT MAX(r.completed_at)
         FROM task_runs r
         JOIN tasks t ON t.id = r.task_id
         WHERE json_extract(t.body, '$.action') = 'brief'
           AND r.state = 'completed'
           AND r.result IS NOT NULL
           AND r.completed_at IS NOT NULL
           AND (?1 IS NULL OR r.id != ?1)",
        [exclude_run_id],
        |r| r.get(0),
    )?;

    let due_reminders = collect_due_reminders(conn, &zone, day_start, day_end, lang)?;
    let notifications = collect_notifications(conn, last_brief_at, exclude_run_id, lang)?;
    let paused_and_failed = collect_paused_and_failed(conn, last_brief_at, lang)?;
    let completed_work = collect_completed_work(conn, at, last_brief_at, &zone, lang)?;
    let needs_you = collect_needs_you(conn, lang)?;

    if due_reminders.is_empty()
        && notifications.is_empty()
        && paused_and_failed.is_empty()
        && completed_work.is_empty()
        && needs_you.is_empty()
    {
        return Ok(None);
    }

    let title = brief_title(lang).to_string();
    let body = render_brief_text(
        lang,
        &needs_you,
        &due_reminders,
        &notifications,
        &paused_and_failed,
        &completed_work,
    );
    let needs_you_count = needs_you.len();

    Ok(Some(DailyBrief {
        day_key: day,
        language: lang.code().into(),
        generated_at: at,
        title,
        body,
        due_reminders,
        notifications,
        paused_and_failed,
        completed_work,
        needs_you_count,
        needs_you,
    }))
}

fn collect_due_reminders(
    conn: &Connection,
    zone: &TimeZone,
    day_start: i64,
    day_end: i64,
    lang: BriefLanguage,
) -> Result<Vec<BriefSectionItem>> {
    let mut stmt = conn.prepare(
        "SELECT body FROM tasks
         WHERE json_extract(body, '$.action') = 'reminder'
           AND state IN ('scheduled', 'running', 'retrying')
           AND next_run_at IS NOT NULL
           AND next_run_at < ?1
         ORDER BY next_run_at ASC, id ASC
         LIMIT 25",
    )?;
    let rows = stmt
        .query_map([day_end], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut items = Vec::with_capacity(rows.len());
    for raw in rows {
        let task: Task = decode(raw)?;
        let Some(due_at) = task.next_run_at else {
            continue;
        };
        let hhmm = format_hhmm(due_at, zone)?;
        let detail = if due_at < day_start {
            match lang {
                BriefLanguage::English => format!("overdue from {hhmm}"),
                BriefLanguage::Hindi => format!("समय से लंबित ({hhmm})"),
                BriefLanguage::Hinglish => format!("overdue ({hhmm})"),
            }
        } else {
            hhmm
        };
        items.push(BriefSectionItem {
            category: "reminder".into(),
            source_id: task.id,
            title: task.title,
            detail,
        });
    }
    Ok(items)
}

fn collect_notifications(
    conn: &Connection,
    last_brief_at: Option<i64>,
    exclude_run_id: Option<&str>,
    lang: BriefLanguage,
) -> Result<Vec<BriefSectionItem>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, t.body, n.eligible, n.reason, n.delivery_outcome
         FROM notifications n
         JOIN tasks t ON t.id = n.task_id
         WHERE (?1 IS NULL OR n.id != ?1)
           AND json_extract(t.body, '$.action') != 'brief'
           AND (
             (n.eligible = 1 AND n.acknowledged_at IS NULL)
             OR (n.delivery_outcome IN ('permission_denied', 'blocked') AND (?2 IS NULL OR COALESCE(n.acknowledged_at, n.created_at) > ?2))
             OR (n.eligible = 0 AND n.reason IN ('quiet_hours', 'daily_limit', 'paused') AND (?2 IS NULL OR n.created_at > ?2))
           )
         ORDER BY n.created_at ASC, n.id ASC
         LIMIT 25",
    )?;
    let rows = stmt
        .query_map(params![exclude_run_id, last_brief_at], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut items = Vec::with_capacity(rows.len());
    for (id, body, eligible, reason, outcome) in rows {
        let task: Task = decode(body)?;
        let detail = notification_status_label(lang, eligible, &reason, outcome.as_deref());
        items.push(BriefSectionItem {
            category: "notification".into(),
            source_id: id,
            title: task.title,
            detail: detail.into(),
        });
    }
    Ok(items)
}

fn collect_paused_and_failed(
    conn: &Connection,
    last_brief_at: Option<i64>,
    lang: BriefLanguage,
) -> Result<Vec<BriefSectionItem>> {
    let mut items = Vec::new();
    let mut seen_tasks = HashSet::new();

    {
        let mut stmt = conn.prepare(
            "SELECT body FROM tasks
             WHERE state = 'paused'
               AND json_extract(body, '$.action') != 'brief'
             ORDER BY CASE WHEN next_run_at IS NULL THEN 1 ELSE 0 END, next_run_at ASC, id ASC
             LIMIT 25",
        )?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for raw in rows {
            let task: Task = decode(raw)?;
            seen_tasks.insert(task.id.clone());
            items.push(BriefSectionItem {
                category: "attention".into(),
                source_id: task.id,
                title: task.title,
                detail: paused_label(lang).into(),
            });
        }
    }

    {
        let mut stmt = conn.prepare(
            "SELECT body FROM tasks
             WHERE state = 'failed'
               AND json_extract(body, '$.action') != 'brief'
               AND (?1 IS NULL OR CAST(json_extract(body, '$.updated_at') AS INTEGER) > ?1)
             ORDER BY CAST(json_extract(body, '$.updated_at') AS INTEGER) ASC, id ASC
             LIMIT 25",
        )?;
        let rows = stmt
            .query_map([last_brief_at], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for raw in rows {
            let task: Task = decode(raw)?;
            seen_tasks.insert(task.id.clone());
            items.push(BriefSectionItem {
                category: "attention".into(),
                source_id: task.id,
                title: task.title,
                detail: failed_label(lang).into(),
            });
        }
    }

    {
        let mut stmt = conn.prepare(
            "SELECT r.id, r.task_id, t.body
             FROM task_runs r
             JOIN tasks t ON t.id = r.task_id
             WHERE r.state = 'failed'
               AND json_extract(t.body, '$.action') != 'brief'
               AND (?1 IS NULL OR COALESCE(r.completed_at, r.occurrence_at) > ?1)
             ORDER BY COALESCE(r.completed_at, r.occurrence_at) ASC, r.id ASC
             LIMIT 25",
        )?;
        let rows = stmt
            .query_map([last_brief_at], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for (run_id, task_id, body) in rows {
            if !seen_tasks.insert(task_id) {
                continue;
            }
            let task: Task = decode(body)?;
            items.push(BriefSectionItem {
                category: "attention".into(),
                source_id: run_id,
                title: task.title,
                detail: failed_label(lang).into(),
            });
        }
    }

    Ok(items)
}

fn collect_completed_work(
    conn: &Connection,
    at: i64,
    last_brief_at: Option<i64>,
    zone: &TimeZone,
    lang: BriefLanguage,
) -> Result<Vec<BriefSectionItem>> {
    let mut stmt = conn.prepare(
        "SELECT r.id, t.body, r.completed_at
         FROM task_runs r
         JOIN tasks t ON t.id = r.task_id
         WHERE r.state = 'completed'
           AND t.state NOT IN ('awaiting_acceptance', 'cancelled', 'failed')
           AND json_extract(t.body, '$.action') != 'brief'
           AND r.completed_at IS NOT NULL
           AND r.completed_at <= ?1
           AND (?2 IS NULL OR r.completed_at > ?2)
         ORDER BY r.completed_at ASC, r.id ASC
         LIMIT 25",
    )?;
    let rows = stmt
        .query_map(params![at, last_brief_at], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut items = Vec::with_capacity(rows.len());
    for (run_id, body, completed_at) in rows {
        let task: Task = decode(body)?;
        let hhmm = format_hhmm(completed_at, zone)?;
        let detail = match lang {
            BriefLanguage::English => format!("completed at {hhmm}"),
            BriefLanguage::Hindi => format!("{hhmm} पर पूरा हुआ"),
            BriefLanguage::Hinglish => format!("{hhmm} par poora hua"),
        };
        items.push(BriefSectionItem {
            category: "completed".into(),
            source_id: run_id,
            title: task.title,
            detail,
        });
    }
    Ok(items)
}

fn format_hhmm(at: i64, zone: &TimeZone) -> Result<String> {
    let local = Timestamp::from_second(at)
        .map_err(|_| CoreError::Invalid("Invalid timestamp".into()))?
        .to_zoned_datetime(zone.clone());
    Ok(format!("{:02}:{:02}", local.hour(), local.minute()))
}

pub(crate) fn brief_title(lang: BriefLanguage) -> &'static str {
    match lang {
        BriefLanguage::English => "Daily brief",
        BriefLanguage::Hindi => "दैनिक ब्रीफ",
        BriefLanguage::Hinglish => "Aaj ka daily brief",
    }
}

fn notification_status_label(
    lang: BriefLanguage,
    eligible: bool,
    reason: &str,
    outcome: Option<&str>,
) -> &'static str {
    if matches!(outcome, Some("permission_denied" | "blocked")) {
        return match lang {
            BriefLanguage::English => "blocked: notification permission denied",
            BriefLanguage::Hindi => "रुका हुआ: नोटिफिकेशन अनुमति नहीं है",
            BriefLanguage::Hinglish => "blocked: notification permission band hai",
        };
    }
    if eligible {
        return match lang {
            BriefLanguage::English => "unacknowledged notification",
            BriefLanguage::Hindi => "अपुष्ट नोटिफिकेशन",
            BriefLanguage::Hinglish => "unacknowledged notification",
        };
    }
    match (lang, reason) {
        (BriefLanguage::English, "quiet_hours") => "blocked by quiet hours",
        (BriefLanguage::English, "daily_limit") => "blocked by daily limit",
        (BriefLanguage::English, "paused") => "blocked while notifications paused",
        (BriefLanguage::English, _) => "blocked notification",
        (BriefLanguage::Hindi, "quiet_hours") => "शांत समय के कारण रोका गया",
        (BriefLanguage::Hindi, "daily_limit") => "दैनिक सीमा के कारण रोका गया",
        (BriefLanguage::Hindi, "paused") => "नोटिफिकेशन विराम के कारण रोका गया",
        (BriefLanguage::Hindi, _) => "रुका हुआ नोटिफिकेशन",
        (BriefLanguage::Hinglish, "quiet_hours") => "quiet hours ke kaaran roka gaya",
        (BriefLanguage::Hinglish, "daily_limit") => "daily limit ke kaaran roka gaya",
        (BriefLanguage::Hinglish, "paused") => "notifications paused hone se roka gaya",
        (BriefLanguage::Hinglish, _) => "blocked notification",
    }
}

fn paused_label(lang: BriefLanguage) -> &'static str {
    match lang {
        BriefLanguage::English => "paused",
        BriefLanguage::Hindi => "रोका गया",
        BriefLanguage::Hinglish => "paused",
    }
}

fn failed_label(lang: BriefLanguage) -> &'static str {
    match lang {
        BriefLanguage::English => "failed",
        BriefLanguage::Hindi => "असफल",
        BriefLanguage::Hinglish => "failed",
    }
}

fn collect_needs_you(conn: &Connection, lang: BriefLanguage) -> Result<Vec<BriefSectionItem>> {
    let queue = needs_you_queue_conn(conn)?;
    Ok(queue
        .into_iter()
        .take(25)
        .map(|item| {
            let detail = match (item.kind, lang) {
                (NeedsYouKind::AwaitingAcceptance, BriefLanguage::English) => {
                    "awaiting your acceptance".to_string()
                }
                (NeedsYouKind::AwaitingAcceptance, BriefLanguage::Hindi) => {
                    "आपकी पुष्टि आवश्यक है".to_string()
                }
                (NeedsYouKind::AwaitingAcceptance, BriefLanguage::Hinglish) => {
                    "aapki acceptance baaki hai".to_string()
                }
                (NeedsYouKind::BlockedReminder, BriefLanguage::English) => {
                    "blocked reminder — open Reminder health".to_string()
                }
                (NeedsYouKind::BlockedReminder, BriefLanguage::Hindi) => {
                    "रिमाइंडर अलर्ट रुका है — रिमाइंडर स्वास्थ्य देखें".to_string()
                }
                (NeedsYouKind::BlockedReminder, BriefLanguage::Hinglish) => {
                    "reminder alert blocked — Reminder health dekhein".to_string()
                }
            };
            BriefSectionItem {
                category: "needs_you".into(),
                source_id: item.source_id,
                title: item.title,
                detail,
            }
        })
        .collect())
}

fn render_brief_text(
    lang: BriefLanguage,
    needs_you: &[BriefSectionItem],
    due_reminders: &[BriefSectionItem],
    notifications: &[BriefSectionItem],
    paused_and_failed: &[BriefSectionItem],
    completed_work: &[BriefSectionItem],
) -> String {
    let headers = match lang {
        BriefLanguage::English => (
            "Needs you:",
            "Today's reminders:",
            "Notifications needing attention:",
            "Paused or failed tasks:",
            "Completed since last brief:",
        ),
        BriefLanguage::Hindi => (
            "आपके ध्यान की आवश्यकता:",
            "आज के रिमाइंडर:",
            "ध्यान देने योग्य नोटिफिकेशन:",
            "रुके या असफल कार्य:",
            "पिछले ब्रीफ के बाद पूरा हुआ काम:",
        ),
        BriefLanguage::Hinglish => (
            "Aapke dhyan ke liye:",
            "Aaj ke reminders:",
            "Notifications jinhe dekhna hai:",
            "Paused ya failed tasks:",
            "Pichhle brief ke baad poora kaam:",
        ),
    };
    let mut sections = Vec::new();
    for (header, items) in [
        (headers.0, needs_you),
        (headers.1, due_reminders),
        (headers.2, notifications),
        (headers.3, paused_and_failed),
        (headers.4, completed_work),
    ] {
        if items.is_empty() {
            continue;
        }
        let mut block = String::from(header);
        for item in items {
            block.push_str(&format!("\n- {} ({})", item.title, item.detail));
        }
        sections.push(block);
    }
    sections.join("\n\n")
}
