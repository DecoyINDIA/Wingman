//! B01: one live OpenRouter `:free` receipt through Wingman's own provider gateway.
//!
//! Run by the owner, in the owner's own shell, with the owner's own key:
//!
//! ```text
//! WINGMAN_RECEIPT_API_KEY=<key> cargo run --locked -p wingman-providers --example live_receipt [model-id]
//! ```
//!
//! The key is read from the environment only, never printed, and never written to disk.
//! Without a model argument the gateway picks a model the same way the app does
//! (`select_openrouter_free_model`). Generation is refused unless the catalog reports the
//! model's price as verified zero, so this cannot make a paid call. The prompt is a fixed,
//! harmless string. The output is one JSON object with allowlisted fields only: no
//! prompt, no response text, no key, no request or response body.
//! Check it with `python3 scripts/check-live-receipt.py <file>` before committing it.

use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;
use wingman_providers::{
    Cancellation, FinishReason, Gateway, GatewayConfig, GenerationRequest, Limits, Message,
    PricingStatus, Protocol, Role, StreamEvent, Usage, select_openrouter_free_model,
};

const ENDPOINT: &str = "https://openrouter.ai/api/v1";
const PROMPT: &str = "Reply with the single word: ok";

fn config(key: &str, model: &str) -> GatewayConfig {
    GatewayConfig {
        protocol: Protocol::OpenRouter,
        endpoint: ENDPOINT.into(),
        api_key: key.to_string().into(),
        model: model.into(),
        free_only: true,
        allow_personal_data: false,
        limits: Limits::default(),
    }
}

fn fail(stage: &str, code: impl std::fmt::Debug) -> ! {
    // Only the stage and the gateway's error code: never provider error text.
    eprintln!("live receipt failed at {stage}: {code:?}");
    std::process::exit(1);
}

#[tokio::main]
async fn main() {
    let key = std::env::var("WINGMAN_RECEIPT_API_KEY")
        .unwrap_or_else(|_| fail("configuration", "WINGMAN_RECEIPT_API_KEY is not set"));
    if key.trim().is_empty() {
        fail("configuration", "WINGMAN_RECEIPT_API_KEY is empty");
    }
    let cancel = Cancellation::new();

    let probe = Gateway::new(config(&key, "")).unwrap_or_else(|e| fail("configuration", e.code));
    let validation = probe
        .validate_key(&cancel)
        .await
        .unwrap_or_else(|e| fail("key validation", e.code));
    let models = probe
        .discover_models(&cancel)
        .await
        .unwrap_or_else(|e| fail("model discovery", e.code));
    let model = match std::env::args().nth(1) {
        Some(id) => models
            .iter()
            .find(|m| m.id == id)
            .cloned()
            .unwrap_or_else(|| fail("model selection", "model not in the catalog")),
        None => select_openrouter_free_model(&models)
            .cloned()
            .unwrap_or_else(|| fail("model selection", "no eligible :free model")),
    };
    if !model.id.ends_with(":free") || model.pricing != PricingStatus::VerifiedZero {
        fail(
            "model selection",
            "model is not a verified zero-price :free model",
        );
    }

    let gateway =
        Gateway::new(config(&key, &model.id)).unwrap_or_else(|e| fail("configuration", e.code));
    let (sender, mut receiver) = mpsc::channel(64);
    let request = GenerationRequest {
        messages: vec![Message {
            role: Role::User,
            content: PROMPT.into(),
        }],
        max_output_tokens: 16,
    };
    let started = Instant::now();
    let stream = tokio::spawn(async move { gateway.stream(request, sender, cancel).await });
    let mut first_token_ms = None;
    let mut output_chars = 0usize;
    let mut finish: Option<FinishReason> = None;
    let mut usage = Usage::default();
    while let Some(event) = receiver.recv().await {
        match event {
            StreamEvent::TextDelta { text } => {
                first_token_ms.get_or_insert(started.elapsed().as_millis());
                output_chars += text.chars().count();
            }
            StreamEvent::Usage { usage: reported } => usage = reported,
            StreamEvent::Finished { reason } => finish = Some(reason),
        }
    }
    let final_usage = match stream.await {
        Ok(Ok(final_usage)) => final_usage,
        Ok(Err(e)) => fail("generation", e.code),
        Err(_) => fail("generation", "task failed"),
    };
    if final_usage != Usage::default() {
        usage = final_usage;
    }
    let total_ms = started.elapsed().as_millis();
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let receipt = serde_json::json!({
        "schema": "wingman-live-provider-receipt/1",
        "provider": "openrouter",
        "endpoint": ENDPOINT,
        "model_id": model.id,
        "pricing": "verified_zero",
        "free_tier_account": validation.free_tier_account,
        "latency_ms_first_token": first_token_ms,
        "latency_ms_total": total_ms,
        "usage": usage,
        "finish_reason": finish,
        "output_chars": output_chars,
        "timestamp_utc": timestamp,
        "wingman_version": env!("CARGO_PKG_VERSION"),
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&receipt).expect("receipt serializes")
    );
}
