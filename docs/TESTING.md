# Verification strategy

Separate deterministic tests, real integration evidence and physical-device evidence. A mock model tests protocol interpretation, not provider availability, billing or output quality. A build tests packaging, not UX or release readiness.

Required suites: Rust domain/migrations/memory/permission/budget/task-recovery/notification-policy tests; provider streaming/model/error/timeout/rate-limit/cancel contracts; Android Kotlin unit/instrumentation/Compose/Keystore/lifecycle tests; PostgreSQL auth/claim/fencing/retry/idempotency/sync tests; source/dependency/secret checks; host retrieval benchmarks; physical startup/UI/battery tests and live provider/integration tests.

Use fixed clocks and seeds for deterministic core cases. Include DST gaps/folds, Unicode, malformed/oversized model output, revoked permissions between plan/execution, database reopen, task crash windows, duplicate message/occurrence IDs, stale version writes and unavailable networks. A model answer asserting completion does not satisfy result verification.

Store reproducible commands, source SHA, toolchain/OS/device IDs, sample sizes, raw results and reviewer scope. A skipped test must name the missing prerequisite and cannot count toward a passing gate. The reviewer works independently, preferably using another model, and reports defects before approving. G0 review is only a plan review; G11 needs production evidence.
