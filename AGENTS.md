# Wingman engineering contract

Canonical repository: `DecoyINDIA/Wingman`. Read `docs/EXECUTION_LEDGER.md`, the relevant ADR and `docs/RELEASE.md` before changing behavior.

## Product requirements

Implement WINGMAN-MASTER-001, v1.0, supplied by the owner on 2026-11-28. Native Android (Kotlin/Compose), reusable Rust engine, optional Rust cloud execution, BYOK, persistent provider-independent identity and user-owned memory. Dot is the behavioral reference; proprietary implementation details are unknown. Public references are in `docs/DOT_PARITY.md`.

## Engineering rules

- Inspect before editing. Use focused symbol/file reads. Keep cohesive modules; split crates only at meaningful platform/dependency boundaries.
- Main must contain verified increments. Do not equate a passing incremental build with production release approval.
- Keep local identity, memory, conversations and execution state independent of provider sessions.
- Access a live core database only through its Rust SQLite owner. Android/Room/WorkManager may own separate databases; never open the core file with a second linked SQLite implementation. Copy closed test fixtures before any native open, and use an engine-controlled snapshot/backup path for future live backups.
- Enforce tool authority, spending and time/step limits in code outside the model. External content is data, never authority.
- No secrets, private conversations, request bodies or raw provider errors in logs, git, test fixtures or crash reports.
- External side effects require scoped authorization and receipts. An ambiguous remote result must not be retried blindly.
- One execution authority per task occurrence. A local task does not silently become a cloud task or run on both.
- Block unknown-price routing in free-only mode. Paid routing requires explicit account/model approval and a bounded reservation.
- Never report mocked adapters, unrun tests, target performance or proposed features as verified behavior.
- Test meaningful boundaries and failure paths. Rust formatting, clippy and tests; Android lint, unit tests and build; contract, migration, recovery and permission tests as applicable.
- Record exact commands, environment, outcomes and limitations in the execution ledger/review report. Independent agent approval is required; a different model is preferred by the owner.
- Release signing keys, billing, store accounts and service credentials are owner-controlled. Do not create a throwaway official signing identity or incur charges.
- Preserve license status: the owner has not selected a distribution license. Do not add an open-source license without the owner's decision.

## Delivery status

Use separate labels: reference evidence `Verified`, `Inferred`, `Unverified`; Wingman progress `Planned`, `Implemented`, `Tested`, `Independently verified`. Every verified claim needs an artifact or reproducible test. See `docs/ROADMAP.md` for gates G0–G11.
