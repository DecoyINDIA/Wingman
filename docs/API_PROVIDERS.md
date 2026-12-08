# AI providers and gateway

Implementation: `crates/wingman-providers`. Contract version: **0.1 development**. Documentation checked against primary sources on **2026-11-28**.

**Gate G2 remains blocked by unfinished engineering and missing live evidence.** Only the OpenRouter consumer generation route is enabled; a second independently eligible consumer route still needs its policy/authorization implementation and adapter acceptance. Supplying two keys alone cannot meet this gate. No owner-authorized real API keys were supplied. Local socket contract tests exercise real HTTP and protocol parsing against synthetic responses; they do not establish provider availability, account eligibility, free quota, billing behavior, or commercial suitability.

The [second-provider assessment](research/SECOND_PROVIDER_ASSESSMENT.md) checks current Groq, Mistral, Cerebras, Hugging Face and Cloudflare documentation. Cloudflare Workers AI is a candidate for further account/authorization investigation, not an enabled adapter. An account's free allowance is distinct from a zero model price; account changes, quota exhaustion and paid fallback require explicit policy and live evidence. The assessment does not authorize billing or approve production terms.

## What exists

The gateway implements authenticated model discovery, provider-specific key-check semantics, bounded HTTP/SSE text generation, cancellation, metadata caching, normalized errors, usage events, and explicit generation policy. Two wire protocols exist: OpenAI-compatible chat completions and native Gemini streaming. OpenRouter adds an authoritative catalog price check and request-side routing constraints.

No provider owns companion identity, conversation persistence, memories, task state, or tool grants. The caller assembles permitted context and supplies typed messages. The gateway does not execute model tool calls, run an autonomous loop, retry silently, select another model, or send data to a fallback provider.

| Connection | Protocol implementation | Consumer generation status | Evidence and remaining work |
| --- | --- | --- | --- |
| OpenRouter | Native catalog/account metadata plus OpenAI-compatible HTTP/SSE | Permitted only with explicit remote-data authorization, selected model, and verified zero pricing; unavailable routes fail closed | Synthetic socket contracts; owner-approved live account and data-policy/terms review still required for release |
| Google Gemini | Native model listing/pagination, request encoding, HTTP/SSE parsing and usage | **Policy hold** in all production constructors | Synthetic protocol tests do not waive provider terms |
| Generic OpenAI-compatible HTTPS endpoint | Model discovery and compatible protocol | **Held for unknown pricing/account budget** | A successful public model-list request does not prove key authentication or free usage |
| OpenAI, Groq, Cerebras, xAI, DeepSeek, Mistral, Together, Hugging Face | Potential compatible adapter candidates | Planned, individually unverified | Validate each endpoint, model API, stream contract, account eligibility, pricing and data policy; names are not certifications |
| Anthropic Claude | Native Messages adapter | Planned | Distinct auth, event protocol, capability and usage contracts needed |
| Ollama/self-hosted LAN model | Device-only local endpoint policy | Planned | Current public gateway rejects HTTP/private addresses; do not bypass this guard to imply support |
| On-device models | Local model runtime | Planned | Device RAM, model license, installation size, quality and battery require separate validation |

### Provider decisions for 1.0 (ADR-007, 2026-12-08)

| Route | Decision | Reason |
| --- | --- | --- |
| OpenRouter `:free` | Enabled (rung 2) | Verified zero price; data collection denied; 50 requests a day per user account |
| On-device model (LiteRT-LM) | Planned rung 1 and G2's second connection | No account and no per-request cost; licence and eligibility decided by the M3 bake-off |
| Gemini free tier | Excluded | Current terms (effective 2026-03-23) prohibit personal information on unpaid services and say the API is "not for consumer use" |
| Groq, Mistral, Cerebras, Hugging Face, Sarvam | Excluded from free-only mode | Consumer-use clause, no free API, a trial only, or paid after credit (`research/INDIA_FREE_AI.md`) |
| Cloudflare Workers AI | Candidate, off the release path | Eligibility unresolved; impractical setup for mass users |
| Any paid route | Not built for 1.0 | MASTER_PLAN D06 |

Before any remote request, the core's sensitive-pattern detector redacts Aadhaar, PAN, card, account+IFSC, OTP and UPI PIN data (MASTER_PLAN D10).

### Provider eligibility is separate from protocol compatibility

The [Gemini additional terms](https://ai.google.dev/gemini-api/terms) describe professional/business use and restrictions on personal, confidential, or sensitive information in unpaid services. Wingman's consumer-companion generation route is therefore disabled pending an applicable eligibility decision. A user's data-sharing checkbox cannot waive a provider's terms. Discovery can inspect metadata without transmitting conversation content.

[OpenRouter's catalog documentation](https://openrouter.ai/docs/api_reference/models) provides current pricing/capability metadata, distinguishes dynamic router prices from zero-price entries, and describes free variants as rate-limited testing/evaluation endpoints. Wingman does not promise continuous free production capacity or any particular model. A provider/account can impose additional restrictions.

[OpenAI's key-safety guidance](https://help.openai.com/en/articles/5112595-best-practices-for-api-key-safety) recommends backend handling rather than shipping keys in a mobile application. Wingman never includes a developer-owned shared key. Owner-controlled gateway deployment and each provider's BYOK eligibility must be reviewed before release; Keystore encryption is not a blanket claim that direct mobile key use satisfies every provider's requirements.

## Native integration contract

`GatewayConfig` supports deserialization for an in-memory FFI request and deliberately has no `Serialize` implementation. Android authenticates and encrypts the protocol, endpoint, selected model and key together in its Keystore-backed credential record, separately from the core content database. Do not save plaintext or log the complete example object.

```json
{
  "protocol": "open_router",
  "endpoint": "https://openrouter.ai/api/v1",
  "api_key": "SUPPLIED_FROM_KEYSTORE_IN_MEMORY",
  "model": "SELECT_FROM_CURRENT_CATALOG",
  "free_only": true,
  "allow_personal_data": true
}
```

`protocol` accepts `open_router`, `open_ai_compatible`, or `gemini`. `model` may be empty for discovery only. Consent defaults to false. Free-only defaults to true; setting it to false does **not** authorize spending and returns `paid_usage_disabled`. Unknown JSON fields are rejected so misspelled policy controls cannot silently disappear.

```rust,ignore
let gateway = Gateway::new(config)?;
let cancel = Cancellation::new();
let validation = gateway.validate_key(&cancel).await?;
let models = gateway.discover_models(&cancel).await?;
let usage = gateway.stream(request, bounded_sender, cancel.clone()).await?;
```

Public methods:

- `Gateway::new(GatewayConfig) -> Result<Gateway, ProviderError>`: structural validation only; no network call.
- `discover_models(&Cancellation) -> Result<Vec<ModelInfo>, ProviderError>`: refreshes catalog metadata.
- `validate_key(&Cancellation) -> Result<KeyValidation, ProviderError>`: metadata/account request, never a generation probe. OpenRouter uses authenticated `/key`; generic model-list success returns `authenticated: false`.
- `stream(GenerationRequest, tokio::sync::mpsc::Sender<StreamEvent>, Cancellation) -> Result<Usage, ProviderError>`: emits bounded events and returns normalized usage or an actionable error.
- `Cancellation::new`, `cancel`, `is_cancelled`, and asynchronous `cancelled`: cloneable cancellation shared with UI/task lifecycle.

`GenerationRequest` contains `messages` and `max_output_tokens`. A message contains `role` (`system`, `user`, `assistant`) and text `content`. System instructions must precede conversation messages. There must be a nonempty user message. This first contract intentionally does not accept arbitrary tool definitions, image URLs, response-format JSON, hidden reasoning instructions, or provider-specific passthrough parameters.

`ModelInfo` returns `id`, `name`, optional `context_window`, `capabilities`, and `pricing`. Capabilities describe provider-reported metadata; they do not mean the gateway implements every capability. Price values are `verified_zero`, `non_zero`, or `unknown`. Caller-supplied model metadata is never accepted as billing authority.

Stream JSON events:

```json
{"type":"text_delta","text":"A response fragment"}
{"type":"usage","usage":{"input_tokens":12,"output_tokens":5,"total_tokens":17}}
{"type":"finished","reason":"stop"}
```

Finish reasons are `stop`, `length`, `content_filter`, or `other`. Missing token counts remain null, not invented zeros. A provider finish event confirms protocol completion, not that the user's broader task succeeded. A stream can return an error after text has arrived: preserve that text as interrupted and expose recovery. Never append a success marker after a failed stream. Tool-call responses fail explicitly until the separately authorized tool orchestration contract exists. Private reasoning fields are not forwarded to visible activity.

## Cost and data policy

The generation preflight is deterministic and outside the prompt:

1. Reject paid mode while the persistent budget/reservation integration is absent.
2. Reject the Gemini consumer route regardless of consent.
3. Require explicit authorization to transmit selected personal context.
4. Reject generic compatible routes whose price/account budget is not established.
5. For OpenRouter, load the authenticated account's model catalog and find the exact selected model.
6. Require every advertised pricing field to be an exact, well-formed zero decimal string, including both prompt and completion fields. Negative sentinels, numbers in an unexpected representation, absent fields, positive fees, or unknown fee values fail closed.
7. Require a text/streaming-capable entry. Send one selected model with zero maximum prompt/completion/request/image prices, provider fallback disabled, required parameter support, and data collection denied.

Catalog evidence is private to the gateway and cached for at most five minutes. A new gateway instance refreshes it; explicit discovery refreshes it. A model name containing “free” is never evidence. Decimal classification avoids floating-point underflow: a tiny positive price such as `1e-999` must not become zero. Request-side price caps protect the gap between discovery and dispatch. See [OpenRouter provider routing](https://openrouter.ai/docs/guides/routing/provider-selection) for documented controls.

The data-collection constraint is **not an end-to-end encryption or universal zero-retention guarantee**. The account, router, and selected downstream provider have their own terms. If the selected privacy constraints have no eligible free endpoint, the result is a blocked/unavailable request; Wingman does not relax the constraints. No user text is placed in catalog or key-validation requests.

No paid request path exists yet. Future paid operation must obtain a scoped, atomic reservation from the single budget authority before HTTP dispatch; cancellation and uncertain remote usage require conservative reconciliation. An adapter must not add a boolean that bypasses that authority.

## Transport boundary

Production configuration requires HTTPS on port 443, no URL credentials, query, or fragment. OpenRouter and Gemini are bound to their known origin and API base path; a user cannot label an arbitrary endpoint “OpenRouter” to forge zero-price evidence. Generic HTTPS endpoints remain useful for metadata inspection but cannot generate without a future approved pricing path.

The transport resolves the destination, rejects nonpublic addresses, and pins the validated address list into its reusable HTTP client. Private, loopback, link-local, metadata, multicast, reserved, documentation, and IPv6 transition ranges are blocked. This prevents a checked hostname from being resolved again to an internal address at connection time. TLS still validates the original hostname. Environment proxies and redirects are disabled, so credentials cannot follow a redirect or an inherited proxy configuration. A changed DNS deployment may require rebuilding the gateway instance; unavailable pinned addresses return a visible connection failure.

The loopback/mock constructor exists only inside `cfg(test)` and is private. There is no production JSON flag or environment variable to enable it. Native-device LAN and self-host modes need a separately reviewed policy rather than a transport bypass.

Default limits:

| Resource | Default | Hard configuration ceiling |
| --- | --- | --- |
| Connect timeout | 10 seconds | 60 seconds |
| Overall operation deadline | 120 seconds | 600 seconds |
| Idle response timeout | 30 seconds | 120 seconds |
| Serialized generation request | 256 KiB | 1 MiB |
| Entire streamed response | 8 MiB | 16 MiB |
| One SSE frame | 64 KiB | 256 KiB |
| One catalog response | 8 MiB | 16 MiB |
| Requested output tokens | 16,384 | 32,768 |
| Messages per request | 200 | 200 |
| Catalog entries | 5,000 | 5,000 |
| Gemini catalog pages | 10 | 10 |
| Concurrent operations per gateway instance | 1 | 1 |

The embedding/specialist architecture may add its own smaller limits. HTTP chunk size is not a trusted memory budget. SSE framing validates complete UTF-8 lines and supports fragmented Unicode, CR/LF/CRLF, comments, multiline data, and a first-line BOM. Oversized/incomplete/malformed responses cannot be reported as success.

The caller supplies a bounded Tokio channel. A full channel applies backpressure; cancellation, the overall deadline, and receiver closure interrupt blocked sends and network waits. Cancellation does not guarantee that a remote provider stopped processing an already accepted request.

## Failures and recovery

Errors expose a local stable code, a locally authored message, a retryability hint, and optional `retry_after_seconds`. They never include a raw provider body, reflected prompt, key, or URL. `Retry-After` accepts seconds or an HTTP date and is capped at one day. The gateway performs no automatic retry. The caller may offer a retry after inspecting partial output and preserving uncertainty about an already processed request.

| Failure class | Expected user action |
| --- | --- |
| Invalid/revoked key | Reconnect the account; retain the unsent draft. |
| Policy hold or missing data consent | Explain the actual blocked policy; do not suggest that consent overrides terms. |
| Unknown/nonzero pricing | Select a currently eligible zero-price route; do not switch silently. |
| Rate limit | Show the retry time when supplied; pause work or queue under a separately bounded scheduler. |
| Network/timeout/truncated stream | Preserve partial text and mark interruption; the provider may have processed the request. |
| Unsupported tools/images/format | Explain that this adapter does not yet support the capability. |
| Oversized or malformed data | Stop parsing; do not display a fabricated completion. |
| Receiver closed/cancelled | Stop local work; keep cancellation distinct from successful completion. |

## Credential handling

Secrets have redacted `Debug`, no `Display`/`Serialize`, and zeroize the owned Rust string on drop. Authorization headers are marked sensitive. Requests, response text, and raw provider errors are not logged. These measures do not claim that every Kotlin, JNI, HTTP, allocator, or OS memory copy can be erased; avoid unnecessary copies and keep secrets scoped to the dispatch lifetime. Backups and exports exclude credentials.

## Verification and extension procedure

Run `cargo test -p wingman-providers` for parser, policy, socket transport, cancellation, quota-boundary, error, pagination, and redaction contracts. Run `cargo clippy -p wingman-providers --all-targets -- -D warnings` and formatting checks. Exact executed results belong in the execution ledger and independent review. The synthetic tests never use a real key or call a live paid service.

### Executed development checks — 2026-11-28

On Linux x86_64 using Rust 1.100.1, the implementation-agent run of `cargo test -p wingman-providers` recorded **29 passed, 0 failed**, with no ignored tests; provider Clippy and formatting checks also passed. GPT-6.2 Sol subsequently reviewed the provider boundary and independently ran those 29 synthetic protocol/HTTP contracts within the locked host workspace. The [independent implementation review](reviews/IMPLEMENTATION_REVIEW.md) records the original reviewed source and the follow-up frozen suite of 57 host tests. This verifies the stated protocol/security subset; it does not certify a live provider, pass G2, approve consumer/account terms, or establish Android/device performance.

### Work required before live G2 acceptance

Engineering must implement and review a second eligible consumer generation route, preserve deterministic pricing/data authorization, and complete the gateway capabilities required by G2. The current generic discovery path and Gemini policy hold are not second working consumer providers. Missing multi-provider configuration, routing/usage integration and other capabilities listed below remain engineering work even when credentials are available.

Owner inputs then enable external checks: authorized accounts/keys, applicable intended-use/data permissions and confirmed free-account classification or an explicit permitted spend bound. Real requests, failure/recovery behavior and provider-independent continuity must be independently verified. Neither credentials nor successful catalog discovery substitute for the missing route or its acceptance evidence.

Before enabling another provider:

1. Record official endpoint/auth/protocol, terms, geography, intended audience, data classes, account pricing, quota, and credential-handling requirements.
2. Add synthetic malformed/partial/error/rate-limit fixtures and actual HTTP contract tests. Preserve the public network and secret boundaries.
3. Advertise only documented capabilities. Add new typed operations rather than arbitrary passthrough fields that bypass policy.
4. Connect the single budget authority for paid or account-attested routes; do not equate a trial balance or model suffix with guaranteed free operation.
5. Obtain authorized credentials and execute minimal live compatibility checks under an explicit spend bound. Record model/account configuration without the key.
6. Independently verify errors, deletion/context policy, cancellation, usage uncertainty, and provider switching. Update this matrix and `DOT_PARITY.md`; only then consider release eligibility.

Pending capabilities include embeddings, native Anthropic, image/document input, tool calling, structured output, reasoning-budget controls, persistent multi-provider routing/usage, account quota synchronization, paid-budget authority, approved LAN/on-device execution, and live-provider certification. The UI must not represent these as functional integrations.
