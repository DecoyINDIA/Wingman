# Cost model and budget policy

**Target policy with partial implementation.** The current gateway permits OpenRouter text generation only for models confirmed zero-price by its catalog, and disables paid generation. Local reservation/replay/overshoot primitives have tests, but shared-account spending authority, provider quota synchronization, paid routing and the complete usage interface are not implemented. The rules below define the acceptance contract for that remaining work; they are not a claim that supplying credentials enables those controls.

No price table or free-tier availability is assumed permanently valid. A provider key does not prove a non-billed account. A ChatGPT/Claude subscription is not assumed to include third-party API or cloud hosting rights.

## Separate cost centers

Track inference input/output/reasoning/cache tokens; embedding input; voice seconds; search requests; browser CPU/minutes; worker compute time; PostgreSQL storage/backups; network egress; file storage; notification delivery and operational services separately. Unknown/estimated/provider-reported values must be visibly distinct. Do not label total cost zero when infrastructure or service usage is unknown.

Inference upper bound per request: `(max input tokens × input rate + max output tokens × output rate) / 1,000,000`, plus any tool/voice/search fixed costs. Use integer microcurrency units and checked arithmetic. Reasoning output needs model-specific token accounting. Reserve an upper bound before dispatch, settle provider-reported actual use afterward, retain a conservative reservation if outcome/usage is uncertain. Atomic reservations prevent concurrent workers each spending the same remaining limit. Quota and money are separate constraints.

Free-only is the default. Permit verified zero-price routes within known quota or explicitly configured non-billed account settings; label user-supplied price assumptions. Unknown pricing or exhausted quota pauses the task. A paid fallback is never implicit. Disable endpoint redirection/routing that bypasses the approval. Set per-request/token/time/step caps plus daily/monthly budgets. Budgets persist and are scoped to the billing account, not merely a key; rotating keys does not reset quotas or authorization.

One store authorizes a shared account's paid spending: device for local-only, cloud for any shared phone/cloud use. Remote calls and local calls must reserve through that same authority, and loss of access blocks paid dispatch. Disjoint offline allocations are a future protocol requiring replay-safe signed allotments and reconciliation; they are not achieved by copying the balance to SQLite. Usage outside Wingman can exceed a Wingman cap; configure provider-side account limits and describe that separately.

Provider eligibility precedes cost. As checked2026-11-28, [Gemini additional terms](https://ai.google.dev/gemini-api/terms) describe professional/business use and prohibit personal information on unpaid services. The consumer route is on policy hold; a low price cannot override permitted-use/data restrictions. An alternative eligible free provider is needed for the consumer free-tier release scenario. This is a provider eligibility check, not a blanket conclusion about every Google AI offering.

Self-hosting estimate is deployment-specific. Start one API process, one bounded worker and PostgreSQL on existing user infrastructure; this has resource cost even when no additional invoice appears. Free hosting may sleep, terminate, cap bandwidth or omit backups. Never promise always-on availability from a provider-free-tier label.

Sources: [Gemini rate limits](https://ai.google.dev/gemini-api/docs/rate-limits), [Gemini pricing](https://ai.google.dev/gemini-api/docs/pricing), [OpenRouter free variants](https://openrouter.ai/docs/guides/routing/model-variants/free). Refresh authoritative pricing at connection/release and preserve retrieval time, source and user consent.
