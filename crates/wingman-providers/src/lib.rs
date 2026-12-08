//! Provider-neutral text streaming with explicit cost and data policy.
//!
//! A successful contract test does not certify live provider eligibility. Public
//! Gemini generation is held for terms review. Generic compatible generation
//! is held until authoritative price/account budgets can be established. Only
//! OpenRouter's current zero-price catalog routes may generate in this increment.
//! No paid routing, implicit fallback, automatic retry, or tool execution exists.

mod protocol;
mod sse;
mod types;

pub use types::*;

use futures_util::StreamExt;
use protocol::{ResponseState, error_from_json, error_from_status, models_from_json, request_body};
use reqwest::{Client, RequestBuilder, Response, header};
use serde_json::Value;
use sse::SseDecoder;
use std::{
    future::Future,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::{Duration, Instant, SystemTime},
};
use tokio::sync::{OnceCell, RwLock, Semaphore, mpsc};
use url::Url;

const CATALOG_TTL: Duration = Duration::from_secs(300);

pub struct Gateway {
    config: GatewayConfig,
    endpoint: Url,
    client: OnceCell<Client>,
    catalog: RwLock<Option<(Instant, Vec<ModelInfo>)>>,
    requests: Semaphore,
    #[cfg(test)]
    test_endpoint: bool,
    #[cfg(test)]
    synthetic_generation: bool,
}

impl Gateway {
    /// Validates configuration without contacting the network. HTTPS/DNS/TLS
    /// validation also happens before the first request. Keys never enter URLs.
    pub fn new(config: GatewayConfig) -> Result<Self, ProviderError> {
        validate_config(&config)?;
        let endpoint = validate_endpoint(&config)?;
        Ok(Self::from_config(config, endpoint))
    }

    fn from_config(config: GatewayConfig, endpoint: Url) -> Self {
        Self {
            config,
            endpoint,
            client: OnceCell::new(),
            catalog: RwLock::new(None),
            requests: Semaphore::new(1),
            #[cfg(test)]
            test_endpoint: false,
            #[cfg(test)]
            synthetic_generation: false,
        }
    }

    /// Catalog metadata is provider-reported. Unsupported gateway features stay
    /// unsupported even when the underlying model advertises them.
    pub async fn discover_models(
        &self,
        cancel: &Cancellation,
    ) -> Result<Vec<ModelInfo>, ProviderError> {
        self.bounded(cancel, async {
            let _permit = self
                .requests
                .acquire()
                .await
                .map_err(|_| ProviderError::new(ErrorCode::Cancelled))?;
            self.catalog_inner(true).await
        })
        .await
    }

    /// Uses discovery/account metadata; it does not send a paid generation probe.
    /// Generic model-list success cannot prove an API key was authenticated.
    pub async fn validate_key(
        &self,
        cancel: &Cancellation,
    ) -> Result<KeyValidation, ProviderError> {
        self.bounded(cancel, async {
            let _permit = self
                .requests
                .acquire()
                .await
                .map_err(|_| ProviderError::new(ErrorCode::Cancelled))?;
            if self.config.protocol == Protocol::OpenRouter {
                let url = self.url(&["key"])?;
                let response = self
                    .send(self.authenticated(self.client().await?.get(url))?)
                    .await?;
                let value = self.read_json(response, 65_536).await?;
                if value.get("error").is_some() {
                    return Err(error_from_json(&value));
                }
                let data = value
                    .get("data")
                    .filter(|v| v.is_object())
                    .ok_or_else(|| ProviderError::new(ErrorCode::MalformedResponse))?;
                Ok(KeyValidation {
                    authenticated: true,
                    generation_tested: false,
                    free_tier_account: data.get("is_free_tier").and_then(Value::as_bool),
                })
            } else {
                self.catalog_inner(true).await?;
                Ok(KeyValidation {
                    authenticated: self.config.protocol == Protocol::Gemini,
                    generation_tested: false,
                    free_tier_account: None,
                })
            }
        })
        .await
    }

    /// Streams with caller-selected channel capacity. Backpressure stops polling
    /// the network; cancellation, consumer closure, and the overall deadline
    /// interrupt all waits, including a full output channel. A returned error can
    /// follow partial text: retain that text as interrupted, never as completed.
    pub async fn stream(
        &self,
        request: GenerationRequest,
        events: mpsc::Sender<StreamEvent>,
        cancel: Cancellation,
    ) -> Result<Usage, ProviderError> {
        let observer = events.clone();
        tokio::select! {
            biased;
            _ = cancel.cancelled() => Err(ProviderError::new(ErrorCode::Cancelled)),
            _ = observer.closed() => Err(ProviderError::new(ErrorCode::ConsumerClosed)),
            result = self.bounded(&cancel, async {
                let _permit = self.requests.acquire().await.map_err(|_| ProviderError::new(ErrorCode::Cancelled))?;
                self.stream_inner(request, events).await
            }) => result,
        }
    }

    async fn stream_inner(
        &self,
        request: GenerationRequest,
        events: mpsc::Sender<StreamEvent>,
    ) -> Result<Usage, ProviderError> {
        self.check_policy()?;
        validate_request(&request, &self.config)?;
        if self.config.protocol == Protocol::OpenRouter {
            let models = self.catalog_inner(false).await?;
            let model = models
                .iter()
                .find(|m| m.id == self.config.model)
                .ok_or_else(|| ProviderError::new(ErrorCode::ModelUnavailable))?;
            if model.pricing != PricingStatus::VerifiedZero {
                return Err(ProviderError::new(ErrorCode::UnverifiedPricing));
            }
            if !model.capabilities.text || !model.capabilities.streaming {
                return Err(ProviderError::new(ErrorCode::UnsupportedCapability));
            }
        }
        let mut url = if self.config.protocol == Protocol::Gemini {
            let model = self
                .config
                .model
                .strip_prefix("models/")
                .unwrap_or(&self.config.model);
            let mut url = self.url(&["models", &format!("{model}:streamGenerateContent")])?;
            url.query_pairs_mut().append_pair("alt", "sse");
            url
        } else {
            self.url(&["chat", "completions"])?
        };
        url.set_fragment(None);
        let body = serde_json::to_vec(&request_body(
            self.config.protocol,
            &self.config.model,
            &request,
        ))
        .map_err(|_| ProviderError::new(ErrorCode::InvalidRequest))?;
        if body.len() > self.config.limits.max_request_bytes {
            return Err(ProviderError::new(ErrorCode::InvalidRequest));
        }
        let request = self
            .authenticated(self.client().await?.post(url))?
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::ACCEPT, "text/event-stream")
            .body(body);
        let response = self.send(request).await?;
        let stream_content = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(';').next())
            .is_some_and(|s| s.trim().eq_ignore_ascii_case("text/event-stream"));
        if !stream_content {
            let value = self
                .read_json(response, self.config.limits.max_frame_bytes)
                .await?;
            return Err(if value.get("error").is_some() {
                error_from_json(&value)
            } else {
                ProviderError::new(ErrorCode::MalformedResponse)
            });
        }
        let mut stream = response.bytes_stream();
        let mut total = 0usize;
        let mut decoder = SseDecoder::new(self.config.limits.max_frame_bytes);
        let mut state = ResponseState::default();
        while let Some(chunk) = tokio::time::timeout(
            Duration::from_millis(self.config.limits.idle_timeout_ms),
            stream.next(),
        )
        .await
        .map_err(|_| ProviderError::new(ErrorCode::Timeout))?
        {
            let chunk = chunk.map_err(normalize_transport)?;
            total = total
                .checked_add(chunk.len())
                .ok_or_else(|| ProviderError::new(ErrorCode::ResponseTooLarge))?;
            if total > self.config.limits.max_response_bytes {
                return Err(ProviderError::new(ErrorCode::ResponseTooLarge));
            }
            for frame in decoder.push(&chunk)? {
                for event in state.decode(self.config.protocol, frame)? {
                    events
                        .send(event)
                        .await
                        .map_err(|_| ProviderError::new(ErrorCode::ConsumerClosed))?;
                }
                if state.done {
                    break;
                }
            }
            if state.done {
                break;
            }
        }
        if !state.done && (state.finish.is_none() || decoder.has_partial_frame()) {
            return Err(ProviderError::new(ErrorCode::TruncatedStream));
        }
        let reason = state.finish.unwrap_or(FinishReason::Other);
        events
            .send(StreamEvent::Finished { reason })
            .await
            .map_err(|_| ProviderError::new(ErrorCode::ConsumerClosed))?;
        Ok(state.usage)
    }

    fn check_policy(&self) -> Result<(), ProviderError> {
        if !self.config.free_only {
            return Err(ProviderError::new(ErrorCode::PaidUsageDisabled));
        }
        #[cfg(test)]
        if self.synthetic_generation {
            return Ok(());
        }
        if self.config.protocol == Protocol::Gemini {
            return Err(ProviderError::new(ErrorCode::PolicyHold));
        }
        if !self.config.allow_personal_data {
            return Err(ProviderError::new(ErrorCode::ConsentRequired));
        }
        if self.config.protocol != Protocol::OpenRouter {
            return Err(ProviderError::new(ErrorCode::UnverifiedPricing));
        }
        Ok(())
    }

    async fn catalog_inner(&self, force: bool) -> Result<Vec<ModelInfo>, ProviderError> {
        if !force {
            let guard = self.catalog.read().await;
            if let Some((fetched, models)) = guard.as_ref()
                && fetched.elapsed() < CATALOG_TTL
            {
                return Ok(models.clone());
            }
        }
        let segments: &[&str] = if self.config.protocol == Protocol::OpenRouter {
            &["models", "user"]
        } else {
            &["models"]
        };
        let url = self.url(segments)?;
        let mut models = Vec::new();
        let mut token: Option<String> = None;
        let mut seen_tokens = std::collections::BTreeSet::new();
        for _ in 0..10 {
            let mut page = url.clone();
            if let Some(ref token) = token {
                page.query_pairs_mut().append_pair("pageToken", token);
            }
            let response = self
                .send(self.authenticated(self.client().await?.get(page))?)
                .await?;
            let value = self
                .read_json(response, self.config.limits.max_catalog_bytes)
                .await?;
            token = if self.config.protocol == Protocol::Gemini {
                value
                    .get("nextPageToken")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            } else {
                None
            };
            models.extend(models_from_json(self.config.protocol, value)?);
            if models.len() > 5_000 {
                return Err(ProviderError::new(ErrorCode::ResponseTooLarge));
            }
            if token.is_none() {
                let unique: std::collections::BTreeSet<_> = models.iter().map(|m| &m.id).collect();
                if unique.len() != models.len() {
                    return Err(ProviderError::new(ErrorCode::MalformedResponse));
                }
                *self.catalog.write().await = Some((Instant::now(), models.clone()));
                return Ok(models);
            }
            let token_ref = token.as_ref().expect("checked above");
            if token_ref.len() > 4096 || !seen_tokens.insert(token_ref.clone()) {
                return Err(ProviderError::new(ErrorCode::MalformedResponse));
            }
        }
        Err(ProviderError::new(ErrorCode::ResponseTooLarge))
    }

    async fn client(&self) -> Result<&Client, ProviderError> {
        self.client
            .get_or_try_init(|| async {
                let host = self
                    .endpoint
                    .host_str()
                    .ok_or_else(|| ProviderError::new(ErrorCode::InvalidConfig))?;
                let port = self
                    .endpoint
                    .port_or_known_default()
                    .ok_or_else(|| ProviderError::new(ErrorCode::InvalidConfig))?;
                // Resolve once into an allow-checked, pinned address list. The client
                // never does a second unchecked DNS resolution when connecting.
                let lookup_host = host.trim_start_matches('[').trim_end_matches(']');
                let addrs: Vec<SocketAddr> = tokio::net::lookup_host((lookup_host, port))
                    .await
                    .map_err(|_| ProviderError::new(ErrorCode::Network))?
                    .collect();
                if addrs.is_empty()
                    || (!self.is_test_endpoint() && addrs.iter().any(|a| !public_ip(a.ip())))
                {
                    return Err(ProviderError::new(ErrorCode::EndpointBlocked));
                }
                Client::builder()
                    .https_only(!self.is_test_endpoint())
                    .redirect(reqwest::redirect::Policy::none())
                    .no_proxy()
                    .resolve_to_addrs(host, &addrs)
                    .connect_timeout(Duration::from_millis(self.config.limits.connect_timeout_ms))
                    .timeout(Duration::from_millis(self.config.limits.total_timeout_ms))
                    .pool_idle_timeout(Duration::from_secs(90))
                    .user_agent("Wingman/0.1")
                    .build()
                    .map_err(|_| ProviderError::new(ErrorCode::InvalidConfig))
            })
            .await
    }

    fn authenticated(&self, builder: RequestBuilder) -> Result<RequestBuilder, ProviderError> {
        let (name, mut value) = if self.config.protocol == Protocol::Gemini {
            (
                header::HeaderName::from_static("x-goog-api-key"),
                header::HeaderValue::from_str(self.config.api_key.expose()),
            )
        } else {
            (
                header::AUTHORIZATION,
                header::HeaderValue::from_str(&format!("Bearer {}", self.config.api_key.expose())),
            )
        };
        let value = value
            .as_mut()
            .map_err(|_| ProviderError::new(ErrorCode::InvalidConfig))?;
        value.set_sensitive(true);
        Ok(builder.header(name, value.clone()))
    }

    fn url(&self, segments: &[&str]) -> Result<Url, ProviderError> {
        let mut url = self.endpoint.clone();
        {
            let mut path = url
                .path_segments_mut()
                .map_err(|_| ProviderError::new(ErrorCode::InvalidConfig))?;
            path.pop_if_empty();
            for segment in segments {
                path.push(segment);
            }
        }
        Ok(url)
    }

    async fn send(&self, request: RequestBuilder) -> Result<Response, ProviderError> {
        let response = request.send().await.map_err(normalize_transport)?;
        if !response.status().is_success() {
            let status = response.status().as_u16();
            let is_daily_free_exhausted = status == 429
                && self.config.protocol == Protocol::OpenRouter
                && response
                    .headers()
                    .get("x-ratelimit-limit")
                    .and_then(|h| h.to_str().ok())
                    .is_some_and(|v| v.trim() == "50")
                && response
                    .headers()
                    .get("x-ratelimit-remaining")
                    .and_then(|h| h.to_str().ok())
                    .is_some_and(|v| v.trim() == "0");
            let mut error = if is_daily_free_exhausted {
                ProviderError::new(ErrorCode::FreeLimitReached)
            } else {
                error_from_status(status)
            };
            error.retry_after_seconds = response
                .headers()
                .get(header::RETRY_AFTER)
                .and_then(|h| h.to_str().ok())
                .and_then(retry_after);
            // Provider response bodies may contain reflected keys/prompts.
            // Never forward or log them, even for debugging an unsuccessful call.
            return Err(error);
        }
        Ok(response)
    }

    async fn read_json(&self, response: Response, limit: usize) -> Result<Value, ProviderError> {
        if response.content_length().is_some_and(|n| n > limit as u64) {
            return Err(ProviderError::new(ErrorCode::ResponseTooLarge));
        }
        let mut body = Vec::new();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = tokio::time::timeout(
            Duration::from_millis(self.config.limits.idle_timeout_ms),
            stream.next(),
        )
        .await
        .map_err(|_| ProviderError::new(ErrorCode::Timeout))?
        {
            let chunk = chunk.map_err(normalize_transport)?;
            if body.len().saturating_add(chunk.len()) > limit {
                return Err(ProviderError::new(ErrorCode::ResponseTooLarge));
            }
            body.extend_from_slice(&chunk);
        }
        serde_json::from_slice(&body).map_err(|_| ProviderError::new(ErrorCode::MalformedResponse))
    }

    async fn bounded<T>(
        &self,
        cancel: &Cancellation,
        future: impl Future<Output = Result<T, ProviderError>>,
    ) -> Result<T, ProviderError> {
        tokio::select! {
            biased;
            _ = cancel.cancelled() => Err(ProviderError::new(ErrorCode::Cancelled)),
            result = tokio::time::timeout(Duration::from_millis(self.config.limits.total_timeout_ms), future) =>
                result.map_err(|_| ProviderError::new(ErrorCode::Timeout))?,
        }
    }

    fn is_test_endpoint(&self) -> bool {
        #[cfg(test)]
        {
            self.test_endpoint
        }
        #[cfg(not(test))]
        {
            false
        }
    }

    #[cfg(test)]
    fn for_test(config: GatewayConfig, synthetic_generation: bool) -> Self {
        validate_config(&config).unwrap();
        let endpoint = Url::parse(&config.endpoint).unwrap();
        assert_eq!(endpoint.host_str(), Some("127.0.0.1"));
        let mut gateway = Self::from_config(config, endpoint);
        gateway.test_endpoint = true;
        gateway.synthetic_generation = synthetic_generation;
        gateway
    }
}

fn validate_config(config: &GatewayConfig) -> Result<(), ProviderError> {
    let key = config.api_key.expose();
    let l = &config.limits;
    if key.is_empty()
        || key.len() > 8192
        || key.trim() != key
        || key.bytes().any(|b| !(0x21..=0x7e).contains(&b))
        || config.model.len() > 256
        || config.model.chars().any(char::is_control)
        || !(1..=60_000).contains(&l.connect_timeout_ms)
        || !(1..=600_000).contains(&l.total_timeout_ms)
        || !(1..=120_000).contains(&l.idle_timeout_ms)
        || l.connect_timeout_ms > l.total_timeout_ms
        || l.idle_timeout_ms > l.total_timeout_ms
        || !(128..=1_048_576).contains(&l.max_request_bytes)
        || !(128..=16_777_216).contains(&l.max_response_bytes)
        || !(128..=262_144).contains(&l.max_frame_bytes)
        || l.max_frame_bytes > l.max_response_bytes
        || !(128..=16_777_216).contains(&l.max_catalog_bytes)
        || !(1..=32_768).contains(&l.max_output_tokens)
    {
        return Err(ProviderError::new(ErrorCode::InvalidConfig));
    }
    Ok(())
}

fn validate_endpoint(config: &GatewayConfig) -> Result<Url, ProviderError> {
    let url =
        Url::parse(&config.endpoint).map_err(|_| ProviderError::new(ErrorCode::InvalidConfig))?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.port_or_known_default() != Some(443)
        || url.path().len() > 1024
    {
        return Err(ProviderError::new(ErrorCode::EndpointBlocked));
    }
    let host = url.host_str().unwrap_or_default();
    if matches!(url.host(), Some(url::Host::Ipv4(ip)) if !public_v4(ip))
        || matches!(url.host(), Some(url::Host::Ipv6(ip)) if !public_v6(ip))
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || !host.contains('.') && !host.contains(':')
    {
        return Err(ProviderError::new(ErrorCode::EndpointBlocked));
    }
    let path = url.path().trim_end_matches('/');
    if (config.protocol == Protocol::OpenRouter && (host != "openrouter.ai" || path != "/api/v1"))
        || (config.protocol == Protocol::Gemini
            && (host != "generativelanguage.googleapis.com" || path != "/v1beta"))
    {
        return Err(ProviderError::new(ErrorCode::EndpointBlocked));
    }
    Ok(url)
}

fn validate_request(
    request: &GenerationRequest,
    config: &GatewayConfig,
) -> Result<(), ProviderError> {
    if config.model.is_empty()
        || request.messages.is_empty()
        || request.messages.len() > 200
        || request.max_output_tokens == 0
        || request.max_output_tokens > config.limits.max_output_tokens
    {
        return Err(ProviderError::new(ErrorCode::InvalidRequest));
    }
    if config.protocol == Protocol::Gemini {
        let model = config
            .model
            .strip_prefix("models/")
            .unwrap_or(&config.model);
        if model.is_empty()
            || !model
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
        {
            return Err(ProviderError::new(ErrorCode::InvalidRequest));
        }
    }
    let mut bytes = 0usize;
    let mut started = false;
    let mut user = false;
    for message in &request.messages {
        bytes = bytes.saturating_add(message.content.len());
        if bytes > config.limits.max_request_bytes || (started && message.role == Role::System) {
            return Err(ProviderError::new(ErrorCode::InvalidRequest));
        }
        started |= message.role != Role::System;
        user |= message.role == Role::User && !message.content.trim().is_empty();
    }
    if !user {
        return Err(ProviderError::new(ErrorCode::InvalidRequest));
    }
    Ok(())
}

fn normalize_transport(error: reqwest::Error) -> ProviderError {
    ProviderError::new(if error.is_timeout() {
        ErrorCode::Timeout
    } else {
        ErrorCode::Network
    })
}

fn retry_after(value: &str) -> Option<u64> {
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(seconds.min(86_400));
    }
    httpdate::parse_http_date(value).ok().map(|date| {
        date.duration_since(SystemTime::now())
            .unwrap_or_default()
            .as_secs()
            .min(86_400)
    })
}

fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => public_v4(ip),
        IpAddr::V6(ip) => public_v6(ip),
    }
}

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(a == 0
        || a == 10
        || a == 127
        || a >= 224
        || (a == 100 && (64..=127).contains(&b))
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && (b == 168 || b == 0 && (c == 0 || c == 2)))
        || (a == 192 && b == 88 && c == 99)
        || (a == 198 && (b == 18 || b == 19 || b == 51 && c == 100))
        || (a == 203 && b == 0 && c == 113))
}

fn public_v6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    // Allow global unicast only; exclude transition/special/documentation space.
    (s[0] & 0xe000) == 0x2000
        && s[0] != 0x2002
        && s[0] != 0x3fff
        && !(s[0] == 0x2001 && (s[1] <= 0x01ff || s[1] == 0x0db8))
}

#[cfg(test)]
mod transport_tests;
