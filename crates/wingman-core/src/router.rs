//! Deterministic Free AI Ladder router (ADR-007).
//!
//! Routing rules are enforced in Rust outside the model:
//! 1. Local fast path (reminders, memory lookup, today summary, brief, search) -> `Rung0`.
//! 2. Sensitive detection + sensitive-memory guard: redact before any remote payload;
//!    if `keep_sensitive_local` is enabled, route to `Rung1` or refuse with `KeepLocalUnavailable`.
//! 3. User's route order (`Rung1` first when installed by default, or `Rung2` first).
//! 4. Approved fallback only: never fall back silently on OpenRouter daily limit, and never
//!    route to a priced (`NonZero`) or `Unknown`-price model.

use crate::sensitive::{SensitiveKind, notice_for_kinds, redact_with_language};
use crate::{Context, CoreError, Memory, Role, Settings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;

pub const DEFAULT_OPENROUTER_DAILY_LIMIT: u32 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rung {
    Rung0,
    Rung1,
    Rung2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalFastPath {
    Reminder,
    MemoryLookup,
    TodaySummary,
    DailyBrief,
    Search,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutePricing {
    VerifiedZero,
    NonZero,
    Unknown,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnDeviceStatus {
    pub installed: bool,
    pub eligible: bool,
}

impl OnDeviceStatus {
    pub fn is_ready(&self) -> bool {
        self.installed && self.eligible
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteRouteStatus {
    pub configured: bool,
    pub allow_personal_data: bool,
    pub pricing: RoutePricing,
    pub data_collection_denied: bool,
    pub daily_requests_used: u32,
    pub daily_request_limit: u32,
    pub limit_reached_from_provider: bool,
}

impl Default for RemoteRouteStatus {
    fn default() -> Self {
        Self {
            configured: false,
            allow_personal_data: false,
            pricing: RoutePricing::Unknown,
            data_collection_denied: true,
            daily_requests_used: 0,
            daily_request_limit: DEFAULT_OPENROUTER_DAILY_LIMIT,
            limit_reached_from_provider: false,
        }
    }
}

impl RemoteRouteStatus {
    pub fn is_limit_reached(&self) -> bool {
        self.limit_reached_from_provider
            || (self.daily_request_limit > 0
                && self.daily_requests_used >= self.daily_request_limit)
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RouteMessage {
    pub role: Role,
    pub content: String,
}

impl fmt::Debug for RouteMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RouteMessage")
            .field("role", &self.role)
            .field("content", &"[REDACTED]")
            .finish()
    }
}

impl From<&crate::Message> for RouteMessage {
    fn from(value: &crate::Message) -> Self {
        Self {
            role: value.role.clone(),
            content: value.content.clone(),
        }
    }
}

#[derive(Clone, Default)]
pub struct RouteInput {
    pub user_message: String,
    pub system_prompt: Option<String>,
    pub conversation_messages: Vec<RouteMessage>,
    pub memories: Vec<Memory>,
    pub has_sensitive_memories: bool,
    pub is_background: bool,
    pub background_rung2_granted: bool,
    pub background_quota_remaining: Option<u32>,
}

impl fmt::Debug for RouteInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RouteInput")
            .field("user_message_len", &self.user_message.len())
            .field("has_system_prompt", &self.system_prompt.is_some())
            .field("conversation_len", &self.conversation_messages.len())
            .field("memories_len", &self.memories.len())
            .field("has_sensitive_memories", &self.has_sensitive_memories)
            .field("is_background", &self.is_background)
            .field("background_rung2_granted", &self.background_rung2_granted)
            .field(
                "background_quota_remaining",
                &self.background_quota_remaining,
            )
            .finish()
    }
}

/// Outbound payload for `Rung2` only. Can only be constructed by `router::route` after
/// sensitive-pattern redaction and sensitive-memory exclusion.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactedRemotePayload {
    system_prompt: Option<String>,
    messages: Vec<RouteMessage>,
    memories: Vec<String>,
    user_message: String,
    sensitive_kinds: Vec<SensitiveKind>,
}

impl fmt::Debug for RedactedRemotePayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RedactedRemotePayload")
            .field("has_system_prompt", &self.system_prompt.is_some())
            .field("message_count", &self.messages.len())
            .field("memory_count", &self.memories.len())
            .field("sensitive_kinds", &self.sensitive_kinds)
            .finish()
    }
}

impl RedactedRemotePayload {
    pub fn system_prompt(&self) -> Option<&str> {
        self.system_prompt.as_deref()
    }

    pub fn messages(&self) -> &[RouteMessage] {
        &self.messages
    }

    pub fn memories(&self) -> &[String] {
        &self.memories
    }

    pub fn user_message(&self) -> &str {
        &self.user_message
    }

    pub fn sensitive_kinds(&self) -> &[SensitiveKind] {
        &self.sensitive_kinds
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteReason {
    LocalFastPath(LocalFastPath),
    SensitiveKeptLocal,
    UserPreference,
    LadderFallbackWhenUninstalled,
    ApprovedLimitFallback,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitReason {
    RemoteDailyLimit,
    BackgroundQuota,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SelectedRoute {
    pub rung: Rung,
    pub reason: RouteReason,
    pub fast_path: Option<LocalFastPath>,
    pub sensitive_detected: bool,
    pub sensitive_kinds: Vec<SensitiveKind>,
    pub notice: Option<String>,
    pub remote_payload: Option<RedactedRemotePayload>,
    pub local_prompt: Option<String>,
}

impl fmt::Debug for SelectedRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SelectedRoute")
            .field("rung", &self.rung)
            .field("reason", &self.reason)
            .field("fast_path", &self.fast_path)
            .field("sensitive_detected", &self.sensitive_detected)
            .field("sensitive_kinds", &self.sensitive_kinds)
            .field("notice", &self.notice)
            .field("remote_payload", &self.remote_payload)
            .field(
                "local_prompt",
                &self.local_prompt.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteOutcome {
    Selected(SelectedRoute),
    LimitReached {
        reason: LimitReason,
        offered_rungs: Vec<Rung>,
        message: String,
        sensitive_detected: bool,
        sensitive_kinds: Vec<SensitiveKind>,
        notice: Option<String>,
    },
    Unavailable {
        offered_rungs: Vec<Rung>,
        message: String,
        sensitive_detected: bool,
        sensitive_kinds: Vec<SensitiveKind>,
        notice: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RouteError {
    #[error(
        "Sensitive chats are set to stay on this phone, but the on-device model is not installed."
    )]
    KeepLocalUnavailable,
    #[error("Free-only policy blocks this route: {0}")]
    FreeOnlyViolation(String),
    #[error("Remote AI consent is required before sending context: {0}")]
    ConsentRequired(String),
    #[error("Background tasks cannot use the remote route without an explicit grant.")]
    BackgroundRemoteDenied,
}

impl From<RouteError> for CoreError {
    fn from(value: RouteError) -> Self {
        match value {
            RouteError::KeepLocalUnavailable => CoreError::Denied(
                "Sensitive chats are set to stay on this phone, and the on-device model is unavailable."
                    .into(),
            ),
            RouteError::FreeOnlyViolation(msg) => CoreError::Denied(msg),
            RouteError::ConsentRequired(msg) => CoreError::Denied(msg),
            RouteError::BackgroundRemoteDenied => CoreError::Denied(
                "Background tasks may only run locally unless OpenRouter is explicitly granted."
                    .into(),
            ),
        }
    }
}

pub trait RemoteTransport {
    type Error;
    fn send(&mut self, payload: &RedactedRemotePayload) -> Result<String, Self::Error>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum RouteDispatchError<E> {
    Policy(RouteError),
    Transport(E),
}

/// Dispatches only when `RouteOutcome` selected `Rung2` with a redacted payload.
/// Never invokes `transport` for `Rung0`, `Rung1`, `LimitReached`, or `Unavailable`.
pub fn dispatch_remote<T: RemoteTransport>(
    outcome: &RouteOutcome,
    transport: &mut T,
) -> Result<Option<String>, RouteDispatchError<T::Error>> {
    match outcome {
        RouteOutcome::Selected(selected) => match (selected.rung, &selected.remote_payload) {
            (Rung::Rung2, Some(payload)) => transport
                .send(payload)
                .map(Some)
                .map_err(RouteDispatchError::Transport),
            (Rung::Rung2, None) => Err(RouteDispatchError::Policy(RouteError::ConsentRequired(
                "Missing redacted payload for remote route".into(),
            ))),
            _ => Ok(None),
        },
        RouteOutcome::LimitReached { .. } | RouteOutcome::Unavailable { .. } => Ok(None),
    }
}

/// Deterministic local fast-path classifier (ADR-007 #1, MASTER_PLAN M4 #2).
pub fn classify_local_fast_path(text: &str) -> Option<LocalFastPath> {
    let trimmed = text.trim().trim_end_matches(['?', '.', '!', '।']).trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = trimmed
        .split_whitespace()
        .map(|part| {
            part.chars()
                .map(|c| c.to_ascii_lowercase())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ");

    // Daily brief requests
    if normalized == "brief"
        || [
            "show my brief",
            "show brief",
            "show daily brief",
            "read my brief",
            "open my brief",
            "daily brief",
            "morning brief",
            "mera brief dikhao",
            "aaj ka brief",
            "daily brief dikhao",
            "brief dikhao",
            "मेरा ब्रीफ दिखाओ",
            "दैनिक ब्रीफ",
            "आज का ब्रीफ",
            "ब्रीफ दिखाओ",
        ]
        .iter()
        .any(|p| normalized == *p || normalized.starts_with(&format!("{p} ")))
    {
        return Some(LocalFastPath::DailyBrief);
    }

    // Today summary requests
    if [
        "what is today",
        "what's today",
        "whats today",
        "what is on today",
        "what's on today",
        "today's schedule",
        "todays schedule",
        "aaj kya hai",
        "aaj ka schedule",
        "aaj ke kaam",
        "आज क्या है",
        "आज का शेड्यूल",
        "आज के काम",
    ]
    .iter()
    .any(|p| normalized == *p || normalized.starts_with(&format!("{p} ")))
    {
        return Some(LocalFastPath::TodaySummary);
    }

    // Memory lookup requests
    if [
        "what do you remember about",
        "what do you remember",
        "what did i tell you about",
        "do you remember",
        "tumhe kya yaad hai",
        "kya yaad hai",
        "mere baare mein kya yaad",
        "तुम्हें क्या याद है",
        "क्या याद है",
        "मेरे बारे में क्या याद",
    ]
    .iter()
    .any(|p| normalized == *p || normalized.starts_with(&format!("{p} ")))
    {
        return Some(LocalFastPath::MemoryLookup);
    }

    // Reminder requests (English, Hinglish, Hindi; including SOV "yaad dilana" phrasing)
    if [
        "remind me",
        "set a reminder",
        "set reminder",
        "yaad dilana",
        "yaad dila do",
        "mujhe yaad",
        "reminder lagao",
        "reminder set",
        "याद दिलाना",
        "याद दिला दो",
        "मुझे याद",
        "रिमाइंडर",
    ]
    .iter()
    .any(|p| normalized == *p || normalized.starts_with(&format!("{p} ")))
        || [
            "yaad dilana",
            "yaad dila dena",
            "yaad dila do",
            "याद दिलाना",
            "याद दिला देना",
            "याद दिला दो",
        ]
        .iter()
        .any(|p| normalized.contains(p))
    {
        return Some(LocalFastPath::Reminder);
    }

    // Search requests
    if [
        "search ",
        "search:",
        "search for ",
        "search memories",
        "find in memory",
        "memory mein dhoondho",
        "search karo",
        "मेमोरी में खोजो",
        "खोजो ",
    ]
    .iter()
    .any(|p| normalized == p.trim() || normalized.starts_with(p))
    {
        return Some(LocalFastPath::Search);
    }

    None
}

/// Convenience entry point integrating an assembled `Context` with `Settings` and route statuses.
pub fn route_with_context(
    settings: &Settings,
    context: &Context,
    user_message: &str,
    on_device: &OnDeviceStatus,
    remote: &RemoteRouteStatus,
) -> Result<RouteOutcome, RouteError> {
    let input = RouteInput {
        user_message: user_message.to_owned(),
        system_prompt: Some(context.system.clone()),
        conversation_messages: context.messages.iter().map(RouteMessage::from).collect(),
        memories: context.memories.clone(),
        has_sensitive_memories: context.memories.iter().any(|m| m.sensitive),
        is_background: false,
        background_rung2_granted: false,
        background_quota_remaining: None,
    };
    route(settings, &input, on_device, remote)
}

/// Deterministic Free AI Ladder routing (ADR-007).
pub fn route(
    settings: &Settings,
    input: &RouteInput,
    on_device: &OnDeviceStatus,
    remote: &RemoteRouteStatus,
) -> Result<RouteOutcome, RouteError> {
    // Hard free-only enforcement outside the model.
    if !settings.free_only {
        return Err(RouteError::FreeOnlyViolation(
            "Paid inference is disabled in free-only mode.".into(),
        ));
    }

    // Scan user message, conversation messages, system prompt, and non-sensitive memories.
    let user_redaction = redact_with_language(&input.user_message, &settings.language);
    let mut kind_set: BTreeSet<SensitiveKind> = user_redaction.kinds.iter().copied().collect();

    let mut redacted_messages = Vec::with_capacity(input.conversation_messages.len());
    for msg in &input.conversation_messages {
        let res = redact_with_language(&msg.content, &settings.language);
        kind_set.extend(res.kinds);
        redacted_messages.push(RouteMessage {
            role: msg.role.clone(),
            content: res.redacted,
        });
    }

    let redacted_system = input.system_prompt.as_deref().map(|sys| {
        let res = redact_with_language(sys, &settings.language);
        kind_set.extend(res.kinds);
        res.redacted
    });

    let mut has_sensitive_memory = input.has_sensitive_memories;
    let mut safe_memories = Vec::new();
    for mem in &input.memories {
        if mem.sensitive {
            has_sensitive_memory = true;
            continue;
        }
        let res = redact_with_language(&mem.content, &settings.language);
        kind_set.extend(res.kinds);
        safe_memories.push(res.redacted);
    }

    let sensitive_kinds: Vec<SensitiveKind> = kind_set.into_iter().collect();
    let sensitive_detected = !sensitive_kinds.is_empty() || has_sensitive_memory;
    let notice = if !sensitive_kinds.is_empty() {
        notice_for_kinds(&sensitive_kinds, &settings.language)
    } else if has_sensitive_memory {
        Some(sensitive_memory_notice(&settings.language))
    } else {
        None
    };

    // 1. Local fast path first (Rung 0, no model call, never leaves device).
    if let Some(fast_path) = classify_local_fast_path(&input.user_message) {
        return Ok(RouteOutcome::Selected(SelectedRoute {
            rung: Rung::Rung0,
            reason: RouteReason::LocalFastPath(fast_path),
            fast_path: Some(fast_path),
            sensitive_detected,
            sensitive_kinds,
            notice,
            remote_payload: None,
            local_prompt: None,
        }));
    }

    // Background quota check before any model rung (Rung 1 or Rung 2).
    if input.is_background && input.background_quota_remaining == Some(0) {
        return Ok(RouteOutcome::LimitReached {
            reason: LimitReason::BackgroundQuota,
            offered_rungs: vec![Rung::Rung0],
            message: "Daily background AI quota has been reached; local deterministic core (rung 0) remains available.".into(),
            sensitive_detected,
            sensitive_kinds,
            notice,
        });
    }

    // 2. Sensitive routing: keep on device (Rung 1) or fail closed when `keep_sensitive_local` is enabled.
    if sensitive_detected && settings.keep_sensitive_local {
        if on_device.is_ready() {
            return Ok(RouteOutcome::Selected(SelectedRoute {
                rung: Rung::Rung1,
                reason: RouteReason::SensitiveKeptLocal,
                fast_path: None,
                sensitive_detected,
                sensitive_kinds,
                notice,
                remote_payload: None,
                local_prompt: Some(input.user_message.clone()),
            }));
        }
        return Err(RouteError::KeepLocalUnavailable);
    }

    let make_rung1 = |reason: RouteReason| {
        RouteOutcome::Selected(SelectedRoute {
            rung: Rung::Rung1,
            reason,
            fast_path: None,
            sensitive_detected,
            sensitive_kinds: sensitive_kinds.clone(),
            notice: notice.clone(),
            remote_payload: None,
            local_prompt: Some(input.user_message.clone()),
        })
    };

    let make_rung2 = |reason: RouteReason| {
        let payload = RedactedRemotePayload {
            system_prompt: redacted_system.clone(),
            messages: redacted_messages.clone(),
            memories: safe_memories.clone(),
            user_message: user_redaction.redacted.clone(),
            sensitive_kinds: sensitive_kinds.clone(),
        };
        RouteOutcome::Selected(SelectedRoute {
            rung: Rung::Rung2,
            reason,
            fast_path: None,
            sensitive_detected,
            sensitive_kinds: sensitive_kinds.clone(),
            notice: notice.clone(),
            remote_payload: Some(payload),
            local_prompt: None,
        })
    };

    // 3. User's route order (`prefer_on_device == true` -> [Rung1, Rung2]; false -> [Rung2, Rung1]).
    if settings.prefer_on_device {
        if on_device.is_ready() {
            return Ok(make_rung1(RouteReason::UserPreference));
        }
        // Rung 1 is absent/ineligible: evaluate Rung 2 if configured/permitted.
        if input.is_background && !input.background_rung2_granted {
            return Err(RouteError::BackgroundRemoteDenied);
        }
        return evaluate_rung2(
            settings,
            remote,
            on_device,
            sensitive_detected,
            sensitive_kinds.clone(),
            notice.clone(),
            &make_rung1,
            &make_rung2,
            RouteReason::LadderFallbackWhenUninstalled,
        );
    }

    // User chose Rung 2 (OpenRouter free) first.
    if input.is_background && !input.background_rung2_granted {
        if on_device.is_ready() {
            return Ok(make_rung1(RouteReason::UserPreference));
        }
        return Err(RouteError::BackgroundRemoteDenied);
    }

    if !remote.configured && !settings.remote_ai_enabled && on_device.is_ready() {
        return Ok(make_rung1(RouteReason::LadderFallbackWhenUninstalled));
    }

    evaluate_rung2(
        settings,
        remote,
        on_device,
        sensitive_detected,
        sensitive_kinds.clone(),
        notice.clone(),
        &make_rung1,
        &make_rung2,
        RouteReason::UserPreference,
    )
}

#[allow(clippy::too_many_arguments)]
fn evaluate_rung2<F1, F2>(
    settings: &Settings,
    remote: &RemoteRouteStatus,
    on_device: &OnDeviceStatus,
    sensitive_detected: bool,
    sensitive_kinds: Vec<SensitiveKind>,
    notice: Option<String>,
    make_rung1: &F1,
    make_rung2: &F2,
    success_reason: RouteReason,
) -> Result<RouteOutcome, RouteError>
where
    F1: Fn(RouteReason) -> RouteOutcome,
    F2: Fn(RouteReason) -> RouteOutcome,
{
    if !remote.configured {
        let mut offered = Vec::new();
        if on_device.is_ready() {
            offered.push(Rung::Rung1);
        }
        offered.push(Rung::Rung0);
        return Ok(RouteOutcome::Unavailable {
            offered_rungs: offered,
            message: "No remote free AI connection is configured; local options are available."
                .into(),
            sensitive_detected,
            sensitive_kinds,
            notice,
        });
    }

    // Never route to a priced or unknown-price model.
    match remote.pricing {
        RoutePricing::VerifiedZero => {}
        RoutePricing::NonZero => {
            return Err(RouteError::FreeOnlyViolation(
                "Selected remote model is priced and blocked in free-only mode.".into(),
            ));
        }
        RoutePricing::Unknown => {
            return Err(RouteError::FreeOnlyViolation(
                "Selected remote model has unverified pricing and is blocked in free-only mode."
                    .into(),
            ));
        }
    }

    if !settings.remote_ai_enabled || !remote.allow_personal_data {
        return Err(RouteError::ConsentRequired(
            "Enable remote AI and personal-data sharing consent before using OpenRouter free."
                .into(),
        ));
    }

    if !remote.data_collection_denied {
        return Err(RouteError::ConsentRequired(
            "Remote OpenRouter requests must enforce data_collection = deny.".into(),
        ));
    }

    // 4. Approved fallback only on daily free limit exhaustion.
    if remote.is_limit_reached() {
        if settings.auto_fallback_on_limit && on_device.is_ready() {
            return Ok(make_rung1(RouteReason::ApprovedLimitFallback));
        }
        let mut offered = Vec::new();
        if on_device.is_ready() {
            offered.push(Rung::Rung1);
        }
        offered.push(Rung::Rung0);
        return Ok(RouteOutcome::LimitReached {
            reason: LimitReason::RemoteDailyLimit,
            offered_rungs: offered,
            message: limit_reached_message(&settings.language, on_device.is_ready()),
            sensitive_detected,
            sensitive_kinds,
            notice,
        });
    }

    Ok(make_rung2(success_reason))
}

fn sensitive_memory_notice(language: &str) -> String {
    match language.trim().to_ascii_lowercase().as_str() {
        "hi" | "hindi" | "hi-in" | "hi_in" => "संवेदनशील चिह्नित मेमोरी को बाहर नहीं भेजा जाएगा।".into(),
        "hinglish" | "hi-latn" | "hi_latn" => {
            "Sensitive marked memories ko remote request mein nahi bheja jayega.".into()
        }
        _ => "Memories marked sensitive are excluded from remote requests.".into(),
    }
}

fn limit_reached_message(language: &str, rung1_ready: bool) -> String {
    match language.trim().to_ascii_lowercase().as_str() {
        "hi" | "hindi" | "hi-in" | "hi_in" => {
            if rung1_ready {
                "OpenRouter की दैनिक मुफ्त सीमा पूरी हो गई है। आप ऑन-डिवाइस मॉडल (rung 1) या बिना AI के कोर (rung 0) का उपयोग कर सकते हैं।".into()
            } else {
                "OpenRouter की दैनिक मुफ्त सीमा पूरी हो गई है। आप बिना AI के स्थानीय कोर (rung 0) का उपयोग कर सकते हैं।".into()
            }
        }
        "hinglish" | "hi-latn" | "hi_latn" => {
            if rung1_ready {
                "OpenRouter ki daily free limit poori ho gayi hai. Aap on-device model (rung 1) ya offline core (rung 0) choose kar sakte hain.".into()
            } else {
                "OpenRouter ki daily free limit poori ho gayi hai. Aap offline core (rung 0) use kar sakte hain.".into()
            }
        }
        _ => {
            if rung1_ready {
                "OpenRouter daily free limit reached. Choose the on-device model (rung 1) or offline core (rung 0).".into()
            } else {
                "OpenRouter daily free limit reached. Offline core features (rung 0) remain available.".into()
            }
        }
    }
}
