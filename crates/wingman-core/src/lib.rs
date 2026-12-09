#![forbid(unsafe_code)]
//! Provider-independent companion state and deterministic policy.

pub mod brief;
pub mod context;
pub mod conversation;
pub mod export;
pub mod memory;
pub mod migrate;
pub mod models;
pub mod policy;
pub mod restore;
pub mod router;
pub mod scam;
pub mod schedule;
pub mod sensitive;
pub mod store;
pub mod tasks;

pub use models::*;
pub use store::Engine;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("Invalid input: {0}")]
    Invalid(String),
    #[error("The record changed. Refresh before trying again.")]
    Conflict,
    #[error("The requested record was not found.")]
    NotFound,
    #[error("This action is not authorized: {0}")]
    Denied(String),
    #[error("Storage could not complete the operation.")]
    Storage(#[from] rusqlite::Error),
    #[error("Stored data has an unsupported format.")]
    Data(#[from] serde_json::Error),
    #[error("The database was created by a newer Wingman version.")]
    NewerSchema,
    #[error("The operation exceeds its resource limit.")]
    Limit,
}

impl CoreError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "invalid_input",
            Self::Conflict => "conflict",
            Self::NotFound => "not_found",
            Self::Denied(_) => "permission_denied",
            Self::Storage(_) => "storage_error",
            Self::Data(_) => "data_error",
            Self::NewerSchema => "newer_schema",
            Self::Limit => "resource_limit",
        }
    }
}

pub type Result<T> = std::result::Result<T, CoreError>;

pub fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

pub(crate) fn text_valid(value: &str, max: usize, field: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > max || value.contains('\0') {
        return Err(CoreError::Invalid(format!(
            "{field} must be nonempty and at most {max} bytes"
        )));
    }
    Ok(())
}
