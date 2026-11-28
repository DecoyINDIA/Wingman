# Independent development foundation review

**Host development foundation verified on 2026-11-28. Production release remains blocked.** Independent reviewer GPT-6.2 Sol reviewed the implementation separately from the implementation agents. [The G0 plan review](G0_REVIEW.md) records approval before application code was written.

The independently tested host source is canonical commit `eb1314c01c4c581ce2ddadebb774f80af71d4d10`, tree `83972a5e0ce1c7bd564719253e2335152811b02a`. The local test checkpoint `490621da2f182d715ed86439f4d12ffcfac45c48` had the same tree. `Cargo.lock` SHA-256 is `f5cb61df45f2eeb066a3afa208beab46a9eec71c49bf0f0a848f7f7a2574e955`. Tests ran on Linux x86-64 with Rust 1.100.1, OpenJDK 21.0.13.1 and disposable PostgreSQL 17.12.

## Independently executed evidence

| Check | Result | Scope |
| --- | --- | --- |
| `cargo test --locked --workspace --lib --bins --tests` | **56 passed** | 18 core tests including six independent regressions, two Rust bridge tests, 29 synthetic provider protocol/loopback HTTP tests, seven cloud host tests. Database tests ran separately. |
| `python3 scripts/test-cloud-local.py --pg-bindir <postgres-17-bin>` | **12 PostgreSQL tests and process smoke passed** | Real temporary PostgreSQL, Axum and worker processes. The worker persisted one reminder while the API was stopped. The restarted API returned that result through sync and a restarted worker kept the result count at one. API and worker exited cleanly on SIGTERM. |
| `cargo build --locked -p wingman-ffi` and [host JNI fixture](../../tests/independent/jni-smoke/NativeCore.java) | **Passed in two JVM processes** | Loaded the actual Linux JNI shared library, saved a Unicode companion identity, reopened its SQLite store from a second JVM and checked malformed-input redaction. |
| `python3 scripts/verify-android-native.py` with NDK `28.2.13676358` | **Passed for both Android ABIs** | Frozen `arm64-v8a` (5,902,536 bytes) and `x86_64` (6,353,320 bytes) Rust libraries matched their source manifest and hashes. JNI exports and 16 KiB ELF load alignment passed. Native source digest `c2c325b977dc0d29c2d1d4514a538a776ea1f2cf2d204022c18015993325eb2f`. |
| `cargo audit --deny warnings --no-fetch` | **Passed** | 246 resolved crates checked against 1,571 local RustSec advisories. The lock uses the updated SQLite dependency and Jiff for time-zone support. |
| `cargo fmt --all -- --check` and `git diff --check` | **Passed** | Formatting and changed-text checks on the tested source. |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | **Passed** | The locked host workspace, including service and test targets. |
| `python3 -m unittest discover -s tests/release -p 'test_*.py'` and `python3 scripts/check-source.py` | **Four tests and source scan passed** | Release contract validation and committed-source pattern checks. A full security review remains a separate gate. |

The PostgreSQL tests cover authenticated JSON requests, migration integrity, concurrent idempotent creation and claims, lease expiration during lock waits, bounded recovery, paused edits, stop and resume, ordered synchronization, and content deletion with replay prevention. The process smoke used a temporary cluster on loopback and removed it after the run. [PostgreSQL fixtures](../../services/api/tests/postgres.rs) · [Process smoke](../../scripts/test-cloud-local.py)

## Review findings resolved in the host candidate

- A concurrent first-open test originally failed with a SQLite busy error. The core now rechecks schema version under its migration lock and retries journal initialization with a bounded delay. The six-caller regression passed 100 fresh repetitions against the audited lock.
- Duplicate memory creation formerly discarded changed sensitivity and provenance. The store now requires an explicit versioned edit and excludes sensitive memories from inference in this development build. Export uses its own guarded bounds and includes conversations outside the UI list limit. Message pagination uses the stored sequence and supports rows created without a populated cursor.
- Local completion now relies on the authoritative run and task, fences expired leases and retains a pending notification through restart. Paid reservation replay fails, and overshoot freezes future reservations. Paid provider generation is disabled in this build.
- The provider boundary denies unknown price and paid generation, holds Gemini consumer inference, exposes normalized rate-limit metadata, restricts known origins, and blocks redirects and inherited proxies. The router's request uses zero price limits and disables fallback. Live billing, account eligibility and downstream data handling remain unverified.
- Cloud edits preserve pause and fence obsolete runs. Terminal edits fail until a new task is explicitly created. Completion uses the database occurrence and rechecks the clock after locking. Cloud integration tests verify that authenticated requests, the database and worker all enforce these invariants.

## Follow-up release tooling review

The follow-up Python suite passed **11 tests** across the release contract and Cargo inventory. Independent regeneration matched 246 Rust component/package audit rows, collected 453 actual license and notice files, and exposed 10 packages for publisher review. The inventory describes the resolved default-feature Cargo graph across platforms. The supplement's 11 source files matched their recorded SHA-256 and Git blob identities. Its six actual registry archives matched `Cargo.lock`, embedded source commits and original manifests. Exact binary composition and publisher license decisions remain separate. [Cargo inventory tool](../../scripts/make-cargo-sbom.py) · [License supplement](../licenses/README.md)

The revised release workflow validates the protected external approval from the current workflow revision before executing candidate code. Package verification and signing run with repository read permissions. The publishing job rechecks hashes and creates the approved tag at its exact commit before publishing. The public approval projection contains only whitelisted fields. The installed Android test runner requires the sole selected emulator serial before clearing the debug package and checks the launch response. Five Python blocks in the release workflow parsed successfully, and the release and test-runner patterns matched positive fixtures. No owner signing, tag creation or publication was executed in this review. [Release workflow](../../.github/workflows/release.yml) · [Android test runner](../../scripts/test-installed-android.py)

The follow-up notification fix applies the current local-day limit when selecting deliveries from the outbox. The frozen workspace passed **57 locked host tests**, including **seven independent core tests**. The added regression covers an earlier-day backlog, lowering the limit, posted and permission-denied outcomes, exhaustion and next-day delivery. A user can change notification settings while Android is posting a selected batch. A crash after posting can leave the receipt pending. Those paths still require separate G7 evidence. [Core regressions](../../tests/independent/core.rs)

## Frozen Android development candidate

These packages were built from canonical candidate `64f195edd640846afa271eed0426f0d76a87f78d`, tree `a8ac0a31bd95b6faed53c0ef213d986ddb861ae6`, with Gradle dependency verification in strict mode. The build report shows four Android JVM tests passed and no Android lint errors. The debug APK is `io.wingman.app.dev`, min API 26 and target API 36, with a verified Android Debug v2 signature. The unsigned release APK is `io.wingman.app` and has the same SDK targets. Both application APKs passed 16 KiB ZIP alignment verification. All native library entries in both application APKs and the AAB have the correct ARM64 or x86-64 architecture and 16 KiB ELF load alignment. The packaged Wingman JNI library hashes match the frozen cross-build. The debug APK manifest disables Android backups and cleartext traffic.

Source review of the editor update confirmed that a persisted companion version and a distinct successful memory save receipt close their respective dialogs. The earlier implementation could leave a second dialog open while the first success snackbar was still visible. The updated sensitive-memory text describes retrieval of saved records and separately typed conversation text.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `app-debug.apk` | 24,268,646 | `d6c927e0ce6f702b131302a8459de5845d9278c738e0d7cd94ef33789cd08cb7` |
| `app-debug-androidTest.apk` | 1,121,178 | `d0f001fcbda55c98d6ff8b174987a68540b7dc253d43418a76744a1a3bcc706e` |
| `app-release-unsigned.apk` | 13,781,188 | `1e6b26a6779153fb74e4f993948a81e6e4e9291e8864072a9f1d018bd25c1c5c` |
| `app-release.aab` (unsigned) | 9,652,070 | `82167f09454548f1678daf3c665a92d811ecff996a616f8e9022a3dc2c6c4425` |

Hashes identify the local build outputs. The separate GitHub build used the same source digest and produced different bytes. Both builds were checked against their respective native manifests.

The [GitHub CI run for `64f195e`](https://github.com/DecoyINDIA/Wingman/actions/runs/46133847042) packaged these exact development files for its installed-app jobs. Each application APK passed 16 KiB ZIP alignment. Both debug packages have the same verified Android Debug signer. Every packaged native library has the expected architecture and 16 KiB ELF load alignment.

| CI artifact | SHA-256 |
| --- | --- |
| `app-debug.apk` | `60c4740d9753cedcac3dcde00534016a06eefacb13f1dcaef987e4ee9c19047e` |
| `app-debug-androidTest.apk` | `11244701acb21383061b900abc7cd63b0516417e641666be5fa55c290b89b86f` |
| `app-release-unsigned.apk` | `60683a6a913d83e0212f9577232d807c7913a1ba18c68cd9b8278425ee44aa50` |
| `app-release.aab` (unsigned) | `ca8704ec353ed1037c7690d99754f92fff383ff874496dcdaf62f98cc7cad085` |

The API 36 emulator installed the packages and ran seven tests. Six passed. The same-timestamp pagination test returned a storage error on the first JNI read after a fixture wrote through Android's separate SQLite engine while the Rust connection remained open. The exception hides the underlying database error, so this ordering identifies a likely cause rather than proving one. The follow-up must preserve the 75 same-timestamp records and verify both pages through JNI without holding overlapping SQLite engines. [SQLite locking behavior](https://www.sqlite.org/howtocorrupt.html#multiple_copies_of_sqlite_linked_into_the_same_application)

The follow-up generates a closed test-only database from the canonical v1 migration and copies it before the first native open. Independent checks matched every schema object and both hashes. SQLite integrity and foreign-key checks passed. All 75 records have the same timestamp and a legacy zero cursor. A temporary host JVM harness called the actual bundled Rust JNI read on a fresh copy and received 50 and 25 records in order with the expected IDs and increasing cursors. The next page was empty. Android retains those assertions and must rerun them in its installed environment. [Fixture generator](../../scripts/generate-android-test-fixtures.py)

## Host benchmark evidence review

Independently matched the recorded raw JSONL, source manifest, executable and script hashes. Recomputed results and nearest-rank percentiles from all **1,200 query samples**. Exact-token retrieval p95 measured 0.1520 ms at 1,000 rows, 0.1331 ms at 10,000 rows, 0.2278 ms at 50,000 rows and 0.1952 ms at 100,000 rows in one shared Linux host session. The two largest query sets address fixture indices up to 14,056. Device workloads, cold-cache behavior, memory use, rendering, and battery remain gated. [Host benchmark report](../../benchmarks/results/host-2026-11-28.md) · [Raw measurements](../../benchmarks/results/host-2026-11-28.jsonl)

## Remaining evidence

G1 awaits the installed-app results. This review establishes packaged Android/JNI build evidence, deterministic core behavior, Linux JNI, provider protocol contracts and a single-owner reminder server. G2 requires two terms-eligible live provider connections plus free-account proof. G6 requires deployed, credential-scoped workflows and an Android phone-off/reconnect demonstration with result sync. G8 requires authorization at real tool execution and external effect reconciliation. G10 requires actual Android performance, battery and upgrade/restore measurements. G11 remains blocked pending those gates, official owner signing and publisher inputs, complete feature acceptance and independent production security review of the exact candidate. [Release checklist](../RELEASE.md) · [All release scenarios](../ROADMAP.md)
