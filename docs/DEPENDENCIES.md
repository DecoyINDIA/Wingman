# Dependency inventory, licenses and audit evidence

This document records the resolved development snapshot and its remaining review work. It does not select a distribution license for Wingman, give legal approval, or imply production readiness. `Cargo.lock` is authoritative for exact Rust versions; regenerate evidence after any lockfile change. Android/Gradle and container/OS dependencies require their own inventories.

## Generate the Cargo deliverables

The standard-library Python generator calls `cargo metadata --locked --format-version 1`, then performs a fresh `cargo-audit` scan with warnings denied. It checks that the lockfile did not change during collection, binds the report to that lockfile's SHA-256, and records the advisory database revision/date and scanner settings when reported. Cargo documents metadata as the workspace/resolved dependency interface.[1]

```sh
cargo install cargo-audit --version 0.23.0 --locked
python3 scripts/make-cargo-sbom.py
```

For an explicitly installed scanner:

```sh
python3 scripts/make-cargo-sbom.py --audit-bin /path/to/cargo-audit
```

`--output` changes the default `artifacts/sbom` directory. `--cargo` selects Cargo. `--offline` uses cached package sources and passes `--no-fetch` to the scanner; this mode may report no advisory commit/date and **does not establish freshness**. Use a normal fetched run for release evidence. A nonzero audit status remains a failing generator exit even though evidence files are retained. No vulnerabilities/warnings are suppressed by the generator.

| File | Meaning |
| --- | --- |
| `cargo-sbom.cdx.json` | CycloneDX 1.6 resolved Cargo package inventory, registry archive SHA-256 values, source-qualified component IDs and dependency graph |
| `CARGO_THIRD_PARTY_NOTICES.txt` | Actual UTF-8 license/notice texts found in downloaded packages, with package names, declared licenses, original relative filenames and hashes |
| `cargo-license-evidence.json` | Machine-readable declarations, collected text/hash evidence and unresolved review items |
| `cargo-audit.json` | Unmodified JSON from the actual scanner invocation |
| `cargo-audit-provenance.json` | Captured lock hash, raw report hash, scanner version/status, source commit/dirty state, advisory revision/date and settings |

The BOM uses the CycloneDX `pre-build` lifecycle. It covers the workspace's resolved default-feature graph across platforms, including build and development dependencies. This is a superset, **not an exact manifest of a shipped APK or cloud container**. Its composition is marked incomplete because Java/Android dependencies, OS packages, final binary contents and separately vendored native subcomponents are outside this Cargo inventory. A dirty working tree is identified as a snapshot rather than misrepresented as the committed release source.

Cargo license declarations are preserved. Modern expressions are recorded as expressions; legacy slash forms such as `MIT/Apache-2.0` remain named Cargo declarations rather than silently selecting or rewriting their meaning. Missing license metadata stays missing. The generator never assigns Wingman an MIT, Apache or other distribution license by inference. Cargo distinguishes declared license expressions from a `license-file`; neither is a substitute for reviewing redistribution obligations.[2]

The collector searches package directories for license/notice filenames and a manifest's explicit `license-file`, bounds text-file size, and refuses paths escaping their package. This supports notice preparation but cannot guarantee it finds every source-header notice or identifies every bundled C/assembly/data license. Release review must examine native vendored sources, license alternatives, notices and any source-distribution obligations. Credential-bearing/query-token URLs are excluded from generated external references.

## Recorded snapshot, 2026-11-28

The current generation has **246 Cargo package components** and **453 collected license/notice files**. Six inventory contract tests cover missing declarations, legacy expressions, lock/graph mismatches, duplicate name/version sources, path escape and credential-bearing URLs. The emitted file was validated against the official CycloneDX 1.6 JSON schema with a Draft 7 validator and format checks. `cyclonedx-schema-validation.json` records the specific BOM hash and downloaded schema hashes; regenerate validation whenever the BOM changes. CycloneDX publishes the format and JSON schema.[3]

The current fetched scan used `cargo-audit 0.23.0` and completed with **0 reported vulnerabilities, no warnings and exit code 0**. Its settings have no ignored advisories. The advisory database reports 1,571 records, revision `3eebb903ba6c43f60c57dc0e15fa61eef06231d1`, updated `2026-11-28T09:03:49+01:00`. The captured lockfile SHA-256 is `f5cb61df45f2eeb066a3afa208beab46a9eec71c49bf0f0a848f7f7a2574e955`. These values describe that scan, not future builds or undisclosed vulnerabilities. The raw report and provenance are the evidence; the source commit and dirty state are recorded there rather than a claim that all work was committed at capture time.

An earlier dependency choice included vulnerable bundled SQLite. The current lockfile uses `libsqlite3-sys 0.40.0`, beyond the `>=0.39.0` patched range in RUSTSEC-2026-0459. That advisory concerns possible memory disclosure when opening an attacker-controlled database/WAL pair. The upgrade does not replace database import validation, permission checks or a product security review.[4] The time-zone implementation now uses Jiff and its bundled database; obsolete Chrono selections have been removed from this lockfile.

### Selected resolved Rust packages

Declarations below are verbatim Cargo metadata. `OR` alternatives are not a choice made by this project; `AND` obligations must not be collapsed into one alternative. The complete graph and license text are in the generated deliverables.

| Package | Resolved version | Declared license |
| --- | --- | --- |
| `rusqlite` | 0.43.0 | MIT |
| `libsqlite3-sys` | 0.40.0 | MIT |
| `jiff` | 1.0.3 | Unlicense OR MIT |
| `jiff-tzdb` | 1.0.0 | Unlicense OR MIT |
| `reqwest` | 0.12.28 | MIT OR Apache-2.0 |
| `tokio` | 1.54.1 | MIT |
| `rustls` | 0.23.46 | Apache-2.0 OR ISC OR MIT |
| `ring` | 0.17.14 | Apache-2.0 AND ISC |
| `webpki-roots` | 1.0.12 | CDLA-Permissive-2.0 |
| `axum` | 0.8.9 | MIT |
| `tokio-postgres` | 0.7.18 | MIT OR Apache-2.0 |
| `serde` | 1.0.229 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 |
| `subtle` | 2.6.1 | BSD-3-Clause |
| `jni` | 0.21.1 | MIT/Apache-2.0 |

## Unresolved license items

Four first-party packages have no license declaration: `wingman-core`, `wingman-ffi`, `wingman-providers` and `wingman-service`, all `0.1.0-dev.1`. The owner must select Wingman's distribution license and confirm rights before a public production release. This implementation has not invented one.

Six downloaded third-party package archives declare licenses but contain no detected license/notice text. This finding does not mean they are unlicensed or prohibited. It means the notice collection is incomplete and the publisher's matching source/licensing must be checked before redistribution. Some packages are target-specific; determine actual shipped targets before assigning their obligations to an artifact.

| Package | Version | Cargo declaration | Review source from package metadata |
| --- | --- | --- | --- |
| `jni-sys-macros` | 0.4.1 | MIT OR Apache-2.0 | [jni-rs/jni-sys](https://github.com/jni-rs/jni-sys), source commit `64d77b7a5f119d7b55b4e2c169a4668067ff59e6` |
| `objc2-core-foundation` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | [madsmtm/objc2](https://github.com/madsmtm/objc2), source commit `7b1abfd750a2cacaea71d6a56ecfb83cb7de560b` |
| `objc2-system-configuration` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Same objc2 source commit |
| `r-efi` | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | [r-efi/r-efi](https://github.com/r-efi/r-efi), source commit `7e1b0322d31d625f81a5656096330934f9cd835d` |
| `valuable` | 0.1.1 | MIT | [tokio-rs/valuable](https://github.com/tokio-rs/valuable), source commit `9efc29b6e58cef28f6566a47aa7e142a55fead77` |
| `wasite` | 1.0.2 | Apache-2.0 OR BSL-1.0 OR MIT | [ardaku/wasite](https://github.com/ardaku/wasite), source commit `3f7d6ad926848cd52c8d2142fdb2f43ab01ae8ec` |

Commit IDs above come from the downloaded package's `.cargo_vcs_info.json`. The [exact-source follow-up supplement](licenses/README.md) now preserves actual root license texts for `jni-sys-macros`, `valuable` and `wasite`, with upstream blob hashes, file SHA-256 values and matching manifest evidence. It also preserves objc2's root policy, which explicitly raises uncertainty about Apple SDK-derived bindings; that issue remains open. The exact `r-efi` root had no license-text file, so its source/notice review also remains open.

This follow-up is not a completed external license audit and does not change the archive generator's original 10 review flags. It distinguishes verified supplemental text from unresolved legal/target decisions rather than filling gaps with generic templates. Before release, assemble applicable notices, choose supported license alternatives with the owner and verify the notice artifact matches the exact shipped dependency/target set. No Wingman distribution license has been inferred or selected.

## Maintenance procedure

Android uses checked-in strict Gradle verification with metadata verification enabled. The current baseline contains506 components/995 SHA-256 values. CI's optional public Google Maven Central mirror preserves those checks; newly observed metadata is rejected until compared with its canonical origin. The 108-component runtime Maven inventory and its OSV scan are a separate, explicitly narrower scope than the full Gradle build/test graph. CI pins `gradle/actions/setup-gradle` and selects its MIT-licensed `basic` cache provider rather than the default enhanced provider; the upstream [distribution document at the pinned revision](https://github.com/gradle/actions/blob/7ca78c16c887dc6c5f36fd6d0cb0f5c23d940e69/DISTRIBUTION.md) documents that choice.

1. Change dependencies in a coherent branch and update the lockfile with the pinned toolchain.
2. Review release notes, primary advisories, API/behavior changes and license changes. Re-run relevant core/provider/Android/service contracts.
3. Generate the Cargo inventory and a fetched audit; review new/missing declarations, native vendored code and provenance. Update this snapshot description when versions/evidence change.
4. Regenerate Android and container inventories separately, then combine them at artifact level for an official release. Do not label a Cargo-only BOM as complete Android coverage.
5. Validate the final BOM against the published schema and bind its hash, notices, audit and independent review to the release commit. Include actual artifacts in canonical release packaging; do not publish source snapshots as approved binaries.

## Sources

1. [Cargo metadata command](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html).
2. [Cargo manifest license and license-file fields](https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields).
3. [CycloneDX 1.6 format](https://cyclonedx.org/docs/1.6/json/) and [official JSON schema](https://raw.githubusercontent.com/CycloneDX/specification/1.6/schema/bom-1.6.schema.json).
4. [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459.html); [RustSec advisory database](https://github.com/RustSec/advisory-db) and [cargo-audit](https://github.com/RustSec/rustsec/tree/main/cargo-audit).

External documentation checked 2026-11-28. Package versions/declarations and audit numbers are derived from the repository's actual generated metadata/reports, not from a generic recommendation list.
