# Wingman for Android

This is a native Kotlin and Jetpack Compose application backed by the reusable Rust engine. The current application is a development build: local identity, conversation storage, user-managed memories, reminder scheduling and the guarded provider connection are implemented. The release gates in `../../docs/RELEASE.md` remain authoritative.

## Build prerequisites

Use Linux or WSL with JDK 17 or newer (the development build was verified with JDK 21), Python 3, the pinned Rust toolchain, and Android SDK platform 36. Install Android build-tools 36.0.0 and NDK 28.2.13676358. The checked-in Gradle wrapper pins Gradle 8.13 and its distribution checksum.

Set `ANDROID_HOME` to your SDK directory, or place `sdk.dir=/absolute/path/to/sdk` in the ignored `local.properties` file in this directory. Add both Rust Android targets:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
```

From the repository root:

```sh
./apps/android/gradlew -p apps/android :app:assembleDebug
./apps/android/gradlew -p apps/android :app:testDebugUnitTest :app:lintDebug
./apps/android/gradlew -p apps/android :app:assembleDebugAndroidTest
```

The native build invokes `scripts/build-android-native.py`. It uses locked Rust dependencies, builds both supported ABIs, strips the libraries, checks 16 KiB ELF segment alignment, verifies every declared JNI export, and records source and binary hashes. APK and bundle packaging reject missing or stale native provenance. `-PskipNativeBuild=true` may reuse an already verified native build; it does not disable those packaging checks.

## Runtime verification

Install the development application and test APK on a dedicated test device or emulator, then use `scripts/test-installed-android.py` from the repository root. The script checks the actual instrumentation result count and collects the native boundary measurement. These tests exercise the packaged Rust library, SQLite, Android Keystore, paging and WorkManager. They do not simulate successful live AI-provider calls.

The tests create fixture data. Use a test installation with no personal data. Clear that test installation before onboarding or visual checks. The diagnostic native-boundary timings from an emulator do not satisfy the physical-device startup, UI or battery gates.

## Dependency evidence

```sh
./apps/android/gradlew -p apps/android :app:runtimeDependencyInventory
```

This resolves the exact release runtime graph and writes three files under `app/build/reports/dependencies/`:

- `android-runtime-dependencies.json`: Maven coordinates, artifact hashes, file sizes and POM license evidence.
- `android-runtime-sbom.cdx.json`: CycloneDX 1.5 component and dependency graph.
- `ANDROID_THIRD_PARTY_NOTICES.txt`: human-readable attribution inventory.

Parent POM license declarations are resolved through the configured Maven repositories, with bounded inheritance. Unresolved licenses stay explicitly unresolved. Rust dependencies have a separate SBOM; this inventory is not a complete legal or vulnerability approval.

## Release identity

Development defaults are `0.1.0-dev.1`, code `1`, with application ID `io.wingman.app.dev`. Release builds use `io.wingman.app`. A protected release pipeline must supply both `WINGMAN_VERSION_NAME` (stable semantic version) and `WINGMAN_VERSION_CODE` (positive, increasing Android version code, at most 2,100,000,000).

Production signing is enabled only when the owner supplies `WINGMAN_ANDROID_KEYSTORE`, `WINGMAN_ANDROID_STORE_PASSWORD`, `WINGMAN_ANDROID_KEY_ALIAS` and `WINGMAN_ANDROID_KEY_PASSWORD`. Without those inputs, release APKs and bundles are unsigned. The routine Android debug key is for test installation only and must never be represented as the official release identity.

The application does not contain provider credentials. Users explicitly connect their key on the device; the connection is encrypted using Android Keystore. Unknown-price and paid routes remain blocked in this increment. Physical-device validation, live authorized provider tests, privacy review and the other release gates must pass before publishing an official production release.
