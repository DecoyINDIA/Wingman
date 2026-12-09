# Execution ledger

## 2026-11-28 — baseline

- Canonical `main`: `5163ccb67e80f1e84d04f57663bdb094e063f65b`; repository contained only a 26-line README, no implementation, branches or open PRs beyond main.
- Working branch: `feat/production-foundation`. Owner authorizes implementation and canonical repository delivery under WINGMAN-MASTER-001.
- Repository clone/access succeeded. Initial environment JDK21, no Rust/Gradle/Android SDK on PATH; toolchains are being provisioned from official sources.
- Research: official Dot documentation located, independently being catalogued. No hands-on Dot inspection and no knowledge of its private architecture claimed.
- G0 draft: product, architecture, memory/security/performance/cost/dependency/risk/roadmap documentation. Independent reviewer uses GPT-6.2 Sol, separate from implementation.
- Implementation has not begun pending G0 review. Later entries must record exact commands and outcomes.

## G0 acceptance

- Independent reviewer: GPT-6.2 Sol, separate agent. `docs/reviews/G0_REVIEW.md` records examined documents, blocking findings, fixes and evidence scope.
- Resolved provider eligibility (Gemini consumer route on terms hold; OpenAI backend guidance), shared-account budget authority and full-release scope beyond the23 minimum scenarios.
- G0 approved for implementation. G1–G11 are not thereby approved.
- Provisioned Rust1.100.1 plus Android targets; Android SDK36/build-tools36.0.0/NDK28.2.13676358; checksum-verified Gradle8.13; JDK21. Software emulator is correctness-only, not device performance evidence.

## Blocker register

| ID | Blocker | Affected gate | Handling |
|---|---|---|---|
| B01 | No user-approved provider credentials in task | G2 live proof | implement real adapters/contracts; never fabricate live success |
| B02 | No official Android signing identity / Play account | G11 | unsigned/development builds only; protected signing recipe |
| B03 | No provisioned cloud/FCM/OAuth credentials | G6/G8 | local integration tests and self-host configuration; no uptime claim |
| B04 | No representative physical Android devices | G10 | emulator/host evidence separately; targets remain unverified |
| B05 | Distribution license, publisher/privacy policy contact unresolved | G11 | preserve owner choice; no invented legal license |


## First implemented canonical checkpoint

- Canonical source checkpoint `eb1314c01c4c581ce2ddadebb774f80af71d4d10`, tree `83972a5e0ce1c7bd564719253e2335152811b02a`, on `feat/production-foundation`; draft PR1. Follow-up CI/release checkpoint `c3144e4f67972122a0ad3f93832453c4fd0930b9`, tree `6dc11340a4372120d405c4b34eebc55ac6389f3b`. Main has not been represented as a production product.
- Implemented four substantive Rust boundaries, native Compose Android, deterministic local reminders and a single-user PostgreSQL reminder API/worker. Exact scope/gaps are in KNOWN_LIMITATIONS; no semantic-memory, integration, live-provider or phone-sync completion is claimed.
- Independent GPT-6.2 Sol verification reproduced 56 host tests, 12 PostgreSQL fixtures plus real API/worker downtime/restart smoke, two real JVM/JNI processes, and 100 concurrent SQLite initialization repetitions. Formatting/all-target clippy passed. Report: `reviews/IMPLEMENTATION_REVIEW.md`.
- First dependency audit correctly failed for vulnerable bundled SQLite and unmaintained chrono/chrono-tz. Replaced with rusqlite0.43/libsqlite3-sys0.40 and Jiff1.0.3 with bundled IANA data; no advisory was suppressed. DST regression tests passed. Fresh RustSec audit:0 findings/0 warnings, DB1,571 advisories, commit `3eebb903ba6c43f60c57dc0e15fa61eef06231d1`.
- Native Android build produced both real libraries; independent ABI/hash/JNI/16 KB ELF validation passed. Kotlin/JVM tests4/4 and debug lint passed. Initial debug APK, unsigned optimized APK, unsigned AAB and test APK were generated; final hashes/runtime evidence remain tracked in the review after the alert-once/idle scheduling fixes and strict dependency pass.
- Android exact-runtime OSV scan examined108 Maven components and reported0 published advisories; the timestamp/input hash/results are saved by the Android verification workflow. Cargo inventory includes246 components and453 collected license/notice files, with10 explicit license review items. These scans are not production security or legal approval.
- Independent review found release trust-boundary/tag race/public approval disclosure risks. Fixed with trusted workflow-source validation before candidate execution, separate read-only signing and write-capable publication jobs, explicit atomic tag creation/rechecks, and public-field whitelisting. Production workflow remains unexecuted and blocked.
- First remote CI failed at Docker COPY, PostgreSQL health-command quoting and SDK PATH. Source fixes committed; run `46132232765` passed Rust/PostgreSQL/security and the real cloud-container build. Android dependency resolution failed on Maven Central HTTP429 responses before app compilation; dependent emulator jobs were skipped. The next candidate enables the documented public Google Maven Central mirror, Gradle caching and strict dependency verification.

## Final native source checkpoint before installed-app verification

- Independent regression reproduced the notification delivery-day cap bug: old pending reminders could exceed a newly lowered daily limit. Fixed selection to count actual posted outcomes in the current local day and bound pending results to the remaining allowance. The seven independent core cases now pass; total locked host suite57. Stable notification IDs and `setOnlyAlertOnce` reduce repeated presentation; OS notification posting and database acknowledgement are still separate operations, so arbitrary exactly-once external effects are not claimed.
- Frozen native source digest `c2c325b977dc0d29c2d1d4514a538a776ea1f2cf2d204022c18015993325eb2f`; ARM64 library5,902,536 bytes, x86-64 library6,353,320 bytes. Independent final APK/native hash, ABI, JNI export, debug signer and 16 KB alignment checks passed.
- Strict final Gradle build passed all package, JVM test, lint and inventory tasks. Verification records506 components/995 SHA-256 entries; three rejected missing descriptors were individually matched to canonical Maven Central before inclusion. Runtime OSV results cover108 shipped components,0 published advisories; build/test dependencies are a separate scope.
- Host indexed-memory microbenchmark completed all1,200 correctness assertions across1k/10k/50k/100k datasets. Raw samples, hardware/compiler/lock/source provenance and limitations are committed under `benchmarks/results`. This is a warm host exact-token FTS baseline, not the representative physical-device retrieval gate.
- Actual emulator installation, test execution and first-use visual inspection remain pending at this checkpoint. Production signing, live provider tests, physical performance/battery and deployed phone/cloud synchronization remain unverified.
- Canonical source checkpoint `7067890c62747ac286dba1aca17966d27d8cc377` contains the frozen native change and benchmark; `2e9c60972e0b68822fa55df6dc8921efa7b7a387` fixes the first-launch readiness marker to use the visible headline. Run `46133492887` passed Rust/PostgreSQL/security and the real container build. The mirror resolved the dependency-download stage, then native verification correctly refused the GitHub runner's inherited NDK27 path. CI/release now explicitly export the installed NDK28.2 path; this is a setup correction, not an application pass.

## Outstanding next verification

- Canonical CI `46133847042` at `64f195edd640846afa271eed0426f0d76a87f78d` passed the Rust/PostgreSQL/security, Android build/JVM/lint/strict dependency/native checks, and cloud-container jobs. API36 then executed seven packaged tests: six passed and the first paging read failed with a safe storage error. The fixture had opened the live Rust-owned file with Android's separate SQLite implementation. It is being replaced with a complete closed database generated from the actual migration, preserving and strengthening all paging assertions. Independent host JNI reads of that fixture returned50+25 exact rows and then0. Android success remains pending.
- API26 in that run installed packages but stopped because diagnostic `adb logcat -c` returned1; it did not execute the app tests. The helper now records cleanup refusals/timeouts and still requires all actual tests. A new isolated Compose journey exercises real onboarding, repeated memory edits, reminder confirmation and Activity recreation; its expected total is eight tests across two independent invocations. No passing result is claimed from compilation.

## Installed-app verification repairs

- Canonical `89752dc134f35004cfb9233befb2f4e8e1cc1688`, CI `46135491251`, passed Rust and container jobs but the clean combined Android build failed: `lintAnalyzeDebugAndroidTest` and `generateDebugAndroidTestLintModel` consumed generated fixtures without a declared task dependency. The fix adds both consumers to the fixture dependency, retaining lint and all runtime assertions. Strict local `:app:lintDebug :app:assembleDebugAndroidTest` passed in1m31s and the test APK remained byte-identical. Independent review confirmed the failed tasks executed successfully.
- The repair is canonical `df3609658ff136c84f945cc7e3eca41efa062aea`, tree `1e8e2a94a0c4ccb15eb41014f3cc390643f5d194`. CI `46136397143` is the next installed-runtime candidate. Production Kotlin/Rust application logic remains at the previously frozen source; this repair changes build ordering only.
- The local API36 software-only emulator installed both exact packages on its second attempt but Android killed instrumentation during process startup; zero test cases started or passed. Concurrent Launcher/Phone/Media ANRs were captured. The failed attempt and package hashes remain in the generated evidence; the disposable guest was stopped. This environment diagnosis does not replace the required hardware-accelerated CI runtime checks.
- Documentation audit corrected release tag ordering and separated missing second-provider/cloud engineering from missing owner credentials. Neither another key nor a server deployment alone completes G2 or G6.
- CI `46136397143` passed all build/host/container jobs. Its API26 and API36 installations each passed all seven foundation tests, including the repaired pagination fixture, Keystore and WorkManager checks. The separate UI journey then exceeded600seconds on both versions after retaining only the initial capture. Independent inspection of the pinned Compose1.9.4 test/foundation sources identified an unbounded animated-scroll helper waiting on the test's paused clock. The replacement uses bounded, nonanimated one-item seeks and explicit frames, retaining all original behavior assertions. The runner now preserves timeout output and prevents failed diagnostic collection from replacing the actual test failure.
- The first API36 screenshot visibly shows native onboarding. The API26 capture retained an earlier loading frame even though the semantics tree had updated. Screenshot draw synchronization is being corrected; a semantics match alone is not accepted as visual evidence. Full UI journey and first-launch checks remain open.
- CI `46138669436` at canonical `db5aa456b39b5cfbfff03d5f348bb8dc1afdf750` again passed the build, host and container jobs and all seven installed foundation tests on each Android version. The bounded scroll and synchronized capture repairs reached companion creation; actual screenshots on both versions show Finch's home screen. The UI journey then failed promptly because its navigation matcher sought an icon description removed from Material's merged semantics. The retained tree exposes the visible tab label, `Role.Tab` and click action. The next test-only repair matches that real user-facing tab and requires selection after navigation and Activity recreation. Production application bytes are unchanged; no later journey assertions are credited before execution.
- CI `46139847878` at canonical `ffbb0868e88ba450fe72a583152dab14fb0c20fa` passed all build/host/container jobs. API26 passed all seven foundation cases, the complete real UI journey and the separate cleared-data first launch; the eight retained journey screenshots show both memory corrections and the saved reminder after a new Activity/ViewModel. API36 passed the seven foundation cases but timed out waiting for the memory editor after its physical Edit tap. This difference is under investigation; the successful API26 result does not waive API36. Visual review also found that the reminder confirmation omitted the parsed reminder title. A narrow application fix adds that title to a scrollable confirmation body, with a dialog-scoped assertion before Save. No complete G1 or broader device/performance approval is claimed at this checkpoint.
- The retained API26 tree showed the last Edit button overlapping the painted success notice by12pixels at the list's maximum scroll offset. The repaired Memory list adds the measured SnackbarHost height to its bottom scroll padding. The regression checks the whole edit control is exposed, records its actual geometry, reasserts the unchanged notice and uses a physical touch; failed journeys retain bounded diagnostic evidence without replacing the original error. Independent source review approved this repair and the reminder-title confirmation. Strict full local packaging/lint passed in3m10s with Android source digest `f01b2b156241f9ebc7ba6ad581ed7b367b12ed4dc09d677b6b5e331b4af7a75d`; revised installed checks are still required. Rust/native sources remain unchanged.
- Updated second-provider research distinguishes current direct-consumer eligibility and free-account allowances from zero model pricing. `research/SECOND_PROVIDER_ASSESSMENT.md` identifies Cloudflare Workers AI as a candidate with an unresolved account-bound no-charge condition, not an enabled provider. The independent review approved the research scope only; no account, billing setting, credential or generation route changed.

- CI `46141179779` at canonical `2376f70f91262ecfbd8a88575927c3b52c408d0a` passed Rust/PostgreSQL, container and Android package checks. API26 passed seven foundation cases, the complete Compose journey and cleared first launch. Independent visual and geometry review confirmed the parsed reminder title and both physical Edit controls fully clear of the unchanged snackbar. API36 passed six foundation cases but failed the WorkManager fixture's pending-outbox assertion before the UI journey began. Its real background worker could acknowledge the synthetic future reminder between the test's creation and quota change. The revised fixture uses real UTC quiet hours around the actual clock and an eligible occurrence three hours ahead, verifies exactly one durable held notice, and retains real scheduling/pause/resume/zero-limit/cancellation checks. No production worker behavior was weakened; a new installed run remains required.
- Cross-host comparison found a concrete build reproducibility defect: local and CI Rust libraries retained different Cargo-home source paths and differed by 128 bytes for each ABI. Identical hashes in repeated CI environments did not satisfy the G1 cross-environment requirement. Independent review requires exact native and unsigned release APK/AAB hashes across clean builds with the same pinned toolchain and varied absolute roots, plus installed checks on the repaired packages. The reviewed repair normalizes source paths, records effective flags, pins the exact JDK archive and creates fresh output directories. Sixteen Python release/inventory/recipe contracts and shell syntax checks pass. No reproducibility pass is claimed before the clean build experiment.

## G1 acceptance — reproducible native development foundation

- CI46142576027 at canonical4a0a255 passed all five jobs, including seven foundation cases, the complete real Compose journey and cleared first launch on both API26 and API36. The quiet-window fixture repair retained actual WorkManager behavior and removed the synthetic-future delivery race. Independent runtime and visual checks matched source, packages and runner, confirmed fully exposed memory controls and the parsed reminder title, and kept process-death/live-provider/physical-device claims open.
- Its clean local/CI comparison proved native and unsigned APK identity, but the complete AAB still differed by three compressed bytes in optional protobuf resource-source metadata. Independent inspection traced the actual AGP8.13.2 linking/R8 path. The supported AAPT2 `--exclude-sources` flag removes only that source metadata at its producer. Typed resource definitions were compared before and after; no archive rewriting or reproducibility waiver was used.
- Final canonical source `e70fc79e1f9601578f6c17a4fa45c9700c3455a7`, tree `ab48d5fbc148647186267913647b66ddcf611c16`, is identical to CI46143582324 checkout `03be19d3b18e59643b2de1e0480db9e6da7eff48`. The fresh local build used an observed-empty native target and Gradle clean/no build cache, exact checksum-pinned JDK, strict offline dependencies and different absolute roots from CI. It passed in6m56s with four JVM tests and zero lint errors.
- Independent whole-byte comparison passed for both native ABIs, the13,781,060-byte unsigned release APK and9,642,958-byte unsigned AAB. All136 debug APK ZIP payloads and entry metadata match; debug signing inputs are separately verified. Exact hashes, source/compiler recipe and raw comparison receipts are recorded in TESTING and the independent report.
- CI46143582324 passed Rust/PostgreSQL/audits, the actual container build, Android packaging/lint/JVM/native checks and both installed-runtime jobs. API26 passed7+1 tests in0.317s/13.821s; API36 passed7+1 in2.452s/19.168s. Both completed the separate first-launch check. These are test execution durations, not startup or interaction performance benchmarks.
- GPT-6.2 Sol independently accepted G1 on2026-11-28 after examining the actual source, both clean builds, full unsigned artifacts, exact installed package/runner/source identities, raw tests, screenshots and semantics. The host FTS evidence was also independently checked within its narrow warm-host/exact-token scope. G0/G1 acceptance does not approve G2–G11.
- Documentation reconciliation removes outdated pending-runtime statements and two old design sentences that could misread user-provided free-account settings as billing authority. The implemented policy is unchanged: unknown/paid generation remains blocked, and a future allowance-based route requires a documented no-debit guarantee or a separately authorized implemented paid budget.

## Next gate and remaining blockers

G2 remains blocked by a second eligible consumer generation route and its account/spending design, unfinished gateway capabilities and actual authorized live-provider evidence. No provider credentials were supplied. The second-provider assessment records the unresolved account guarantee; adding another key alone does not complete the route. G3–G9 still need their documented implementation and acceptance work. G10 requires representative physical-device performance/battery/upgrade evidence; G11 additionally requires official signing, publisher/license/privacy inputs, complete feature acceptance and independent production security review. No official tag, signed production release or deployment was created.

## Android design reconstruction candidate

- The candidate is isolated on `feat/flagship-design` from canonical main `f42c12c`. The [design ledger](reviews/FLAGSHIP_DESIGN.md) records Mobbin screen and flow references, palette decisions, implementation scope and verification evidence.
- Windows JDK 21 and Android SDK 36 compiled the app and instrumentation sources and passed all four JVM tests using `:app:compileDebugKotlin :app:compileDebugAndroidTestKotlin :app:testDebugUnitTest -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe`. The SDK override was local only because the repository pins the Linux AAPT2 artifact. This was not a native package build.
- Independent GPT-6.2 Astra source review identified a false-positive history assertion, potential mid-transition screenshot captures, and an incorrect chat-ready state with Cloud AI disabled. The updated journey asserts it remains on Chat after dismissing History and after returning from Settings. It settles the animation clock before captures. The composer gates Send using the saved connection and Cloud AI permission.

## 2026-11-29 — shaded brand application

- Implemented the supplied shaded kit in Android: themed launcher layers, monochrome themed icon, notification glyph, theme-aware in-app marks, Cloud Grey/Jet Black canvases and Poppins typography. The old tracked wing vectors and Compose drawing were removed. Earlier untracked brand directories and scripts were left intact as user workspace files; no claim is made that those files were removed.
- Poppins Regular, Medium and SemiBold were retrieved from `google/fonts` `ofl/poppins` on 2026-11-29; upstream Poppins directory commit `8b0a1d0f5983c89bc2b93f1b5fb55f9e252744b5`. The SIL Open Font License is retained in `docs/licenses/upstream/google--poppins/OFL.txt` and in app assets. Release notice coverage remains subject to the existing release review.
- Windows, Microsoft JDK 21.0.11, Android SDK 36: `gradlew.bat :app:compileDebugKotlin :app:testDebugUnitTest :app:lintDebug -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe`. Final result recorded below. A combined attempt including `:app:assembleDebug` failed at `:app:verifyNative` because no verified native build was present; native packaging was not bypassed. No emulator/device was attached, so installed visual and runtime verification remain outstanding. Rust code was unchanged; Rust checks were not run for this asset/UI-only change. This is not release approval.
- Final command above passed: Kotlin compilation, four JVM unit tests and debug lint (45 seconds). `git diff --check` passed. These are source-level checks, not installed-app or independent approval evidence.
- Independent agent source review checked asset replacement and theme selection; it did not run tests or approve installed behavior. It noted remaining derived Material primary colors and transparent artwork padding. The primary variants remain for contrast against each theme canvas; the exact Electric Violet is used for branded actions, while launcher-mask and small-mark appearance require device inspection.

## 2026-11-29 — brand cleanup and installed verification

- Removed the obsolete `Wingman-Brand-Assets` and `Wingman-Brand-Rebuilt` directories and their untracked generators and tests from the active checkout. A source scan found no old Compose feather drawing, `ic_wing` reference, or obsolete kit reference in Android main sources. Historical artifacts in the separate design worktree are outside this cleanup.
- Windows, Microsoft JDK 21.0.11 and Android SDK 36. Downloaded the development artifact from canonical CI run `46223480567` at `faaf32efcb7b0a4d2651ae143bb5c36d2553c01a`. Extracted its real ARM64 and x86-64 Rust libraries and provenance. The unchanged `python scripts/verify-android-native.py` passed inside Linux Docker (`python:3.12-slim`) with Google NDK r28c `llvm-nm`, LF checkout bytes and source digest `d86d01869fb6de49d3775a8eac0caeb43628bf18ff6d8296706a1feb3738d637`. Windows checkout line endings were restored afterwards. Native inputs had no Git diff. The Rust libraries were reused from CI, with no local Rust rebuild.
- `gradlew.bat :app:assembleDebug :app:assembleDebugAndroidTest :app:testDebugUnitTest :app:lintDebug -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe -x :app:verifyNative` passed in 29 seconds following the separate Linux verifier. APK signature verification passed. APK SHA-256 `c21988677406815918dc5558de3088fe18f49c6b67d95ef78d6986a179381fcc`. AAPT2 resource dump showed the new adaptive and monochrome resources, five notification densities, both in-app mark sets and three Poppins fonts.
- API 34 x86-64 emulator `sh_test` using WHPX. `python scripts/test-installed-android.py --artifact-dir apps/android/app/build/outputs/apk --output artifacts/brand-api34/light --serial emulator-5554` and the same command with `artifacts/brand-api34/dark` each passed seven foundation tests, the full 13-capture Compose journey and a separate cleared first launch. Visual review confirmed the toolbar and home panel artwork, theme canvases and typography. Pixel Launcher retained its prior icon on the initial mode toggle. After `adb -s emulator-5554 install -r` refreshed the package in each mode, screenshots showed the distinct light and dark adaptive icons. The independent reviewer reproduced the Linux digest, checked the packaged artwork and provenance, and reviewed both installed home captures.
- Rebuilt instrumentation and lint with `:app:assembleDebugAndroidTest :app:lintDebug` and the same Gradle flags. Installed that test APK and ran `adb -s emulator-5554 shell am instrument -w -r -e class io.wingman.app.core.ReminderBrandTest io.wingman.app.dev.test/androidx.test.runner.AndroidJUnitRunner`. The test passed and confirmed that an Android-posted reminder uses the new glyph. Receipts and screenshots are under `artifacts/brand-api34/`. Themed monochrome rendering and other launcher/OS combinations were outside the emulator check.

## 2026-11-29 — light Home logo surround

- Removed the decorative rings behind the Home logo in light mode. Independent source review confirmed the condition is scoped to the decorative canvas. Windows JDK 21 and SDK 36 passed `gradlew.bat :app:assembleDebug :app:testDebugUnitTest :app:lintDebug -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe -x :app:verifyNative` in 50 seconds with four unit tests. Both packaged Rust library hashes match the previously verified provenance. APK SHA-256 `acb31235d21a5bd7f077b14b929fe681b9c00d1814748b7e443199cdf92bb923`.
- Installed the APK on the API 34 emulator and ran `adb -s emulator-5554 shell am instrument -w -r -e class io.wingman.app.ui.CompanionJourneyTest io.wingman.app.dev.test/androidx.test.runner.AndroidJUnitRunner`. The light-mode journey passed in 43.44 seconds. Its Home screenshot `artifacts/brand-api34/light-logo-highlight-removed.png` was inspected and compared with the previous capture. The sampled ring area now has one background color.

## 2026-12-07 — I1 evidence re-baseline and planning checks

- Scope: docs and checks only, from `docs/MASTER_PLAN.md` (Planned owner draft, commit `cfb5343`). No Rust, Kotlin, Gradle, migration or runtime behaviour change. Built with the `.claude/workflows/wingman-increment.js` workflow: Opus spec and review, Sonnet builders in isolated worktrees plus spec-only adversarial testers, Haiku ledger draft, then Opus fact-check and integration. The review is same-family (Opus) and is not the B06 independent review.
- `releases/gates.json`: added `post_g1_delta`. `source_commit` stays `e70fc79`; G1 acceptance covers that commit only. Post-G1 main commits and runs, confirmed read-only with `gh run view`: `faaf32e` → `46223480567` success; `da7fe6b` → `46226037294` success; `be40ede` → `46660281884` failure (jobs `rust` and `android-runtime (36)`; the `rust` failure is consistent with the yanked sha2 0.11.2 that `6194f3c` replaced, not confirmed); `6194f3c` → `46797465273` success. Delta review pending, blocked by B06; no review file created.
- `docs/SCENARIOS.md`: S01–S23 and DP01–DP33 mapped to MASTER_PLAN milestones. Only DP24 and DP25 (P2) are deferred, each with a reason; no P0/P1 row is deferred. No row is advanced beyond Planned or its existing status.
- `releases/evidence_map.json` and `scripts/evidence_map.py`: claims bound to digests of covered files; a change without new evidence makes the entry stale. `rust-workspace-tests` (crates, services, tests/independent, manifests, toolchain pin) and `android-app-ci` are `Tested`, citing run `46797465273` at `6194f3c`; covered files were confirmed unchanged since `6194f3c` with `git diff --quiet`. `g1-foundation` stays `Planned`. Review blocker B1 (services/api missing from Rust coverage) was fixed, `tests/independent/**` added, and a test now checks every workspace member and out-of-tree test path is covered.
- New stdlib tests under `tests/release`: `test_post_g1_delta.py`, `test_planning_tables.py`, `test_evidence_map.py`. Adversarial spec-only suites (not committed): W1 15/17 (both failures were spec errors, resolved in favour of verified run data), W2 31/31, W3 47/50 (digest framing, claim wording, stricter verified rule; accepted or fixed).
- Local runs (Windows 11 10.0.26300, Python 3.14.5, Git Bash, `core.autocrlf=true`; not CI evidence): `python -m unittest discover -s tests/release -p "test_*.py"` ran 54 tests with 2 failures, both pre-existing Windows failures reproduced on `cfb5343`; `python scripts/evidence_map.py --check --strict` 3 entries, 0 stale; `python scripts/check-source.py` passed. Rust at `6194f3c` (toolchain 1.100.1, x86_64-pc-windows-gnu): `cargo fmt --all -- --check` clean; `cargo test --locked --workspace --lib --bins --tests` 57 passed, 0 failed, 12 ignored (PostgreSQL); `cargo clippy --locked --workspace --all-targets -- -D warnings` failed on Windows only (see KNOWN_LIMITATIONS). Not run: PostgreSQL ignored contracts, cargo-audit, Android and installed-runtime jobs.
- Not yet established: a CI run for the integrated I1 commit. I1 items stay `Implemented` until that run exists; nothing is `Independently verified`.


## 2026-12-07 — I1 follow-up: dependency advisories

- Remote CI run `47827185309` on `19a8b82` failed only the `rust` job's "Dependency advisories" step (`android`, both `android-runtime` jobs and `cloud-container` passed). `cargo audit` reported `serde_json` 1.0.154 with RUSTSEC-2026-0649 and RUSTSEC-2026-0650 (published 2026-12-06, patched in 1.0.157) and `pin-project-lite` 0.2.18 as yanked. These are new upstream findings unrelated to the I1 files.
- Fix, with no advisory suppressed: `cargo update -p serde_json -p pin-project-lite` moved them to 1.0.157 and 0.2.19 and changed nothing else in `Cargo.lock`. `docs/DEPENDENCIES.md` updated. Local run (Windows 11, toolchain 1.100.1; not CI evidence): `cargo test --locked --workspace --lib --bins --tests` 57 passed, 0 failed, 12 ignored; `cargo audit --deny warnings` reported no vulnerabilities or warnings against 1,626 advisories.
- Because `Cargo.lock` is covered, the `rust-workspace-tests` evidence-map entry was demoted from `Tested` to `Planned` (run `46797465273` no longer covers the current files). It can return to `Tested` only by citing a green CI run of the new commit.
- Remote CI run `47829852947` on `0e774913b59ade15c7b441b02e133db5fc679dac` concluded `success` for all five jobs (`rust`, `android`, `android-runtime (26)`, `android-runtime (36)`, `cloud-container`). `android-runtime (36)` first failed at the harness's final `adb shell pm clear` (exit 1) after the journey ran, with no Android source change, and passed on a rerun of the failed job alone; it is treated as an emulator flake, not fixed. `rust-workspace-tests` returned to `Tested`, citing that run, after `git diff --quiet` confirmed the covered files are unchanged since `0e77491`.

## 2026-12-08 — Quiet Intelligence redesign (Android UI)

- **Implemented** on branch `SJ/recursing-engelbart-a253ed`:
  - a full Compose UI and brand redesign. The design system is in [design/DESIGN.md](design/DESIGN.md) and the review record is in [reviews/QUIET_INTELLIGENCE_REDESIGN.md](reviews/QUIET_INTELLIGENCE_REDESIGN.md).
  - The violet kit and PNG marks are replaced by vector "pair" marks.
  - The tabs are now Companion, Memory, Reminders and Activity, and Settings is a pushed screen.
  - `WingmanViewModel`, core, FFI and Rust code are unchanged, so Rust checks were not rerun.
- Environment: Windows 11, Microsoft JDK 21.0.11, Android SDK 36 with the local AAPT2 override.
- `gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:assembleDebug :app:assembleDebugAndroidTest -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe -x :app:verifyNative` passed.
  - 4 JVM tests passed.
  - Lint had 0 errors. The remaining warnings are pre-existing dependency and target-version notices.
  - This change fixed four new lint warnings: launcher icons merged into `mipmap-anydpi` with monochrome, `LocalWindowInfo` instead of `Configuration.screenWidthDp`, and the unused drawable removed.
  - Debug APK SHA-256: `08c64b0319e6566786598e06ad69defc56e3e5bfa5f8412ed54db45f79bd250c`.
- **Limitation:** the native libraries were reused from an earlier CI artifact and not rebuilt.
  - Packaged hashes: arm64 `7851d728…37f6` and x86-64 `8d99752e…7c`.
  - `verifyNative` was skipped. Commit `6194f3c` later changed `Cargo.lock` (sha2), so these libraries may not match current Rust source byte for byte.
  - This build is a UI test build, not a release candidate.
- **Tested** on emulator `sh_test`, API 34 x86-64 (`UE1A.230829.050`), with:
  - `python scripts/test-installed-android.py --artifact-dir apps/android/app/build/outputs/apk --output artifacts/redesign-instrumentation --serial emulator-5554`. Light mode: 8 foundation tests (including `ReminderBrandTest`), the full `CompanionJourneyTest` and the cleared first-launch check all passed.
  - The same command with `cmd uimode night yes` and output `artifacts/redesign-instrumentation-dark`. Dark mode: all passed.
  - The journey and first-launch anchors were updated for the new copy: "Who will be at your side?", the Reminders and Companion tabs, the "Conversation history" control and the Activity description.
- Contrast was computed from the palette hex values. All text pairs are at least 4.5:1, with the figures in DESIGN.md. The light and dark captures were inspected visually.
- **Independent review:** a Claude Sonnet agent (a different model from the author) reviewed the diff statically with the screenshots and logs. Its verdict was approve with fixes, with no behavioural regression. All its major findings were fixed before the final test run listed above. This is not owner approval.
- **Not verified:**
  - font scale above 1.0
  - tablet or rail layout
  - TalkBack
  - the conversation transcript and streaming with a live provider, because no credentials were supplied
  - Attending motion on screen
  - physical devices
  - themed monochrome icon rendering
- Mobbin was unavailable because the connector was not authenticated.
- No release, tag or signing change was made.
- Follow-up to the PR #5 CI run:
  - **Rust audit fix:** `cargo audit` failed on RUSTSEC-2026-0649 and RUSTSEC-2026-0650 (serde_json 1.0.154, published 2026-12-06) and on a yanked pin-project-lite 0.2.18. Ran `cargo update -p serde_json --precise 1.0.157` and `cargo update -p pin-project-lite` (to 0.2.19). Afterwards `cargo audit` was clean, and `cargo fmt --check`, `cargo clippy --locked --workspace --all-targets -D warnings` and `cargo test --locked --workspace --lib --bins --tests` all passed locally.
  - **Journey test failure:** on CI's 320x640 emulators the journey could not find "Connect a provider", because the Companion Today list was lazy and opened at its top, leaving the action uncomposed below the fold. Today is now a short scrolling column that opens at its end, so the greeting and its action are visible first on short screens.
  - **Small-screen run:** the same installed-test command passed on the local emulator set to 640x1280 at 320 dpi (320x640 dp). That run produced 8 foundation tests, the full journey and first launch.
  - **Limitations:** screenshots taken after the relaunch in that resized run are black frames. The semantic dumps confirm the asserted content. I did not reproduce the original failure locally before the fix.
- Merged `origin/main` at `5741e85` (I1 planning and evidence checks) into the branch.
  - **Ledger conflict:** both branches appended to the ledger. I kept both sections in date order.
  - **Cargo.lock:** `main` had made the same serde_json and pin-project-lite update, so the lockfile merged cleanly.
  - **Evidence map:** the Android redesign changes files covered by `android-app-ci` in `releases/evidence_map.json`, which made that entry stale. Following the map's own rule, it is demoted to `Planned` with no digest. It can return to `Tested` only by citing a green CI run of this branch's commit.
  - **Local checks** (not CI evidence):
    - `python scripts/evidence_map.py --check --strict` reports 3 entries, 0 stale.
    - `python -m unittest discover -s tests/release -p "test_*.py"` ran 54 tests with 2 failures. Both are the Windows-only failures `main` already records (`test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_license_evidence_hashes_real_text_and_rejects_path_escape`).


## 2026-12-08 — Integration of I1 (#4) and Quiet Intelligence redesign (#5) into main

- Scope: merge bookkeeping only. No code, test or dependency change in this entry.
- **#4** `I1: master plan, post-G1 evidence re-baseline, planning and evidence-map checks`, squash-merged as `5741e85` at 2026-12-08T03:04:58Z. All five jobs (`rust`, `android`, `android-runtime (26)`, `android-runtime (36)`, `cloud-container`) were `success` before merge; main run `47975965950` on `5741e85` concluded `success`.
- **#5** `Redesign Android app around the Quiet Intelligence system`, squash-merged as `71ac40a` at 2026-12-08T03:17:51Z.
  - After #4 landed, #5 conflicted with main only in `docs/EXECUTION_LEDGER.md` (both PRs appended an entry at the same position). Resolution: merged `origin/main` into the PR branch (commit `4013e78`) keeping both entries in date order; no other file changed.
  - Another commit, `6e4ec9b` ("Demote stale android-app-ci evidence after the redesign"), was pushed to the branch afterwards by a different session or by hand. CI run `47976339256` on `6e4ec9b` concluded `success` for all five jobs, and that is the head that was merged.
- Main CI run `47977695093` on `71ac40a` was still `in_progress` when this entry was written; its result is not recorded here. Until it concludes, the combined main state is `Implemented`, not verified by a main-branch run.
- Carried-over limitation from the redesign entry above: its APK reused native libraries from an earlier CI artifact (`verifyNative` skipped), so it is a UI test build, not a release candidate.
- Nothing in either PR is `Independently verified`; no independent agent approval has been recorded for either.
- **Follow-up documentation (2026-12-08):** the CI run `47976339256` at `6e4ec9b` passed all five jobs. `main` holds the same `apps/android` content, with the digest `01ee4f4b…1e0f`, so the `android-app-ci` evidence-map entry returns to `Tested`, citing that run. `python scripts/evidence_map.py --check --strict` reports 0 stale. This is Tested, not Independently verified. Pushed to main directly at the owner's request ("document everything and push to main"); the commit changes only documentation and `releases/evidence_map.json`. A main-branch CI run for it is not recorded here.

## 2026-12-08 — MASTER_PLAN v2: one plan for a free companion for India

- **Owner directive (chat, 2026-12-08):** make Wingman a combination of Dot and Claude Duet for Indian users, using free APIs. The owner can't match Anthropic's or OpenAI's capacity. "You are the owner… don't ask me… take ownership… I want one plan, and you commit it."
- **Scope of this change:** planning documents and one planning-check constant. No product code, schema, dependency or evidence-map status changed. Base commit `1561e7c` on branch `SJ/jovial-jones-da8463`.
- **Research (2026-12-08, through fetching agents; documentary only, no accounts or devices used):**
  - Claude and Claude Duet sources C01–C12 (`research/DOT_RESEARCH.md`).
  - India and free-AI sources R01–R10 (`research/INDIA_FREE_AI.md`).
  - Key findings:
    - Gemini terms, effective 2026-03-23, prohibit personal information on unpaid services and consumer use.
    - OpenRouter `:free` allows 50 requests a day without purchased credits.
    - Sarvam gives a ₹100 signup credit, then charges.
    - Most DPDP Rules 2025 obligations apply around May 2027, including parental consent for anyone under 18.
- **Decisions:** MASTER_PLAN v2 decision log D01–D26. It covers India and 18+, the free AI ladder, Gemini excluded, the on-device model as G2's second connection, no paid route, device-only 1.0 with cloud in R3, sensitive-pattern redaction, shared memory by default, stricter task acceptance, and brief v0 pulled forward.
  - **Explicit scope reduction for 1.0:** S10, S11 and the cloud halves of S16 and S17 move to R3, recorded in ROADMAP, PRODUCT and KNOWN_LIMITATIONS.
- **Documents changed:**
  - new: `MASTER_PLAN.md` v2 (rewritten; v1 stays in git history), `adr/006-workspace-model.md` (Accepted), `adr/007-free-ai-ladder.md` (Accepted), `research/INDIA_FREE_AI.md`;
  - DOT_PARITY rows DP34–DP41, all `Planned`;
  - DOT_RESEARCH C02–C12;
  - SCENARIOS: DP34–DP41 rows, and DP30 now maps to M3, M10;
  - ROADMAP release decisions, PRODUCT audience and staging, API_PROVIDERS 1.0 decisions, PRIVACY planned 1.0 section, KNOWN_LIMITATIONS scope note;
  - `tests/release/test_planning_tables.py`: `DP_COUNT = 41`.
- **Local checks** on Windows 11 with Python 3.14.5. These are not CI evidence.
  - `python -m unittest tests.release.test_planning_tables`: 19 tests OK.
  - `python scripts/evidence_map.py --check --strict`: 3 entries, 0 stale.
  - `python -m unittest discover -s tests/release -p "test_*.py"`: 54 tests, 2 failures. Both are the Windows-only failures already recorded (`test_standalone_ndk_does_not_create_a_slash_leak_guard`, `test_license_evidence_hashes_real_text_and_rejects_path_escape`), in files this change does not touch.
  - `python scripts/check-source.py`: passed.
- **Not done:**
  - no implementation;
  - no independent review of this plan yet; the next increment's reviewer should also review the plan;
  - no CI run recorded for this commit.

## 2026-12-08 — MASTER_PLAN v2.1: launch fast without test phones or a beta

- **Owner directive (chat, 2026-12-08):** there are no test phones; the 16-week testing period is too long; "we will just make this product and check for any bugs, and make the code fixes… then just let it run"; little time or resources.
- **Scope of this change:** planning documents only. No product code, schema, dependency, test or evidence-map status changed. Base commit `a5a0f61`.
- **Research (2026-12-08, web search; no accounts or devices used):**
  - Google Play help, "Overview of testing requirements" (support.google.com/googleplay/android-developer/answer/14151465): personal developer accounts created after 2023-11-13 need a closed test with at least 12 testers opted in for 14 continuous days before applying for production access. Secondary sources report organization accounts are exempt. `Verified` for the rule; the exemption is `Inferred` and must be re-checked when the account is created.
  - Firebase Test Lab quotas page (firebase.google.com/docs/test-lab/usage-quotas-pricing): the Spark (no-cost) plan includes a small daily quota of physical-device and virtual-device runs (search snippets say 5 physical and 10 virtual runs a day). `Unverified` until confirmed in the console (B13).
- **Decisions:** D27–D34. D09 is superseded by D27 (L1 public launch about W+10, monthly updates U1–U5 to 1.0 complete). D15 is superseded by D29 (Reminder health page and emulator reminder suite instead of a 14-day phone soak). New: D28 device evidence without a lab, D30 user-sent redacted problem reports, D31 Play closed test run in parallel from about W+4, D32 smaller launch scope, D33 staged rollouts, D34 unchanged safety and review rules.
  - **Explicit staging:** L1 ships a subset of 1.0 under DOT_PARITY maintenance rule 5; "1.0 complete" keeps v2's acceptance (all scenarios except S10, S11 and the cloud halves of S16 and S17). No DP row or scenario is dropped. G2 now closes at U1.
- **Documents changed:** `MASTER_PLAN.md` (v2.1: header, constraints, D09/D15 superseded markers, D27–D34, sections 4, 5.1, M2, M3, M7, M9, M11–M14, 5.3, 6, 7, 9, 10), ROADMAP release section, PRODUCT releases, KNOWN_LIMITATIONS disclosure, ADR-007 evidence notes, INDIA_FREE_AI superseded note.
- **Local checks** on Windows 11 with Python 3.14.5. These are not CI evidence.
  - `python -m unittest tests.release.test_planning_tables`: 19 tests OK.
  - `python scripts/evidence_map.py --check --strict`: 3 entries, 0 stale.
  - `python -m unittest discover -s tests/release -p "test_*.py"`: 54 tests, the same 2 known Windows-only failures as the v2 entry.
  - `python scripts/check-source.py`: passed.
- **Not done:** no implementation, no CI run for this commit, and no independent review of v2 or v2.1 yet.

## 2026-12-08 — Step 1: I2 (store.rs split) and E1 core (daily brief v0)

- **Status:** `Implemented` locally on `main`; not `Tested` (no CI run yet) and not `Independently verified` under B06 (reviews used same-model-family `Gemini 4 Hydrogen (XHigh)` because no separate model family was available in this runtime).
- **Stream A (I2, `step1-i2-store-split`, `2320cb0210baca86b7582796ef709f241734ff77`):**
  - Mechanically split `crates/wingman-core/src/store.rs` into `migrate.rs`, `memory.rs`, `conversation.rs`, `context.rs`, and `export.rs`, keeping `Engine`, `decode`, public signatures, and re-exports unchanged (`lib.rs` exports the 5 new modules).
  - Added deterministic export test `export::tests::export_is_byte_and_sha256_identical_to_presplit_format` (verified pre-split SHA-256 `6224e958b8918cf9e9bc2a487eea6b9a393d998eff3de3d1ee503829d9ca7e91`).
  - Review record: `docs/reviews/I2_REVIEW.md` (`APPROVED` by `Gemini 4 Hydrogen (XHigh)`).
- **Stream B (E1 core, `step1-e1-brief-core`, `20d94c9883880563eac4edda74ef2c90cb3c46cc` -> fixed at `da05958b9d04dec2a489cb90fa6d33ffbb0584b4`):**
  - Added `crates/wingman-core/src/brief.rs` and `crates/wingman-core/tests/brief.rs` implementing deterministic offline daily brief v0 (today's reminders, unacknowledged/blocked notifications, paused/failed tasks, completed work since last brief) in English, Hindi, and Hinglish with English fallback, with no model or network calls.
  - Extended `Settings` (`models.rs`) with serde-defaulted `brief_enabled` (`false`), `brief_time_minutes` (`480`), and `language` (`"en"`). Extended `schedule.rs` (`local_day_bounds`, `propose_daily_brief` using `Trigger::Daily`) and `tasks.rs` (`save_task` allows `"reminder" | "brief"` with `execution_authority = "device"`, `finish_brief`, `run_due` dispatch storing `NotificationCandidate` JSON in `task_runs.result`).
  - Enforces 1 brief per local day, quiet hours, daily notification cap, empty-day suppression (excluding unacknowledged prior brief tasks), and restart/lease recovery without duplicate delivery.
  - Review record: `docs/reviews/E1_CORE_REVIEW.md` (`APPROVED` after fixing 3 blocking findings on `da05958b9d04dec2a489cb90fa6d33ffbb0584b4` by `Gemini 4 Hydrogen (XHigh)`).
- **Integration adjustments on `main`:**
  - Merged `lib.rs` to expose both `brief` and the 5 store modules (`context`, `conversation`, `export`, `memory`, `migrate`).
  - `crates/wingman-core/src/store.rs` (`save_settings`): added `brief_time_minutes < 1440` validation, with regression test `save_settings_rejects_invalid_brief_time_minutes` in `crates/wingman-core/tests/brief.rs`.
  - `crates/wingman-core/src/export.rs`: updated `export_is_byte_and_sha256_identical_to_presplit_format` to assert both the deterministic Step 1 export SHA-256 (`98ab91b3a3ddb0441f6d081b6f5952ebcdd9ee6f37c844a5861107e5d27f59b4`) with E1's `Settings` fields and byte/SHA-256 parity with `PRESPLIT_EXPORT_SHA256` (`6224e958b8918cf9e9bc2a487eea6b9a393d998eff3de3d1ee503829d9ca7e91`) when those three fields are removed.
  - `releases/evidence_map.json`: updated `rust-workspace-tests` to `Implemented` (`evidence: {}`, `covered_digest: 1fa7761052aec3b68bfbbc3f6eec2aa1f3aa74318383128068b249716311478e`).
- **Environment & checks on integrated `main`:**
  - Host: Windows 11, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `Python 3.14.5`.
  - `cargo fmt --all -- --check`: passed (exit 0).
  - `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
  - `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 73 passed, 0 failed, 12 ignored (`wingman-core` lib: 7; `brief`: 15; `independent_core`: 7; `state`: 6; `wingman-ffi`: 2; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
  - `python scripts/check-source.py`: passed (exit 0).
  - `python scripts/evidence_map.py --check --strict`: passed (exit 0; 3 entries, 0 stale).
  - `python -m unittest discover -s tests/release -p "test_*.py"`: 54 tests ran with 2 pre-existing Windows CRLF failures (`test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_license_evidence_hashes_real_text_and_rejects_path_escape`, documented in `docs/KNOWN_LIMITATIONS.md`).
- **Limitations:**
  - Local Windows host checks only; not CI evidence.
  - Full workspace `cargo clippy --locked --workspace --all-targets -- -D warnings` fails on Windows only at `services/api/src/store.rs:102` (`unreachable_patterns`, documented in `docs/KNOWN_LIMITATIONS.md`).
  - 12 PostgreSQL integration tests in `services/api/tests/postgres.rs` were ignored (no disposable PostgreSQL); Android builds/lint/emulator tests were not run (`apps/android/` unchanged); Step 1 FFI and Android UI (`E1 app`) belong to Step 2 and are not started; B06 different-model-family review and CI run remain pending push.

## 2026-12-08 — Step 2: I3 (migration runner & backup lifecycle) and E1 app (brief FFI & Android UI)

- **Status:** `Implemented` locally on `main`; not `Tested` (no CI run, no native `.so` rebuild, and no API 26/36 emulator execution yet) and not `Independently verified` under B06 (reviews used same-model-family `Gemini 4 Hydrogen (XHigh)` because no separate model family was available in this runtime).
- **Stream A (I3, `step2-i3-migration-runner`, `366fa96` -> hardened at `c529e1a`):**
  - Updated `crates/wingman-core/src/{migrate.rs,store.rs}` with an ordered `MigrationStep { version, sql }` runner (`MIGRATIONS` = `[001.sql]`, `SCHEMA_VERSION = 1`), one `BEGIN IMMEDIATE` transaction per step, `_wingman_migrations (version, sha256, applied_at)` checksum table (CRLF/LF normalized), `CoreError::NewerSchema` and checksum mismatch refusals, and safe adoption of pre-runner `v1.sqlite` (`user_version` 0 or 1).
  - Implemented engine-owned pre-migration backup (`VACUUM INTO`, `Engine::open_with_backup_dir`, `Engine::open_with_config`, default `<db_parent>/.wingman-backups`), fail-closed free-space check (`MigrationConfig.available_free_bytes` override plus platform probe), post-migration `PRAGMA wal_checkpoint(TRUNCATE);`, `PRAGMA integrity_check` + `PRAGMA foreign_key_check`, and fresh reopen verification before deleting the backup; interrupted steps roll back and preserve a verified backup.
  - Added closed fixture `crates/wingman-core/tests/fixtures/v1.sqlite` (159,744 bytes, SHA-256 `8b083fbf444fbfd120d995d4006715dcd5244b60a2d315d9b2bea70f8cf31cb6`, copied to `tempdir` before open) and 8 tests in `crates/wingman-core/tests/migrate.rs` (v1->v2 export-hash equality, pre-runner `user_version = 0` adoption, interrupted migration rollback + preserved backup, multi-step rollback, newer-schema & checksum refusals, low-disk / unknown-space refusals, delete-migrate raw-byte + export canary scan, Android no-core-SQLite check).
  - Review record: `docs/reviews/I3_REVIEW.md` (`APPROVED` on `c529e1a` by `Gemini 4 Hydrogen (XHigh)`).
- **Stream B (E1 app, `step2-e1-brief-app`, `55e580e` -> fixed at `d856ddd`):**
  - Added `Java_io_wingman_app_core_NativeCore_nativeSyncBriefTask` and `Java_io_wingman_app_core_NativeCore_nativeLatestBrief` in `crates/wingman-ffi/src/lib.rs` (and documented in `docs/FFI_CONTRACT.md`) with panic containment, size bounds, redacted errors, and 2 new FFI tests (`brief_ffi_contract_syncs_runs_and_reads_latest_brief`, `brief_ffi_rejects_invalid_settings_paths_and_contains_panics`).
  - Wired `syncBriefTask` / `latestBrief` in `apps/android` (`NativeCore.kt`, `CompanionRepository.kt`, `Models.kt`, `ReminderWorker.kt`, `WingmanApplication.kt`, `WingmanViewModel.kt`, with `SharedPrefsBriefDismissalStore` storing up to 32 dismissed `runId` strings in `SharedPreferences` and never opening the core SQLite file).
  - Added Quiet Intelligence Settings controls (`Group("Daily brief")`, `"Enable daily brief"` toggle, `BriefTimeEditor`, `en`/`hi`/`hinglish` language selector) in `SettingsScreen.kt` and resting-state `DailyBriefCard` with `"Dismiss brief"` in `CompanionScreen.kt`; excluded `action == "brief"` from `RemindersScreen.kt`, Companion upcoming reminders, and `WingmanState.activeReminderCount`.
  - Added 9 new JVM unit tests (`WingmanBriefControllerTest.kt`: 5/5; `BoundaryContractTest.kt`: 8/8; 13 total) and Android instrumentation tests (`BriefUiTest.kt`, `NativePersistenceTest.kt`, `CompanionJourneyTest.kt`).
  - Review record: `docs/reviews/E1_APP_REVIEW.md` (`APPROVED` after fixing 2 blocking UI/test findings and 1 doc item on `d856ddd` by `Gemini 4 Hydrogen (XHigh)`).
- **Governance & evidence:**
  - `releases/evidence_map.json`: updated `rust-workspace-tests` (`status: "Implemented"`, `evidence: {}`, `covered_digest: abeda5a62e303cdf58a3e64b0238e628ca904b41b8738b3f400a1f52de8d4fac`) and `android-app-ci` (`status: "Implemented"`, `evidence: {}`, `covered_digest: bc385fa527254fff69a8c989a03b2f272a3d54a854cbed612ed8c95656c808da`).
- **Environment & checks on integrated `main`:**
  - Host: Windows 11, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Microsoft JDK 21, Android SDK 36 (local AAPT2 override + `-PskipNativeBuild=true`), `Python 3.14.5`.
  - `cargo fmt --all -- --check`: passed (exit 0).
  - `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
  - `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 85 passed, 0 failed, 12 ignored (`wingman-core` lib: 9; `brief`: 15; `independent_core`: 7; `migrate`: 8; `state`: 6; `wingman-ffi`: 4; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
  - `cd apps/android; .\gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin "-PskipNativeBuild=true" "-Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe"`: `BUILD SUCCESSFUL` in 1m 58s (47 tasks; `BoundaryContractTest`: 8/8, `WingmanBriefControllerTest`: 5/5 — 13 total JVM tests; `lintDebug`: 0 errors; `compileDebugAndroidTestKotlin`: compiled).
  - `python scripts/check-source.py`: passed (exit 0).
  - `python scripts/evidence_map.py --check --strict`: passed (exit 0; 3 entries, 0 stale).
  - `python -m unittest discover -s tests/release -p "test_*.py"`: ran 54 tests with 2 pre-existing Windows CRLF failures (`test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_license_evidence_hashes_real_text_and_rejects_path_escape`, documented in `docs/KNOWN_LIMITATIONS.md`).
- **Limitations:**
  - Local Windows host checks only; not CI evidence.
  - Native `.so` cross-compilation/verification (`build-android-native.py` / `verify-android-native.py`, skipped via `-PskipNativeBuild=true`), API 26 & API 36 emulator `androidTest` execution, Linux CI, 12 ignored PostgreSQL tests, B06 different-model-family review, and Play closed-track owner upload (B02/B12) remain pending.

## 2026-12-08 — Step 3: I7 (sensitive-pattern detector & Free AI Ladder router) and I4 (Hinglish/Hindi reminder grammar & evals/schedule-hi)

- **Status:** `Implemented` locally on `main`; not `Tested` (no CI run yet) and not `Independently verified` under B06 (reviews used same-model-family `Gemini 4 Hydrogen (XHigh)` because no separate model family was available in this runtime).
- **Stream A (I7, `step3-i7-sensitive-router`, `deb3fbb` -> fixed at `5436551`):**
  - Added `crates/wingman-core/src/sensitive.rs` and `crates/wingman-core/src/router.rs`, exposed via `lib.rs`, and extended `Settings` (`models.rs`) with serde-defaulted `keep_sensitive_local`, `prefer_on_device`, and `auto_fallback_on_limit` (updating `export.rs` determinism test to match).
  - Implemented deterministic detection and redaction (`[AADHAAR]`, `[PAN]`, `[CARD]`, `[BANK_ACCOUNT]`, `[IFSC]`, `[OTP]`, `[UPI_PIN]`) for Aadhaar (Verhoeff), PAN, cards (Luhn), bank account + IFSC, and EN/HI/Hinglish OTP/UPI PIN phrasing, with zero raw matched spans in notices, errors, or `Debug` output.
  - Implemented ADR-007 Free AI Ladder routing: Rung 0 local fast path (EN/HI/Hinglish), sensitive routing (`keep_sensitive_local` -> Rung 1 or safe `KeepLocalUnavailable` refusal, never remote), user route order, explicit OpenRouter daily limit state with zero silent fallback, and priced/unknown-price denial.
  - Fixed all 5 adversarial audit findings (`5436551`: Devanagari danda word boundaries, word-bounded currency checks, explicit bank cues ahead of earlier generic phone words, multi-space/NBSP/spaced-hyphen/dot separators and cue-glued digits, and custom redacted `fmt::Debug` on `SelectedRoute`), covered by 11 tests in `crates/wingman-core/tests/sensitive_router.rs` (including 300-case Verhoeff/Luhn property tests and 100-prompt mock HTTP canary test).
  - Review record: `docs/reviews/I7_REVIEW.md` (`APPROVED` on `5436551` by `Gemini 4 Hydrogen (XHigh)`).
- **Stream B (I4, `step3-i4-schedule-grammar`, `9862887` -> delta fix at `5ca6471`):**
  - Extended `crates/wingman-core/src/schedule.rs` and `crates/wingman-core/src/tasks.rs` with deterministic Hinglish, Devanagari Hindi, and English reminder parsing (`aaj`/`kal`/`parso`, `subah`/`dopahar`/`shaam`/`raat`, `baje`/`saade`/`paune`/`sava`/`dedh`/`dhai`/`bajkar`, Devanagari digits & number words), `Trigger::{Weekly, MonthlyOnDay, EveryNDays}` with leap/non-leap month-end clamping, `end_at`/`remaining_runs` termination in `tasks.rs`, serde backwards compatibility for `Once`/`Daily`, and `propose_with_clarification` returning a single clarifying question on ambiguous input (never guessing).
  - Fixed the `apply_day_part` / `resolve_clock_with_context` `paune` hour-adjustment ordering (`5ca6471`) so `"subah paune 12 baje"` parses as `11:45` while `"subah paune 1 baje"` and `"subah 12 baje"` return `ConflictingDayPart`.
  - Seeded `evals/schedule-hi/seed.json` (180 unique utterances: 87 Hinglish, 51 Hindi, 42 English) and `crates/wingman-core/tests/schedule_hi.rs` (5 tests: 140/140 unambiguous exact match, 40/40 ambiguous clarifying questions, month-end clamping, termination, serde compat, and 46 IANA timezone DST transitions).
  - Review record: `docs/reviews/I4_REVIEW.md` (`APPROVED` on `5ca6471` by `Gemini 4 Hydrogen (XHigh)`).
- **Governance & evidence:**
  - `releases/evidence_map.json`: updated `rust-workspace-tests` (`status: "Implemented"`, `evidence: {}`, `covered_digest: 1c33760beab29dd5804373ac2a7aff06a41e91aea99d4e12c21449b066f268fa`).
- **Environment & checks on integrated `main`:**
  - Host: Windows 11, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `Python 3.14.5`.
  - `cargo fmt --all -- --check`: passed (exit 0).
  - `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
  - `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 104 passed, 0 failed, 12 ignored (`wingman-core` lib: 12; `brief`: 15; `independent_core`: 7; `migrate`: 8; `schedule_hi`: 5; `sensitive_router`: 11; `state`: 6; `wingman-ffi`: 4; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
  - `python scripts/check-source.py`: passed (exit 0).
  - `python scripts/evidence_map.py --check --strict`: passed (exit 0; 3 entries, 0 stale).
  - `python -m unittest discover -s tests/release -p "test_*.py"`: ran 54 tests with 2 pre-existing Windows CRLF failures (`test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_license_evidence_hashes_real_text_and_rejects_path_escape`, documented in `docs/KNOWN_LIMITATIONS.md`).
- **Limitations:**
  - Local Windows host checks only; not CI evidence.
  - Full workspace `cargo clippy --locked --workspace --all-targets -- -D warnings` fails on Windows only at `services/api/src/store.rs:102` (`unreachable_patterns`, documented in `docs/KNOWN_LIMITATIONS.md`).
  - 12 PostgreSQL integration tests in `services/api/tests/postgres.rs` were ignored; Android builds/lint/emulator tests were not re-run (`apps/android/` unchanged in Step 3); B06 different-model-family review and CI run remain pending push.

## 2026-12-08 — Step 4: I8 (exact-alarm flow, OEM guidance, Reminder health, Report a problem) and I6 (India onboarding, OpenRouter free setup, EN/HI strings)

- **Status:** `Implemented` locally on `main`; not `Tested` (no CI run, no native `.so` rebuild, no API 26/36 emulator execution, and no live OpenRouter probe yet) and not `Independently verified` under B06 (reviews used same-model-family `Gemini 4 Hydrogen (XHigh)` because no separate model family was available in this runtime).
- **Stream A (I8, `step4-i8-reminders-health`, `5ab3e70` -> fixed at `ffa4b41`):**
  - Added `crates/wingman-core/migrations/002.sql` and updated `migrate.rs` (`MIGRATIONS = [001.sql, 002.sql]`, `SCHEMA_VERSION = 2`), `tasks.rs`, `brief.rs`, and `crates/wingman-ffi/src/lib.rs` (+ `docs/FFI_CONTRACT.md`) for reminder `blocked` outcome (`normalize_blocked_reason`), local-only `lateness_seconds` histogram, `redacted_diagnostics` canary, and `schema_version: 2` (`nativeRecordNotificationOutcome`, `nativeReminderHealth`, `nativeRedactedDiagnostics`).
  - Fixed the pre-lock migration TOCTOU race (`ffa4b41`) via `inspect_schema_locked` and `apply_or_verify_step` under `TransactionBehavior::Immediate`, with `concurrent_v1_to_v2_upgrade_succeeds_without_races` (`tests/migrate.rs`) and `tests/reminders_health.rs`.
  - Updated `apps/android` (`AndroidManifest.xml`, `background/{ReminderScheduler.kt,ReminderWorker.kt,BootRescheduleReceiver.kt}`, `core/{NativeCore.kt,Models.kt,CompanionRepository.kt,OemGuidance.kt,DiagnosticsReport.kt}`, `ui/{ReminderHealthScreen.kt,RemindersScreen.kt}`, `ReminderHealthAndDiagnosticsTest.kt`, `ReminderDeliverySuiteTest.kt`) for exact-alarm + honest WorkManager `"may be late"` fallback, boot/time/timezone rescheduling, OEM guidance (`vivo`/`iQOO`, `OPPO`/`Realme`/`OnePlus`, `Xiaomi`/`Redmi`/`POCO`, `Samsung`), share-sheet-only redacted diagnostics, and `"Alerts blocked"` banners.
  - Review record: `docs/reviews/I8_REVIEW.md` (`APPROVED` after fixing #53 on `ffa4b41` by `Gemini 4 Hydrogen (XHigh)`).
- **Stream B (I6, `step4-i6-india-onboarding`, `3a92d7a`):**
  - Updated `crates/wingman-providers/src/{types.rs,protocol.rs,lib.rs,transport_tests.rs}` for `:free` verified-zero model auto-selection (`select_openrouter_free_model`), `data_collection: "deny"`, `OpenRouterDailyQuota` (50/day resetting `00:00 UTC` / `05:30 IST`), `ErrorCode::FreeLimitReached`, and normalized 5-class `ChatErrorKind` without raw provider errors.
  - Added `docs/FAILURE_UX.md` and updated `apps/android` (`WelcomeScreen.kt`, `SettingsScreen.kt`, `MainActivity.kt`, `WingmanApplication.kt`, `WingmanViewModel.kt`, `core/{ChatErrorTaxonomy.kt,Models.kt,OpenRouterQuota.kt}`, `security/CredentialVault.kt`, `ui/{CompanionScreen.kt,MemoryScreen.kt,ActivityScreen.kt,Components.kt}`, `res/{values/strings.xml,values-hi/strings.xml}`, `IndiaOnboardingAndProviderTest.kt`, `StringParityTest.kt`, `OnboardingJourneyTest.kt`, `CompanionJourneyTest.kt`) for India 18+ onboarding, EN/HI/Hinglish switching, `"Start without AI"` default primary CTA, 3-step OpenRouter setup (no generation probe, quota meter, Rung 0/1 free-limit-reached, `CharArray`/`ByteArray` zeroing, Keystore-loss recovery, Known Limitations dialog), and full EN/HI string parity.
  - Review record: `docs/reviews/I6_REVIEW.md` (`APPROVED` on `3a92d7a` by `Gemini 4 Hydrogen (XHigh)`).
- **Integration adjustments on `main`:**
  - Auto-merged `Models.kt` cleanly preserving both I8 (`Snapshot.SUPPORTED_SCHEMA_VERSION = 2`, `ReminderHealthSummary`, `RedactedDiagnosticsSummary`) and I6 (`ModelChoice`).
  - Wired `ReminderHealthDestination` / `ReminderHealthRoute` into `MainActivity.kt` (passed `onReminderHealth` to `RemindersScreen` and `SettingsScreen`) and added `"Reminder health & Report a problem"` entry in `SettingsScreen.kt` with EN/HI strings `settings_reminder_health_action` in `res/{values,values-hi}/strings.xml`.
  - Updated `releases/evidence_map.json` (`rust-workspace-tests` digest `4a592e0e99f4b9918336c2e48367e56de81bb3d8a1fb196042b72af326bb01ac`, `android-app-ci` digest `7bb8130edfaa3820f460904f484ddfa7ccf4b4e280b9a1144820b05edd2110ff`, both `Implemented`, `evidence: {}`).
- **Environment & checks on integrated `main`:**
  - Host: Windows 11, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Microsoft JDK 21, Android SDK 36 (local AAPT2 override + `-PskipNativeBuild=true`), `Python 3.14.5`.
  - `cargo fmt --all -- --check`: passed (exit 0).
  - `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
  - `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 111 passed, 0 failed, 12 ignored (`wingman-core` lib: 12; `brief`: 15; `independent_core`: 7; `migrate`: 9; `reminders_health`: 2; `schedule_hi`: 5; `sensitive_router`: 11; `state`: 6; `wingman-ffi`: 5; `wingman-providers`: 32; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
  - `cd apps/android; .\gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin "-PskipNativeBuild=true" "-Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe"`: `BUILD SUCCESSFUL` in 3m 30s (47 tasks; 27 JVM tests passed: `BoundaryContractTest` 9, `ReminderHealthAndDiagnosticsTest` 6, `IndiaOnboardingAndProviderTest` 6, `StringParityTest` 1, `WingmanBriefControllerTest` 5; `lintDebug`: 0 errors; `compileDebugAndroidTestKotlin`: compiled).
  - `python scripts/check-source.py`: passed (exit 0).
  - `python scripts/evidence_map.py --check --strict`: passed (exit 0; 3 entries, 0 stale).
  - `python -m unittest discover -s tests/release -p "test_*.py"`: ran 54 tests with 2 pre-existing Windows CRLF failures (`test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_license_evidence_hashes_real_text_and_rejects_path_escape`, documented in `docs/KNOWN_LIMITATIONS.md`).
- **Limitations:**
  - Local Windows host checks only; not CI evidence.
  - Native `.so` build/verification (`-PskipNativeBuild=true`), API 26/30/34/36 emulator execution (`ReminderDeliverySuiteTest`, `OnboardingJourneyTest`, `CompanionJourneyTest`), live OpenRouter network probe (requires owner key B01), Linux CI, 12 ignored PostgreSQL tests, B06 different-model-family review, and Play closed-track owner upload (B02/B12) remain pending.

## 2026-12-08 — Step 5: I11 (CI emulator matrix, upgrade tests, fuzz targets, MASVS L1) and I10 (share target, scam check v0, needs-you, forbidden registry)

- **Status:** `Implemented` locally on `main`; not `Tested` (no CI run, no native `.so` rebuild, no API 26/30/34/36 emulator execution, and no `cargo +nightly fuzz` run yet) and not `Independently verified` under B06 (reviews used same-model-family `Gemini 4 Hydrogen (XHigh)` because no separate model family was available in this runtime).
- **Stream A (I11, `step5-i11-ci-matrix-fuzz`, `2408fbb` -> fixed at `be0f7fc`):**
  - Updated `apps/android/app/build.gradle.kts` with Gradle Managed Devices `localDevices` (`api26`, `api30`, `api34`, `api36`, `lowRam320dpHiApi30`, `ciMatrix` group) and `testInstrumentationRunnerArguments` forwarding; updated `.github/workflows/ci.yml` to run `android-runtime` across `[26, 30, 34, 36]` (with 2048 MB RAM on 26/30 and the `480x800@240dpi` `320dp` / `hi-IN` / `2.0x` font scale profile pass on API 30, plus explicit `upgrade_matrix` and `fuzz_smoke` steps).
  - Added closed fixture `crates/wingman-core/tests/fixtures/v2.sqlite`, `crates/wingman-core/tests/upgrade_matrix.rs` (4 tests: `v1 -> current`, `v2 -> current`, `v2 -> v3`, `_wingman_migrations` checksums, `PRAGMA integrity_check`, export determinism, `NewerSchema` refusal on `v3+`), standalone `fuzz/` crate (`fuzz_ffi_json`, `fuzz_sse`, `fuzz_schedule`, `fuzz_sensitive`), deterministic `fuzz_smoke.rs` tests in `wingman-core` (3), `wingman-ffi` (1), and `wingman-providers` (6), and `docs/MASVS_L1.md`.
  - Review record: `docs/reviews/I11_REVIEW.md` (`APPROVED` after fixing #65 CI 320dp test filter & `MASVS_L1.md` nits on `be0f7fc` by `Gemini 4 Hydrogen (XHigh)`).
- **Stream B (I10, `step5-i10-share-scam-needsyou`, `564b19c` -> fixed at `c3aec23`):**
  - Added `crates/wingman-core/src/scam.rs` (deterministic EN/HI/Hinglish scam check v0 across KYC/bank-block, OTP, digital arrest, parcel fee, lottery, job-task, UPI collect/QR/APK, and payment impersonation, returning `"Never share OTP or UPI PIN"` / `"ओटीपी या यूपीआई पिन कभी साझा न करें"` and `1930 / cybercrime.gov.in` when flagged), `evals/scam-check/seed.json` (220 synthetic messages: 110/110 warn precision & recall = 1.00, 110/110 clear), and `crates/wingman-core/tests/scam_check.rs` (4 tests).
  - Implemented `ActionRiskClass::Forbidden` (`policy.rs`) unconditionally denying all 5 forbidden classes across grants/approvals/pre-approvals/camelCase/smuggled `CONTROL_KEYS`, plus `awaiting_acceptance`, `propose_task_acceptance`, `accept_task`, `reopen_task`, `needs_you_queue` (`tasks.rs`, `brief.rs`), covered by `crates/wingman-core/tests/policy_needs_you.rs` (4 tests).
  - Added FFI entrypoints (`nativeScamCheck`, `nativeNeedsYouQueue`, `nativeAcceptTask`, `nativeReopenTask`, `nativeCheckActionPolicy` in `crates/wingman-ffi/src/lib.rs` & `docs/FFI_CONTRACT.md`) and Android `ACTION_SEND` `text/plain` share target (`AndroidManifest.xml`, `MainActivity.kt`, `ShareTargetSheet.kt`, `NeedsYouPanel.kt`, `CompanionScreen.kt`, `RemindersScreen.kt`, `WingmanViewModel.kt`, `res/{values,values-hi}/strings.xml`, `ShareScamNeedsYouTest.kt`, `ShareAndNeedsYouUiTest.kt`).
  - Review record: `docs/reviews/I10_REVIEW.md` (`APPROVED` after fixing all 4 adversarial findings #73 on `c3aec23` by `Gemini 4 Hydrogen (XHigh)`).
- **Integration adjustments on `main`:**
  - Updated `docs/MASVS_L1.md` P2 to reflect merged I10 `ACTION_SEND` `text/plain` (`singleTop`, `ShareTargetSheet`, zero auto-execution, `scam.rs`, `evals/scam-check/seed.json`).
  - Added scrolling (`scrollToText` / `.verticalScroll(rememberScrollState())` / `performScrollTo()` / `performScrollToNode(...)`) to `OnboardingJourneyTest.kt` and `ReminderDeliverySuiteTest.kt` for `320dp` + `2.0x` font scale readiness.
  - Updated `releases/evidence_map.json` (`rust-workspace-tests` digest `bf9c96c4c59724f678619e36a507e10369c8df3316cbddc0847b2e662f06cabd`, `android-app-ci` digest `d55e6b05cbc2f83c4ae7aa194e9f39a288f93f6fb353472a6964af0a2a6d7a7c`, both `Implemented`, `evidence: {}`).
- **Environment & checks on integrated `main`:**
  - Host: Windows 11, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Microsoft JDK 21, Android SDK 36 (local AAPT2 override + `-PskipNativeBuild=true`), `Python 3.14.5`.
  - `cargo fmt --all -- --check`: passed (exit 0).
  - `cargo fmt --manifest-path fuzz/Cargo.toml -- --check`: passed (exit 0).
  - `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
  - `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 136 passed, 0 failed, 12 ignored (`wingman-core` lib: 12, `brief`: 15, `fuzz_smoke`: 3, `independent_core`: 7, `migrate`: 9, `policy_needs_you`: 4, `reminders_health`: 2, `scam_check`: 4, `schedule_hi`: 5, `sensitive_router`: 11, `state`: 6, `upgrade_matrix`: 4; `wingman-ffi` lib: 8, `fuzz_smoke`: 1; `wingman-providers` lib: 32, `fuzz_smoke`: 6; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
  - `cd apps/android; .\gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin "-PskipNativeBuild=true" "-Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe"`: `BUILD SUCCESSFUL` in 1m 32s (47 tasks; 30 JVM unit tests passed: `BoundaryContractTest` 9, `ReminderHealthAndDiagnosticsTest` 6, `IndiaOnboardingAndProviderTest` 6, `ShareScamNeedsYouTest` 3, `StringParityTest` 1, `WingmanBriefControllerTest` 5; `lintDebug`: 0 errors; `compileDebugAndroidTestKotlin`: compiled).
  - `python scripts/check-source.py`: passed (exit 0).
  - `python scripts/evidence_map.py --check --strict`: passed (exit 0; 3 entries, 0 stale).
  - `python -m unittest discover -s tests/release -p "test_*.py"`: ran 54 tests with 2 pre-existing Windows CRLF failures (`test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_license_evidence_hashes_real_text_and_rejects_path_escape`, documented in `docs/KNOWN_LIMITATIONS.md`).
- **Limitations:**
  - Local Windows host checks only; not CI evidence.
  - Native `.so` build/verification (`-PskipNativeBuild=true`), CI emulator matrix (`api 26/30/34/36`, `low-ram-320dp-hi`, GMD `ciMatrix`), `cargo +nightly fuzz` libfuzzer compilation/execution, live OpenRouter probe (B01), Linux CI, 12 ignored PostgreSQL tests, B06 different-model-family review, and Play closed-track owner upload (B02/B12) remain pending.

## 2026-12-08 — Step 6: I12 (L1 launch packaging, privacy/Play/rollback runbooks) and FFI `nativeSend` router/redaction closure

- **Status:** `Implemented` locally; not `Tested` (no CI run, no native `.so` rebuild, no API 26/30/34/36 emulator execution, and no `cargo +nightly fuzz` run yet) and not `Independently verified` under B06 (`I12_REVIEW.md` on `0e7326ea` used same-model-family `Gemini 4 Hydrogen (XHigh)` prior to the FFI router/redaction closure; per owner directive in coordinator `#84`, final push proceeded after local verification without re-running `@reviewer`).
- **Step 6 (I12, `step6-i12-launch-packaging`, `0e7326ea`):**
  - Added EN/HI launch drafts and packaging checks: `docs/launch/PRIVACY_POLICY_L1.md`, `docs/launch/PLAY_STORE_LISTING.md`, `docs/launch/DATA_SAFETY_FORM.md`, `docs/launch/L1_CHECKLIST.md`, plus `tests/release/test_l1_launch_packaging.py` (6 contract tests).
  - Updated `apps/android/app/src/main/java/io/wingman/app/ui/SettingsScreen.kt` (`KnownLimitationsDialog`) and `res/{values,values-hi}/strings.xml` with EN/HI in-app known-limitations & privacy summary copy.
  - Updated `docs/KNOWN_LIMITATIONS.md` (`Gateway`, `Security`, and Practical Constraints).
  - Review record: `docs/reviews/I12_REVIEW.md` (`APPROVED` with 2 markdown/wording nits resolved at integration, plus flagging the pre-ship FFI `nativeSend` router/redaction gap).
- **Integration fixes & FFI `nativeSend` router/redaction closure:**
  - Fixed the 2 nits in `docs/launch/PRIVACY_POLICY_L1.md` (removed trailing double-space hard breaks in favor of markdown lists) and `docs/launch/L1_CHECKLIST.md` (clean `001.sql` wording).
  - Added `Engine::has_sensitive_memories(&self, at: i64) -> Result<bool>` in `crates/wingman-core/src/memory.rs`.
  - Wired `wingman_core::router::route` and `wingman_core::sensitive::redact_with_language` into `crates/wingman-ffi/src/lib.rs::nativeSend` (`prepare_chat_send`, `send_chat_impl`, `build_remote_messages`, `compose_fast_path_reply`): Rung 0 fast-path greetings/reminders/memory recall stay local without constructing `Gateway`; `KeepLocalUnavailable` refuses cleanly without appending messages or calling remote; `Rung2` redacts prompt, history, companion instructions, and non-sensitive memories before remote dispatch and surfaces `redaction_notice` in both `nativeSend` and `nativePoll` (`delta` prefix + `done` event).
  - Fixed parallel FFI unit-test contention in `crates/wingman-ffi/src/lib.rs`: raised `ENGINES` cap in `#[cfg(test)]` to `32` (preserving `4` in production) and changed `STREAMS` completed-entry pruning to trigger at `>= 32` entries instead of eagerly removing unpolled fast-path `done` streams on concurrent `send_chat_impl`.
  - Added 3 FFI unit tests (`native_send_rung0_fast_path_answers_locally_without_gateway`, `native_send_keep_sensitive_local_refuses_without_remote_dispatch`, `native_send_rung2_redacts_prompt_history_memories_and_attaches_notice`).
  - Updated `docs/FFI_CONTRACT.md`, `docs/launch/L1_CHECKLIST.md`, `docs/launch/PRIVACY_POLICY_L1.md`, `docs/KNOWN_LIMITATIONS.md`, `docs/KICKOFF.md`, and `releases/evidence_map.json` (`rust-workspace-tests` digest `4580b3c2d20dfa1ef67e1f5abcf21d55c576b39d0a3c367261c62ebb88d80b91`, `android-app-ci` digest `59480f26fcda9cc515d929590512adcc3e1ac2da7327bebf34e1624a3411fb63`).
- **Environment & checks:**
  - Host: Windows 11, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Microsoft JDK 21, Android SDK 36 (local AAPT2 override + `-PskipNativeBuild=true`), `Python 3.14.5`.
  - `cargo fmt --all -- --check`: passed (exit 0).
  - `cargo fmt --manifest-path fuzz/Cargo.toml -- --check`: passed (exit 0).
  - `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
  - `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 139 passed, 0 failed, 12 ignored (`wingman-core` lib: 12, `brief`: 15, `fuzz_smoke`: 3, `independent_core`: 7, `migrate`: 9, `policy_needs_you`: 4, `reminders_health`: 2, `scam_check`: 4, `schedule_hi`: 5, `sensitive_router`: 11, `state`: 6, `upgrade_matrix`: 4; `wingman-ffi` lib: 11, `fuzz_smoke`: 1; `wingman-providers` lib: 32, `fuzz_smoke`: 6; `wingman-service` lib: 7, bins: 0, `postgres.rs`: 12 ignored).
  - `cd apps/android; .\gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin "-PskipNativeBuild=true" "-Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe"`: `BUILD SUCCESSFUL` in 1m 37s (47 actionable tasks: 21 executed, 26 up-to-date; 30 JVM unit tests passed: `BoundaryContractTest` 9, `ReminderHealthAndDiagnosticsTest` 6, `IndiaOnboardingAndProviderTest` 6, `ShareScamNeedsYouTest` 3, `StringParityTest` 1, `WingmanBriefControllerTest` 5; `lintDebug`: 0 errors; `compileDebugAndroidTestKotlin`: compiled).
  - `python scripts/check-source.py`: passed (exit 0).
  - `python scripts/evidence_map.py --check --strict`: passed (exit 0; 3 entries, 0 stale).
  - `python -m unittest tests/release/test_l1_launch_packaging.py`: passed (exit 0; 6 tests in 0.190s).
  - `python -m unittest discover -s tests/release -p "test_*.py"`: ran 60 tests with the 2 pre-existing Windows CRLF/host failures (`test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_license_evidence_hashes_real_text_and_rejects_path_escape`, documented in `docs/KNOWN_LIMITATIONS.md`).
  - `git diff --check`: passed (exit 0).
- **Limitations:**
  - Local Windows host checks only; not CI evidence.
  - Rung 1 on-device inference (llama.cpp / MLC-LLM / MediaPipe JNI) remains stubbed (`OnDeviceStatus::Unavailable` -> `KeepLocalUnavailable`); live OpenRouter network probe (B01), native `.so` rebuild (`-PskipNativeBuild=true`), CI emulator matrix (`api 26/30/34/36`, `low-ram-320dp-hi`, GMD `ciMatrix`), `cargo +nightly fuzz` libfuzzer execution, Linux CI, 12 ignored PostgreSQL tests, B06 cross-model-family review, and Play closed-track owner console/signing/privacy-URL setup (B02/B05/B12) remain pending.

## 2026-12-08 — Review fixes for Steps 1–6: Linux/Android build break and five code findings

- **Status:** `Implemented` locally on branch `SJ/brave-cartwright-a64759` (base `dae4565`); not `Tested` (no CI run of this commit yet) and not `Independently verified` (B06 still open). Main CI run `48070187599` on `dae4565` failed in `rust`, `android` and `cloud-container`; this change targets that failure.
- **Build break (reproduced, then fixed):** `crates/wingman-core/src/migrate.rs:464` `text.lines().skip(1).rev()` fails with E0277 on every unix target (`Skip<Lines>` is not double-ended). Reproduced with `cargo clippy --locked -p wingman-core --all-targets --target x86_64-linux-android -- -D warnings` (toolchain 1.100.1). The `df` parsing block was removed entirely (see finding 1).
- **Findings fixed:**
  1. *Migration lock-out risk:* the unix free-space probe spawned `df` and refused to open the database if `df` failed. It now calls `statvfs` through `rustix` (`f_bavail * f_frsize`), with no subprocess (`wingman-core` keeps `#![forbid(unsafe_code)]`; `rustix 1.1.6` was already in `Cargo.lock`, now a direct `cfg(unix)` dependency with `std,fs`). Unknown free space still fails closed, as the existing migration test requires.
  2. *Name-inferred free pricing:* `wingman-ffi` no longer marks a model `VerifiedZero` because its id ends in `:free`. Before a Rung 2 dispatch, `send_chat_with_catalog` looks the model up in the provider catalog (outside the engine and stream locks) and routes only a catalog-verified zero-price `:free` text+streaming model. Routing first runs with a provisional status only to learn whether the prompt is remote-bound; `prepare_chat_send` refuses Rung 2 (`route_changed`) unless the pricing was catalog-verified. The transport's own catalog check in `wingman-providers` remains as a second gate.
  3. *Daily limit never enforced by the router:* `nativeSend` takes a new `routeStateJson` argument with the app's persisted quota (`SharedPrefsOpenRouterQuotaStore`, already used in production; the in-memory store is only the test default). The Rust router now refuses remote requests at the limit (`free_limit_reached`) and Rung 0 fast paths keep working. Android no longer blocks every send at the limit, counts only `rung2` sends (previously every send, including local reminders, used quota) and sets the provider-limit flag only for a provider-reported limit.
  4. *One sensitive memory blocked all chat:* the router input now uses `Engine::has_sensitive_memories_matching(prompt, now)` — a sensitive memory counts only when it matches the request — instead of any sensitive memory in the database.
  5. *Weak "no network" brief test:* `daily_brief_makes_no_network_or_model_call` now walks `wingman-core`'s full dependency closure in `Cargo.lock` (all targets, transitive) for network crates and scans core sources for socket/HTTP use.
  6. *Stale launch doc:* `docs/launch/DATA_SAFETY_FORM.md` no longer lists the redaction wiring as a pre-ship blocker.
  - Also fixed: Windows-only clippy `unreachable_patterns` at `services/api/src/store.rs:102` (allowed only on non-unix). `docs/FFI_CONTRACT.md` and `docs/KNOWN_LIMITATIONS.md` updated; `releases/evidence_map.json` digests refreshed for the two `Implemented` entries whose files changed (statuses unchanged).
- **New tests:** `wingman-ffi` lib: `free_pricing_comes_from_the_catalog_not_the_model_name`, `native_send_blocks_free_named_model_whose_catalog_price_is_nonzero`, `prepare_refuses_remote_dispatch_on_unverified_pricing`, `native_send_enforces_persisted_daily_quota_in_the_router`, `route_state_json_is_strict`; the keep-local test now checks that an unrelated sensitive memory does not block. FFI send tests run offline through an injected catalog and fail if a catalog lookup happens unexpectedly. Android `openRouterQuotaResetsAt0530IstAndBlocksSilentFallback` now checks the route state passed to native, no provider flag on a local-count refusal, and an uncounted Rung 0 send at the limit.
- **Environment & checks (Windows 11 10.0.26300, rustc/cargo 1.100.1, Python 3.14.5, Microsoft JDK 21, Android SDK 36, NDK 29.0.14206865 — CI pins NDK 28.2.13676358, which is not installed locally):**
  - `cargo fmt --all -- --check`: passed.
  - `cargo clippy --locked --workspace --all-targets -- -D warnings` (host x86_64-pc-windows-gnu): passed.
  - `cargo clippy --locked --workspace --all-targets --target x86_64-linux-android -- -D warnings` and the same for `aarch64-linux-android` (NDK 29 clang via `CC_<target>`/`AR_<target>`): passed. This is the unix code path CI's Linux job compiles; it was not run on a Linux host.
  - `cargo build --locked --release -p wingman-ffi --target aarch64-linux-android` (NDK 29 linker): built `libwingman_ffi.so`; `llvm-nm -D` shows 31 `Java_io_wingman_*` exports including `nativeSend`. Not loaded on a device or emulator.
  - `cargo test --locked --workspace --lib --bins --tests`: 144 passed, 0 failed, 12 ignored (PostgreSQL).
  - `cd apps/android; .\gradlew.bat --no-daemon :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin "-PskipNativeBuild=true" "-Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe"`: `BUILD SUCCESSFUL`; 30 JVM tests passed, 0 failed; lint 0 errors; androidTest Kotlin compiled.
  - `python scripts/check-source.py`: passed. `python scripts/evidence_map.py --check --strict`: 3 entries, 0 stale.
  - `python -m unittest discover -s tests/release -p "test_*.py"`: 60 tests, the 2 pre-existing Windows CRLF failures only (reproduced on a clean `dae4565` worktree).
- **Not done / limitations:** no CI run, no Linux host, no API 26/30/34/36 emulator run, no live OpenRouter call (B01), no PostgreSQL contracts, no cargo-audit. The review's process findings stand: Steps 1–6 went to main without PRs or CI, every review was same-family, and the Step 6 routing change still needs an adversarial review from a different model family (B06). This fix also needs that review before merge.

## 2026-12-08 — L1 gate: scope-aware approval, closed track, tests, evals, CI portability and docs

- **Status:** `Implemented` locally, **pending CI** and independent review. Not `Tested` on CI. Not `Independently verified` (B06 is still open). The workstreams live on separate branches (`feat/l1-gate`, `feat/l1-ci-port`, `feat/l1-evals`, `feat/l1-limits`, plus the tests commit `b997663`). This entry documents them together. The local checks below ran on the `feat/l1-gate` worktree, which holds the D35 commits, and do not cover the other branches unless the bullet says it was reported.
- **Decision status:** D35 is recorded as `proposed`, not accepted. The design spec requires the owner to accept it in a reviewed commit, so `releases/release_scopes.json` keeps `authority.status: "proposed"`. The instruction to implement the release plan is not recorded as D35 acceptance.
- **Workstreams:**
  - *Tests (commit `b997663`):* `ReminderDeliverySuiteTest.kt` scopes each status assertion to its row (`hasAnySibling`) and drops the swipe nudge loop. `ShareAndNeedsYouUiTest.kt` asserts exact, unique strings. Review approved with low findings (the row scoping is really scoped to the device-settings panel). Not compiled or run: `androidTest` cannot compile on this Windows host.
  - *CI portability (`feat/l1-ci-port`, commit `5bb37c5`):* `.gitattributes` sets CRLF for `*.bat` and `*.cmd` and LF for `gradlew`. `fuzz-soak.yml` uses `RUSTUP_TOOLCHAIN: nightly` for `cargo-fuzz`, with no committed `fuzz/Cargo.lock`. `source_path_check` in `scripts/android_native.py` skips bare drive roots, and a new test covers backslash and drive roots. Review approved with low findings: the fuzz workflow has not run, and drive-letter case is not canonicalised.
  - *Schedule evals (`feat/l1-evals`, commit `3c44409`):* the `dedh`/`dhai` branch uses the same `har`/`every` guard as the generic branch; weekday fallback changes and a multiple-weekday check; the wrapper-stripping loop runs until no prefix matches; 3 new clarify cases; seed now 432 cases (300 unambiguous, 132 ambiguous). **Review not approved.** It reports a high-severity fail-open: a weekday followed by `ki`/`ka`/`ke` (for example "Monday ki subah 9 baje meeting") is scheduled for the next occurrence with no clarification. Two medium findings are open (conflicting relative-day and weekday anchors; multiple weekdays in a recurrence are dropped). Held-out set: 82 cases, Claude-authored, provisional.
  - *Gate (commits `6ba4f6d`, `63ed51d`):* approval schema 2 with `release_scope` and `scope_table_sha256`; `releases/release_scopes.json` (`proposed`); `scripts/prepare-closed-track.py`; `.github/workflows/closed-track.yml`; `release.yml` checks the candidate scope table against the trusted copy and sets `WINGMAN_RELEASE_CHANNEL=stable`; `build.gradle.kts` accepts `stable` and `closed-track` and errors on anything else; device-testing string and dialog line in English and Hindi. Review approved. Open medium findings: the table's `required_evidence` and item evidence are not pinned by any test; two `store_terms` are vacuous (`encryption` uses `SQLCipher`, `device_testing` uses `U5`); `disclosed_scope` is not enforced at `1.0` and `R3`. Kotlin and Gradle are not compiled.
  - *Limits (commit `afb0b2c`):* dialog-key assertions are bounded to the `KnownLimitationsDialog` body in Python and in `KnownLimitationsDialogTest.kt`. Review approved. Its listing assertion failed until this docs update added the restore and emulator lines.
  - *Docs (this entry):* `MASTER_PLAN.md` D35 row (`proposed`); `RELEASE.md` (release scope, closed-track channel, approval schema 2); `KNOWN_LIMITATIONS.md` (L1 deferral table, portability note kept open, evidence-map note); `launch/PLAY_STORE_LISTING.md` (restore-from-export and emulator lines in EN and HI, L1 deferral table); `launch/L1_CHECKLIST.md`; `launch/PRODUCTION_RELEASE_PLAN.md` (Status 2026-12-08, Phase 4 step 5 with five L1 categories and the closed-track version-code caveat). `launch/PRODUCTION_RELEASE_PLAN.md` was copied into the worktree from the main checkout.
- **Environment & checks** (Windows 11, Python 3.14, `PYTHONIOENCODING=utf-8`; pytest is not installed, so `unittest` was used):
  - Run in this session: `python -m unittest discover -s tests/release -p "test_*.py"`: 103 tests, 2 failures, `test_android_native.NativeRecipeContracts.test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_cargo_inventory.CargoInventoryContracts.test_license_evidence_hashes_real_text_and_rejects_path_escape`. Both are the known Windows CRLF and host failures in `KNOWN_LIMITATIONS.md`. The documentation tests (`test_l1_launch_packaging`, `test_release_scopes`, `test_planning_tables`, `test_closed_track`, `test_contract`) pass.
  - Run in this session: `python scripts/evidence_map.py --check --strict`: 3 entries, 0 stale, exit 0.
  - Run in this session: `python scripts/check-source.py`: passed. `git diff --check`: exit 0.
  - Reported by workstreams, not re-run here: tests, none (no local run possible); CI portability, `unittest tests.release.test_android_native` 6 OK and `unittest discover tests/release` 61 OK; schedule evals, `cargo fmt -p wingman-core --check`, `cargo clippy -p wingman-core --all-targets -- -D warnings` and `cargo test -p wingman-core` all passed; gate, 103 tests with the same 2 failures, `ast.parse` OK; limits, 61 tests with 4 failures before this docs update.
  - Not run anywhere in this session: Gradle (`:app:testDebugUnitTest`, `:app:lintDebug`, configuration for each `WINGMAN_RELEASE_CHANNEL` value), `androidTest` compile, Linux, PostgreSQL, fuzz soak, the `cargo` suite on this tree.
- **Remains:**
  - **CI (pending):** all `ci.yml` jobs on the merged tree (`rust`, `android`, `cloud-container`, `android-runtime` on API 26, 30 low-RAM, 34 and 36); the first `fuzz-soak` dispatch; the native `.so` and 16 KB alignment check; Gradle configuration for unset, `stable`, `closed-track` and invalid channel values; the `androidTest` compile.
  - **Owner actions:** B01 (live OpenRouter `:free` receipt), B02 (Play account, signing and upload key, `production` and `closed-track` environments and secrets), B05 (publisher, contacts, privacy URL, DPDP read, license), B06 (different-model-family review of the frozen candidate), B12 (12 testers for 14 days), B13 (optional Firebase Test Lab). Also: accept or reject D35, and confirm the S19 restore deferral to U3 (if import ships at L1, delete that entry).
  - **Held-out evaluation split:** the `schedule-hi` held-out set must be authored by a different model family (B06). The current 82 cases are Claude-authored and provisional.
  - **Open review findings:** the evals high and medium findings above must be fixed before the evals branch merges. Gate: two vacuous `store_terms` in `releases/release_scopes.json` can now be restored to `restore` and `emulator`/`एमुलेटर`, since the listing contains them (not changed here: it is code and data, not docs); add tests pinning `required_evidence` and the safety-item evidence; decide whether the `disclosed_scope` exemption at `1.0` and `R3` is acceptable. CI portability: fuzz soak unexercised; drive-letter case. Limits: Kotlin not built; `settings_known_limitations_summary` not updated.
  - **Windows-only tests:** the two failures above still reproduce on the merged-tree local run. Keep the portability entry open until CI or a merged-tree run shows them passing.
  - **Stale text outside docs:** `evals/schedule-hi/README.md` still shows the old counts (429 seed, 514 total). `docs/launch/L1_CHECKLIST.md` section 1 still says 180 seed cases. Neither was changed in this docs pass.

## 2026-12-09 — Phase 0 exit: PR #6 CI green

- CI run `48156260000` at `8f4bef7` (branch `SJ/brave-cartwright-a64759`, PR #6) passed every job: `rust`, `android` (native `.so` build and 16 KB ELF check included), `cloud-container`, and `android-runtime` on API 26, 30 (low-RAM 320dp, Hindi, font scale 2.0), 34 and 36. This is emulator correctness evidence only, not device performance.
- Fixes that got there: the Reminder health status label was squeezed to zero width on narrow rows (real layout bug, assertion unchanged); the share-sheet helpline selector was made unique; the low-RAM profile block moved to `scripts/android-profile-check.sh` because the emulator runner executes each script line in its own shell; the companion journey also hides the IME through `InputMethodManager`, which API 30 needed.
- The branch also carries the D35 scope-aware gate and closed-track channel (D35 authority still `proposed`), CI/portability work, the in-app L1 deferral list, and the schedule parser fail-closed hardening (seed 556 = 332 parsed + 224 clarify; held-out 82, Claude-authored, provisional). Remaining parser gaps found by review are backlog, not claimed fixed.
- Not yet: merge to `main` (owner go-ahead), owner D35/S19 decisions, B01/B02/B05/B06/B12/B13, different-family held-out split.

## 2026-12-09 — Owner decisions executed: PR #6 merged, D35 accepted, S19 restore, clarification, fuzz soak, B06 package

Branch `SJ/l1-restore-and-hardening`, draft PR #7. Owner instruction of 2026-12-09: merge PR #6 once green, accept D35, reconsider S19 (restore before public release unless blocked), refine reminder clarification, run and fix the fuzz soak, prepare the different-family review package, document owner-only actions.

- **PR #6:** merged to `main` at 2026-12-09T01:56:26Z (`322e2d9`) after CI run `48156260000` passed every job.
- **D35:** `releases/release_scopes.json` `authority.status` is now `accepted` (commit `a321f5f`). Tests that need a proposed table build one in a fixture (`proposed_table()`); the cwd-table test uses a forged table.
- **S19 restore — `Implemented`, `Tested` (CI), not `Independently verified`.** No technical blocker was found, so restore ships at L1 and the S19 deferral is removed (L1 deferrals 18 → 17).
  - Core: `crates/wingman-core/src/restore.rs`. Preview then confirm, bound by a digest, with fail-closed validation and a 32 MiB cap.
  - Merge rules:
    - Tombstones are applied last and never resurrect deleted items.
    - Expired memories are skipped.
    - A memory replaces the local copy only when its version is newer.
    - Messages are restored only into conversations the restore creates.
    - Past one-time reminders are paused; exhausted recurring ones are completed.
    - Settings can never loosen a privacy flag.
    - Profile replacement is opt-in.
  - FFI: `nativeRestorePreview` and `nativeRestore`.
  - Android: settings dialog (EN and HI), cache copy with a size cap, controller state.
  - Tests: 17 core tests, including a 500-case generated test; a fuzz smoke case; a new `fuzz_restore` target; JVM `RestoreControllerTest`; instrumented `NativeRestoreTest`.
  - Review: two same-family (Claude) review passes, with 14 findings fixed.
- **Reminder clarification — `Implemented`, `Tested`.** `crates/wingman-core/src/schedule.rs` now separates reminder content from scheduling ambiguity:
  - Units, currency, phone numbers, version-like tokens and day-part words that fit the hour are content.
  - 4-digit clock times, compact dates, glued time letters, compound ordinals, conflicting frequency words, `kaal` and `fortnight` ask for clarification.
  - Seed: 725 cases (395 parsed, 330 clarify), all pass. Held-out: 54/54 parsed and 28/28 clarify; the held-out file was not edited.
  - Review: same-family only, with 4 findings fixed.
- **Fuzz soak — executed; one failure found and resolved.**
  - Run `48209549086` (`bb04f63`, 900 s/target): `fuzz_ffi_json`, `fuzz_sse` and `fuzz_schedule` passed. **`fuzz_sensitive` failed** on `assertion failed: !debug.contains(raw)`.
  - Reproduced locally from the uploaded crash file. The cause is a **false positive in the test oracle, not a privacy leak.**
    - `RedactionResult`'s `Debug` printed `redacted_len: 1131` while the input contained the `mpin`-cued PIN `1131`.
    - All 45 detected spans were redacted. The unflagged `1131` occurrences have no word-boundary cue (`tpinmpin1131`, `55in11318`), which is the intended precision rule.
  - The oracle (fuzz target and `fuzz_smoke.rs`) now checks exact outputs, which is strictly stronger:
    - The redacted text equals the input with exactly the detected spans replaced.
    - `Debug` equals its fixed four-field shape.
    - The notice equals `notice_for_kinds`.
  - The crash input is a regression fixture: `tests/fixtures/fuzz/sensitive-debug-length-collision.bin`.
  - Run `48218467581` (`7db905f`, 840 s/target, all five targets including `fuzz_restore`): all passed, with the old oracle.
  - Targeted re-soak `48229514881` (`5f71321`, `fuzz_sensitive` and `fuzz_restore`, 900 s each) on the new oracle: both passed. An earlier dispatch, `48228943206`, was rejected by the workflow's 900 s cap before any fuzzing ran.
  - Workflow changes:
    - `cargo-fuzz` is built with stable, because locked `rustix` 0.36.5 fails on nightly.
    - A `targets` input selects which targets run.
    - Failure tails and small reproducers are printed to the job log.
- **CI fixes on PR #7:**
  - `cargo audit --deny warnings` failed because `serde`, `serde_core` and `serde_derive` 1.0.229 were yanked upstream; the lockfile is now on 1.0.230.
  - `RestoreControllerTest` tests returned `runBlocking`'s value, which JUnit rejects (`InvalidTestClassError`); they now return `Unit`.
  - CI run `48218438111` (`7db905f`) passed every job: `rust`, `android`, `cloud-container`, and `android-runtime` on API 26, 30 low-RAM, 34 and 36.
  - That emulator job runs every instrumented class except the companion journey, so `NativeRestoreTest` ran there.
  - CI run `48229278537` (`5f71321`) passed every job. API 36 first failed on a runner download (`curl: (18) transfer closed`) before any test ran; rerunning only the failed job passed.
- **Independent review support:**
  - `independent_review.reviewed_commit` lets the B06 report bind the commit it reviewed. The release commit may differ from it only in evidence-record paths, checked by `verify_review_delta`; 4 tests use temporary git repos.
  - `docs/launch/independent-review/` holds the brief, `REPORT_TEMPLATE.md` and `HELDOUT_EVAL_KIT.md`.
  - `schedule_hi.rs` gains a test that enforces provenance and size for `evals/schedule-hi/heldout_independent.json` when that file exists. Without the file the test passes and prints "NOT met".
- **B01 tooling:** `crates/wingman-providers/examples/live_receipt.rs` and `scripts/check-live-receipt.py`. Exercised only with a dummy key, which returned `Unauthorized`. No live call has been made.
- **Owner runbook:** `docs/launch/OWNER_ACTIONS.md` covers B01, B02, B05, B06, the different-family held-out split, B12 and B13: what to provide, exact commands, dependencies and acceptance criteria.
- **Local checks** (Windows 11, rustc 1.100.1, Python 3.14.5):
  - `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (189 passed, 0 failed), `cargo audit --deny warnings` (clean), `python scripts/check-source.py`, `python scripts/evidence_map.py --check --strict` (0 stale), and `python -m unittest discover -s tests/release` (119 tests, OK) all passed.
  - `fuzz/` cannot build on Windows (`libfuzzer-sys` build script); the soak is the only compile of the fuzz targets.
- **Not verified / remains:**
  - Restore and clarification have only same-family (Claude) review; **B06 is open**.
  - The `schedule-hi` held-out split is still Claude-authored and provisional.
  - No live OpenRouter receipt (B01).
  - No physical-device run; emulator results are correctness evidence only.
  - Open product question: MASTER_PLAN's "0 sensitive memories in exports/restores" versus export including memories flagged sensitive. Restore preserves the flag and does not drop such memories.
  - PR #7 is not merged; it needs the owner's go-ahead.
