# Technical discovery and risk register

Reviewed 2026-11-28. Use actual resolution/build before accepting a dependency; no prerelease framework adoption is necessary. Versions are candidates until lockfiles and CI prove them.

## Candidate baseline

| Component | Candidate / decision | Reason and validation |
|---|---|---|
| Android | min26, target/compile36; Kotlin2.3, Compose | native OS integration; target current Play requirement |
| Android build | AGP8.13.2, Gradle8.13, JDK17+ | documented compatibility; pin wrapper checksum and dependency versions |
| Native build | NDKr28+ (specific revision after installation), ARM64 and x86_64 | 16KB page alignment; test all packaged ELF files |
| Rust | stable1.100.1 discovered official manifest2026-11-27 | pin toolchain and Cargo.lock; fmt/clippy/test |
| Local store | rusqlite + bundled SQLite | one canonical schema/FTS path; mobile cross-build proof required |
| Network | Reqwest + Rustls, Tokio | shared connections/cancel; TLS provider roots/Android tests |
| FFI | UniFFI versus explicit JNI spike | pick through ADR only after build/benchmark evidence |
| Server | Axum/Tokio, PostgreSQL durable queue | avoid another broker/coordination layer |
| Secrets | Android Keystore AES-GCM; server envelope encryption | no committed keys; rotation/revoke recovery |
| Notifications | native Android + optional FCM | hint only; durable result sync remains source of truth |

Use explicit dependency versions and regenerate locks intentionally. Audit licenses/advisories and native transitive libraries. A current docs page is not proof that every latest crate builds together. Avoid adding an agent framework, vector database or Kubernetes before a measured need.

Gemini native is a protocol evaluation target, not an approved consumer launch route. Its [current terms](https://ai.google.dev/gemini-api/terms) (effective2026-03-23; reviewed2026-11-28) restrict use/data in ways requiring clearance for this personal companion, particularly unpaid personal context. Keep it disabled in consumer configuration until cleared. G2 needs two eligible live providers, possibly different choices from the initial protocol fixtures. OpenAI's [key guidance](https://help.openai.com/en/articles/5112595-best-practices-for-api-key-safety) favors a user-controlled backend; no provider secret may be embedded in a distributable package. Evaluate direct BYOK per provider rather than treating generic compatibility as permission.

## Architectural risks

| Risk | Impact | Mitigation / exit proof |
|---|---|---|
| Android cannot run exact/continuous background tasks | broken reminders/phone-off promise | WorkManager honest limits; cloud authoritative schedule; physical tests |
| FFI threading, panic, cancellation, ABI or 16KB incompatibility | crashes, stalls, rejected release | narrow typed envelope, errors, safe handles, roundtrip and ELF/ABI tests |
| Free-tier price uncertainty / Gemini project billing | surprise charges | unknown-cost denial, account-level verification, no key sharding for quota |
| Provider protocol divergence | unreliable model switching | two native contracts, capability flags, no inferred support from brand aliases |
| Confirmed memory overwritten / stale deletion resurrected | personal trust/privacy failure | version/provenance/proposals, tombstones/epoch, conflict tests |
| Mixed phone/cloud execution ownership | duplicate remote action | one authority/occurrence, fenced handoff, stable receipts |
| Cloud secret/tenant exposure | compromise | self-host single-user first; encrypted secrets; RLS before multi-user |
| SSRF or prompt-based exfiltration | data/credential exposure | policy outside model; explicit data scope; network boundaries |
| Broad vision creates shallow fake completeness | unsafe release | evidence-gated vertical increments and explicit unavailable controls |
| Signing/publisher/license unknown | cannot distribute production | owner provisioned long-lived identity and policy before G11 |

## Sources

- [AGP8.13 compatibility](https://developer.android.com/build/releases/agp-8-13-0-release-notes)
- [Target API requirements](https://developer.android.com/google/play/requirements/target-sdk)
- [Native16KB support](https://developer.android.com/guide/practices/page-sizes)
- [PeriodicWorkRequest](https://developer.android.com/reference/androidx/work/PeriodicWorkRequest): minimum15min and inexact execution.
- [SpeechRecognizer](https://developer.android.com/reference/android/speech/SpeechRecognizer): lifecycle/permission and no continuous-listening assumption.
- [FCM priority](https://firebase.google.com/docs/cloud-messaging/android-message-priority)
- [UniFFI](https://mozilla.github.io/uniffi-rs/latest/)
- [Gemini models](https://ai.google.dev/api/models), [generation](https://ai.google.dev/api/generate-content), [rate limits](https://ai.google.dev/gemini-api/docs/rate-limits)
- [OpenRouter API](https://openrouter.ai/docs/api-reference/overview), [free variants](https://openrouter.ai/docs/guides/routing/model-variants/free)
- [PostgreSQL locking](https://www.postgresql.org/docs/current/sql-select.html), [RLS](https://www.postgresql.org/docs/current/ddl-rowsecurity.html)
