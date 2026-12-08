# OWASP MASVS L1 Self-Assessment (Wingman Android + Rust Core)

Date: 2026-12-08 (Step 5 / M13, Increment I11)
Scope: Wingman L1 Android client (`apps/android`) and native Rust core/FFI (`crates/wingman-core`, `crates/wingman-providers`, `crates/wingman-ffi`), aligned to `docs/MASTER_PLAN.md` v2.1 (D25, D28, D30, D32) and `docs/SECURITY.md`.

> **Honesty notice:** This is an engineering self-assessment against OWASP MASVS v2 (L1) controls based on direct inspection of repository source and automated test coverage on integrated `main` (Step 5: I11 + I10). It is **not** an independent penetration test or formal certification. Per `MASTER_PLAN.md` §5.2 M13 and D25, an independent review by a different-model agent is required before release approval, and a paid human pentest is gated on R3 cloud scope.

## Summary Status

| MASVS Category | Status | Summary |
|---|---|---|
| **MASVS-STORAGE** | **Partial (L1 open item: SQLCipher in U3)** | App-private `noBackupFilesDir`, backups/device-transfer disabled, Keystore-encrypted credentials, explicit redacted diagnostics; core SQLite database currently relies on OS app-sandbox + file-based encryption (FBE) until SQLCipher lands in U3 (D20, D32). |
| **MASVS-CRYPTO** | **Implemented (code) / Emulator-tested** | AES-256-GCM via `AndroidKeyStore` (`AndroidKeystoreVaultCipher`) with random IV, per-package+namespace AAD, and byte-array key zeroing (`ProviderConnection.clear()`). |
| **MASVS-AUTH** | **Implemented (L1 local-only scope)** | Wingman 1.0 has no Wingman cloud account or OAuth session (D08). User-supplied OpenRouter BYOK keys are validated via metadata (`/api/v1/key`) without generation probes and never persisted in Rust SQLite or `SavedStateHandle`. |
| **MASVS-NETWORK** | **Implemented (Rust gateway)** | `usesCleartextTraffic="false"` in Android manifest; `wingman_providers::Gateway` enforces HTTPS-only, port 443, public IPv4/IPv6 DNS pinning, no URL credentials/query/fragments, `Policy::none()` redirects, `no_proxy()`, bounded timeouts/frames, and zero raw provider bodies in `ProviderError`. |
| **MASVS-PLATFORM** | **Implemented (L1 baseline + I10 share target)** | Minimal exported surface (`MainActivity` with `singleTop` + `ACTION_SEND` `text/plain`, `BootRescheduleReceiver` with action allowlist), `ExactAlarmReceiver` `exported="false"`, `FLAG_IMMUTABLE` `PendingIntent`, exact-alarm `SecurityException` fallback, `queries` limited to OEM battery-settings packages, and untrusted share-text handling in `ShareTargetSheet`. |
| **MASVS-CODE** | **Implemented / Hardened** | `#![forbid(unsafe_code)]` in `wingman-core`, panic containment (`catch_unwind`) and size bounds in `wingman-ffi`, release R8 minification + resource shrinking, locked Cargo/Gradle verification, RustSec + Maven OSV audits, `check-source.py`, and fuzz/upgrade suites. |
| **MASVS-RESILIENCE** | **L1 N/A (RASP/anti-tamper is L2/R)** | MASVS L1 does not mandate anti-tampering/anti-reversing; build integrity relies on reproducible native provenance (`provenance.json`), `verify-android-native.py`, and owner-held Play App Signing (B02). |

---

## 1. MASVS-STORAGE (Data Storage and Privacy)

| Control | Implementation & Evidence | Status & Open Items |
|---|---|---|
| **S1: Sensitive data in app-private storage only** | Core SQLite DB is stored at `context.noBackupFilesDir.resolve("wingman.sqlite3")` (`apps/android/app/src/main/java/io/wingman/app/core/CompanionRepository.kt`). Single SQLite owner enforced (`crates/wingman-core/tests/migrate.rs::android_must_not_open_core_file` fails if Android imports `android.database.sqlite`, `androidx.room`, or `androidx.sqlite`). | **Implemented** (verified in `migrate.rs` test). |
| **S1a: At-rest database encryption** | Core database `wingman.sqlite3` is plain SQLite under Android OS sandbox + file-based encryption (FBE). Whole-DB SQLCipher encryption is explicitly scheduled for **U3** (M6, D20, D32). | **Open (accepted for L1 per D20/D32; U3 target)**. |
| **S2: Backup & device-transfer exclusion** | `AndroidManifest.xml` sets `android:allowBackup="false"`, `android:fullBackupContent="false"`, and `android:dataExtractionRules="@xml/data_extraction_rules"`. `res/xml/data_extraction_rules.xml` excludes `root`, `database`, `sharedpref`, and `file` for both `<cloud-backup>` and `<device-transfer>`. | **Implemented** (verified in manifest + XML). |
| **S3: Credentials & UI state separation** | API keys are encrypted in `CredentialVault` (`wingman_credentials_v1` `MODE_PRIVATE` SharedPreferences), never stored in `wingman.sqlite3` or `SavedStateHandle` (`WingmanViewModel.kt` only saves `conversationId` and composer draft in `SavedStateGateway`). `ProviderConnection.toString()` returns `"ProviderConnection([redacted])"` and `clear()` zeroes `apiKeyBytes`. | **Implemented** (`CredentialVault.kt`, `WingmanViewModel.kt`). |
| **S4: Exports, diagnostics & logs free of secrets** | `Engine::export()` (`crates/wingman-core/src/export.rs`) sets `"credentials_included": false`. `DiagnosticsReport.buildRedactedReport()` (`DiagnosticsReport.kt`) exports only counts, permission booleans, device model, and allowlisted reason codes (`ALLOWED_REASON_CODES`), with `nativeRedactedDiagnostics` tested against `CANARY_FFI_REMINDER_SECRET` (`crates/wingman-ffi/src/lib.rs`). No analytics or crash-reporting SDK is included (`D22`). | **Implemented** (`export.rs`, `DiagnosticsReport.kt`, `crates/wingman-ffi/src/lib.rs`). |
| **S5: Deletion & sensitive-data hygiene** | `delete_memory` uses tombstones + FTS cleanup and `delete_migrate_canary_scan` (`crates/wingman-core/tests/migrate.rs`) verifies deleted canary strings do not persist in `.sqlite3` or `-wal` bytes after migration. `sensitive.rs` detects and redacts Aadhaar (Verhoeff), PAN, card numbers (Luhn), bank account+IFSC, OTP, and UPI PIN before remote requests. | **Implemented** (`sensitive.rs`, `migrate.rs`). |

---

## 2. MASVS-CRYPTO (Cryptography)

| Control | Implementation & Evidence | Status & Open Items |
|---|---|---|
| **C1: Proven platform cryptography & authenticated encryption** | `AndroidKeystoreVaultCipher` (`apps/android/app/src/main/java/io/wingman/app/security/CredentialVault.kt`) generates a 256-bit AES key in `"AndroidKeyStore"` with `PURPOSE_ENCRYPT \| PURPOSE_DECRYPT`, `BLOCK_MODE_GCM`, `ENCRYPTION_PADDING_NONE`, and `setRandomizedEncryptionRequired(true)`. Encryption uses `Cipher.getInstance("AES/GCM/NoPadding")` with 12-byte random IV and 128-bit GCM authentication tag (`GCMParameterSpec(128, iv)`). | **Implemented** (`CredentialVault.kt`). |
| **C2: Key binding & AAD integrity** | `CredentialVault` binds every ciphertext with UTF-8 AAD `"{namespace}.credentials.v1:{packageName}"` and enforces version == 1 and 12-byte IV. Plaintext buffers are zeroed in `finally` blocks (`Arrays.fill(plaintext, 0)`). | **Implemented**; JVM tests cover corruption and AAD mismatch (`IndiaOnboardingAndProviderTest.kt` / `BoundaryContractTest.kt`). |
| **C3: Fail-closed Keystore recovery** | On decryption failure / Keystore invalidation, `WingmanController.safeKeystoreError()` (`WingmanViewModel.kt`) surfaces a safe bilingual recovery prompt without touching companion/memory SQLite data; `CredentialVault.disconnect()` clears ciphertext and deletes the Keystore alias. | **Implemented** (`CredentialVault.kt`, `WingmanViewModel.kt`). |
| **C4: Cryptographic hashing** | Migration integrity and memory fingerprints use SHA-256 (`sha2` crate v0.10.9 in `migrate.rs` and `memory.rs`). | **Implemented**. |

---

## 3. MASVS-AUTH (Authentication and Session Management)

| Control | Implementation & Evidence | Status & Open Items |
|---|---|---|
| **A1: Provider-independent local identity** | Wingman 1.0 requires no user account, password, or server session (`MASTER_PLAN.md` §1, D08). Local companion state lives in Rust SQLite independent of any AI provider. | **Implemented** (by architecture). |
| **A2: BYOK credential validation & scope** | `Gateway::validate_key` (`crates/wingman-providers/src/lib.rs`) validates OpenRouter keys via `GET /api/v1/key` metadata without running a paid/generation probe. `free_only = true` is enforced in `GatewayConfig` and `ProviderConnection.requestJson()`, rejecting non-zero or unknown pricing (`ErrorCode::UnverifiedPricing`, `ErrorCode::PaidUsageDisabled`). | **Implemented** (`crates/wingman-providers/src/transport_tests.rs`). |
| **A3: Consent & context epoch authorization** | `nativeSend` (`crates/wingman-ffi/src/lib.rs`) checks `db.settings()?.remote_ai_enabled` before creating a stream and re-checks `memory_epoch` and `remote_ai_enabled` inside `stream_response` before invoking `gateway.stream(...)`. Memory/settings/companion mutations cancel active streams (`cancel_store_requests`). | **Implemented** (`crates/wingman-ffi/src/lib.rs`). |

---

## 4. MASVS-NETWORK (Network Communication)

| Control | Implementation & Evidence | Status & Open Items |
|---|---|---|
| **N1: Cleartext traffic blocked** | `AndroidManifest.xml` sets `android:usesCleartextTraffic="false"`. All network calls go through Rust `wingman-providers` (`reqwest` with `rustls-tls`, never Android `HttpURLConnection`/cleartext). | **Implemented**. |
| **N2: Strict HTTPS, endpoint allowlist & SSRF protection** | `validate_endpoint` (`crates/wingman-providers/src/lib.rs`) requires `https`, port `443`, no username/password/query/fragment, rejects non-public IPv4/IPv6/localhost/`.local`, and locks OpenRouter to `openrouter.ai/api/v1` (Gemini remains held by `ErrorCode::PolicyHold`). `Gateway::client()` resolves DNS once, checks every resolved IP with `public_ip()`, pins via `resolve_to_addrs`, disables redirects (`Policy::none()`), and disables ambient proxies (`no_proxy()`). | **Implemented** (`transport_tests.rs` tests SSRF, private IPs, and redirect refusal). |
| **N3: Header hygiene & zero raw error leakage** | API keys are sent in `Authorization: Bearer ...` (or `x-goog-api-key`) with `header::HeaderValue::set_sensitive(true)` and `SecretString(Zeroizing<String>)` (`types.rs`), never in URLs. `ProviderError` uses static messages only and discards raw HTTP response bodies (`crates/wingman-providers/src/lib.rs`). | **Implemented** (`transport_tests.rs`). |
| **N4: Certificate pinning** | Relies on `rustls-tls` + `webpki-roots` standard WebPKI validation rather than custom SPKI pinning (appropriate for MASVS L1 against public OpenRouter endpoints to avoid pin-rotation lockouts). | **N/A / Accepted for L1** (WebPKI via `rustls` + `webpki-roots`). |

---

## 5. MASVS-PLATFORM (Platform Interaction)

| Control | Implementation & Evidence | Status & Open Items |
|---|---|---|
| **P1: Minimal exported components** | `AndroidManifest.xml` exports only: (1) `MainActivity` (`MAIN`/`LAUNCHER`), and (2) `BootRescheduleReceiver` (strictly filtered by `BootRescheduleReceiver.isSupportedAction` to `BOOT_COMPLETED`, `MY_PACKAGE_REPLACED`, `TIME_CHANGED`, `TIMEZONE_CHANGED`, `SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`). `ExactAlarmReceiver` is `android:exported="false"`. | **Implemented**. |
| **P2: Share target (`ACTION_SEND`) validation** | `AndroidManifest.xml` exports `MainActivity` with `launchMode="singleTop"` and `<intent-filter>` restricted to `ACTION_SEND` + `CATEGORY_DEFAULT` + `mimeType="text/plain"`. `MainActivity.extractSharedText()` reads `EXTRA_TEXT` (capped at `8192` chars) strictly as untrusted data into `ShareTargetSheet` with zero auto-execution and explicit user actions (`Scam check`, `Save as memory`, `Make a reminder`). `scam.rs` + `evals/scam-check/seed.json` (220 cases) + `crates/wingman-ffi` `nativeScamCheck` (`65536`-byte cap) + `ShareScamNeedsYouTest.kt` / `ShareAndNeedsYouUiTest.kt` cover sanitization and boundaries. | **Implemented** (I10; emulator UI execution pending CI). |
| **P3: PendingIntents & exact alarms** | `ExactAlarmScheduler.pendingIntent` (`ReminderScheduler.kt`) sets `PendingIntent.FLAG_IMMUTABLE` (with `FLAG_UPDATE_CURRENT` or `FLAG_NO_CREATE`) targeting explicit `ExactAlarmReceiver::class.java`. `ExactAlarmScheduler.schedule()` checks `canScheduleExactAlarms`, catches `SecurityException`, and falls back to `WorkManager` (`ScheduleMode.WORK_MANAGER_FALLBACK`). | **Implemented** (`ReminderScheduler.kt`, `ReminderDeliverySuiteTest.kt`). |
| **P4: Minimal permissions & package visibility** | Manifest requests only `INTERNET`, `POST_NOTIFICATIONS`, `SCHEDULE_EXACT_ALARM`, `RECEIVE_BOOT_COMPLETED`. `<queries>` lists only the 8 specific OEM battery/autostart settings packages used by `OemGuidance`. | **Implemented**. |
| **P5: UI / WebView / Clipboard** | App uses native Jetpack Compose (`MainActivity.kt`) with no `WebView`, no JavaScript bridge, and no runtime code loading. Diagnostics share sheet (`DiagnosticsReport.launchShareSheet`) uses `Intent.createChooser` with `ACTION_SEND` `text/plain` only upon explicit user tap. | **Implemented**. |

---

## 6. MASVS-CODE (Code Quality and Build Settings)

| Control | Implementation & Evidence | Status & Open Items |
|---|---|---|
| **Q1: Memory safety & FFI boundary hardening** | `crates/wingman-core/src/lib.rs` enforces `#![forbid(unsafe_code)]`. `crates/wingman-ffi/src/lib.rs` wraps every JNI entry point in `catch_unwind(AssertUnwindSafe(...))`, caps string inputs (`4096` path, `32768` prompt/config, `65536` JSON bodies), bounds active engines (`<= 4`) and streams (`<= 4`), and strips panic payloads behind static `"internal_error"`. | **Implemented** (`crates/wingman-ffi/src/lib.rs`, `fuzz_smoke.rs`). |
| **Q2: Release minification & ProGuard** | Release build type (`apps/android/app/build.gradle.kts`) enables `isMinifyEnabled = true` and `isShrinkResources = true` with `proguard-android-optimize.txt` + `proguard-rules.pro` keeping only `NativeCore` JNI signatures. | **Implemented**. |
| **Q3: Supply-chain, dependency & secret hygiene** | CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace --lib --bins --tests`, `cargo audit --deny warnings`, `make-cargo-sbom.py`, `audit-android-dependencies.py` (OSV), `verify-android-native.py` (16 KB ELF + JNI exports + provenance), and `scripts/check-source.py` (secret/artifact scan). | **Implemented** in CI and local gates. |
| **Q4: Upgrade matrix & fuzz coverage** | `crates/wingman-core/tests/upgrade_matrix.rs` exercises clean upgrades from closed `v1.sqlite` and `v2.sqlite` fixtures, `_wingman_migrations` checksum verification, `PRAGMA integrity_check`, export determinism, and `NewerSchema` refusal on `v3+`. Standalone `fuzz/` targets (`fuzz_ffi_json`, `fuzz_sse`, `fuzz_schedule`, `fuzz_sensitive`) plus deterministic `fuzz_smoke` tests cover all four parser/FFI surfaces. | **Implemented** on `step5-i11-ci-matrix-fuzz`. |

---

## 7. MASVS-RESILIENCE (Resilience Against Reverse Engineering)

MASVS L1 does not require RASP, root detection, or anti-tamper obfuscation (`MASTER_PLAN.md` D25 scopes self-assessment to **MASVS L1**). Wingman explicitly documents that rooted/unlocked devices are outside OS sandbox guarantees (`docs/SECURITY.md`). Release authenticity relies on reproducible native builds (`docs/TESTING.md`) and owner-controlled Play App Signing (`B02`).

---

## Open Items Before L1 Launch Approval

1. **CI matrix execution on merged `main`:** `.github/workflows/ci.yml` configures `android-runtime` for API `[26, 30, 34, 36]` (including 2 GB RAM, 320 dp, `hi-IN`, 200% font scale profile on API 30) and `apps/android/app/build.gradle.kts` configures Gradle Managed Devices; full remote CI emulator execution must be observed green after push.
2. **SQLCipher at-rest encryption:** Tracked for **U3** (M6, D20, D32); not part of L1 scope.
3. **Independent review & owner release inputs:** Different-model review of this self-assessment (`D25`, `B06`), live OpenRouter free receipt (`B01`), Play closed-track / signing key (`B02`, `B12`), and publisher/privacy policy (`B05`).
