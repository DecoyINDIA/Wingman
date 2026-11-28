# Verification strategy

Separate deterministic tests, real integration evidence and physical-device evidence. A mock model tests protocol interpretation, not provider availability, billing or output quality. A build tests packaging, not UX or release readiness.

Required suites: Rust domain/migrations/memory/permission/budget/task-recovery/notification-policy tests; provider streaming/model/error/timeout/rate-limit/cancel contracts; Android Kotlin unit/instrumentation/Compose/Keystore/lifecycle tests; PostgreSQL auth/claim/fencing/retry/idempotency/sync tests; source/dependency/secret checks; host retrieval benchmarks; physical startup/UI/battery tests and live provider/integration tests.

Use fixed clocks and seeds for deterministic core cases. Include DST gaps/folds, Unicode, malformed/oversized model output, revoked permissions between plan/execution, database reopen, task crash windows, duplicate message/occurrence IDs, stale version writes and unavailable networks. A model answer asserting completion does not satisfy result verification.

Store reproducible commands, source SHA, toolchain/OS/device IDs, sample sizes, raw results and reviewer scope. A skipped test must name the missing prerequisite and cannot count toward a passing gate. The reviewer works independently, preferably using another model, and reports defects before approving. G0 review is only a plan review; G11 needs production evidence.


## Reproducing the current foundation

The controlled build baseline pins Rust 1.100.1, Microsoft OpenJDK 21.0.13.1+2-LTS, Gradle 8.13 (wrapper/distribution checksums), Android SDK 36/build-tools 36.0.0 and NDK 28.2.13676358. Product minimum API 26; packaged ABIs ARM64 and x86-64. Configure `JAVA_HOME` and `ANDROID_HOME` for local installations. `scripts/install-build-jdk.sh /new/absolute/directory` verifies the exact official Linux x64 archive checksum before extraction and checks its vendor/runtime metadata. In a local shell, set `JAVA_HOME` to that directory and put its `bin` on `PATH`; GitHub workflows receive those settings automatically. Never disable TLS verification to work around a development proxy; use a trusted CA store.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --lib --bins --tests
python3 -m unittest discover -s tests/release -p 'test_*.py'
python3 scripts/check-source.py
cargo install cargo-audit --version 0.23.0 --locked
cargo audit --deny warnings
python3 scripts/make-cargo-sbom.py
```

The ordinary Cargo test invocation deliberately skips database tests without an explicit isolated test database. They must be run separately, never counted as passing because Cargo reports them ignored. For a disposable local PostgreSQL installation:

```sh
PG_BINDIR=/absolute/path/to/postgresql/bin python3 scripts/test-cloud-local.py
```

The helper initializes a temporary loopback-only test database, runs the 12 PostgreSQL contracts, starts real API/worker processes, stops the API while the worker executes, restarts it, verifies result synchronization and duplicate prevention, tests orderly SIGTERM, then stops/removes its own fixture. It does not connect to a production database. For CI's explicitly disposable service, set `WINGMAN_TEST_DATABASE_URL` and run `cargo test --locked -p wingman-service --test postgres -- --ignored --test-threads=1`.

### Android builds

```sh
rustup target add aarch64-linux-android x86_64-linux-android
sdkmanager 'platforms;android-36' 'build-tools;36.0.0' 'ndk;28.2.13676358'
cd apps/android
./gradlew --no-daemon :app:testDebugUnitTest :app:lintDebug :app:assembleDebug :app:assembleRelease :app:bundleRelease :app:assembleDebugAndroidTest :app:runtimeDependencyInventory
```

`buildNative` builds both real Rust targets. `verifyNative` compares source digest, ABI, library hashes, JNI exports and 16 KB ELF segments before packaging. `-PskipNativeBuild=true` is only a development shortcut: stale/missing native provenance still prevents packaging. After source/lock/bridge changes, rebuild; never edit provenance to bypass the gate.

For a controlled reproducibility comparison, use the exact same reviewed commit and toolchain with different absolute checkout, Cargo, target and Gradle-home paths. Start with an empty native target directory and run Gradle `clean --no-build-cache`; dependency download caches may remain. CI creates a new native target directory and restores dependency caches only. Compare SHA-256 for both native libraries and the complete unsigned release APK/AAB. Each fresh debug signing identity is a separate input: compare debug payload entries and verify each exact installed APK and its signer instead of claiming full signed APK identity.

Native provenance schema 2 records effective encoded Rust flags, Cargo configuration hashes, compiler/tool identities and path remaps. Repository, Cargo source and target roots map to fixed virtual paths; verification rejects retained host/toolchain roots. The builder preserves documented Cargo environment-flag precedence and refuses unsupported compiler overrides or implicit config-only flags. Changes to source, lockfiles or the build recipe invalidate the native manifest. This is a reproducibility mechanism; passing output comparisons must still be recorded separately.

Outputs under `apps/android/app/build/outputs`: debug installable APK, unsigned release APK/AAB without production credentials, and test APK. `build/generated/native/provenance.json` binds native inputs and outputs. Runtime dependency inventory/notices are in `build/reports/dependencies`.

Run the packaged tests against an explicitly disposable emulator, using a new empty evidence directory for every attempt (the script clears only the selected emulator's development app data and refuses to mix old and new evidence):

```sh
python3 scripts/test-installed-android.py --serial emulator-5554 --artifact-dir apps/android/app/build/outputs --output artifacts/android-runtime
```

It refuses physical targets/multiple devices, installs both actual APKs and records their hashes. It requires seven completed foundation instrumentation tests, then a separate real Compose journey after the previous test process ends and the disposable app data is cleared. That journey checks companion creation, memory creation/repeated edits, reminder confirmation and Activity recreation. Both invocations must pass, for at least eight tests in total; ignored/assumption statuses do not satisfy the gate. Screenshots and semantics from the journey are preserved before a final clear and first-launch check. The onboarding readiness marker is in the initial viewport, so smaller displays do not have to scroll to pass it. Log-buffer clearing is diagnostic: its failure is recorded and cannot skip the actual runtime tests.

Foundation cases cover real JNI, memory deletion, stable pagination, Keystore encryption and WorkManager removal after pause/completion. Diagnostic JNI timings and Activity recreation are not physical performance or full phone process-death approval. CI runs API26 and API36 separately after APK compilation to avoid emulator/compiler contention.

The paging fixture is a complete, closed v1 SQLite database generated from the canonical migration before it is copied into test storage and opened by JNI. It retains75 equal-timestamp legacy rows with zero stored cursors and requires exact50+25 ordered records, distinct IDs and then an empty page. Never seed a Rust-open database through Android's separate SQLite library: SQLite documents [cross-library lock interference](https://www.sqlite.org/howtocorrupt.html#multiple_copies_of_sqlite_linked_into_the_same_application). The failed original API36 test and the fixture correction are recorded in the execution ledger; production code does not use the removed platform writer.

Gradle dependency verification is strict, with metadata verification enabled and 995 recorded SHA-256 values across 506 components at this checkpoint. CI uses the documented public Google mirror of Maven Central plus the normal repositories; `WINGMAN_USE_CENTRAL_MIRROR=true` enables the same configuration locally. This does not disable TLS or checksum checks. Three previously missing metadata descriptors were rejected in the strict build, compared byte-for-byte by SHA-256 with canonical Maven Central, then explicitly added. The final strict full build passed. The OSV scan covers the 108 shipped runtime Maven components, not the entire build/test dependency graph.

### Recorded evidence and honest limits

Independent baseline: canonical commit `eb1314c01c4c581ce2ddadebb774f80af71d4d10`; reviewed follow-ups are recorded in `reviews/IMPLEMENTATION_REVIEW.md`.

| Check | Observed result at the reviewed development checkpoint |
| --- | --- |
| Locked Rust host suite | 57 passed on the final frozen native source; external PostgreSQL fixtures separately ignored |
| Explicit real PostgreSQL suite | 12 passed plus real API/worker restart smoke |
| Independent JVM/JNI | Two separate JVM executions passed, including persisted Unicode data and safe malformed-input error |
| Concurrent first SQLite open | 100/100 independent iterations passed after bounded WAL-init retry fix |
| Rust formatting and all-target clippy | Passed |
| RustSec audit | 0 vulnerabilities, 0 warnings; 1,571-advisory database commit recorded in inventory provenance |
| Python release/inventory/native-recipe contracts | 16 passed, including encoded flag precedence, implicit flag rejection, standalone NDK paths, recipe tampering and source-root checks |
| Android Kotlin/JVM/lint | Compilation passed, four JVM tests passed, debug lint passed |
| Native libraries | Both ABIs built; independent ABI/hash/JNI/16 KB verification passed |
| Android full packages | Final strict build passed: debug/unsigned release APKs, unsigned AAB and instrumentation APK |
| Android instrumentation | CI46143582324 at e70fc79 passed seven foundation cases, the real Compose journey and cleared first launch on both API26 and API36; exact installed package, source and runner hashes independently matched |
| Clean cross-host reproducibility | Same reviewed source and pinned toolchain, independent local/CI compilation roots: both native libraries and complete unsigned APK/AAB byte-identical; all136 debug APK payload entries and metadata identical with separate debug signing inputs |
| Host FTS benchmark | All 1,200 exact-result checks passed; raw samples and scope limits in `../benchmarks/results/host-2026-11-28.md`; independent numerical review tracked separately |
| Live providers, physical performance/battery, production signing/deployment | Not executed; blocking inputs and implementation gaps remain |

First remote CI failed on setup defects (Docker COPY of an absent directory, health-command quoting, missing SDK tool PATH). These were fixed. Run `46132232765` then passed the Rust/PostgreSQL/security job and real cloud-container build; Android dependency resolution failed with Maven Central HTTP429 responses before application compilation. The public mirror and strict checksum baseline resolved that stage. Run `46133492887` again passed Rust/PostgreSQL/security and the container build, then correctly rejected the runner's inherited NDK27 path although NDK28 had been installed. CI and release workflows now explicitly select the installed pinned NDK. Run `46133847042` passed all three build/host/container jobs. Its API36 runtime executed seven tests with one paging-fixture failure, while API26 stopped at log clearing before any tests. Corrections are described above; installed checks must pass on a later run before G1 approval. Local results do not erase failed remote runs.

Run `46136397143` passed all three build/host/container jobs and all seven installed foundation cases on both API26 and API36. Its separate Compose journey exceeded the600-second instrumentation deadline after the initial capture. The pinned Compose animated-scroll search could not progress with the test clock paused; the repaired helper uses bounded nonanimated item seeks and explicit frames. Action checks wait for enabled controls while real native IO completes. Screenshot collection now synchronizes actual drawing: the pinned PixelCopy helper captures app roots and supported dialog windows, while pre28 dialogs use a bounded actual-draw/full-display fallback. Capture metadata distinguishes these scopes. The independent review records exact packages, prior failures and the next required runtime result; this repair is not itself a passing journey.

Run `46139847878` subsequently passed the complete eight-test installed suite and independent first-launch check on API26. Its retained images and semantics show the final corrected memory and saved reminder after fresh Activity/ViewModel creation. API36 passed the seven foundation tests but timed out waiting for the editor after an Edit touch; its exact failing touch geometry was not captured. The next harness adds physical exposure checks and failure evidence without dismissing the prior success notice or bypassing touch input. Visual review also identified missing reminder text in the confirmation dialog; the narrow application repair shows that parsed title and tests it inside the dialog before Save. The earlier successful API26 result does not establish the revised application's acceptance or waive API36.

Run `46141179779` verifies the repaired title and Memory scroll clearance on API26. Its actual pre-touch records show the entire Edit button above the painted success notice during both corrections. API36 failed earlier at the WorkManager test's synthetic-future outbox setup: the real worker could acknowledge the newly eligible row before the fixture lowered its quota. The revised test keeps real-time delivery inside a three-hour quiet window, executes the explicit future occurrence outside that window, and verifies the exact held queue before/after zero-limit reconciliation. Real scheduling and all pause/resume/cancellation assertions remain enabled. This isolates fixture timing; it does not establish atomic settings changes during actual notification posting.

The earlier cross-host experiment found different Cargo-home paths in the native libraries despite matching source, Rust version and NDK. The native recipe now remaps those paths and pins the complete toolchain. CI46142576027 and its clean local counterpart produced identical native bytes and unsigned APKs, but their AABs differed in optional resource-source metadata. The supported AAPT2 `--exclude-sources` option removes that metadata at the actual linking producer; no finished archive is rewritten.

## Accepted G1 candidate — e70fc79

Canonical `e70fc79e1f9601578f6c17a4fa45c9700c3455a7` and CI46143582324 checkout `03be19d3b18e59643b2de1e0480db9e6da7eff48` have the same tree `ab48d5fbc148647186267913647b66ddcf611c16`. Both clean builds used the exact Microsoft JDK archive, Rust1.100.1 and NDK28.2.13676358 with distinct absolute workspace, Cargo, target and Gradle roots. The local build passed in6m56s, with145 tasks (142 executed), four JVM tests and zero lint errors. Dependency caches were reused; compiled project outputs were not.

| Compared product | SHA-256 shared by both clean builds |
| --- | --- |
| ARM64 native library | `7851d728d8338940422c62f8a533ab8dabc42714aae1f83f3be5b58ecfba37f6` |
| x86-64 native library | `8d99752e3cf986a20b851f6da2f9796b0c133552a89960f6cffb914757bcdf7c` |
| Complete unsigned release APK | `c771f1847c917c98d4ac002bcc0ba3b4641f5eec8fc3fff9c77be3654fae0635` |
| Complete unsigned AAB | `900b666a4f04e04e252fd764bc8ffe7b242c7dc778f624a9837178d6938081e7` |

All136 ordered debug APK payload entries and their ZIP metadata match; the valid debug signing certificates differ between hosts. The instrumentation APK also differs in its two generated SQLite fixture assets because host SQLite versions differ. The independent reviewer checked the canonical fixture schema, exact rows and integrity, and bound each installed test result to the actual CI APK hashes. No full test-APK reproducibility claim is made.

The CI debug APK SHA-256 is `0d0dbf37664364aac610063ee6703656984eafa376fd090d499865b871fbce8b`, and its test APK is `39999c4d1f83c4b1afb0492a9e44a6d9baab4d8f71a47fe104522160435cd48c`. API26 and API36 each passed seven foundation cases plus one real Compose journey, followed by a cleared first-launch check. Retained captures and semantics show companion creation, two memory corrections, reminder-title confirmation, saving and reopening state. Both complete physical Edit controls remain above the unchanged save notice. Activity recreation and fresh Activity/ViewModel creation are the tested lifecycle scope; phone process death, actual external provider calls and physical performance/battery remain unverified.

GPT-6.2 Sol independently accepted G1 for this exact development candidate. The [review](reviews/IMPLEMENTATION_REVIEW.md) retains the prior failures, fixes, package identities and acceptance limits. [Canonical CI](https://github.com/DecoyINDIA/Wingman/actions/runs/46143582324) contains all five passing jobs and their artifacts. G2–G11 remain separately gated.
