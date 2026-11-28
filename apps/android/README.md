# Wingman for Android

This is a native Kotlin and Jetpack Compose application backed by the reusable Rust engine. The current application is a development build: local identity, conversation storage, user-managed memories, reminder scheduling and the guarded provider connection are implemented. The release gates in `../../docs/RELEASE.md` remain authoritative.

## Build prerequisites

Use Linux or WSL with JDK 17 or newer, Python 3.11 or newer, the pinned Rust toolchain, and Android SDK platform 36. Install Android build-tools 36.0.0 and NDK 28.2.13676358. The checked-in Gradle wrapper pins Gradle 8.13 and its distribution checksum. For the controlled release comparison, use the exact Microsoft JDK21.0.13.1+2-LTS installed by `scripts/install-build-jdk.sh /new/absolute/directory`, then set `JAVA_HOME` and add its `bin` directory to `PATH`. The installer verifies the official archive's pinned SHA-256 before extraction and checks the vendor, patch and runtime build. CI and the protected release workflow use this same archive.

Set `ANDROID_HOME` to your SDK directory, or place `sdk.dir=/absolute/path/to/sdk` in the ignored `local.properties` file in this directory. Add both Rust Android targets:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
```

CI runners with shared Maven Central rate limits may set `WINGMAN_USE_CENTRAL_MIRROR=true` to try [Google’s documented public Central mirror](https://docs.cloud.google.com/docs/buildpacks/java) before Central. This changes only repository ordering; dependency versions, checksum verification and the normal repository fallback remain in force.

From the repository root:

```sh
./apps/android/gradlew -p apps/android :app:assembleDebug
./apps/android/gradlew -p apps/android :app:testDebugUnitTest :app:lintDebug
./apps/android/gradlew -p apps/android :app:assembleDebugAndroidTest
```

The native build invokes `scripts/build-android-native.py`. It uses locked Rust dependencies, builds both supported ABIs, strips the libraries, checks 16 KiB ELF segment alignment, verifies every declared JNI export, and records source and binary hashes. APK and bundle packaging reject missing or stale native provenance. `-PskipNativeBuild=true` may reuse an already verified native build; it does not disable those packaging checks.

Native provenance schema2 also records the effective compiler recipe. Repository, Cargo-cache and target-output source prefixes map to fixed virtual roots; the verifier rejects retained recorded host source/toolchain prefixes. Global compiler flags follow Cargo's `CARGO_ENCODED_RUSTFLAGS` before `RUSTFLAGS` precedence. The builder retains the selected arguments and appends its required remapping/alignment flags using encoded transport, including paths containing spaces. Lower-priority inputs are explicitly reported. Config-only/target flags must be moved into one of those global variables; Cargo config includes, Cargo `[env]` flag injection and compiler overrides/wrappers are rejected by this controlled builder instead of being silently misrepresented. Compiler flags and configuration hashes enter public build provenance, so they must not contain credentials.

For an independent byte comparison, start with an empty `CARGO_TARGET_DIR`, run Gradle `clean --no-build-cache`, and compare the actual native libraries plus unsigned APK/AAB from distinct build roots/hosts using the same pinned tools. Dependency download caches may be reused; compiled project outputs may not. CI uses a fresh native directory and caches only Cargo downloads for the Android job. Matching tool versions or source hashes alone do not establish reproducibility; the compared artifact evidence is the acceptance result.

AAPT2 receives [`--exclude-sources`](https://developer.android.com/tools/aapt2) through the [Android resource parameters](https://developer.android.com/reference/tools/gradle-api/8.13/com/android/build/api/dsl/AndroidResources). This omits optional source-file metadata from the bundle's resource protobuf. The controlled comparison found host-dependent virtual source identifiers in that metadata even when the resource definitions and unsigned APK were identical. Resource definitions remain included; build diagnostics still use the original source files. A new cross-host artifact comparison is required to verify the resulting bundle bytes.

Primary build references: [Rust source-path remapping](https://doc.rust-lang.org/rustc/remap-source-paths.html), [Cargo compiler-flag precedence](https://doc.rust-lang.org/cargo/reference/config.html#buildrustflags), and the [Microsoft OpenJDK archive and checksum listing](https://learn.microsoft.com/en-us/java/openjdk/download).

## Runtime verification

Use `scripts/test-installed-android.py` from the repository root with an explicit emulator serial, for example `--serial emulator-5554`. This development runner intentionally refuses physical devices. It installs the development application and test APK, checks the actual instrumentation result count and collects the native boundary measurement. These tests exercise the packaged Rust library, SQLite, Android Keystore, paging and WorkManager. They do not simulate successful live AI-provider calls. Physical-device testing requires a separate supervised harness and the measurements defined in `../../docs/PERFORMANCE.md`.

The tests create fixture data. Use a test installation with no personal data. Clear that test installation before onboarding or visual checks. The diagnostic native-boundary timings from an emulator do not satisfy the physical-device startup, UI or battery gates.

The paging test packages a synthetic, closed v1 SQLite database generated from the canonical migration by `scripts/generate-android-test-fixtures.py`. The fixture generator requires Python SQLite with FTS5, records schema/database hashes and checks database integrity. The test copies it before the first native open, then checks all 75 messages with identical timestamps through the packaged Rust engine. Android's separate SQLite library never writes an open companion database.

The runner isolates seven foundation tests from one Compose user journey by clearing the disposable development installation between the two instrumentation invocations. The journey creates a companion through onboarding, saves a memory and corrects it twice while the previous success notice remains, reviews and saves a reminder, then checks the data after activity recreation and a fresh Activity/ViewModel launch. It captures actual Android screenshots and Compose semantics under `files/ui-journey/`; the runner collects these before the final first-launch check. Activity relaunch is not an Android process-death or physical-device performance claim.

## Dependency evidence

```sh
./apps/android/gradlew -p apps/android :app:runtimeDependencyInventory
```

This resolves the exact release runtime graph and writes three files under `app/build/reports/dependencies/`:

- `android-runtime-dependencies.json`: Maven coordinates, artifact hashes, file sizes and POM license evidence.
- `android-runtime-sbom.cdx.json`: CycloneDX 1.5 component and dependency graph.
- `ANDROID_THIRD_PARTY_NOTICES.txt`: human-readable attribution inventory.

Parent POM license declarations are resolved through the configured Maven repositories, with bounded inheritance. Unresolved licenses stay explicitly unresolved. Rust dependencies have a separate SBOM; this inventory is not a complete legal or vulnerability approval.

Audit the exact resolved runtime coordinates against public OSV records:

```sh
python3 scripts/audit-android-dependencies.py --inventory apps/android/app/build/reports/dependencies/android-runtime-dependencies.json --output artifacts/evidence/android-maven-osv.json
```

The audit records its UTC timestamp, input hash, every package result and complete returned advisory records. Findings and incomplete scans exit unsuccessfully. A result with no known advisories does not prove that dependencies have no undiscovered vulnerabilities.

`gradle/verification-metadata.xml` records SHA-256 checksums for the resolved build, runtime and test dependencies. Build with `--dependency-verification=strict` to reject unknown or mismatched artifacts. When intentionally updating dependencies, review the changed dependency graph and source before collecting a replacement baseline with `--write-verification-metadata sha256`; then run a separate strict build. Initial checksum collection is a trust baseline, not an independent package-authenticity audit.

## Release identity

Development defaults are `0.1.0-dev.1`, code `1`, with application ID `io.wingman.app.dev`. Release builds use `io.wingman.app`. A protected release pipeline must supply both `WINGMAN_VERSION_NAME` (stable semantic version) and `WINGMAN_VERSION_CODE` (positive, increasing Android version code, at most 2,100,000,000).

Production signing is enabled only when the owner supplies `WINGMAN_ANDROID_KEYSTORE`, `WINGMAN_ANDROID_STORE_PASSWORD`, `WINGMAN_ANDROID_KEY_ALIAS` and `WINGMAN_ANDROID_KEY_PASSWORD`. Without those inputs, release APKs and bundles are unsigned. The routine Android debug key is for test installation only and must never be represented as the official release identity.

The application does not contain provider credentials. Users explicitly connect their key on the device; the connection is encrypted using Android Keystore. Unknown-price and paid routes remain blocked in this increment. Physical-device validation, live authorized provider tests, privacy review and the other release gates must pass before publishing an official production release.
