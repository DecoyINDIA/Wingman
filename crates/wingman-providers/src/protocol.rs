use crate::sse::SseFrame;
use crate::{
    Capabilities, ErrorCode, FinishReason, GenerationRequest, ModelInfo, PricingStatus, Protocol,
    ProviderError, Role, StreamEvent, Usage,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const MAX_MODELS: usize = 5_000;

pub(crate) fn models_from_json(
    protocol: Protocol,
    value: Value,
) -> Result<Vec<ModelInfo>, ProviderError> {
    if value.get("error").is_some() {
        return Err(error_from_json(&value));
    }
    let field = if protocol == Protocol::Gemini {
        "models"
    } else {
        "data"
    };
    let items = value
        .get(field)
        .and_then(Value::as_array)
        .ok_or_else(|| ProviderError::new(ErrorCode::MalformedResponse))?;
    if items.len() > MAX_MODELS {
        return Err(ProviderError::new(ErrorCode::ResponseTooLarge));
    }
    let mut ids = BTreeSet::new();
    items
        .iter()
        .map(|item| {
            let raw_id = item
                .get(if protocol == Protocol::Gemini {
                    "name"
                } else {
                    "id"
                })
                .and_then(Value::as_str)
                .ok_or_else(|| ProviderError::new(ErrorCode::MalformedResponse))?;
            let id = if protocol == Protocol::Gemini {
                raw_id.strip_prefix("models/").unwrap_or(raw_id)
            } else {
                raw_id
            };
            if id.is_empty()
                || id.len() > 256
                || id.chars().any(char::is_control)
                || !ids.insert(id.to_owned())
            {
                return Err(ProviderError::new(ErrorCode::MalformedResponse));
            }
            let name = item
                .get(if protocol == Protocol::Gemini {
                    "displayName"
                } else {
                    "name"
                })
                .and_then(Value::as_str)
                .unwrap_or(id);
            if name.len() > 512 || name.chars().any(char::is_control) {
                return Err(ProviderError::new(ErrorCode::MalformedResponse));
            }
            let mut capabilities = Capabilities::default();
            let pricing = if protocol == Protocol::OpenRouter {
                let inputs = item.pointer("/architecture/input_modalities");
                let outputs = item.pointer("/architecture/output_modalities");
                capabilities.text = contains(outputs, "text");
                capabilities.streaming = capabilities.text;
                capabilities.vision = contains(inputs, "image");
                capabilities.tools = contains(item.get("supported_parameters"), "tools");
                capabilities.structured_output =
                    contains(item.get("supported_parameters"), "structured_outputs")
                        || contains(item.get("supported_parameters"), "response_format");
                capabilities.embeddings = contains(outputs, "embeddings");
                classify_pricing(item.get("pricing"))
            } else if protocol == Protocol::Gemini {
                capabilities.text =
                    contains(item.get("supportedGenerationMethods"), "generateContent");
                capabilities.streaming = capabilities.text;
                capabilities.embeddings =
                    contains(item.get("supportedGenerationMethods"), "embedContent");
                PricingStatus::Unknown
            } else {
                // OpenAI's model list does not provide a standard capability/price contract.
                // Do not infer vision/tools or cost from a model's name.
                PricingStatus::Unknown
            };
            Ok(ModelInfo {
                id: id.to_owned(),
                name: name.to_owned(),
                context_window: item
                    .get(if protocol == Protocol::Gemini {
                        "inputTokenLimit"
                    } else {
                        "context_length"
                    })
                    .and_then(Value::as_u64),
                capabilities,
                pricing,
            })
        })
        .collect()
}

fn contains(value: Option<&Value>, needle: &str) -> bool {
    value
        .and_then(Value::as_array)
        .is_some_and(|values| values.iter().any(|v| v.as_str() == Some(needle)))
}

/// Catalog prices are decimal strings. Never parse them through f64: tiny
/// positive prices can underflow to zero, and -1 denotes an unknown router cost.
fn decimal_price(value: &Value) -> PricingStatus {
    let Some(text) = value.as_str() else {
        return PricingStatus::Unknown;
    };
    if text.is_empty()
        || text.len() > 128
        || text.trim() != text
        || text.starts_with('-')
        || text.starts_with('+')
    {
        return PricingStatus::Unknown;
    }
    let mut split = text.split(['e', 'E']);
    let mantissa = split.next().unwrap_or("");
    if let Some(exponent) = split.next() {
        let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        if digits.is_empty()
            || !digits.bytes().all(|b| b.is_ascii_digit())
            || split.next().is_some()
        {
            return PricingStatus::Unknown;
        }
    }
    let mut decimal_seen = false;
    let mut digit_seen = false;
    let mut nonzero = false;
    for byte in mantissa.bytes() {
        if byte == b'.' && !decimal_seen {
            decimal_seen = true;
        } else if byte.is_ascii_digit() {
            digit_seen = true;
            nonzero |= byte != b'0';
        } else {
            return PricingStatus::Unknown;
        }
    }
    if !digit_seen {
        PricingStatus::Unknown
    } else if nonzero {
        PricingStatus::NonZero
    } else {
        PricingStatus::VerifiedZero
    }
}

pub(crate) fn classify_pricing(value: Option<&Value>) -> PricingStatus {
    let Some(prices) = value.and_then(Value::as_object) else {
        return PricingStatus::Unknown;
    };
    if !prices.contains_key("prompt") || !prices.contains_key("completion") {
        return PricingStatus::Unknown;
    }
    let mut state = PricingStatus::VerifiedZero;
    for price in prices.values() {
        match decimal_price(price) {
            PricingStatus::Unknown => return PricingStatus::Unknown,
            PricingStatus::NonZero => state = PricingStatus::NonZero,
            PricingStatus::VerifiedZero => {}
        }
    }
    state
}

pub(crate) fn request_body(protocol: Protocol, model: &str, request: &GenerationRequest) -> Value {
    if protocol == Protocol::Gemini {
        let system: Vec<_> = request
            .messages
            .iter()
            .filter(|m| m.role == Role::System)
            .map(|m| json!({"text": m.content}))
            .collect();
        let contents: Vec<_> = request.messages.iter().filter(|m| m.role != Role::System)
            .map(|m| json!({"role": if m.role == Role::Assistant { "model" } else { "user" }, "parts": [{"text": m.content}]})).collect();
        let mut body = json!({"contents": contents, "generationConfig": {"maxOutputTokens": request.max_output_tokens}});
        if !system.is_empty() {
            body["systemInstruction"] = json!({"parts": system});
        }
        body
    } else {
        let mut body = json!({
            "model": model,
            "messages": request.messages,
            "max_tokens": request.max_output_tokens,
            "stream": true,
            "stream_options": {"include_usage": true}
        });
        if protocol == Protocol::OpenRouter {
            body["provider"] = json!({
                "allow_fallbacks": false,
                "require_parameters": true,
                "data_collection": "deny",
                "max_price": {"prompt": 0, "completion": 0, "request": 0, "image": 0}
            });
        }
        body
    }
}

pub(crate) fn error_from_status(status: u16) -> ProviderError {
    ProviderError::new(match status {
        300..=399 => ErrorCode::RedirectBlocked,
        401 => ErrorCode::Unauthorized,
        402 => ErrorCode::PaidUsageDisabled,
        403 => ErrorCode::PermissionDenied,
        404 => ErrorCode::ModelUnavailable,
        408 => ErrorCode::Timeout,
        413 => ErrorCode::ResponseTooLarge,
        429 => ErrorCode::RateLimited,
        500..=599 => ErrorCode::ProviderUnavailable,
        _ => ErrorCode::InvalidRequest,
    })
}

pub(crate) fn error_from_json(value: &Value) -> ProviderError {
    let error = value.get("error").unwrap_or(value);
    let is_daily_free_limit = error
        .get("message")
        .and_then(Value::as_str)
        .is_some_and(|msg| {
            let lower = msg.to_ascii_lowercase();
            lower.contains("free-models-per-day") || lower.contains("daily limit")
        });
    if let Some(code) = error
        .get("code")
        .and_then(Value::as_u64)
        .and_then(|n| u16::try_from(n).ok())
    {
        if code == 429 && is_daily_free_limit {
            return ProviderError::new(ErrorCode::FreeLimitReached);
        }
        return error_from_status(code);
    }
    if is_daily_free_limit {
        return ProviderError::new(ErrorCode::FreeLimitReached);
    }
    ProviderError::new(match error.get("status").and_then(Value::as_str) {
        Some("RESOURCE_EXHAUSTED") => ErrorCode::RateLimited,
        Some("UNAUTHENTICATED") => ErrorCode::Unauthorized,
        Some("PERMISSION_DENIED") => ErrorCode::PermissionDenied,
        Some("INVALID_ARGUMENT") => ErrorCode::InvalidRequest,
        Some("UNAVAILABLE" | "INTERNAL") => ErrorCode::ProviderUnavailable,
        _ => ErrorCode::ProviderUnavailable,
    })
}

#[derive(Default)]
pub(crate) struct ResponseState {
    pub usage: Usage,
    pub finish: Option<FinishReason>,
    pub done: bool,
    pub has_text: bool,
}

impl ResponseState {
    pub fn decode(
        &mut self,
        protocol: Protocol,
        frame: SseFrame,
    ) -> Result<Vec<StreamEvent>, ProviderError> {
        if frame.data == "[DONE]" {
            if self.finish.is_none() && !self.has_text {
                return Err(ProviderError::new(ErrorCode::MalformedResponse));
            }
            self.done = true;
            return Ok(Vec::new());
        }
        let value: Value = serde_json::from_str(&frame.data)
            .map_err(|_| ProviderError::new(ErrorCode::MalformedResponse))?;
        if value.get("error").is_some() || frame.event.as_deref() == Some("error") {
            return Err(error_from_json(&value));
        }
        if protocol == Protocol::Gemini {
            self.gemini(value)
        } else {
            self.compatible(value)
        }
    }

    fn add_text(&mut self, text: &str, output: &mut Vec<StreamEvent>) -> Result<(), ProviderError> {
        if !text.is_empty() {
            if self.finish.is_some() {
                return Err(ProviderError::new(ErrorCode::MalformedResponse));
            }
            self.has_text = true;
            output.push(StreamEvent::TextDelta {
                text: text.to_owned(),
            });
        }
        Ok(())
    }

    fn add_usage(&mut self, usage: Usage, output: &mut Vec<StreamEvent>) {
        self.usage.merge(&usage);
        output.push(StreamEvent::Usage {
            usage: self.usage.clone(),
        });
    }

    fn compatible(&mut self, value: Value) -> Result<Vec<StreamEvent>, ProviderError> {
        let mut output = Vec::new();
        if let Some(usage) = value.get("usage").filter(|v| !v.is_null()) {
            if !usage.is_object() {
                return Err(ProviderError::new(ErrorCode::MalformedResponse));
            }
            self.add_usage(
                Usage {
                    input_tokens: usage.get("prompt_tokens").and_then(Value::as_u64),
                    output_tokens: usage.get("completion_tokens").and_then(Value::as_u64),
                    total_tokens: usage.get("total_tokens").and_then(Value::as_u64),
                },
                &mut output,
            );
        }
        let choices = value
            .get("choices")
            .and_then(Value::as_array)
            .ok_or_else(|| ProviderError::new(ErrorCode::MalformedResponse))?;
        if choices.len() > 1 {
            return Err(ProviderError::new(ErrorCode::MalformedResponse));
        }
        for choice in choices {
            if choice
                .get("index")
                .and_then(Value::as_u64)
                .is_some_and(|n| n != 0)
            {
                return Err(ProviderError::new(ErrorCode::MalformedResponse));
            }
            if let Some(delta) = choice.get("delta") {
                if !delta.is_object() {
                    return Err(ProviderError::new(ErrorCode::MalformedResponse));
                }
                if delta
                    .get("tool_calls")
                    .and_then(Value::as_array)
                    .is_some_and(|v| !v.is_empty())
                    || delta.get("function_call").is_some()
                {
                    return Err(ProviderError::new(ErrorCode::UnsupportedCapability));
                }
                if let Some(content) = delta.get("content").filter(|v| !v.is_null()) {
                    let text = content
                        .as_str()
                        .ok_or_else(|| ProviderError::new(ErrorCode::UnsupportedCapability))?;
                    self.add_text(text, &mut output)?;
                }
                // Reasoning fields are intentionally not forwarded into user activity.
            }
            if let Some(reason) = choice.get("finish_reason").filter(|v| !v.is_null()) {
                self.finish = Some(match reason.as_str() {
                    Some("stop") => FinishReason::Stop,
                    Some("length") => FinishReason::Length,
                    Some("content_filter") => FinishReason::ContentFilter,
                    Some("tool_calls" | "function_call") => {
                        return Err(ProviderError::new(ErrorCode::UnsupportedCapability));
                    }
                    Some(_) => FinishReason::Other,
                    None => return Err(ProviderError::new(ErrorCode::MalformedResponse)),
                });
            }
        }
        Ok(output)
    }

    fn gemini(&mut self, value: Value) -> Result<Vec<StreamEvent>, ProviderError> {
        if value.pointer("/promptFeedback/blockReason").is_some() {
            return Err(ProviderError::new(ErrorCode::ContentBlocked));
        }
        let mut output = Vec::new();
        let candidates = value
            .get("candidates")
            .and_then(Value::as_array)
            .ok_or_else(|| ProviderError::new(ErrorCode::MalformedResponse))?;
        if candidates.len() > 1 {
            return Err(ProviderError::new(ErrorCode::MalformedResponse));
        }
        for candidate in candidates {
            if let Some(parts) = candidate
                .pointer("/content/parts")
                .and_then(Value::as_array)
            {
                for part in parts {
                    if part.get("thought").and_then(Value::as_bool) == Some(true) {
                        continue;
                    }
                    if part.get("functionCall").is_some() || part.get("inlineData").is_some() {
                        return Err(ProviderError::new(ErrorCode::UnsupportedCapability));
                    }
                    if let Some(text) = part.get("text") {
                        self.add_text(
                            text.as_str()
                                .ok_or_else(|| ProviderError::new(ErrorCode::MalformedResponse))?,
                            &mut output,
                        )?;
                    }
                }
            }
            if let Some(reason) = candidate.get("finishReason") {
                self.finish = Some(match reason.as_str() {
                    Some("STOP") => FinishReason::Stop,
                    Some("MAX_TOKENS") => FinishReason::Length,
                    Some("SAFETY" | "RECITATION" | "BLOCKLIST" | "PROHIBITED_CONTENT" | "SPII") => {
                        FinishReason::ContentFilter
                    }
                    Some(_) => FinishReason::Other,
                    None => return Err(ProviderError::new(ErrorCode::MalformedResponse)),
                });
            }
        }
        if let Some(usage) = value.get("usageMetadata") {
            if !usage.is_object() {
                return Err(ProviderError::new(ErrorCode::MalformedResponse));
            }
            self.add_usage(
                Usage {
                    input_tokens: usage.get("promptTokenCount").and_then(Value::as_u64),
                    output_tokens: usage.get("candidatesTokenCount").and_then(Value::as_u64),
                    total_tokens: usage.get("totalTokenCount").and_then(Value::as_u64),
                },
                &mut output,
            );
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_check_rejects_tiny_positive_negative_missing_and_malformed() {
        for pricing in [
            json!({"prompt":"1e-999","completion":"0"}),
            json!({"prompt":"-1","completion":"-1"}),
            json!({"prompt":"0"}),
            json!({"prompt":"NaN","completion":"0"}),
            json!({"prompt":0,"completion":0}),
            json!({"prompt":"0","completion":"0","new_fee":"0.0001"}),
            json!({"prompt":"0","completion":"0","unknown_fee":null}),
        ] {
            assert_ne!(
                classify_pricing(Some(&pricing)),
                PricingStatus::VerifiedZero
            );
        }
        assert_eq!(
            classify_pricing(Some(
                &json!({"prompt":"0.0","completion":"0e-6","request":"0"})
            )),
            PricingStatus::VerifiedZero
        );
    }

    #[test]
    fn duplicate_catalog_id_is_not_allowed_to_override_price() {
        assert!(
            models_from_json(
                Protocol::OpenRouter,
                json!({"data":[{"id":"a"},{"id":"a"}]})
            )
            .is_err()
        );
    }

    #[test]
    fn free_request_enforces_server_price_privacy_and_no_fallbacks() {
        let request = GenerationRequest {
            messages: vec![],
            max_output_tokens: 100,
        };
        let body = request_body(Protocol::OpenRouter, "test/free", &request);
        assert_eq!(
            body["provider"]["max_price"],
            json!({"prompt":0,"completion":0,"request":0,"image":0})
        );
        assert_eq!(body["provider"]["allow_fallbacks"], false);
        assert_eq!(body["provider"]["data_collection"], "deny");
        assert!(body.get("models").is_none());
    }

    #[test]
    fn gemini_request_separates_system_and_maps_assistant() {
        let request = GenerationRequest {
            messages: vec![
                crate::Message {
                    role: Role::System,
                    content: "trusted instructions".into(),
                },
                crate::Message {
                    role: Role::User,
                    content: "hello".into(),
                },
                crate::Message {
                    role: Role::Assistant,
                    content: "hi".into(),
                },
            ],
            max_output_tokens: 100,
        };
        let body = request_body(Protocol::Gemini, "model", &request);
        assert_eq!(
            body["systemInstruction"]["parts"][0]["text"],
            "trusted instructions"
        );
        assert_eq!(body["contents"][1]["role"], "model");
        assert_eq!(body["contents"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn tools_are_explicitly_unsupported_and_errors_are_redacted() {
        let mut state = ResponseState::default();
        let error = state
            .decode(
                Protocol::OpenRouter,
                SseFrame {
                    data: json!({"error":{"code":429,"message":"SECRET AND PRIVATE PROMPT"}})
                        .to_string(),
                    event: None,
                },
            )
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::RateLimited);
        assert!(!format!("{error:?}").contains("SECRET"));
        let error = state
            .decode(
                Protocol::OpenRouter,
                SseFrame {
                    data: json!({"choices":[{"delta":{"tool_calls":[{}]}}]}).to_string(),
                    event: None,
                },
            )
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::UnsupportedCapability);
    }

    #[test]
    fn private_reasoning_does_not_enter_visible_output() {
        let mut state = ResponseState::default();
        let events = state.decode(Protocol::Gemini, SseFrame { data: json!({"candidates":[{"content":{"parts":[{"thought":true,"text":"hidden"},{"text":"visible"}]},"finishReason":"STOP"}]}).to_string(), event: None }).unwrap();
        assert_eq!(
            events,
            vec![StreamEvent::TextDelta {
                text: "visible".into()
            }]
        );
    }
}
