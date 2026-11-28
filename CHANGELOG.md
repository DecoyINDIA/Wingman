# Changelog

## Unreleased

### Discovery

- Establish WINGMAN-MASTER-001 product, architecture, performance, security, cost and release requirements.
- Document publicly evidenced Dot capabilities separately from proposed Wingman implementation.
- Record canonical repository baseline and independent Phase0 review workflow.

### Development implementation

- Add native Compose Android application, Keystore vault, Rust JNI bridge and native provenance checks for ARM64/x86-64 with 16 KB alignment.
- Implement provider-independent identity, conversations, streaming persistence, memory CRUD/FTS, deletion, retention and bounded export.
- Add real OpenRouter/OpenAI-compatible and Gemini protocols with fail-closed eligibility, pricing and downstream data-policy checks. Live provider acceptance remains blocked.
- Implement inspectable once/daily reminders, IANA/DST handling, durable leases/receipts/outbox recovery, attention controls and WorkManager integration.
- Implement scoped single-user Axum/PostgreSQL reminder API/worker and ordered result API. Android cloud sync and FCM remain planned.
- Add independent tests, PostgreSQL process tests, dependency inventories/audits, CI and a protected release contract.
- Fix reviewed concurrency, pagination, sensitive dedupe, lease-fencing, budget-replay, notification acknowledgement and paused-work scheduling defects.
- Show the parsed reminder title before confirmation and keep Memory edit controls above the visible success notice.
- Normalize native source paths, record effective compiler inputs, pin the exact JDK archive and use clean output directories for the controlled reproducibility check.
- Remove optional AAB resource-source metadata through the supported AAPT2 flag; independently verify byte-identical native libraries and full unsigned APK/AAB across clean local and CI builds.
- Verify the exact development APK through seven foundation cases, a real Compose companion/memory/reminder journey and cleared first launch on both API26 and API36. Physical-device, live-provider and production gates remain separate.
- Replace vulnerable bundled SQLite and unmaintained time libraries with audited rusqlite 0.43 and Jiff 1.0 with bundled time zones.

No production version or official signed release exists. Development artifacts and passing tests do not imply full product acceptance.
