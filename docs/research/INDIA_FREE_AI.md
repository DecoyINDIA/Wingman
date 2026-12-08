# India audience and free AI access: research for the v2 plan

Research date: **2026-12-08**. Purpose: ground the v2 master plan in the owner's real constraints:

- an app for Indian users;
- a solo owner without a hosting or inference budget;
- free AI access only.

Pages were read through a fetching agent, or through search-result excerpts where marked. This is documentary evidence. No account was created, no key was used, and no device was tested. Status labels follow AGENTS.md: `Verified` means a cited primary source states it, `Inferred` is our interpretation, and `Unverified` means no adequate source was found.

## Source register

| ID | Source | Read | What it establishes |
|---|---|---|---|
| R01 | [Gemini API Additional Terms](https://ai.google.dev/gemini-api/terms) (now served at aistudio.google.com/docs/terms), effective 2026-03-23 | Full page, through the fetching agent | The terms say: "Do not submit sensitive, confidential, or personal information to the Unpaid Services". Human reviewers may read unpaid inputs and outputs. The API is "for professional or business purposes, not for consumer use". Users must be 18 or older. Paid services only for users in the EEA, Switzerland or the UK. |
| R02 | [OpenRouter limits](https://openrouter.ai/docs/api/reference/limits) | Full page | `:free` models allow 50 requests a day with under 10 credits purchased all-time, 1,000 a day with at least 10 credits, and 20 requests a minute. The daily counter runs per UTC day. |
| R03 | [Cloudflare Workers AI pricing](https://developers.cloudflare.com/workers-ai/platform/pricing/), modified 2026-11-18 | Full page | 10,000 Neurons a day at no charge on Workers Free; requests beyond that fail; the allowance resets at 00:00 UTC. The account-eligibility gaps are in `SECOND_PROVIDER_ASSESSMENT.md`. |
| R04 | [Sarvam API pricing](https://docs.sarvam.ai/api-reference-docs/getting-started/pricing) | Full page | ₹100 signup credit that never expires. No free chat model is listed. Speech-to-text costs ₹0.49 a minute; text-to-speech costs ₹2–3 per 1,000 characters. |
| R05 | [Sarvam changelog, May 2026](https://docs.sarvam.ai/changelog/2026/5/1.md) | Search excerpt | The signup grant was cut from ₹1,000 to ₹100. |
| R06 | `SECOND_PROVIDER_ASSESSMENT.md` (2026-11-28, independently cross-checked) | Repository | Groq's agreement says its services are not for consumer use. Mistral's free mode has no API. Cerebras offers a time-limited trial. Hugging Face includes no free inference credits. Cloudflare is the best remaining free candidate, but its account eligibility is unresolved. |
| R07 | DPDP Rules 2025 reporting: [Bar & Bench](https://www.barandbench.com/news/centre-notifies-digital-personal-data-protection-rules-2025-how-different-are-they-from-the-draft-rules), [India Briefing](https://www.india-briefing.com/news/dpdp-rules-2025-india-data-protection-law-compliance-40769.html), [Lakshmikumaran & Sridharan](https://www.lkslaw.com/insights/articles/digital-personal-data-protection-rules-2025-incremental-tweaks-and-the-way-ahead) | Search excerpts; the gazette text was not read | Notified in mid-November 2025. Most obligations, including Rule 10 (verifiable parental consent for anyone under 18), apply 18 months after publication, around May 2027. Consent-manager rules apply after one year. Reports mention talks about shortening the window; that is `Unverified`. |
| R08 | Market trackers: [IDC Q2 2026](https://www.idc.com/resource-center/press-releases/india-smartphone-shipments-decline-q2-2026/), [Counterpoint Q3 2026](https://counterpointresearch.com/cn/insights/india-smartphone-market-slumps-20-yoy-in-q3-sub-inr-20000-shipments-nearly-halve), [Omdia 2025 summary via GSMArena](https://m.gsmarena.com/vivo_led_indias_smartphone_market_in_2025_with_doubledigit_shipment_growth-amp-71181.php) | Search excerpts | The top five vendors are Samsung, vivo, OPPO, Xiaomi and Realme or Apple, and their order varies by tracker. The US$100–200 band is the largest, at 46.8% of Q2 2026 shipments (IDC). No average-RAM figure was found. |
| R09 | [Android 14: exact alarms denied by default](https://developer.android.com/about/versions/14/changes/schedule-exact-alarms) | Search excerpt | `SCHEDULE_EXACT_ALARM` is no longer pre-granted to new installs that target Android 13 or later. `USE_EXACT_ALARM` is meant for alarm and calendar apps and is subject to Play policy. Whether a reminder companion qualifies is `Unverified`. |
| R10 | [LiteRT-LM overview](https://developers.google.com/edge/litert-lm/overview) and [Gemma 3n E2B LiteRT-LM card](https://huggingface.co/google/gemma-3n-E2B-it-litert-lm) | Search excerpts | An on-device LLM runtime for Android. Gemma E2B-class models run in roughly 0.7–3.3 GB of peak memory, depending on backend and model generation. The figures come from flagship-phone measurements, and none come from budget Indian phones. Hindi quality is `Unverified`. |

## Findings and consequences

### 1. Free cloud AI that the end user owns

- **Google Gemini's free tier is excluded.** R01 bars personal information and consumer use on unpaid services. A personal companion sends exactly that, and consent cannot waive provider terms. This confirms the existing policy hold. Gemini also requires users to be 18 or older, which matches the age decision below.
- **OpenRouter `:free` stays the only enabled free cloud route** (R02), and only on endpoints whose zero price is verified and whose data collection is denied.
  - 50 requests a day is enough for a light personal companion. It is not enough for background agents.
  - Each user needs their own OpenRouter account and key. That is real setup work for a mass Indian audience, so onboarding must make it short and must never require it.
- **Others are excluded from free-only mode** (R03–R06):
  - Groq, because of its consumer-use clause.
  - Mistral, Cerebras and Hugging Face, which have no recurring free API.
  - Sarvam, which is paid after a ₹100 credit.
  - Cloudflare remains a candidate, but asking mass users to create a Cloudflare account and token is impractical, so it is not on the release path.
- **Owner-hosted inference is excluded.** The owner has no inference budget. Sharing one free key among users breaks provider terms and the per-account limits, and a hosted service would make the owner a data fiduciary for every message.

**Consequence (`Inferred`):** for most Indian users, free cloud AI cannot be the foundation. Wingman must be useful with **no AI at all**. Its strongest free intelligence is an **on-device model** for phones that can run one, with OpenRouter free as an optional upgrade.

### 2. On-device inference

- LiteRT-LM (R10) gives Android a maintained runtime for small open models: free per request, offline and private.
- The published memory figures come from flagship phones. The largest Indian segment is US$100–200 phones (R08), and their RAM could not be sourced. Both points mean eligibility must be **measured** on the top-five vendors' budget models, not assumed.
- Model download sizes of about 1.5–2.6 GB make the download optional, Wi-Fi only and resumable.

### 3. Languages and input

- Users mix English and Hindi in Latin script ("kal subah 8 baje yaad dila do"). They also use Devanagari, and regional languages for voice.
- Reminders are the most dependable daily value, so **deterministic parsing** of Hinglish and Hindi date and time phrases is worth more than model quality. It works on every phone, costs nothing and is testable.
- Platform speech recognition and text-to-speech are free. Indian-locale on-device availability varies by device (`Unverified` per device). Sarvam speech is paid (R04), so it is outside free-only mode.

### 4. Devices and delivery

- vivo, OPPO, Xiaomi and Realme dominate (R08), and their OEM battery managers can stop background work. This is a widely reported problem, but no primary source was collected here, so it is `Inferred`.
- Exact alarms need a user grant on Android 14 (R09). Reminder delivery therefore needs:
  - an exact-alarm permission flow;
  - OEM-specific guidance screens;
  - a soak test on those brands before any release. *(Superseded by MASTER_PLAN v2.1 D29: the owner has no test phones, so the emulator reminder suite gates releases and each phone's Reminder health page reports real delivery.)*

### 5. Law and age

- Most DPDP duties apply from about May 2027 (R07). The first public release must be ready for them anyway.
- Under-18 users need verifiable parental consent, which Wingman cannot implement cheaply. Gemini and OpenRouter-style terms also assume adult or professional users. **Wingman 1.0 is 18+ only**, with an age declaration at onboarding.
- Local-first storage means the owner receives no personal data in device-only mode. That keeps the owner's fiduciary role minimal (`Inferred`; legal review remains owner blocker B05). Any later cloud feature changes this and needs its own DPDP review.

## Open items (tracked in MASTER_PLAN v2)

1. Gemma-class versus Qwen-class models on Hinglish journeys and on 4, 6 and 8 GB budget phones: bake-off in M3.
2. Whether a reminder companion qualifies for Play `USE_EXACT_ALARM`. Until that is confirmed, use the `SCHEDULE_EXACT_ALARM` request flow.
3. Platform speech-recognition availability for hi-IN and en-IN on each test device.
4. The DPDP gazette text and a lawyer's read before 1.0 (owner blocker B05).
