use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Companion {
    pub id: String,
    pub name: String,
    pub personality: String,
    pub instructions: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub version: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompanionInput {
    pub name: String,
    #[serde(default)]
    pub personality: String,
    #[serde(default)]
    pub instructions: String,
    pub expected_version: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Message {
    #[serde(default)]
    pub sequence: i64,
    pub id: String,
    pub conversation_id: String,
    pub role: Role,
    pub content: String,
    pub status: String,
    pub created_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MemoryKind {
    Working,
    Episodic,
    Semantic,
    Procedural,
    Prospective,
    Knowledge,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Memory {
    pub id: String,
    pub kind: MemoryKind,
    pub content: String,
    pub source: String,
    pub confidence: f64,
    pub confirmed: bool,
    pub sensitive: bool,
    pub pinned: bool,
    pub created_at: i64,
    pub updated_at: i64,
    pub expires_at: Option<i64>,
    pub archived: bool,
    pub version: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemoryInput {
    pub id: Option<String>,
    pub expected_version: Option<i64>,
    pub kind: MemoryKind,
    pub content: String,
    pub source: String,
    pub confidence: f64,
    #[serde(default)]
    pub confirmed: bool,
    #[serde(default)]
    pub sensitive: bool,
    #[serde(default)]
    pub pinned: bool,
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub archived: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub memory_enabled: bool,
    pub proactive_enabled: bool,
    pub timezone: String,
    pub quiet_start_hour: u8,
    pub quiet_end_hour: u8,
    pub daily_notification_limit: u32,
    pub paused_until: Option<i64>,
    pub share_sensitive: bool,
    pub remote_ai_enabled: bool,
    pub free_only: bool,
    pub autonomy: String,
    #[serde(default)]
    pub brief_enabled: bool,
    #[serde(default = "default_brief_time_minutes")]
    pub brief_time_minutes: u16,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub keep_sensitive_local: bool,
    #[serde(default = "default_true")]
    pub prefer_on_device: bool,
    #[serde(default)]
    pub auto_fallback_on_limit: bool,
}

fn default_brief_time_minutes() -> u16 {
    8 * 60
}

fn default_language() -> String {
    "en".into()
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            memory_enabled: true,
            proactive_enabled: false,
            timezone: "UTC".into(),
            quiet_start_hour: 22,
            quiet_end_hour: 8,
            daily_notification_limit: 3,
            paused_until: None,
            share_sensitive: false,
            remote_ai_enabled: false,
            free_only: true,
            autonomy: "manual".into(),
            brief_enabled: false,
            brief_time_minutes: default_brief_time_minutes(),
            language: default_language(),
            keep_sensitive_local: false,
            prefer_on_device: default_true(),
            auto_fallback_on_limit: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema_version: u32,
    pub companion: Option<Companion>,
    pub conversations: Vec<Conversation>,
    pub memory_count: u64,
    pub active_task_count: u64,
    pub pending_notification_count: u64,
    pub settings: Settings,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Activity {
    pub id: String,
    pub kind: String,
    pub summary: String,
    pub created_at: i64,
    pub entity_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Context {
    pub system: String,
    pub messages: Vec<Message>,
    pub memories: Vec<Memory>,
    pub memory_epoch: i64,
}
