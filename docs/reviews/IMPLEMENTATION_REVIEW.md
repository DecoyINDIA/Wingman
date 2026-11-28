# Independent development foundation review

**G1 accepted on 2026-11-28 for the development foundation at `e70fc79e1f9601578f6c17a4fa45c9700c3455a7`. Production release remains blocked.** Independent reviewer GPT-6.2 Sol reviewed the implementation separately from the implementation agents. [The G0 plan review](G0_REVIEW.md) records approval before application code was written.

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

## Android development delivery candidate

[GitHub CI run `46143582324`](https://github.com/DecoyINDIA/Wingman/actions/runs/46143582324) completed all five jobs successfully. Its workflow merge `03be19d3b18e59643b2de1e0480db9e6da7eff48` and canonical commit `e70fc79e1f9601578f6c17a4fa45c9700c3455a7` share exact source tree `ab48d5fbc148647186267913647b66ddcf611c16`. The downloaded Android archive's SHA-256 matched GitHub's digest `edc1a0c2909a987cbd681cdd0389d635a5c83c9a78e4cea9e31557c1b0a528b3`.

| CI artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| Installable `app-debug.apk` | 24,268,518 | `0d0dbf37664364aac610063ee6703656984eafa376fd090d499865b871fbce8b` |
| `app-debug-androidTest.apk` | 1,133,820 | `39999c4d1f83c4b1afb0492a9e44a6d9baab4d8f71a47fe104522160435cd48c` |
| `app-release-unsigned.apk` | 13,781,060 | `c771f1847c917c98d4ac002bcc0ba3b4641f5eec8fc3fff9c77be3654fae0635` |
| `app-release.aab` (unsigned) | 9,642,958 | `900b666a4f04e04e252fd764bc8ffe7b242c7dc778f624a9837178d6938081e7` |

Independent package inspection verified the min API 26 and target API 36 manifests, native JNI payloads for both ABIs, expected app and test identities, 16 KiB APK ZIP and ELF alignment, and valid v2 signatures for the debug app and test APK. The shared CI Android Debug certificate SHA-256 is `9f5c108e237b6fed4e105c4d915186cb32574275959422cad0812546d29d7f13`. The test-only SQLite asset matched the canonical schema, integrity checks and the 75 exact fixture records. The application packages omit this synthetic fixture.

Two clean builds from the same source tree used the pinned tools and distinct local and CI checkout, Cargo and native output roots. Both native libraries, the entire unsigned APK and the entire unsigned AAB matched byte for byte. ARM64 was 5,902,408 bytes with SHA-256 `7851d728d8338940422c62f8a533ab8dabc42714aae1f83f3be5b58ecfba37f6`. x86-64 was 6,353,192 bytes with SHA-256 `8d99752e3cf986a20b851f6da2f9796b0c133552a89960f6cffb914757bcdf7c`. The native source digest was `d86d01869fb6de49d3775a8eac0caeb43628bf18ff6d8296706a1feb3738d637`. The build receipts match exact Microsoft JDK archive SHA-256 `db216ae5c3a06bbaa0753a3ee538398da41ff6b44037f71c27a20bc4521733b7` and Rust and NDK tool metadata. All 136 ordered debug ZIP entry payloads match. The full debug APKs differ with their independently generated debug signing inputs. The two host SQLite versions produce distinct database and marker bytes in the instrumentation fixture, whose schema and logical rows were independently validated.

Both emulator suites installed the exact same CI debug APK and CI test APK from the table. The raw files have seven named passing foundation cases and one passing Compose journey per emulator, with zero skips. The separate cleared first-launch check also passed on both. Independent review bound the archives to the exact APK and runner hashes and checked the actual PNGs and semantics.

| Android emulator | Foundation | Compose journey | Physical Edit clearance above unchanged notice | Runtime evidence |
| --- | --- | --- | --- | --- |
| API 26 | 7 passed in 0.317 s | 1 passed in 13.821 s | 4.73 px and 4.00 px | [Exact CI evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46143582324/artifacts/15263295709) |
| API 36 | 7 passed in 2.452 s | 1 passed in 19.168 s | 60.19 px and 60.00 px | [Exact CI evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46143582324/artifacts/15263475327) |

The journey created Finch, saved a memory and corrected it twice during the same visible save notice, reviewed the parsed reminder title in the actual confirmation dialog and saved the local reminder. The Scheduled reminder returned after Activity recreation. A fresh Activity and ViewModel loaded Finch, the corrected memory and the Scheduled reminder. The API 36 reopened Memory image clips the record text at the viewport edge. Its retained semantics contain the exact corrected text, and the passing test checks that value and the absence of the earlier versions. These are emulator correctness results and Activity-level lifecycle checks. Physical performance, battery and process-death recovery have separate acceptance work.

## Earlier reminder, Memory and reproducibility verification

[GitHub CI run `46141179779`](https://github.com/DecoyINDIA/Wingman/actions/runs/46141179779) built and installed the reminder-title and Memory touch-clearance candidate. Its workflow merge `15ce46c106e3282c677caef048d2c1c603acb74b` matches canonical head `2376f70f91262ecfbd8a88575927c3b52c408d0a` at source tree `1915379f4ef8efff9d05e9e8042a888b8391babc`. Host Rust, PostgreSQL, Android build and cloud-container checks passed. The downloaded Android archive matched GitHub's SHA-256 `bc43a5ca47eb7e40430ccb7efd628d5b21adda5b6da4a9245c5404b1b6f518de`.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `app-debug.apk` | 24,268,774 | `c9550f1753bf02492b16d6bf9651273767e940bb54726a0bae8ed1fa3e372842` |
| `app-debug-androidTest.apk` | 1,131,764 | `967741197e56ee72178c8412be5c704028042fc26d40bd9abc73b699041209cb` |
| `app-release-unsigned.apk` | 13,781,316 | `d4d873cc072f2aa7979f407a33ca85477ec17d12aa8f54a41c53a74fc0407166` |
| `app-release.aab` (unsigned) | 9,653,639 | `67c972b5cadf8bf0aa6568a600584c6dfcd1584efcb682e881b141bc029c9747` |

Independent checks verified SDK levels and package IDs, 16 KiB ZIP and ELF alignment, both development APK v2 signatures with shared Android Debug certificate SHA-256 `70f2558b986fff7d37714db8d1c1235643c0ca80963617f1732fcf2d2e3232b2`, and the canonical test-only pagination fixture. The two packaged native ABIs match their CI provenance and the preceding CI run. The changed application bytes include the updated Kotlin dex payload.

API 26 passed all seven foundation cases in 0.260 seconds, the Compose journey in 13.908 seconds and the standalone cleared first-launch check. The exact installed package and runner hashes matched the reviewed candidate. Both pre-tap records show the complete Edit target clear of the visible, unchanged save notice by 4.73 and 4.00 pixels. Independent screenshot inspection confirmed both cleared Edit and Delete controls, the parsed reminder title and actual Save control within the dialog, the corrected memory after reopening, and the reopened Scheduled reminder. The artifact retains eight journey captures plus standalone onboarding. [API 26 evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46141179779/artifacts/15261194133)

API 36 passed six of seven foundation cases and stopped at the WorkManager fixture's expected pending-notification assertion. The journey and standalone launch did not start. Logcat shows a real periodic reminder worker started immediately during the fixture, allowing it to acknowledge the synthetic future occurrence before the fixture lowered the limit. The reviewed test-only repair puts real-time checks inside an actual UTC quiet window and creates the future occurrence outside it. It still asserts actual WorkManager start, pause, resume and cancellation, exactly one durable held notice at limit zero and zero notices after acknowledgement. Both emulators passed the repaired test on the delivery candidate. [API 36 failure evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46141179779/artifacts/15261209091)

## Reproducible Android build evidence

Earlier independent binary inspection confirmed a G1 build defect. With the same source digest and declared Rust and NDK revisions, the local and CI engine libraries differed by 128 bytes for each ABI and had different SHA-256 hashes. The binaries embedded host-specific Cargo registry paths. The ARM64 output contained 294 such paths and x86-64 contained 298 on each host. Their extracted path multisets matched after replacing the Cargo home prefix. The corrected builder normalizes these paths with Rust compiler flags, verifies that host prefixes are absent in the library, and records effective recipes and exact tool provenance.

The first controlled remapped build at `4a0a255ef457534185aae4b564a114e8f13b4b59` matched both native libraries and the full unsigned APK. Its full AAB differed only in `base/resources.pb`. Actual Gradle intermediates showed the release resource link introduced host-enumerated virtual source identifiers that R8 and bundle packaging preserved. The final AAPT2 flag excludes the optional source metadata. A typed comparison of the delivered AAB's resource table against the prior one found zero retained source fields and exact equality of all remaining resource definitions. The final clean full AABs match byte for byte. [First controlled CI run and passing emulator matrix](https://github.com/DecoyINDIA/Wingman/actions/runs/46142576027) · [AAPT2 flag](https://developer.android.com/tools/aapt2)

The reproducibility verdict applies to the specified native and unsigned Android artifacts, source tree and pinned Linux build inputs. It uses exact bytes from independently located clean builds. The per-build debug signer is a separate input with its own verified identity. The installed runtime matrix above uses the exact remapped candidate. [Reproducible Builds definition](https://reproducible-builds.org/docs/definition/) · [Rust path remapping](https://doc.rust-lang.org/rustc/command-line-arguments.html#--remap-path-prefix-remap-source-paths-in-output)

## Previous Android reminder and memory observations

[GitHub CI run `46139847878`](https://github.com/DecoyINDIA/Wingman/actions/runs/46139847878) built canonical commit `ffbb0868e88ba450fe72a583152dab14fb0c20fa`. The workflow merge `43e021dc3dbd0d319d261274f6c4e4b1f8576f4d` has the same source tree `b6617d9be4adaa5f1a4bd51f825f190fb05f47b7`. All Android build, Rust and PostgreSQL, and cloud-container jobs passed. The downloaded Android archive matched the GitHub-provided SHA-256 `7ba82d5616b1a302d27fb983d03863d51a71d6896688288b3d0fcb5c9e7509f5`.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `app-debug.apk` | 24,268,774 | `2854b9808d36a8dcd007e3dc41de58baa1f716f6ab6b048857205cf14abb7fa3` |
| `app-debug-androidTest.apk` | 1,127,080 | `b4859e9e20e483af75df154d25e93ca3b0aca01605d25a1524797746a643e7de` |
| `app-release-unsigned.apk` | 13,781,316 | `60683a6a913d83e0212f9577232d807c7913a1ba18c68cd9b8278425ee44aa50` |
| `app-release.aab` (unsigned) | 9,652,271 | `ca8704ec353ed1037c7690d99754f92fff383ff874496dcdaf62f98cc7cad085` |

Independent checks verified min API 26, target API 36, package IDs, both development APK v2 signatures, 16 KiB ZIP and ELF alignment, native source and binary provenance, and the canonical schema plus 75 expected rows in the test-only pagination fixture. The Android Debug certificate SHA-256 is `73a962b49f02674043c26cc941e283a34b38dd04351b14598e71b65912a60823`. All application ZIP entry contents matched CI `46138669436`, including both native ABIs. Full debug APK hashes vary with CI signer. The unsigned release APK and AAB matched across these four CI builds. These results establish repeatable construction of the scoped development packages with verified provenance.

The API 26 emulator passed all seven foundation tests in 0.249 seconds, the real Compose journey in 13.799 seconds and a separate cleared first-launch check. Independent review matched the tested APK hashes, canonical runner hash and workflow commit, and verified the exact test cases. The eight journey screenshots, their semantics and standalone first-launch evidence show the Finch companion, two edits with the same success notice, the local reminder confirmation, and the corrected memory and scheduled reminder after Activity recreation and a fresh Activity and ViewModel. The captured reminder confirmation displays schedule and scope without the parsed reminder title. The follow-up adds that title and requires it to be visible in the dialog before saving. [API 26 evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46139847878/artifacts/15261885056)

The API 36 emulator passed all seven foundation tests. The separate Compose journey timed out at the 20-second editor-title assertion after a physical Edit tap and returned a failing result. Two prior dialog windows appear in logcat. The API 26 capture shows 12 pixels of overlap between the Edit button and the visible snackbar panel, with the tap center just above it. This supported investigating the physical tap and overlay geometry. The failed API 36 run preserved only onboarding and home captures, so it does not establish the precise cause. This checkpoint kept G1 open. [API 36 evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46139847878/artifacts/15261766192)

The reviewed follow-up uses the measured snackbar host height to give the Memory list additional bottom scroll clearance while the notice is visible. Only the Memory list uses that measurement. The journey requires the full edit control to clear the observed snackbar surface before tapping and preserves geometry and semantics for both physical taps. It still requires the unchanged success notice during both edits. Failed journey diagnostics have a ten-second collection deadline and retain the original failure. The follow-up also displays and tests the parsed reminder title inside a scrollable confirmation dialog. Another installed run must verify the corrected package.

## Previous navigation verification and repair

[GitHub CI run `46138669436`](https://github.com/DecoyINDIA/Wingman/actions/runs/46138669436) built an earlier candidate with the reviewed test harness corrections. Its synthetic merge `548e48ce634f4a470e12517b5e9f19da05d66e3d` and the canonical branch head `db5aa456b39b5cfbfff03d5f348bb8dc1afdf750` have identical source tree `6cabe34079e30ed2ab96ca0dea0d008300639bf8`. The downloaded Android archive matched the GitHub-provided SHA-256 `1cb662c98d5ed4dce5e5e2371ef3f41b055773a7fb2128e243b56c52a9d48df5`. The Android build, Rust and PostgreSQL checks, and cloud container job passed.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `app-debug.apk` | 24,268,774 | `6eb98a70096222b08e615a519ceb906fc2ded6512f30e075ad51b912849d7735` |
| `app-debug-androidTest.apk` | 1,126,804 | `3e0d4676e84e5d38dd7e046bb5d3f65d3c8c73190308604651452e71a2ce7f3f` |
| `app-release-unsigned.apk` | 13,781,316 | `60683a6a913d83e0212f9577232d807c7913a1ba18c68cd9b8278425ee44aa50` |
| `app-release.aab` (unsigned) | 9,652,271 | `ca8704ec353ed1037c7690d99754f92fff383ff874496dcdaf62f98cc7cad085` |

Independent checks verified SDK levels, package IDs, v2 debug signatures with shared certificate SHA-256 `db7215718335900563e376e2d2e2f3cec36f6099dcef0a4583911084cdbdb2f1`, 16 KiB APK ZIP alignment, native provenance and 16 KiB ELF alignment. The test-only fixture matched both hashes, all 75 expected rows and database integrity checks. Every application ZIP payload entry matched CI `46136397143`, including the native libraries. The full debug APK hashes and debug signing certificates differ between the runs. The unsigned release APK and AAB have identical hashes across these two CI runs and `46133847042`. Local builds have different native bytes. The repeatable build recipe and matched CI payloads establish the scoped development build evidence.

The installed runner now refuses a nonempty evidence directory before it checks or changes the emulator. An independently exercised rerun preserved the existing result byte-for-byte and failed before device actions.

Both Android emulators installed the exact new packages and again passed all seven named foundation tests in 0.281 seconds on API 26 and 3.723 seconds on API 36. The Compose test passed its onboarding and companion creation assertions, advanced past the earlier scroll stall and captured the actual onboarding and home windows on both API levels. Independent visual inspection confirmed the onboarding text and the created companion `Finch`; the old API 26 loading frame is gone. The journey then failed in both runs because its Memory tab selector looked for an icon content description that Material 3 clears from the merged tree. The captured semantics show the correctly labelled clickable tab and its unmerged, cleared icon description. Memory corrections, reminder confirmation, Activity reopen and standalone first-launch capture did not run in this attempt. [API 26 evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46138669436/artifacts/15261620724) · [API 36 evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46138669436/artifacts/15261675685)

## Previous CI foundation passes and journey repair

[GitHub CI run `46136397143`](https://github.com/DecoyINDIA/Wingman/actions/runs/46136397143) built the previous candidate. Its synthetic merge `49351f5ce84e51d92443afdbf2fc3533cff5b0cb` and the canonical branch head `df3609658ff136c84f945cc7e3eca41efa062aea` have identical source tree `1e8e2a94a0c4ccb15eb41014f3cc390643f5d194`. The downloaded Android archive matched the GitHub-provided SHA-256 `db284b676c74014ed4a41689ea3fa824dcf3f257072e929adc7cc7635826d42b`. The Android build, Rust and PostgreSQL checks, and cloud container job passed.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `app-debug.apk` | 24,268,774 | `23054d0880e9dddaabab6516289b673d488682e4a290a683b162dba736a353c4` |
| `app-debug-androidTest.apk` | 1,122,096 | `a4989e5d907a48082524d0ea27b32b3892324eb0a7ff4a0e6649431cd4232b7b` |
| `app-release-unsigned.apk` | 13,781,316 | `60683a6a913d83e0212f9577232d807c7913a1ba18c68cd9b8278425ee44aa50` |
| `app-release.aab` (unsigned) | 9,652,271 | `ca8704ec353ed1037c7690d99754f92fff383ff874496dcdaf62f98cc7cad085` |

Independent inspection verified the application and test package names, min API 26, target API 36, and the shared Android Debug v2 signer with certificate SHA-256 `a7938e70b1cf7cea42b8f632a32432a10d06480c148e5522d4287b8818359649`. Both application APKs passed 16 KiB ZIP alignment. Their native library entries and those of the AAB match the declared ARM64 and x86-64 architectures and 16 KiB ELF alignment. The packaged Wingman native library hashes match the CI provenance manifest for source digest `c2c325b977dc0d29c2d1d4514a538a776ea1f2cf2d204022c18015993325eb2f`. The pagination fixture and its validated hashes occur only in the test APK.

The unsigned release APK and AAB have identical hashes in this CI build and CI `46133847042`. Local and CI builds used the same native source digest and produced different native bytes and debug signing certificates. The evidence supports repeating the scoped build recipe with provenance checks.

The API 26 and API 36 emulators independently installed the exact debug and test APKs listed above. Both ran and passed all **seven foundation tests**, covering companion and memory persistence, Keystore round trip, equal-timestamp pagination, malformed-input checks, notification outbox replay, WorkManager shutdown after the final reminder, and boundary measurement. The tests ran in 0.616 seconds on API 26 and 3.635 seconds on API 36. The separate Compose journey timed out after 600 seconds on both emulators. Each kept its initial onboarding semantics. The API 36 screenshot shows onboarding and the API 26 screenshot still shows the loading frame, which makes that capture incomplete. The journey verdict and final standalone launch capture remain open. [API 26 evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46136397143/artifacts/15260417596) · [API 36 evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46136397143/artifacts/15260019102)

The test pinned Compose 1.9.4 and paused its clock for the repeated-save regression. Independent source inspection confirmed that `performScrollToNode` internally polls and starts scroll animations that need clock frames, preventing an outer 20-second polling condition from regaining control. The repaired helper advances frames and uses one nonanimated semantic index seek per iteration. It retains a 20-second and 128-seek limit, checks actual visibility and waits for enabled controls before interacting. The capture helper now uses rendered app-window pixels and, starting at API 28, the dialog's own rendered pixels. On earlier APIs it waits for the actual dialog to draw, takes a full-display screenshot and labels its scope. The harness preserves partial output on timeout and still rejects it. All user-journey assertions remain in place. This repair requires another packaged runtime run.

The repaired local build passed strict, offline lint and test packaging in 1 minute 18 seconds. The 1,135,812-byte test APK has SHA-256 `fa122fe941808ede9444827c57370d580a78b1c7accb56dddfea3b56863e1252`. The test compile configuration exposes the same Espresso 3.5.0 already used by its runtime. The debug application package and production dependency graph are unchanged. Android lint reported zero errors and five warnings, including a newer version notice for the explicitly declared test dependency.

## Earlier Android build and runtime evidence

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

The test-only follow-up is canonical commit `89752dc134f35004cfb9233befb2f4e8e1cc1688`, tree `efec118682d44b807b1ee0140d83a59df878b9a6`. The local 1,131,105-byte test APK has SHA-256 `5bbc35a6cafd8a691120c78efbdda10dcd67996e106cad69b1a06cada2865aa8`. Its packaged fixture matches the canonical schema and recorded database hash, and the fixture is absent from the application APK. The application bytes remain the `d6c927e0…` debug APK verified above. The runner now requires the seven foundation cases and a separate real Compose journey on fresh emulator app data, records both APK hashes, and rejects ignored or assumption-skipped tests. [Compose journey](../../apps/android/app/src/androidTest/java/io/wingman/app/ui/CompanionJourneyTest.kt)

The first CI follow-up passed Rust and container checks. Its Android job stopped before runtime because two Android test lint tasks lacked dependencies on the fixture generator. This build failure is separate from the earlier installed pagination failure. The corrected Gradle task wiring is canonical commit `df3609658ff136c84f945cc7e3eca41efa062aea`, tree `1e8e2a94a0c4ccb15eb41014f3cc390643f5d194`. The local strict `lintDebug` and `assembleDebugAndroidTest` graph passed, including both formerly failing lint tasks and the fixture producer. [Failed CI follow-up](https://github.com/DecoyINDIA/Wingman/actions/runs/46135491251) · [Corrected CI candidate](https://github.com/DecoyINDIA/Wingman/actions/runs/46136397143)

Local API 36 software emulation installed the exact `d6c927e0…` application and `5bbc35a6…` test APKs. Android stopped the instrumentation process during startup before any test began. The same guest recorded system-wide ANRs. The local attempt establishes package installation and an unsuccessful runtime attempt. The subsequent hardware-accelerated run passed the foundation tests and timed out in the separate journey, as recorded above.

## Host benchmark evidence review

Independently matched the recorded raw JSONL, source manifest, executable and script hashes. Recomputed results and nearest-rank percentiles from all **1,200 query samples**. Exact-token retrieval p95 measured 0.1520 ms at 1,000 rows, 0.1331 ms at 10,000 rows, 0.2278 ms at 50,000 rows and 0.1952 ms at 100,000 rows in one shared Linux host session. The two largest query sets address fixture indices up to 14,056. Device workloads, cold-cache behavior, memory use, rendering, and battery remain gated. [Host benchmark report](../../benchmarks/results/host-2026-11-28.md) · [Raw measurements](../../benchmarks/results/host-2026-11-28.jsonl)

## Remaining evidence

G1 covers the native Android and Rust foundation, byte-reproducible native and unsigned package construction, bridge and local store correctness, and the installed API 26 and API 36 matrix. G2–G11 retain their separate acceptance requirements. G2 requires a second implemented eligible generation route, the remaining gateway capabilities, two authorized live provider connections and verified free-account behavior. G6 requires deployed, credential-scoped workflows and an Android phone-off/reconnect demonstration with result sync. G8 requires authorization at real tool execution and external effect reconciliation. G10 requires representative Android performance, battery and upgrade/restore measurements. G11 remains blocked pending those gates, official owner signing and publisher inputs, complete feature acceptance and independent production security review of the exact candidate. [Release checklist](../RELEASE.md) · [All release scenarios](../ROADMAP.md)
