use serde::{Deserialize, Serialize};
use uuid::Uuid;
use wingman_core::schedule::Trigger;

pub type Result<T> = std::result::Result<T, ServiceError>;

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("Check the request fields and schedule.")]
    Invalid,
    #[error("The resource was not found.")]
    NotFound,
    #[error("The resource was deleted; this request cannot recreate it.")]
    Gone,
    #[error("The version or execution lease is no longer current.")]
    Conflict,
    #[error("The execution service is paused.")]
    Stopped,
    #[error("The configured service limit was reached.")]
    Limit,
    #[error("The synchronization epoch changed. A fresh synchronization is required.")]
    EpochMismatch,
    #[error(
        "The database is unavailable. A write outcome may be uncertain; inspect state and reuse the creation idempotency key when retrying."
    )]
    Database,
    #[error("The database schema is missing, incompatible, or has a changed migration checksum.")]
    Schema,
    #[error("Server configuration is missing or unsafe.")]
    Config,
}

// Raw database errors can contain query parameters and connection details.
impl From<tokio_postgres::Error> for ServiceError {
    fn from(_: tokio_postgres::Error) -> Self {
        Self::Database
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskInput {
    pub title: String,
    pub body: String,
    pub timezone: String,
    pub trigger: Trigger,
}

impl TaskInput {
    pub fn validate(&self, now: i64) -> Result<i64> {
        if self.title.trim().is_empty()
            || self.title.len() > 1024
            || self.title.chars().count() > 256
            || self.body.trim().is_empty()
            || self.body.len() > 16_384
            || self.body.chars().count() > 4096
            || self.timezone.len() > 100
            || self.title.chars().any(char::is_control)
            || self
                .body
                .chars()
                .any(|c| c.is_control() && c != '\n' && c != '\t')
        {
            return Err(ServiceError::Invalid);
        }
        let next = self
            .trigger
            .next_after(now, &self.timezone)
            .map_err(|_| ServiceError::Invalid)?
            .ok_or(ServiceError::Invalid)?;
        if next > now.saturating_add(366 * 86_400) {
            return Err(ServiceError::Invalid);
        }
        Ok(next)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTask {
    pub idempotency_key: Uuid,
    pub task: TaskInput,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateTask {
    pub expected_version: i64,
    pub task: TaskInput,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionRequest {
    pub expected_version: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StopRequest {
    pub stopped: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TaskRecord {
    pub id: Uuid,
    pub version: i64,
    pub title: String,
    pub body: String,
    pub timezone: String,
    pub trigger: Trigger,
    pub execution_authority: String,
    pub state: String,
    pub next_occurrence_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct RunRecord {
    pub id: Uuid,
    pub task_id: Uuid,
    pub task_version: i64,
    pub occurrence_at: i64,
    pub state: String,
    pub attempts: i16,
    pub lease_generation: i64,
    pub lease_until: Option<i64>,
    pub failure_code: Option<String>,
    pub finished_at: Option<i64>,
}

/// Lease credentials never cross the public API. No Debug on private task text.
pub struct Lease {
    pub run_id: Uuid,
    pub task_id: Uuid,
    pub task_version: i64,
    pub generation: i64,
    pub token: Uuid,
    pub occurrence_at: i64,
    pub expires_at: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Change {
    pub revision: i64,
    pub task_id: Option<Uuid>,
    pub kind: String,
    pub data: serde_json::Value,
    pub changed_at: i64,
}

#[derive(Serialize, Deserialize)]
pub struct SyncPage {
    pub epoch: Uuid,
    pub next_cursor: i64,
    pub has_more: bool,
    pub changes: Vec<Change>,
}

#[derive(Serialize)]
pub struct TaskPage {
    pub tasks: Vec<TaskRecord>,
    pub next_after: Option<Uuid>,
}

#[derive(Serialize)]
pub struct ServiceStatus {
    pub schema_version: i32,
    pub epoch: Uuid,
    pub stopped: bool,
    pub revision: i64,
    pub mode: &'static str,
}

#[derive(Clone, Copy)]
pub enum TaskControl {
    Pause,
    Resume,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    Created,
    AlreadyCompleted,
}
