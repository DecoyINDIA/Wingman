use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;
use tokio::sync::watch;
use zeroize::Zeroizing;

/// Only the HTTP transport may expose this value. Debug never includes the secret.
/// It deliberately does not implement Serialize or Display.
#[derive(Clone)]
pub struct SecretString(Zeroizing<String>);

impl From<String> for SecretString {
    fn from(value: String) -> Self {
        Self(Zeroizing::new(value))
    }
}

impl<'de> Deserialize<'de> for SecretString {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::from)
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretString([REDACTED])")
    }
}

impl SecretString {
    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    OpenRouter,
    OpenAiCompatible,
    Gemini,
}

/// Provider configuration is deserializable for a coarse FFI call. Never persist
/// this JSON; Android stores the key separately in its Keystore-backed vault.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatewayConfig {
    pub protocol: Protocol,
    pub endpoint: String,
    pub api_key: SecretString,
    #[serde(default)]
    pub model: String,
    #[serde(default = "default_true")]
    pub free_only: bool,
    #[serde(default)]
    pub allow_personal_data: bool,
    #[serde(default)]
    pub limits: Limits,
}

fn default_true() -> bool {
    true
}

impl fmt::Debug for GatewayConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GatewayConfig")
            .field("protocol", &self.protocol)
            .field("endpoint", &"[REDACTED]")
            .field("api_key", &self.api_key)
            .field("model", &"[REDACTED]")
            .field("free_only", &self.free_only)
            .field("allow_personal_data", &self.allow_personal_data)
            .field("limits", &self.limits)
            .finish()
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub connect_timeout_ms: u64,
    pub total_timeout_ms: u64,
    pub idle_timeout_ms: u64,
    pub max_request_bytes: usize,
    pub max_response_bytes: usize,
    pub max_frame_bytes: usize,
    pub max_catalog_bytes: usize,
    pub max_output_tokens: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            connect_timeout_ms: 10_000,
            total_timeout_ms: 120_000,
            idle_timeout_ms: 30_000,
            max_request_bytes: 262_144,
            max_response_bytes: 8_388_608,
            max_frame_bytes: 65_536,
            max_catalog_bytes: 8_388_608,
            max_output_tokens: 16_384,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

// Do not make request content printable through an accidentally derived Debug.
impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Message")
            .field("role", &self.role)
            .field("content", &"[REDACTED]")
            .finish()
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationRequest {
    pub messages: Vec<Message>,
    pub max_output_tokens: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Capabilities {
    pub text: bool,
    pub streaming: bool,
    pub tools: bool,
    pub vision: bool,
    pub structured_output: bool,
    pub embeddings: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PricingStatus {
    VerifiedZero,
    NonZero,
    Unknown,
}

/// Capabilities describe catalog metadata, not implemented gateway features.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub context_window: Option<u64>,
    pub capabilities: Capabilities,
    pub pricing: PricingStatus,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct KeyValidation {
    /// True only when a provider-specific authenticated endpoint accepted it.
    pub authenticated: bool,
    /// Discovery never pretends to be a successful billable generation probe.
    pub generation_tested: bool,
    pub free_tier_account: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Usage {
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
}

impl Usage {
    pub(crate) fn merge(&mut self, other: &Self) {
        if other.input_tokens.is_some() {
            self.input_tokens = other.input_tokens;
        }
        if other.output_tokens.is_some() {
            self.output_tokens = other.output_tokens;
        }
        if other.total_tokens.is_some() {
            self.total_tokens = other.total_tokens;
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    Stop,
    Length,
    ContentFilter,
    Other,
}

#[derive(Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamEvent {
    TextDelta { text: String },
    Usage { usage: Usage },
    Finished { reason: FinishReason },
}

impl fmt::Debug for StreamEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TextDelta { .. } => f.write_str("TextDelta([REDACTED])"),
            Self::Usage { usage } => f.debug_tuple("Usage").field(usage).finish(),
            Self::Finished { reason } => f.debug_tuple("Finished").field(reason).finish(),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidConfig,
    InvalidRequest,
    Unauthorized,
    PermissionDenied,
    PolicyHold,
    ConsentRequired,
    PaidUsageDisabled,
    UnverifiedPricing,
    ModelUnavailable,
    UnsupportedCapability,
    RateLimited,
    ProviderUnavailable,
    Network,
    Timeout,
    Cancelled,
    ConsumerClosed,
    ResponseTooLarge,
    MalformedResponse,
    TruncatedStream,
    RedirectBlocked,
    EndpointBlocked,
    ContentBlocked,
}

/// The message is selected locally; raw provider bodies, URLs, and secrets are
/// never propagated into errors. Retryable is advisory, never an automatic retry.
#[derive(Clone, Debug, Serialize, thiserror::Error, PartialEq, Eq)]
#[error("{message}")]
pub struct ProviderError {
    pub code: ErrorCode,
    pub message: &'static str,
    pub retryable: bool,
    pub retry_after_seconds: Option<u64>,
}

impl ProviderError {
    pub(crate) fn new(code: ErrorCode) -> Self {
        let (message, retryable) = match code {
            ErrorCode::InvalidConfig => ("Check the provider configuration.", false),
            ErrorCode::InvalidRequest => (
                "The request exceeds limits or uses an unsupported message format.",
                false,
            ),
            ErrorCode::Unauthorized => (
                "The provider did not accept this API key. Reconnect the account.",
                false,
            ),
            ErrorCode::PermissionDenied => (
                "This account does not have permission for the request.",
                false,
            ),
            ErrorCode::PolicyHold => (
                "This provider is disabled for consumer companion use pending eligibility review.",
                false,
            ),
            ErrorCode::ConsentRequired => (
                "Authorize sending selected conversation context to this provider first.",
                false,
            ),
            ErrorCode::PaidUsageDisabled => (
                "Paid requests are disabled until an authorized budget is available.",
                false,
            ),
            ErrorCode::UnverifiedPricing => (
                "No current authoritative zero-price route is available. No generation request was sent.",
                false,
            ),
            ErrorCode::ModelUnavailable => (
                "The selected model is unavailable in this account's current catalog.",
                false,
            ),
            ErrorCode::UnsupportedCapability => (
                "This gateway does not yet support the requested model capability.",
                false,
            ),
            ErrorCode::RateLimited => (
                "The provider rate limit was reached. Retry later; no fallback was used.",
                true,
            ),
            ErrorCode::ProviderUnavailable => (
                "The provider is unavailable. Check status before retrying.",
                true,
            ),
            ErrorCode::Network => (
                "The provider connection failed. A partial request may have been processed.",
                true,
            ),
            ErrorCode::Timeout => (
                "The request timed out. A partial request may have been processed.",
                true,
            ),
            ErrorCode::Cancelled => (
                "The request was cancelled. Remote processing may already have occurred.",
                false,
            ),
            ErrorCode::ConsumerClosed => ("The response consumer closed before completion.", false),
            ErrorCode::ResponseTooLarge => (
                "The provider response exceeded the configured size limit.",
                false,
            ),
            ErrorCode::MalformedResponse => (
                "The provider returned an invalid or unsupported response.",
                false,
            ),
            ErrorCode::TruncatedStream => (
                "The connection ended before a complete response was confirmed.",
                true,
            ),
            ErrorCode::RedirectBlocked => (
                "The provider attempted a redirect; credentials were not forwarded.",
                false,
            ),
            ErrorCode::EndpointBlocked => (
                "This endpoint is outside the permitted public HTTPS network boundary.",
                false,
            ),
            ErrorCode::ContentBlocked => {
                ("The provider declined to generate this response.", false)
            }
        };
        Self {
            code,
            message,
            retryable,
            retry_after_seconds: None,
        }
    }
}

/// Cloneable cancellation with no missed wakeup between checking and subscribing.
#[derive(Clone, Debug)]
pub struct Cancellation {
    sender: watch::Sender<bool>,
}

impl Default for Cancellation {
    fn default() -> Self {
        Self::new()
    }
}

impl Cancellation {
    pub fn new() -> Self {
        let (sender, _) = watch::channel(false);
        Self { sender }
    }

    pub fn cancel(&self) {
        self.sender.send_replace(true);
    }

    pub fn is_cancelled(&self) -> bool {
        *self.sender.borrow()
    }

    pub async fn cancelled(&self) {
        let mut receiver = self.sender.subscribe();
        loop {
            if *receiver.borrow_and_update() {
                return;
            }
            if receiver.changed().await.is_err() {
                return;
            }
        }
    }
}
