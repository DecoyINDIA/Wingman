# ADR-007 — The free AI ladder: no-AI core, on-device model, OpenRouter free

Status: **Accepted** by the owner's delegate, 2026-12-08. The owner said: "You are the owner… take ownership". Nothing here is `Implemented`. Evidence: `research/INDIA_FREE_AI.md` (R01–R10).

## Context

- **Audience and budget.** Wingman 1.0 is for adult Indian users on mostly budget Android phones. The owner is a single developer with no inference or hosting budget.
- **Gemini's free tier is unusable** for a personal companion: no personal data and no consumer use on unpaid services (R01).
- **Other free APIs fall short.** OpenRouter `:free` gives each user 50 requests a day on their own account (R02). Every other free API is excluded, impractical, or paid after a small credit (R03–R06).
- **Rules that stay.** Free-only mode, unknown-price denial, grants outside the model, and local ownership of state remain unchanged.

## Decision

Intelligence comes from a ladder. **Every rung below the top must work when the rung above is absent.**

| Rung | What runs | Who can use it | Cost |
|---|---|---|---|
| 0. Core | Deterministic Rust features with no model: Hinglish, Hindi and English reminder parsing; notes and memory; search; the daily brief v0; the needs-you queue; scam-check rules | Every phone, offline | Free |
| 1. On-device model | A small open model through LiteRT-LM, downloaded on request over Wi-Fi | Phones that pass the measured eligibility check | Free; storage and battery |
| 2. OpenRouter free | The user's own OpenRouter key, verified-zero-price `:free` models, data collection denied | Users who complete the guided setup | Free; 50 requests a day |

### Routing (in the core, deterministic, outside the model)

1. **Local fast path first.** "Remind me…", "what do you remember about…", "what is today", brief and search requests are answered by rung 0. They never cost a model call.
2. **Sensitive content never leaves the phone.**
   - The core runs a deterministic **sensitive-pattern detector** before any remote request. It covers: Aadhaar (12 digits with the Verhoeff check), PAN, card numbers (Luhn check), bank account and IFSC pairs, OTP and UPI PIN phrasing, and memories marked sensitive.
   - Matched spans are replaced with typed placeholders, such as `[AADHAAR]`, in the remote request only. The user sees a notice.
   - If the user turns on "keep sensitive chats on this phone", such messages go to rung 1, or are refused if rung 1 is absent.
3. **Route order is the user's.** The default is rung 1 when it is installed, then rung 2, so free private inference comes first. The user can choose rung 2 first for stronger answers.
4. **No silent fallback.**
   - Fallback runs only between connections the user approved for this data class.
   - When OpenRouter's daily free limit is reached, the app says so and offers rung 1 or rung 0. It switches automatically only if the user enabled "use the on-device model when the free limit runs out".
   - It never falls back to a priced or unknown-price route.
5. **Background work** (brief v1, check-ins) may use only rung 0 or rung 1, unless the user grants rung 2 for a named job. Background calls count against a daily background quota, shown in Settings.

### On-device inference architecture

- **Runtime.** LiteRT-LM runs in Kotlin. The Rust core does not link an ML runtime.
  - This avoids a second native toolchain and keeps the 16 KB-aligned Rust libraries unchanged.
  - It follows ADR-001: Kotlin owns platform capabilities.
- **Persistence.** The core stays the only owner of persistence. New coarse FFI operations under ADR-002:
  - `prepareLocalTurn`: appends the user message, assembles context and reserves the assistant message.
  - `finishLocalTurn`: stores the final text with status `complete`, `interrupted` or `failed`.
  - Batched `appendLocalDelta` calls, for crash-safe partial text.
- **Model download.** Optional, Wi-Fi by default, and resumable. Pinned SHA-256 per model file. Stored in app-private no-backup storage. The model can be deleted from Settings.
- **Eligibility is measured, not assumed.** The plan's M3 bake-off records peak memory, tokens per second, time to first token and Hinglish journey quality on 4, 6 and 8 GB budget phones from the top-five vendors. *(MASTER_PLAN v2.1, D28: measured on Firebase Test Lab devices within the free quota and the owner's phone if any, with emulator RAM profiles for memory limits. Without a physical measurement, rung 1 ships opt-in with the run-time memory check.)* The app offers the download only on devices above the measured floor, and reads available memory at run time before loading.
- **Model choice is decided by the M3 bake-off.** Candidates: a Gemma E2B-class model and a Qwen-class model of 1.5–4 B parameters. Criteria, in order:
  1. Hinglish and Hindi journey success;
  2. peak memory on 4–6 GB phones;
  3. licence. A permissive licence wins ties. The Gemma terms are acceptable for an optional, user-initiated download, with the use policy shown on the download screen. This settles owner blocker B10 for the on-device model.
- **On-device embeddings** for hybrid memory retrieval follow the same rules (M6). FTS remains the default until the +10-point recall criterion passes.

### Provider eligibility (replaces the open "second provider" question)

| Route | Decision | Reason |
|---|---|---|
| OpenRouter `:free`, verified zero price, data collection denied | **Enabled** (rung 2) | R02; the existing gateway policy |
| On-device LiteRT-LM | **Enabled after M3** (rung 1). Counts as G2's second independent connection | Terms-eligible by licence; no account; independent protocol |
| Gemini free tier | **Excluded** | R01: personal data and consumer use prohibited on unpaid services |
| Groq, Mistral, Cerebras, Hugging Face | **Excluded** from free-only mode | R06 |
| Sarvam | **Excluded** from free-only mode | R04: paid after the ₹100 credit |
| Cloudflare Workers AI | **Candidate, not on the release path** | R03/R06: eligibility unresolved and setup impractical for mass users |
| Any paid route | **Not built for 1.0** | No billing authority; the budget primitives stay for the future |
| Owner-hosted shared key or proxy | **Rejected** | Breaks provider terms and per-account limits; makes the owner a fiduciary for every message; costs money |

## Consequences

- **G2.** Its second live connection becomes the on-device route. Scenario 3 (a free API connected) is met with OpenRouter free. ROADMAP records this.
- **G2 evidence:**
  - The owner's own free OpenRouter account supplies the live receipts, at no charge. Keys are never given to agents or CI.
  - On-device receipts come from Firebase Test Lab, the owner's phone or an emulator, and name where they ran (MASTER_PLAN v2.1, D28).
- **New engineering in Rust:** the sensitive-pattern detector, with property tests and a canary test showing no detected pattern reaches a mock remote request.
- **New engineering in Kotlin:** the local-turn FFI operations, the model manager, and LiteRT-LM streaming with cancellation, with JVM and installed tests.
- **Android performance budgets** (M13) add a model-loaded state: memory, battery during a 20-turn session, and thermal throttling.

## Revisit

- OpenRouter changes its free limits or data policy (recheck R02 at each milestone).
- No on-device model meets the Hinglish bar on 6 GB phones. Then rung 1 is limited to 8 GB phones, or stays off, and rungs 0 and 2 carry the product (MASTER_PLAN v2.1 kill criterion 4).
- A provider publishes a free, consumer-eligible API that allows personal data.
- The owner later funds paid inference. That needs a new ADR, a reservation design and a billing authority.
