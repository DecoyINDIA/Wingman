use super::*;
use serde_json::json;
use std::sync::Arc;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::{Mutex, Notify},
    task::JoinHandle,
};

const FIXTURE_KEY: &str = "fixture-not-a-real-api-key";

struct Recorded {
    path: String,
    headers: String,
    body: Value,
}

enum Reply {
    Http {
        status: u16,
        content_type: &'static str,
        headers: Vec<(&'static str, String)>,
        chunks: Vec<Vec<u8>>,
    },
    Stall,
}

impl Reply {
    fn json(value: Value) -> Self {
        Self::Http {
            status: 200,
            content_type: "application/json",
            headers: vec![],
            chunks: vec![value.to_string().into_bytes()],
        }
    }
    fn sse(value: &str) -> Self {
        Self::Http {
            status: 200,
            content_type: "text/event-stream; charset=utf-8",
            headers: vec![],
            chunks: value.as_bytes().chunks(3).map(<[u8]>::to_vec).collect(),
        }
    }
}

struct Server {
    endpoint: String,
    recorded: Arc<Mutex<Vec<Recorded>>>,
    notify: Arc<Notify>,
    handle: JoinHandle<()>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

impl Server {
    async fn start(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}/api/v1", listener.local_addr().unwrap());
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let record = recorded.clone();
        let notify = Arc::new(Notify::new());
        let signal = notify.clone();
        let handle = tokio::spawn(async move {
            for reply in replies {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut bytes = Vec::new();
                let header_end;
                loop {
                    let mut buffer = [0; 4096];
                    let n = stream.read(&mut buffer).await.unwrap();
                    assert!(n > 0);
                    bytes.extend_from_slice(&buffer[..n]);
                    assert!(bytes.len() <= 1_048_576);
                    if let Some(position) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                        header_end = position + 4;
                        break;
                    }
                }
                let headers = String::from_utf8(bytes[..header_end].to_vec()).unwrap();
                let content_length = headers
                    .lines()
                    .find_map(|line| {
                        let (key, value) = line.split_once(':')?;
                        key.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                while bytes.len() < header_end + content_length {
                    let mut buffer = [0; 4096];
                    let n = stream.read(&mut buffer).await.unwrap();
                    assert!(n > 0);
                    bytes.extend_from_slice(&buffer[..n]);
                }
                let body = if content_length == 0 {
                    Value::Null
                } else {
                    serde_json::from_slice(&bytes[header_end..header_end + content_length]).unwrap()
                };
                let path = headers
                    .lines()
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .nth(1)
                    .unwrap()
                    .to_owned();
                record.lock().await.push(Recorded {
                    path,
                    headers,
                    body,
                });
                signal.notify_one();
                match reply {
                    Reply::Stall => std::future::pending::<()>().await,
                    Reply::Http {
                        status,
                        content_type,
                        headers,
                        chunks,
                    } => {
                        let mut head = format!(
                            "HTTP/1.1 {status} test\r\nContent-Type: {content_type}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n"
                        );
                        for (name, value) in headers {
                            head.push_str(&format!("{name}: {value}\r\n"));
                        }
                        head.push_str("\r\n");
                        if stream.write_all(head.as_bytes()).await.is_err() {
                            continue;
                        }
                        for chunk in chunks {
                            if stream
                                .write_all(format!("{:x}\r\n", chunk.len()).as_bytes())
                                .await
                                .is_err()
                                || stream.write_all(&chunk).await.is_err()
                                || stream.write_all(b"\r\n").await.is_err()
                            {
                                break;
                            }
                        }
                        let _ = stream.write_all(b"0\r\n\r\n").await;
                    }
                }
            }
        });
        Self {
            endpoint,
            recorded,
            notify,
            handle,
        }
    }

    async fn wait_request(&self, count: usize) {
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                if self.recorded.lock().await.len() >= count {
                    return;
                }
                self.notify.notified().await;
            }
        })
        .await
        .unwrap();
    }
}

fn config(protocol: Protocol, endpoint: &str) -> GatewayConfig {
    GatewayConfig {
        protocol,
        endpoint: endpoint.to_owned(),
        api_key: FIXTURE_KEY.to_owned().into(),
        model: "fixture/model:free".into(),
        free_only: true,
        allow_personal_data: true,
        limits: Limits::default(),
    }
}

fn request() -> GenerationRequest {
    GenerationRequest {
        messages: vec![Message {
            role: Role::User,
            content: "Synthetic fixture only".into(),
        }],
        max_output_tokens: 100,
    }
}

fn catalog(prices: Value) -> Reply {
    Reply::json(json!({"data":[{
        "id":"fixture/model:free", "name":"Fixture", "context_length":8192,
        "architecture":{"input_modalities":["text"],"output_modalities":["text"]},
        "supported_parameters":["tools"], "pricing":prices
    }]}))
}

fn free_catalog() -> Reply {
    catalog(json!({"prompt":"0","completion":"0","request":"0"}))
}

const TEXT_STREAM: &str = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"ନମସ୍କାର 🪽\"}}]}\r\n\r\ndata: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":5,\"total_tokens\":17}}\n\ndata: [DONE]\n\n";

async fn collect(gateway: &Gateway) -> (Result<Usage, ProviderError>, Vec<StreamEvent>) {
    let (sender, mut receiver) = mpsc::channel(8);
    let consume = async move {
        let mut events = Vec::new();
        while let Some(event) = receiver.recv().await {
            events.push(event);
        }
        events
    };
    tokio::join!(
        gateway.stream(request(), sender, Cancellation::new()),
        consume
    )
}

#[test]
fn production_rejects_unsafe_or_spoofed_endpoints() {
    for endpoint in [
        "http://public.example/v1",
        "https://key@public.example/v1",
        "https://public.example/v1?key=x",
        "https://public.example/v1#secret",
        "https://localhost/v1",
        "https://127.0.0.1/v1",
        "https://[::1]/v1",
        "https://169.254.169.254/v1",
        "https://public.example:8443/v1",
    ] {
        assert!(Gateway::new(config(Protocol::OpenAiCompatible, endpoint)).is_err());
    }
    assert!(
        Gateway::new(config(
            Protocol::OpenRouter,
            "https://attacker.example/api/v1"
        ))
        .is_err()
    );
    assert!(Gateway::new(config(Protocol::OpenRouter, "https://openrouter.ai/other")).is_err());
    assert!(Gateway::new(config(Protocol::OpenRouter, "https://openrouter.ai/api/v1")).is_ok());
}

#[test]
fn reserved_addresses_cannot_pass_dns_egress_check() {
    for address in [
        "0.1.2.3",
        "10.2.3.4",
        "100.64.0.1",
        "127.0.0.1",
        "169.254.169.254",
        "172.31.0.1",
        "192.168.0.1",
        "192.0.2.1",
        "198.18.0.1",
        "224.1.2.3",
        "240.1.1.1",
        "::1",
        "::ffff:127.0.0.1",
        "fc00::1",
        "fe80::1",
        "2001:db8::1",
        "2002:7f00:1::",
    ] {
        assert!(!public_ip(address.parse().unwrap()), "{address}");
    }
    assert!(public_ip("8.8.8.8".parse().unwrap()));
    assert!(public_ip("2606:4700:4700::1111".parse().unwrap()));
}

#[test]
fn secrets_and_conversation_are_not_debuggable() {
    assert!(
        !format!(
            "{:?}",
            config(Protocol::OpenRouter, "https://openrouter.ai/api/v1")
        )
        .contains(FIXTURE_KEY)
    );
    assert!(
        !format!(
            "{:?}",
            Message {
                role: Role::User,
                content: "PRIVATE_SENTINEL".into()
            }
        )
        .contains("PRIVATE_SENTINEL")
    );
    assert!(
        !format!(
            "{:?}",
            StreamEvent::TextDelta {
                text: "PRIVATE_SENTINEL".into()
            }
        )
        .contains("PRIVATE_SENTINEL")
    );
}

#[tokio::test]
async fn policies_fail_before_network() {
    let mut settings = config(
        Protocol::Gemini,
        "https://generativelanguage.googleapis.com/v1beta",
    );
    settings.model = "gemini-fixture".into();
    assert_eq!(
        collect(&Gateway::new(settings).unwrap())
            .await
            .0
            .unwrap_err()
            .code,
        ErrorCode::PolicyHold
    );
    let settings = config(Protocol::OpenAiCompatible, "https://compatible.example/v1");
    assert_eq!(
        collect(&Gateway::new(settings).unwrap())
            .await
            .0
            .unwrap_err()
            .code,
        ErrorCode::UnverifiedPricing
    );
    let mut settings = config(Protocol::OpenRouter, "https://openrouter.ai/api/v1");
    settings.free_only = false;
    assert_eq!(
        collect(&Gateway::new(settings.clone()).unwrap())
            .await
            .0
            .unwrap_err()
            .code,
        ErrorCode::PaidUsageDisabled
    );
    settings.free_only = true;
    settings.allow_personal_data = false;
    assert_eq!(
        collect(&Gateway::new(settings).unwrap())
            .await
            .0
            .unwrap_err()
            .code,
        ErrorCode::ConsentRequired
    );
}

#[tokio::test]
async fn free_openrouter_http_stream_enforces_route_and_normalizes_usage() {
    let server = Server::start(vec![free_catalog(), Reply::sse(TEXT_STREAM)]).await;
    let gateway = Gateway::for_test(config(Protocol::OpenRouter, &server.endpoint), false);
    let (result, events) = collect(&gateway).await;
    assert_eq!(
        result.unwrap(),
        Usage {
            input_tokens: Some(12),
            output_tokens: Some(5),
            total_tokens: Some(17)
        }
    );
    assert_eq!(
        events[0],
        StreamEvent::TextDelta {
            text: "ନମସ୍କାର 🪽".into()
        }
    );
    assert_eq!(
        events.last(),
        Some(&StreamEvent::Finished {
            reason: FinishReason::Stop
        })
    );
    let calls = server.recorded.lock().await;
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].path, "/api/v1/models/user");
    assert_eq!(calls[1].path, "/api/v1/chat/completions");
    assert!(!calls[1].path.contains(FIXTURE_KEY));
    assert!(
        calls[1]
            .headers
            .to_lowercase()
            .contains("authorization: bearer fixture-not-a-real-api-key")
    );
    assert_eq!(calls[1].body["provider"]["max_price"]["request"], 0);
    assert_eq!(calls[1].body["provider"]["allow_fallbacks"], false);
}

#[tokio::test]
async fn catalog_cache_is_reused_but_refreshes_expired_prices() {
    let server = Server::start(vec![
        free_catalog(),
        Reply::sse(TEXT_STREAM),
        Reply::sse(TEXT_STREAM),
        catalog(json!({"prompt":"1","completion":"1"})),
    ])
    .await;
    let gateway = Gateway::for_test(config(Protocol::OpenRouter, &server.endpoint), false);
    assert!(collect(&gateway).await.0.is_ok());
    assert!(collect(&gateway).await.0.is_ok());
    gateway.catalog.write().await.as_mut().unwrap().0 = Instant::now() - CATALOG_TTL;
    assert_eq!(
        collect(&gateway).await.0.unwrap_err().code,
        ErrorCode::UnverifiedPricing
    );
    assert_eq!(server.recorded.lock().await.len(), 4);
}

#[tokio::test]
async fn unknown_paid_or_new_fee_prevents_generation() {
    for price in [
        json!({"prompt":"1e-999","completion":"0"}),
        json!({"prompt":"-1","completion":"-1"}),
        json!({"prompt":"0","completion":"0","new_fee":"1"}),
        json!({"prompt":"0"}),
    ] {
        let server = Server::start(vec![catalog(price)]).await;
        let gateway = Gateway::for_test(config(Protocol::OpenRouter, &server.endpoint), false);
        assert_eq!(
            collect(&gateway).await.0.unwrap_err().code,
            ErrorCode::UnverifiedPricing
        );
        assert_eq!(server.recorded.lock().await.len(), 1);
    }
}

#[tokio::test]
async fn key_validation_uses_authenticated_metadata_without_generation() {
    let server = Server::start(vec![Reply::json(json!({"data":{"is_free_tier":true}}))]).await;
    let gateway = Gateway::for_test(config(Protocol::OpenRouter, &server.endpoint), false);
    let result = gateway.validate_key(&Cancellation::new()).await.unwrap();
    assert!(result.authenticated);
    assert!(!result.generation_tested);
    assert_eq!(server.recorded.lock().await[0].path, "/api/v1/key");
}

#[tokio::test]
async fn rate_limit_has_safe_error_retry_after_and_no_retry() {
    let reply = Reply::Http {
        status: 429,
        content_type: "application/json",
        headers: vec![("Retry-After", "42".into())],
        chunks: vec![format!("{{\"secret\":\"{FIXTURE_KEY}\"}}").into_bytes()],
    };
    let server = Server::start(vec![reply]).await;
    let gateway = Gateway::for_test(config(Protocol::OpenRouter, &server.endpoint), false);
    let error = gateway
        .discover_models(&Cancellation::new())
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::RateLimited);
    assert_eq!(error.retry_after_seconds, Some(42));
    assert!(!serde_json::to_string(&error).unwrap().contains(FIXTURE_KEY));
    assert_eq!(server.recorded.lock().await.len(), 1);
}

#[tokio::test]
async fn redirect_is_not_followed() {
    let reply = Reply::Http {
        status: 302,
        content_type: "text/plain",
        headers: vec![("Location", "http://127.0.0.1:1/steal".into())],
        chunks: vec![],
    };
    let server = Server::start(vec![reply]).await;
    let gateway = Gateway::for_test(config(Protocol::OpenRouter, &server.endpoint), false);
    assert_eq!(
        gateway
            .discover_models(&Cancellation::new())
            .await
            .unwrap_err()
            .code,
        ErrorCode::RedirectBlocked
    );
    assert_eq!(server.recorded.lock().await.len(), 1);
}

#[tokio::test]
async fn an_error_after_partial_text_never_emits_finished() {
    let response = "data: {\"choices\":[{\"delta\":{\"content\":\"partial\"}}]}\n\ndata: {\"error\":{\"code\":429,\"message\":\"PRIVATE_SENTINEL\"}}\n\n";
    let server = Server::start(vec![free_catalog(), Reply::sse(response)]).await;
    let gateway = Gateway::for_test(config(Protocol::OpenRouter, &server.endpoint), false);
    let (result, events) = collect(&gateway).await;
    assert_eq!(result.unwrap_err().code, ErrorCode::RateLimited);
    assert_eq!(events.len(), 1);
    assert!(matches!(&events[0], StreamEvent::TextDelta { .. }));
}

#[tokio::test]
async fn truncated_and_oversized_streams_do_not_complete() {
    let server = Server::start(vec![
        free_catalog(),
        Reply::sse("data: {\"choices\":[{\"delta\":{\"content\":\"partial\"}}]}\n\n"),
    ])
    .await;
    let gateway = Gateway::for_test(config(Protocol::OpenRouter, &server.endpoint), false);
    assert_eq!(
        collect(&gateway).await.0.unwrap_err().code,
        ErrorCode::TruncatedStream
    );
    let server = Server::start(vec![
        free_catalog(),
        Reply::sse(&format!("data: {}", "x".repeat(300))),
    ])
    .await;
    let mut settings = config(Protocol::OpenRouter, &server.endpoint);
    settings.limits.max_frame_bytes = 128;
    let gateway = Gateway::for_test(settings, false);
    assert_eq!(
        collect(&gateway).await.0.unwrap_err().code,
        ErrorCode::ResponseTooLarge
    );
}

#[tokio::test]
async fn cancellation_interrupts_waiting_network_and_full_output_channel() {
    let server = Server::start(vec![Reply::Stall]).await;
    let gateway = Arc::new(Gateway::for_test(
        config(Protocol::OpenRouter, &server.endpoint),
        false,
    ));
    let cancel = Cancellation::new();
    let cancel_task = cancel.clone();
    let handle = tokio::spawn(async move { gateway.discover_models(&cancel_task).await });
    server.wait_request(1).await;
    cancel.cancel();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(1), handle)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err()
            .code,
        ErrorCode::Cancelled
    );

    let server = Server::start(vec![free_catalog(), Reply::sse(TEXT_STREAM)]).await;
    let gateway = Arc::new(Gateway::for_test(
        config(Protocol::OpenRouter, &server.endpoint),
        false,
    ));
    let cancel = Cancellation::new();
    let cancel_task = cancel.clone();
    let (sender, _receiver) = mpsc::channel(1);
    let handle = tokio::spawn(async move { gateway.stream(request(), sender, cancel_task).await });
    server.wait_request(2).await;
    cancel.cancel();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(1), handle)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err()
            .code,
        ErrorCode::Cancelled
    );
}

#[tokio::test]
async fn total_timeout_and_consumer_closure_are_bounded() {
    let server = Server::start(vec![Reply::Stall]).await;
    let mut settings = config(Protocol::OpenRouter, &server.endpoint);
    settings.limits.total_timeout_ms = 100;
    settings.limits.connect_timeout_ms = 100;
    settings.limits.idle_timeout_ms = 100;
    let gateway = Gateway::for_test(settings, false);
    assert_eq!(
        gateway
            .discover_models(&Cancellation::new())
            .await
            .unwrap_err()
            .code,
        ErrorCode::Timeout
    );
    let (sender, receiver) = mpsc::channel(1);
    drop(receiver);
    assert_eq!(
        gateway
            .stream(request(), sender, Cancellation::new())
            .await
            .unwrap_err()
            .code,
        ErrorCode::ConsumerClosed
    );
}

#[tokio::test]
async fn pre_cancelled_discovery_does_no_network_work() {
    let cancel = Cancellation::new();
    cancel.cancel();
    let gateway =
        Gateway::new(config(Protocol::OpenRouter, "https://openrouter.ai/api/v1")).unwrap();
    assert_eq!(
        gateway.discover_models(&cancel).await.unwrap_err().code,
        ErrorCode::Cancelled
    );
}

#[tokio::test]
async fn synthetic_gemini_adapter_exercises_real_http_without_enabling_consumer_route() {
    let response = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hello\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":4,\"candidatesTokenCount\":2,\"totalTokenCount\":6}}\n\n";
    let server = Server::start(vec![Reply::sse(response)]).await;
    let mut settings = config(Protocol::Gemini, &server.endpoint);
    settings.model = "gemini-fixture".into();
    let gateway = Gateway::for_test(settings, true);
    let (result, events) = collect(&gateway).await;
    assert_eq!(result.unwrap().total_tokens, Some(6));
    assert_eq!(
        events.last(),
        Some(&StreamEvent::Finished {
            reason: FinishReason::Stop
        })
    );
    let calls = server.recorded.lock().await;
    assert_eq!(
        calls[0].path,
        "/api/v1/models/gemini-fixture:streamGenerateContent?alt=sse"
    );
    assert!(calls[0].headers.contains("x-goog-api-key"));
    assert!(!calls[0].path.contains(FIXTURE_KEY));
    assert_eq!(calls[0].body["contents"][0]["role"], "user");
}

#[tokio::test]
async fn generic_discovery_does_not_claim_authenticated_key_or_free_price() {
    let reply = || Reply::json(json!({"data":[{"id":"example-model"}]}));
    let server = Server::start(vec![reply(), reply()]).await;
    let gateway = Gateway::for_test(config(Protocol::OpenAiCompatible, &server.endpoint), false);
    let models = gateway.discover_models(&Cancellation::new()).await.unwrap();
    assert_eq!(models[0].pricing, PricingStatus::Unknown);
    assert!(
        !gateway
            .validate_key(&Cancellation::new())
            .await
            .unwrap()
            .authenticated
    );
}

#[tokio::test]
async fn gemini_model_discovery_follows_bounded_page_tokens() {
    let server = Server::start(vec![
        Reply::json(json!({"models":[{"name":"models/one","supportedGenerationMethods":["generateContent"]}],"nextPageToken":"next/page"})),
        Reply::json(json!({"models":[{"name":"models/two","supportedGenerationMethods":["embedContent"]}]})),
    ]).await;
    let gateway = Gateway::for_test(config(Protocol::Gemini, &server.endpoint), false);
    let models = gateway.discover_models(&Cancellation::new()).await.unwrap();
    assert_eq!(models.len(), 2);
    assert!(models[0].capabilities.text);
    assert!(models[1].capabilities.embeddings);
    assert_eq!(
        server.recorded.lock().await[1].path,
        "/api/v1/models?pageToken=next%2Fpage"
    );
}

#[test]
fn retry_after_is_bounded_and_http_dates_are_supported() {
    assert_eq!(retry_after("99999999"), Some(86_400));
    assert_eq!(retry_after("not-a-date"), None);
    assert_eq!(retry_after("Thu, 01 Jan 1970 00:00:00 GMT"), Some(0));
}

#[test]
fn openrouter_free_model_auto_selection_requires_verified_zero_and_free_suffix() {
    let models = vec![
        ModelInfo {
            id: "paid/big:free".into(),
            name: "Mislabelled Paid".into(),
            context_window: Some(128_000),
            capabilities: Capabilities {
                text: true,
                streaming: true,
                ..Default::default()
            },
            pricing: PricingStatus::NonZero,
        },
        ModelInfo {
            id: "unknown/zero-lookalike:free".into(),
            name: "Unknown Price".into(),
            context_window: Some(128_000),
            capabilities: Capabilities {
                text: true,
                streaming: true,
                ..Default::default()
            },
            pricing: PricingStatus::Unknown,
        },
        ModelInfo {
            id: "vendor/zero-no-suffix".into(),
            name: "Zero No Suffix".into(),
            context_window: Some(128_000),
            capabilities: Capabilities {
                text: true,
                streaming: true,
                ..Default::default()
            },
            pricing: PricingStatus::VerifiedZero,
        },
        ModelInfo {
            id: "vendor/no-stream:free".into(),
            name: "No Stream".into(),
            context_window: Some(128_000),
            capabilities: Capabilities {
                text: true,
                streaming: false,
                ..Default::default()
            },
            pricing: PricingStatus::VerifiedZero,
        },
        ModelInfo {
            id: "vendor/alpha:free".into(),
            name: "Alpha Free".into(),
            context_window: Some(32_768),
            capabilities: Capabilities {
                text: true,
                streaming: true,
                ..Default::default()
            },
            pricing: PricingStatus::VerifiedZero,
        },
        ModelInfo {
            id: "vendor/beta:free".into(),
            name: "Beta Free".into(),
            context_window: Some(32_768),
            capabilities: Capabilities {
                text: true,
                streaming: true,
                ..Default::default()
            },
            pricing: PricingStatus::VerifiedZero,
        },
    ];
    let selected = select_openrouter_free_model(&models).expect("eligible free model");
    assert_eq!(selected.id, "vendor/alpha:free");
    assert!(!is_eligible_openrouter_free_model(&models[0]));
    assert!(!is_eligible_openrouter_free_model(&models[1]));
    assert!(!is_eligible_openrouter_free_model(&models[2]));
    assert!(!is_eligible_openrouter_free_model(&models[3]));
}

#[test]
fn openrouter_daily_quota_tracks_fifty_per_day_and_resets_at_00_00_utc_05_30_ist() {
    // 2026-12-08T23:59:59Z == 2026-12-09T05:29:59+05:30 (just before IST/UTC reset)
    let before_reset = 1_796_774_399_i64;
    let at_reset = before_reset + 1; // 2026-12-09T00:00:00Z == 05:30:00 IST
    assert_eq!(
        OpenRouterDailyQuota::next_reset_utc_seconds(before_reset),
        at_reset
    );
    assert_eq!(
        (at_reset + IST_UTC_OFFSET_SECONDS).rem_euclid(SECONDS_PER_DAY),
        5 * 3_600 + 30 * 60
    );

    let mut quota = OpenRouterDailyQuota::new(before_reset);
    assert_eq!(quota.remaining(before_reset), OPENROUTER_FREE_DAILY_LIMIT);
    for _ in 0..OPENROUTER_FREE_DAILY_LIMIT {
        quota.record_request(before_reset).unwrap();
    }
    assert!(quota.is_limit_reached(before_reset));
    assert_eq!(quota.remaining(before_reset), 0);
    let err = quota.record_request(before_reset).unwrap_err();
    assert_eq!(err.code, ErrorCode::FreeLimitReached);
    assert_eq!(err.chat_error_kind(), ChatErrorKind::FreeLimitReached);

    // At 00:00 UTC / 05:30 IST, quota resets cleanly to 50 remaining.
    assert!(!quota.is_limit_reached(at_reset));
    assert_eq!(quota.remaining(at_reset), OPENROUTER_FREE_DAILY_LIMIT);
    quota.record_request(at_reset).unwrap();
    assert_eq!(quota.remaining(at_reset), OPENROUTER_FREE_DAILY_LIMIT - 1);
}

#[tokio::test]
async fn chat_error_taxonomy_normalizes_errors_without_leaking_raw_provider_text() {
    let daily_limit_reply = Reply::Http {
        status: 429,
        content_type: "application/json",
        headers: vec![
            ("x-ratelimit-limit", "50".into()),
            ("x-ratelimit-remaining", "0".into()),
        ],
        chunks: vec![format!("{{\"raw\":\"{FIXTURE_KEY}\"}}").into_bytes()],
    };
    let server = Server::start(vec![daily_limit_reply]).await;
    let gateway = Gateway::for_test(config(Protocol::OpenRouter, &server.endpoint), false);
    let err = gateway
        .discover_models(&Cancellation::new())
        .await
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::FreeLimitReached);
    assert_eq!(err.chat_error_kind(), ChatErrorKind::FreeLimitReached);
    assert!(!serde_json::to_string(&err).unwrap().contains(FIXTURE_KEY));

    assert_eq!(
        ProviderError::new(ErrorCode::RateLimited).chat_error_kind(),
        ChatErrorKind::RateLimited
    );
    assert_eq!(
        ProviderError::new(ErrorCode::ConsentRequired).chat_error_kind(),
        ChatErrorKind::ConsentNeeded
    );
    assert_eq!(
        ProviderError::new(ErrorCode::Cancelled).chat_error_kind(),
        ChatErrorKind::Cancelled
    );
    assert_eq!(
        ProviderError::new(ErrorCode::UnverifiedPricing).chat_error_kind(),
        ChatErrorKind::RouteUnavailable
    );
    assert_eq!(
        ProviderError::new(ErrorCode::Network).chat_error_kind(),
        ChatErrorKind::RouteUnavailable
    );
}
