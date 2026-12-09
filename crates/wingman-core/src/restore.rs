//! Restore from a Wingman export (`schema_version` 1).
//!
//! The pipeline is `parse` (pure, fail-closed validation of the whole file), `build_plan`
//! (read-only merge planning against the local database) and `apply` (one immediate
//! transaction). Preview and restore share `build_plan`, so preview counts and applied counts
//! cannot drift. Local data is never silently lost and deleted data is never resurrected.
use crate::memory::{memory_fingerprint, validate_memory_fields};
use crate::store::{validate_companion_fields, validate_settings};
use crate::tasks::{Task, validate_task_text};
use crate::*;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Hard cap on the size of an import file.
pub const MAX_RESTORE_BYTES: usize = 32 * 1024 * 1024;
const MAX_RECORDS: usize = 100_000;
const TOP_LEVEL_KEYS: [&str; 13] = [
    "schema_version",
    "exported_at",
    "companion",
    "settings",
    "conversations",
    "messages",
    "memories",
    "tasks",
    "activity",
    "runs",
    "tombstones",
    "credentials_included",
    "scope",
];

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RestoreOptions {
    /// Replace the local companion profile and settings with the imported ones.
    #[serde(default)]
    pub replace_profile: bool,
}

/// Counts for one record kind. `add` for tombstones also covers a higher-version upgrade.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct KindCounts {
    pub add: u64,
    pub replace: u64,
    pub skip_existing: u64,
    pub skip_tombstoned: u64,
    pub skip_expired: u64,
    pub skip_duplicate: u64,
    pub skip_unsupported: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RestoreCounts {
    pub memories: KindCounts,
    pub conversations: KindCounts,
    pub messages: KindCounts,
    pub tasks: KindCounts,
    pub runs: KindCounts,
    pub activity: KindCounts,
    pub tombstones: KindCounts,
    pub deleted_by_tombstone: u64,
    pub past_one_time_paused: u64,
    /// "add" | "replace" | "keep" | "none"
    pub companion: String,
    /// "replace" | "keep" | "none"
    pub settings: String,
}

impl RestorePreview {
    /// Digest of `bytes` in the same form as [`RestorePreview::digest`].
    pub fn digest_of(bytes: &[u8]) -> String {
        digest_hex(bytes)
    }
}

/// Read-only description of what a restore would do. Counts only, never record content.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RestorePreview {
    pub digest: String,
    pub schema_version: u32,
    pub exported_at: i64,
    pub memories: KindCounts,
    pub conversations: KindCounts,
    pub messages: KindCounts,
    pub tasks: KindCounts,
    pub runs: KindCounts,
    pub activity: KindCounts,
    pub tombstones: KindCounts,
    pub deleted_by_tombstone: u64,
    pub past_one_time_paused: u64,
    pub companion: String,
    pub settings: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RestoreReport {
    pub applied_at: i64,
    pub memories: KindCounts,
    pub conversations: KindCounts,
    pub messages: KindCounts,
    pub tasks: KindCounts,
    pub runs: KindCounts,
    pub activity: KindCounts,
    pub tombstones: KindCounts,
    pub deleted_by_tombstone: u64,
    pub past_one_time_paused: u64,
    pub companion: String,
    pub settings: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportedRun {
    id: String,
    task_id: String,
    occurrence_at: i64,
    state: String,
    attempts: u32,
    result: Option<String>,
    completed_at: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportedTombstone {
    entity_type: String,
    entity_id: String,
    deleted_at: i64,
    version: i64,
}

struct Parsed {
    digest: String,
    exported_at: i64,
    companion: Option<Companion>,
    settings: Settings,
    conversations: Vec<Conversation>,
    messages: Vec<Message>,
    memories: Vec<Memory>,
    tasks: Vec<Task>,
    activity: Vec<Activity>,
    runs: Vec<ImportedRun>,
    tombstones: Vec<ImportedTombstone>,
}

fn invalid(msg: &str) -> CoreError {
    CoreError::Invalid(msg.into())
}

fn digest_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn valid_id(id: &str, what: &str) -> Result<()> {
    if id.is_empty() || id.len() > 128 || id.contains('\0') {
        return Err(CoreError::Invalid(format!(
            "{what} IDs must be nonempty, at most 128 bytes and contain no NUL"
        )));
    }
    Ok(())
}

fn unique<'a>(ids: impl Iterator<Item = &'a str>, what: &str) -> Result<()> {
    let mut seen = HashSet::new();
    for id in ids {
        valid_id(id, what)?;
        if !seen.insert(id) {
            return Err(CoreError::Invalid(format!(
                "Duplicate {what} ID in the file"
            )));
        }
    }
    Ok(())
}

fn take_array(obj: &mut Map<String, Value>, key: &str) -> Result<Vec<Value>> {
    match obj.remove(key) {
        Some(Value::Array(a)) => Ok(a),
        _ => Err(CoreError::Invalid(format!("{key} must be a list"))),
    }
}

fn records<T: serde::de::DeserializeOwned>(values: Vec<Value>) -> Result<Vec<T>> {
    values
        .into_iter()
        .map(|v| serde_json::from_value(v).map_err(CoreError::from))
        .collect()
}

/// Validate the whole file. Any violation rejects it; nothing is written here.
fn parse(bytes: &[u8], at: i64) -> Result<Parsed> {
    if bytes.len() > MAX_RESTORE_BYTES {
        return Err(CoreError::Limit);
    }
    let digest = digest_hex(bytes);
    let Value::Object(mut obj) = serde_json::from_slice::<Value>(bytes)? else {
        return Err(invalid("The file is not a Wingman export"));
    };
    match obj.get("schema_version").map(Value::as_u64) {
        Some(Some(1)) => {}
        Some(Some(v)) if v > 1 => return Err(CoreError::NewerSchema),
        _ => return Err(invalid("Unsupported export schema version")),
    }
    if obj.keys().any(|k| !TOP_LEVEL_KEYS.contains(&k.as_str())) {
        return Err(invalid("The export contains an unknown top-level key"));
    }
    if let Some(k) = TOP_LEVEL_KEYS.iter().find(|k| !obj.contains_key(**k)) {
        return Err(CoreError::Invalid(format!("The export is missing {k}")));
    }
    if obj.get("credentials_included") != Some(&Value::Bool(false)) {
        return Err(invalid("Exports containing credentials are not accepted"));
    }
    if !obj.get("scope").is_some_and(Value::is_string) {
        return Err(invalid("The export scope is invalid"));
    }
    let exported_at = obj
        .get("exported_at")
        .and_then(Value::as_i64)
        .ok_or_else(|| invalid("exported_at must be an integer"))?;

    let conversations = take_array(&mut obj, "conversations")?;
    let messages = take_array(&mut obj, "messages")?;
    let memories = take_array(&mut obj, "memories")?;
    let tasks = take_array(&mut obj, "tasks")?;
    let activity = take_array(&mut obj, "activity")?;
    let runs = take_array(&mut obj, "runs")?;
    let tombstones = take_array(&mut obj, "tombstones")?;
    let total = conversations.len()
        + messages.len()
        + memories.len()
        + tasks.len()
        + activity.len()
        + runs.len()
        + tombstones.len();
    if total > MAX_RECORDS {
        return Err(CoreError::Limit);
    }

    let companion = match obj.remove("companion") {
        Some(Value::Null) => None,
        Some(v) => Some(serde_json::from_value::<Companion>(v)?),
        None => None,
    };
    if let Some(c) = &companion {
        valid_id(&c.id, "Companion")?;
        validate_companion_fields(&c.name, &c.personality, &c.instructions)?;
        if c.version < 1 {
            return Err(invalid("Companion version must be positive"));
        }
    }
    let settings_value = obj.remove("settings").unwrap_or(Value::Null);
    if !settings_value.is_object() {
        return Err(invalid("settings must be an object"));
    }
    let settings: Settings = serde_json::from_value(settings_value)?;
    validate_settings(&settings)?;

    let conversations: Vec<Conversation> = records(conversations)?;
    unique(conversations.iter().map(|c| c.id.as_str()), "Conversation")?;
    for c in &conversations {
        text_valid(&c.title, 160, "Conversation title")?;
    }
    let messages: Vec<Message> = records(messages)?;
    unique(messages.iter().map(|m| m.id.as_str()), "Message")?;
    for m in &messages {
        valid_id(&m.conversation_id, "Conversation")?;
        if m.content.len() > 256 * 1024
            || !matches!(
                m.status.as_str(),
                "complete" | "streaming" | "interrupted" | "failed"
            )
        {
            return Err(invalid("Invalid message or status"));
        }
    }
    let memories: Vec<Memory> = records(memories)?;
    unique(memories.iter().map(|m| m.id.as_str()), "Memory")?;
    for m in &memories {
        validate_memory_fields(&m.content, &m.source, m.confidence)?;
        if m.version < 1 {
            return Err(invalid("Memory version must be positive"));
        }
    }
    let tasks: Vec<Task> = records(tasks)?;
    unique(tasks.iter().map(|t| t.id.as_str()), "Task")?;
    for t in &tasks {
        validate_task_text(&t.title, &t.instructions)?;
        // Validates the trigger and the IANA zone together.
        t.trigger.next_after(at, &t.timezone)?;
        if t.version < 1
            || t.interpretation.len() > 4096
            || t.last_result.as_ref().is_some_and(|r| r.len() > 16 * 1024)
            || !matches!(
                t.state.as_str(),
                "scheduled"
                    | "retrying"
                    | "running"
                    | "paused"
                    | "awaiting_acceptance"
                    | "completed"
                    | "cancelled"
                    | "failed"
            )
        {
            return Err(invalid("Invalid task"));
        }
    }
    let activity: Vec<Activity> = records(activity)?;
    unique(activity.iter().map(|a| a.id.as_str()), "Activity")?;
    for a in &activity {
        text_valid(&a.kind, 80, "Activity kind")?;
        text_valid(&a.summary, 512, "Activity summary")?;
        if let Some(e) = &a.entity_id {
            valid_id(e, "Entity")?;
        }
    }
    let runs: Vec<ImportedRun> = records(runs)?;
    unique(runs.iter().map(|r| r.id.as_str()), "Run")?;
    let task_ids: HashSet<&str> = tasks.iter().map(|t| t.id.as_str()).collect();
    for r in &runs {
        valid_id(&r.task_id, "Task")?;
        if !task_ids.contains(r.task_id.as_str()) {
            return Err(invalid("A run references a task that is not in the file"));
        }
        if r.state.is_empty()
            || r.state.len() > 64
            || r.state.contains('\0')
            || r.result.as_ref().is_some_and(|x| x.len() > 64 * 1024)
        {
            return Err(invalid("Invalid run"));
        }
    }
    let tombstones: Vec<ImportedTombstone> = records(tombstones)?;
    let mut seen = HashSet::new();
    for t in &tombstones {
        valid_id(&t.entity_id, "Tombstone")?;
        if t.entity_type.is_empty()
            || t.entity_type.len() > 64
            || t.entity_type.contains('\0')
            || t.version < 1
        {
            return Err(invalid("Invalid tombstone"));
        }
        if !seen.insert((t.entity_type.as_str(), t.entity_id.as_str())) {
            return Err(invalid("Duplicate tombstone in the file"));
        }
    }
    Ok(Parsed {
        digest,
        exported_at,
        companion,
        settings,
        conversations,
        messages,
        memories,
        tasks,
        activity,
        runs,
        tombstones,
    })
}

#[derive(Default)]
struct Plan {
    counts: Option<RestoreCounts>,
    conversations: Vec<Conversation>,
    messages: Vec<Message>,
    mem_insert: Vec<(Memory, String)>,
    mem_replace: Vec<(Memory, String)>,
    tasks: Vec<Task>,
    runs: Vec<ImportedRun>,
    activity: Vec<Activity>,
    tombstones: Vec<ImportedTombstone>,
    delete_memories: Vec<String>,
    companion: Option<Companion>,
    settings: Option<Settings>,
}

fn row_exists(conn: &Connection, sql: &str, id: &str) -> Result<bool> {
    Ok(conn.query_row(sql, [id], |r| r.get::<_, bool>(0))?)
}

fn newer(a: (i64, i64), b: (i64, i64)) -> bool {
    a.0 > b.0 || (a.0 == b.0 && a.1 > b.1)
}

#[derive(Clone, Copy, PartialEq)]
enum Disposition {
    Add,
    Existing,
    Unsupported,
}

fn build_plan(conn: &Connection, p: &Parsed, opts: &RestoreOptions, at: i64) -> Result<Plan> {
    let mut plan = Plan::default();
    let mut counts = RestoreCounts {
        memories: KindCounts::default(),
        conversations: KindCounts::default(),
        messages: KindCounts::default(),
        tasks: KindCounts::default(),
        runs: KindCounts::default(),
        activity: KindCounts::default(),
        tombstones: KindCounts::default(),
        deleted_by_tombstone: 0,
        past_one_time_paused: 0,
        companion: "none".into(),
        settings: "keep".into(),
    };

    // Tombstones: union of local and imported, higher version wins (tie: later deleted_at).
    let mut local_tombs: HashMap<(String, String), (i64, i64)> = HashMap::new();
    {
        let mut s =
            conn.prepare("SELECT entity_type,entity_id,version,deleted_at FROM tombstones")?;
        let rows = s.query_map([], |r| {
            Ok((
                (r.get::<_, String>(0)?, r.get::<_, String>(1)?),
                (r.get::<_, i64>(2)?, r.get::<_, i64>(3)?),
            ))
        })?;
        for row in rows {
            let (k, v) = row?;
            local_tombs.insert(k, v);
        }
    }
    let mut merged = local_tombs.clone();
    for t in p.tombstones.iter().filter(|t| t.entity_type == "memory") {
        let key = (t.entity_type.clone(), t.entity_id.clone());
        let v = (t.version, t.deleted_at);
        match merged.get(&key) {
            Some(cur) if !newer(v, *cur) => {}
            _ => {
                merged.insert(key, v);
            }
        }
    }
    let tombstoned = |id: &str| merged.contains_key(&("memory".to_string(), id.to_string()));

    // Conversations and messages.
    let file_conversations: HashSet<&str> = p.conversations.iter().map(|c| c.id.as_str()).collect();
    for c in &p.conversations {
        if row_exists(
            conn,
            "SELECT EXISTS(SELECT 1 FROM conversations WHERE id=?1)",
            &c.id,
        )? {
            counts.conversations.skip_existing += 1;
        } else {
            counts.conversations.add += 1;
            plan.conversations.push(c.clone());
        }
    }
    for m in &p.messages {
        if !file_conversations.contains(m.conversation_id.as_str())
            && !row_exists(
                conn,
                "SELECT EXISTS(SELECT 1 FROM conversations WHERE id=?1)",
                &m.conversation_id,
            )?
        {
            return Err(invalid("A message references an unknown conversation"));
        }
        if row_exists(
            conn,
            "SELECT EXISTS(SELECT 1 FROM messages WHERE id=?1)",
            &m.id,
        )? {
            counts.messages.skip_existing += 1;
            continue;
        }
        counts.messages.add += 1;
        let mut m = m.clone();
        if m.status == "streaming" {
            m.status = "interrupted".into();
        }
        plan.messages.push(m);
    }

    // Tombstone records themselves, plus local memories they delete.
    for t in &p.tombstones {
        if t.entity_type != "memory" {
            counts.tombstones.skip_unsupported += 1;
            continue;
        }
        let key = (t.entity_type.clone(), t.entity_id.clone());
        let v = (t.version, t.deleted_at);
        let live: Option<i64> = conn
            .query_row(
                "SELECT version FROM memories WHERE id=?1",
                [&t.entity_id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(live_version) = live {
            if t.version > live_version {
                plan.delete_memories.push(t.entity_id.clone());
                counts.deleted_by_tombstone += 1;
            } else {
                // A newer live local memory outranks an older tombstone.
                counts.tombstones.skip_existing += 1;
                continue;
            }
        }
        if local_tombs.get(&key).is_none_or(|cur| newer(v, *cur)) {
            counts.tombstones.add += 1;
            plan.tombstones.push(t.clone());
        } else {
            counts.tombstones.skip_existing += 1;
        }
    }

    // Memories. Duplicate detection must not depend on file order or on rows this very restore
    // deletes or rewrites, otherwise a second restore of the same file would not be a no-op.
    // So work out the replaced/deleted local ids first, and compare against the post-merge state.
    let mut excluded: HashSet<String> = plan.delete_memories.iter().cloned().collect();
    let mut active_fingerprints: HashSet<String> = HashSet::new();
    let mut local_versions: HashMap<&str, Option<i64>> = HashMap::new();
    for m in &p.memories {
        let local: Option<i64> = conn
            .query_row("SELECT version FROM memories WHERE id=?1", [&m.id], |r| {
                r.get(0)
            })
            .optional()?;
        local_versions.insert(&m.id, local);
        let live = !tombstoned(&m.id) && m.expires_at.is_none_or(|e| e > at);
        if live && local.is_some_and(|v| m.version > v) {
            excluded.insert(m.id.clone());
            if !m.archived {
                active_fingerprints.insert(memory_fingerprint(&m.kind, &m.content));
            }
        }
    }
    for m in &p.memories {
        if tombstoned(&m.id) {
            counts.memories.skip_tombstoned += 1;
            continue;
        }
        if m.expires_at.is_some_and(|e| e <= at) {
            counts.memories.skip_expired += 1;
            continue;
        }
        let fingerprint = memory_fingerprint(&m.kind, &m.content);
        match local_versions[m.id.as_str()] {
            Some(v) if m.version > v => {
                counts.memories.replace += 1;
                plan.mem_replace.push((m.clone(), fingerprint));
            }
            Some(_) => counts.memories.skip_existing += 1,
            None => {
                let mut duplicate = active_fingerprints.contains(&fingerprint);
                if !duplicate {
                    let mut s = conn.prepare_cached(
                        "SELECT id FROM memories WHERE fingerprint=?1 AND archived=0 AND (expires_at IS NULL OR expires_at>?2)",
                    )?;
                    let ids = s.query_map(params![fingerprint, at], |r| r.get::<_, String>(0))?;
                    for id in ids {
                        if !excluded.contains(&id?) {
                            duplicate = true;
                            break;
                        }
                    }
                }
                if duplicate {
                    counts.memories.skip_duplicate += 1;
                } else {
                    counts.memories.add += 1;
                    if !m.archived {
                        active_fingerprints.insert(fingerprint.clone());
                    }
                    plan.mem_insert.push((m.clone(), fingerprint));
                }
            }
        }
    }

    // Tasks: device reminders only. Brief tasks are managed by settings (sync_brief_task).
    let mut disposition: HashMap<&str, Disposition> = HashMap::new();
    for src in &p.tasks {
        if src.execution_authority != "device" || src.action != "reminder" {
            counts.tasks.skip_unsupported += 1;
            disposition.insert(&src.id, Disposition::Unsupported);
            continue;
        }
        if row_exists(
            conn,
            "SELECT EXISTS(SELECT 1 FROM tasks WHERE id=?1)",
            &src.id,
        )? {
            counts.tasks.skip_existing += 1;
            disposition.insert(&src.id, Disposition::Existing);
            continue;
        }
        let mut t = src.clone();
        match src.state.as_str() {
            "completed" | "cancelled" | "failed" => t.next_run_at = None,
            "paused" | "awaiting_acceptance" => t.next_run_at = t.next_run_at.filter(|n| *n > at),
            _ => match t.trigger.next_after(at, &t.timezone)? {
                Some(next) => {
                    t.next_run_at = Some(next);
                    // Without a lease on this device a restored task cannot still be running.
                    if t.state == "running" {
                        t.state = "scheduled".into();
                    }
                }
                None => {
                    t.state = "paused".into();
                    t.next_run_at = None;
                    counts.past_one_time_paused += 1;
                }
            },
        }
        counts.tasks.add += 1;
        disposition.insert(&src.id, Disposition::Add);
        plan.tasks.push(t);
    }

    // Runs: only for tasks this restore adds.
    let mut seen_occurrence: HashSet<(&str, i64)> = HashSet::new();
    for r in &p.runs {
        match disposition.get(r.task_id.as_str()) {
            Some(Disposition::Add) => {}
            Some(Disposition::Existing) => {
                counts.runs.skip_existing += 1;
                continue;
            }
            _ => {
                counts.runs.skip_unsupported += 1;
                continue;
            }
        }
        if row_exists(
            conn,
            "SELECT EXISTS(SELECT 1 FROM task_runs WHERE id=?1)",
            &r.id,
        )? {
            counts.runs.skip_existing += 1;
            continue;
        }
        if !seen_occurrence.insert((r.task_id.as_str(), r.occurrence_at)) {
            counts.runs.skip_duplicate += 1;
            continue;
        }
        let mut r = r.clone();
        if r.state == "running" {
            r.state = "cancelled".into();
        }
        counts.runs.add += 1;
        plan.runs.push(r);
    }

    // Activity.
    for a in &p.activity {
        if row_exists(
            conn,
            "SELECT EXISTS(SELECT 1 FROM activity WHERE id=?1)",
            &a.id,
        )? {
            counts.activity.skip_existing += 1;
        } else {
            counts.activity.add += 1;
            plan.activity.push(a.clone());
        }
    }

    // Companion and settings.
    let local_companion: Option<Companion> = conn
        .query_row("SELECT body FROM companion WHERE singleton=1", [], |r| {
            r.get::<_, String>(0)
        })
        .optional()?
        .map(crate::store::decode::<Companion>)
        .transpose()?;
    if let Some(imported) = &p.companion {
        match local_companion {
            None => {
                counts.companion = "add".into();
                plan.companion = Some(imported.clone());
            }
            Some(local) => {
                let same = local.name == imported.name
                    && local.personality == imported.personality
                    && local.instructions == imported.instructions;
                if opts.replace_profile && !same {
                    counts.companion = "replace".into();
                    plan.companion = Some(Companion {
                        id: local.id,
                        name: imported.name.trim().into(),
                        personality: imported.personality.clone(),
                        instructions: imported.instructions.clone(),
                        created_at: local.created_at,
                        updated_at: at,
                        version: local.version + 1,
                    });
                } else {
                    counts.companion = "keep".into();
                }
            }
        }
    }
    let local_settings: Option<String> = conn
        .query_row("SELECT body FROM settings WHERE id=1", [], |r| r.get(0))
        .optional()?;
    let local_value = match local_settings {
        Some(body) => serde_json::to_value(crate::store::decode::<Settings>(body)?)?,
        None => serde_json::to_value(Settings::default())?,
    };
    if opts.replace_profile && local_value != serde_json::to_value(&p.settings)? {
        counts.settings = "replace".into();
        plan.settings = Some(p.settings.clone());
    }
    plan.counts = Some(counts);
    Ok(plan)
}

impl Plan {
    fn counts(&self) -> &RestoreCounts {
        self.counts.as_ref().expect("plan always carries counts")
    }

    fn changed(&self) -> bool {
        let c = self.counts();
        [
            &c.memories,
            &c.conversations,
            &c.messages,
            &c.tasks,
            &c.runs,
            &c.activity,
            &c.tombstones,
        ]
        .iter()
        .any(|k| k.add + k.replace > 0)
            || c.deleted_by_tombstone > 0
            || self.companion.is_some()
            || self.settings.is_some()
    }
}

fn apply(tx: &Transaction<'_>, plan: &Plan, at: i64) -> Result<()> {
    for c in &plan.conversations {
        tx.execute(
            "INSERT INTO conversations(id,title,created_at,updated_at) VALUES(?1,?2,?3,?4)",
            params![c.id, c.title, c.created_at, c.updated_at],
        )?;
    }
    for m in &plan.messages {
        let mut m = m.clone();
        tx.execute(
            "INSERT INTO messages(id,conversation_id,created_at,body) VALUES(?1,?2,?3,?4)",
            params![
                m.id,
                m.conversation_id,
                m.created_at,
                serde_json::to_string(&m)?
            ],
        )?;
        m.sequence = tx.last_insert_rowid();
        tx.execute(
            "UPDATE messages SET body=?1 WHERE id=?2",
            params![serde_json::to_string(&m)?, m.id],
        )?;
    }
    for (m, fingerprint) in &plan.mem_insert {
        tx.execute(
            "INSERT INTO memories(id,content,body,fingerprint,sensitive,archived,expires_at,updated_at,version) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                m.id,
                m.content,
                serde_json::to_string(m)?,
                fingerprint,
                m.sensitive,
                m.archived,
                m.expires_at,
                m.updated_at,
                m.version
            ],
        )?;
    }
    for (m, fingerprint) in &plan.mem_replace {
        tx.execute(
            "UPDATE memories SET content=?2,body=?3,fingerprint=?4,sensitive=?5,archived=?6,expires_at=?7,updated_at=?8,version=?9 WHERE id=?1",
            params![
                m.id,
                m.content,
                serde_json::to_string(m)?,
                fingerprint,
                m.sensitive,
                m.archived,
                m.expires_at,
                m.updated_at,
                m.version
            ],
        )?;
    }
    for t in &plan.tasks {
        tx.execute(
            "INSERT INTO tasks(id,state,next_run_at,body,version,authority) VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                t.id,
                t.state,
                t.next_run_at,
                serde_json::to_string(t)?,
                t.version,
                t.execution_authority
            ],
        )?;
    }
    for r in &plan.runs {
        tx.execute(
            "INSERT INTO task_runs(id,task_id,occurrence_at,state,lease_token,lease_expires_at,attempts,result,completed_at) VALUES(?1,?2,?3,?4,?5,0,?6,?7,?8)",
            params![
                r.id,
                r.task_id,
                r.occurrence_at,
                r.state,
                Uuid::new_v4().to_string(),
                r.attempts,
                r.result,
                r.completed_at
            ],
        )?;
    }
    for a in &plan.activity {
        tx.execute(
            "INSERT INTO activity(id,kind,summary,created_at,entity_id) VALUES(?1,?2,?3,?4,?5)",
            params![a.id, a.kind, a.summary, a.created_at, a.entity_id],
        )?;
    }
    if let Some(c) = &plan.companion {
        tx.execute(
            "INSERT INTO companion(singleton,body) VALUES(1,?1) ON CONFLICT(singleton) DO UPDATE SET body=excluded.body",
            [serde_json::to_string(c)?],
        )?;
    }
    if let Some(s) = &plan.settings {
        tx.execute(
            "INSERT INTO settings(id,body) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET body=excluded.body",
            [serde_json::to_string(s)?],
        )?;
        if !s.proactive_enabled {
            tx.execute(
                "UPDATE notifications SET acknowledged_at=?1,delivery_outcome='disabled' WHERE acknowledged_at IS NULL",
                [at],
            )?;
        }
    }
    // Tombstones last, so deletions always win over anything imported above.
    for id in &plan.delete_memories {
        tx.execute("DELETE FROM memories WHERE id=?1", [id])?;
    }
    for t in &plan.tombstones {
        tx.execute(
            "INSERT INTO tombstones(entity_type,entity_id,deleted_at,version) VALUES(?1,?2,?3,?4) ON CONFLICT(entity_type,entity_id) DO UPDATE SET deleted_at=excluded.deleted_at,version=excluded.version",
            params![t.entity_type, t.entity_id, t.deleted_at, t.version],
        )?;
    }
    tx.execute(
        "UPDATE metadata SET value=value+1 WHERE key='memory_epoch'",
        [],
    )?;
    let c = plan.counts();
    let summary = format!(
        "Data restored from an export: {} memories, {} conversations, {} messages, {} tasks, {} runs, {} activity, {} tombstones added; {} memories replaced; {} memories deleted by tombstone",
        c.memories.add,
        c.conversations.add,
        c.messages.add,
        c.tasks.add,
        c.runs.add,
        c.activity.add,
        c.tombstones.add,
        c.memories.replace,
        c.deleted_by_tombstone
    );
    tx.execute(
        "INSERT INTO activity(id,kind,summary,created_at,entity_id) VALUES(?1,'data_restored',?2,?3,NULL)",
        params![Uuid::new_v4().to_string(), summary, at],
    )?;
    Ok(())
}

impl Engine {
    /// Read-only: validate `bytes` and report what a restore would do.
    pub fn restore_preview(
        &self,
        bytes: &[u8],
        options: &RestoreOptions,
    ) -> Result<RestorePreview> {
        let at = now();
        let parsed = parse(bytes, at)?;
        let plan = build_plan(&self.conn, &parsed, options, at)?;
        let c = plan.counts().clone();
        Ok(RestorePreview {
            digest: parsed.digest,
            schema_version: 1,
            exported_at: parsed.exported_at,
            memories: c.memories,
            conversations: c.conversations,
            messages: c.messages,
            tasks: c.tasks,
            runs: c.runs,
            activity: c.activity,
            tombstones: c.tombstones,
            deleted_by_tombstone: c.deleted_by_tombstone,
            past_one_time_paused: c.past_one_time_paused,
            companion: c.companion,
            settings: c.settings,
        })
    }

    /// Apply `bytes` atomically. `expected_digest` must be the digest from the preview the user
    /// confirmed; any difference is a [`CoreError::Conflict`].
    pub fn restore(
        &mut self,
        bytes: &[u8],
        options: &RestoreOptions,
        expected_digest: &str,
    ) -> Result<RestoreReport> {
        if bytes.len() > MAX_RESTORE_BYTES {
            return Err(CoreError::Limit);
        }
        if !digest_hex(bytes).eq_ignore_ascii_case(expected_digest.trim()) {
            return Err(CoreError::Conflict);
        }
        let at = now();
        let parsed = parse(bytes, at)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let plan = build_plan(&tx, &parsed, options, at)?;
        let changed = plan.changed();
        if changed {
            apply(&tx, &plan, at)?;
        }
        tx.commit()?;
        if plan.settings.is_some() {
            self.sync_brief_task(at)?;
        }
        if changed {
            self.conn
                .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        }
        let c = plan.counts().clone();
        Ok(RestoreReport {
            applied_at: at,
            memories: c.memories,
            conversations: c.conversations,
            messages: c.messages,
            tasks: c.tasks,
            runs: c.runs,
            activity: c.activity,
            tombstones: c.tombstones,
            deleted_by_tombstone: c.deleted_by_tombstone,
            past_one_time_paused: c.past_one_time_paused,
            companion: c.companion,
            settings: c.settings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Value {
        serde_json::json!({
            "schema_version": 1, "exported_at": 1, "companion": null,
            "settings": serde_json::to_value(Settings::default()).unwrap(),
            "conversations": [], "messages": [], "memories": [], "tasks": [], "activity": [],
            "runs": [], "tombstones": [], "credentials_included": false, "scope": "local"
        })
    }

    fn preview(v: &Value) -> Result<RestorePreview> {
        Engine::open(":memory:")
            .unwrap()
            .restore_preview(&serde_json::to_vec(v).unwrap(), &RestoreOptions::default())
    }

    #[test]
    fn minimal_file_previews_and_digest_is_sha256_of_input() {
        let bytes = serde_json::to_vec(&base()).unwrap();
        let p = Engine::open(":memory:")
            .unwrap()
            .restore_preview(&bytes, &RestoreOptions::default())
            .unwrap();
        assert_eq!(p.digest, digest_hex(&bytes));
        assert_eq!(p.companion, "none");
        assert_eq!(p.settings, "keep");
    }

    #[test]
    fn rejects_structural_violations() {
        let mut v = base();
        v["schema_version"] = 2.into();
        assert!(matches!(preview(&v), Err(CoreError::NewerSchema)));
        let mut v = base();
        v["schema_version"] = 0.into();
        assert!(matches!(preview(&v), Err(CoreError::Invalid(_))));
        let mut v = base();
        v["credentials_included"] = true.into();
        assert!(matches!(preview(&v), Err(CoreError::Invalid(_))));
        let mut v = base();
        v["extra"] = 1.into();
        assert!(matches!(preview(&v), Err(CoreError::Invalid(_))));
        let mut v = base();
        v.as_object_mut().unwrap().remove("tasks");
        assert!(matches!(preview(&v), Err(CoreError::Invalid(_))));
        let mut v = base();
        v["settings"]["share_sensitive"] = true.into();
        assert!(preview(&v).is_err());
        let mut v = base();
        v["settings"]["free_only"] = false.into();
        assert!(preview(&v).is_err());
        let e = Engine::open(":memory:").unwrap();
        assert!(matches!(
            e.restore_preview(
                &vec![b' '; MAX_RESTORE_BYTES + 1],
                &RestoreOptions::default()
            ),
            Err(CoreError::Limit)
        ));
        assert!(
            e.restore_preview(&[0xff, 0xfe], &RestoreOptions::default())
                .is_err()
        );
        assert!(
            e.restore_preview(b"[]", &RestoreOptions::default())
                .is_err()
        );
    }

    #[test]
    fn rejects_bad_ids_duplicates_and_orphans() {
        let conv = |id: &str| serde_json::json!({"id": id, "title": "t", "created_at": 1, "updated_at": 1});
        let mut v = base();
        v["conversations"] = serde_json::json!([conv("a"), conv("a")]);
        assert!(preview(&v).is_err());
        let mut v = base();
        v["conversations"] = serde_json::json!([conv("")]);
        assert!(preview(&v).is_err());
        let mut v = base();
        v["conversations"] = serde_json::json!([conv(&"x".repeat(129))]);
        assert!(preview(&v).is_err());
        let mut v = base();
        v["messages"] = serde_json::json!([{"id":"m","conversation_id":"nope","role":"user","content":"x","status":"complete","created_at":1}]);
        assert!(preview(&v).is_err());
        let mut v = base();
        v["runs"] = serde_json::json!([{"id":"r","task_id":"nope","occurrence_at":1,"state":"completed","attempts":1,"result":null,"completed_at":null}]);
        assert!(preview(&v).is_err());
    }
}
