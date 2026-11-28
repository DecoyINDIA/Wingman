# Known limitations and release blockers

Baseline2026-11-28: repository initially had no code. This file is updated as increments become verified; the execution ledger is the detailed evidence record.

- No production readiness claim. Every G1–G11 gate requires implementation/evidence and independent review.
- Provider API keys, official signing identity, cloud/FCM/OAuth registrations and physical Android devices are not supplied. Their live release scenarios cannot be fabricated.
- Gemini consumer personal-context usage is on terms-policy hold; a protocol adapter/fixture is not eligibility approval. Free provider availability/prices/quotas must be verified per account.
- Local WorkManager is inexact and cannot execute while the phone is off. Cloud AI alone does not supply cloud execution.
- Android content storage initially relies on OS app-private file encryption, not whole-database encryption. Credentials require separate Keystore protection. Provider retention is outside app deletion guarantees.
- Arbitrary external services cannot guarantee exactly-once effects; ambiguous outcomes require reconciliation or human review.
- Distribution license, publisher/privacy/security contact and store declarations need owner decisions before release. Public repository visibility grants no open-source license.
- Host benchmarks and software-emulator tests cannot establish real-device battery, startup or smoothness targets.
