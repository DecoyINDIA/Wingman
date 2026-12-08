# Wingman

**One companion. Any intelligence. Your memory. Your data. Your control.**

Wingman is a native Android personal AI companion in active development. Kotlin/Jetpack Compose owns the mobile experience; a reusable Rust engine owns identity, conversations, memory and execution state independently of the AI provider. ChatGPT Dot is the primary behavioral benchmark. Wingman uses original code, visual identity and architecture.

## Status

**G0 and G1 accepted — production release blocked.** Phase 0 and the native engineering foundation are independently verified. Clean local and CI builds produce byte-identical native libraries, unsigned APK and App Bundle; the exact CI development APK passed installed checks on API26 and API36. The complete product has not passed G2–G11. See [known limitations](docs/KNOWN_LIMITATIONS.md), [independent verification](docs/reviews/IMPLEMENTATION_REVIEW.md), [passing candidate CI](https://github.com/DecoyINDIA/Wingman/actions/runs/46143582324) and [release gates](docs/RELEASE.md).

### What exists

- Native onboarding, companion settings, conversation history and streaming/cancellation, memory management, reminders, activity and privacy controls. No WebView shell.
- Rust SQLite identity/history/memory with optimistic edits, full-text search, retention filters, deletion/tombstones and bounded export. Provider changes do not own or reset this state.
- Real HTTP discovery/streaming adapters with bounded requests, normalized errors, cancellation and zero-price safeguards. Only catalog-verified free OpenRouter generation is enabled in this development build; live provider acceptance is unverified. Gemini consumer use, unknown-price and paid routes are held closed. Read [provider policy](docs/API_PROVIDERS.md).
- Inspectable natural-language **reminder** proposals, once/daily schedules, IANA/DST handling, durable receipts, leases, pause/cancel and a notification outbox. Research/conditional/weekly workflows are not implemented.
- Single-user Axum/PostgreSQL reminder API and worker with a hashed owner bearer token, durable jobs, crash fencing, idempotency, result cursors and tombstones. It has real PostgreSQL/process tests; per-workflow credentials, Android cloud sync, FCM, remote inference and connected tools are not implemented.
- CI for Rust, Android, PostgreSQL contracts, dependency advisories, native packaging and emulator correctness. Production publication is blocked until all release evidence and owner signing inputs exist.

### Design

The interface follows the Quiet Intelligence design system: [design system](docs/design/DESIGN.md), the mark master [wingman-mark.svg](docs/design/wingman-mark.svg), and the [redesign review record](docs/reviews/QUIET_INTELLIGENCE_REDESIGN.md). The tabs are Companion, Memory, Reminders and Activity; Settings opens from any tab.

### Build and test

Rust stable is pinned by `rust-toolchain.toml`; use the committed lockfile.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --lib --bins --tests
python3 -m unittest discover -s tests/release -p 'test_*.py'
python3 scripts/check-source.py
```

Android uses the pinned Microsoft OpenJDK 21.0.13.1+2-LTS build baseline, SDK 36/build-tools 36.0.0, NDK 28.2.13676358 and both Rust Android targets. The exact checksum-verified JDK installer and clean-build comparison procedure are documented in [TESTING.md](docs/TESTING.md). Set `JAVA_HOME` and `ANDROID_HOME`, then:

```sh
cd apps/android
./gradlew --no-daemon :app:testDebugUnitTest :app:lintDebug :app:assembleDebug :app:assembleRelease :app:bundleRelease :app:assembleDebugAndroidTest
```

Gradle builds and verifies the real Rust libraries before packaging. Debug installs use `io.wingman.app.dev`. Release APK/AAB outputs remain unsigned unless owner-controlled signing variables are supplied. An unsigned artifact is not an installable official release. Exact setup and evidence are in [TESTING.md](docs/TESTING.md).

For the optional reminder service, follow [self-hosting instructions](docs/CLOUD_DEPLOYMENT.md). Deploying this service alone does not make the Android app cloud-connected.

### Repository

| Path | Responsibility |
| --- | --- |
| `apps/android` | Compose, lifecycle, WorkManager, Keystore, notifications |
| `crates/wingman-core` | Durable state, context, reminder and policy logic |
| `crates/wingman-providers` | Provider protocols, transport, routing and cost checks |
| `crates/wingman-ffi` | Coarse JNI operations and bounded streaming bridge |
| `services/api` | PostgreSQL-backed API and worker binaries |
| `infrastructure` | Containers and single-user self-host configuration |
| `tests/independent` | Reviewer-authored regression and JVM tests |
| `scripts` | Provenance, integration tests, SBOM and release checks |

## Documentation

- [Development build user guide](docs/USER_GUIDE.md), [current privacy behavior](docs/PRIVACY.md)
- [Product](docs/PRODUCT.md), [roadmap](docs/ROADMAP.md), [execution ledger](docs/EXECUTION_LEDGER.md)
- [Dot research/parity](docs/DOT_PARITY.md), [architecture](docs/ARCHITECTURE.md), [memory](docs/MEMORY.md), [performance](docs/PERFORMANCE.md)
- [Security](docs/SECURITY.md), [providers](docs/API_PROVIDERS.md), [dependency evidence](docs/DEPENDENCIES.md)
- [Testing](docs/TESTING.md), [independent review](docs/reviews/IMPLEMENTATION_REVIEW.md), [release checklist](docs/RELEASE.md)
- [Maintenance SOP](docs/SOP.md), [contributing](CONTRIBUTING.md), [agent instructions](AGENTS.md)

Canonical repository: <https://github.com/DecoyINDIA/Wingman>. Official releases will be published here after verification.

License decision pending; public visibility does not grant an open-source license. API keys, official signing keys and personal test data must never be committed.
