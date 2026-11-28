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

Finish actual packaged emulator tests and visual inspection; independently review the correctness-checked host FTS microbenchmark; fix any remote CI findings; reconcile documentation and candidate source; then seek independent incremental acceptance. G2 live-provider evidence and G10/G11 owner/device inputs remain blocked. Every later phase still requires its full implementation and acceptance evidence.
