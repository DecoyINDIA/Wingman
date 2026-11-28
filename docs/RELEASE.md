# Release status and checklist

**Production release: BLOCKED.** No signed official APK/AAB, no deployed production cloud and no G11 approval exist at this baseline. Development builds must identify themselves as development. Main may contain independently reviewed increments without implying the whole product is releasable.

## Required release evidence

- G0–G10 accepted with reproducible artifacts and independent review; all 23 scenarios in `ROADMAP.md` plus P0/P1 parity scope resolved.
- Two live, eligible authorized providers; tested free-account configuration and pricing/data-use restrictions documented.
- Physical low/mid Android devices meet performance/battery/accessibility budgets; API26/current API behavior and ARM64/x86_64 native16KB alignment tested.
- Cloud phone-off/reconnection, permissions, scoped secrets, isolation, backup restore, kill switch and external-effect recovery demonstrated.
- No unresolved critical/high security findings; independent reviewer names model, scope and exact source commit.
- Publisher identity, privacy policy/contact, distribution license, dependency notices, store data-safety/account-deletion declarations approved by owner.
- Long-lived signing/upload identity injected through protected environment. Never commit keys or substitute a generated debug key for official signing.
- Version/changelog and API/data migrations reviewed. APK and AAB, SHA-256 checksums, SBOM, container image digest and deployment instructions created in canonical repository workflow.
- Release metadata validates canonical repository, tag, source commit, version, channel, artifact URL/checksum/size/platform/ABI and review evidence. Xolver can consume the metadata from GitHub Releases without replacing links manually.

## Intended workflow

Build/test candidate branch → independent review → merge verified source → select exact source commit and proposed tag → protected signing/build → install/upgrade/signature/checksum verification → owner-controlled production environment gate → create the tag at the approved commit and publish the canonical GitHub Release → verify downloads and metadata → staged store submission. Do not create the tag before dispatch: the publication job creates it after validation and refuses an existing tag. The publication workflow must fail closed if evidence or protected signing inputs are missing.

Owner has authorized preparing the product and repository. Missing credentials, signing identities, paid resources and legal selections remain explicit blockers; do all nonblocked work before asking for them. No production release may be created merely to make the checklist look complete.


## Implemented protected workflow

`.github/workflows/release.yml` is manual dispatch from canonical `main`, with exact `source_commit` and stable `tag` inputs. It is authored and independently reviewed, but has not been executed with production credentials. The workflow is not proof that repository environment/branch/tag protections have been configured.

The build/sign job has read-only repository permissions. It checks out trusted release validation code at the workflow revision and separately checks out the candidate. Before executing candidate code, trusted validation checks the owner-controlled external approval, evidence hashes, main ancestry and a successful main CI run for the exact commit. It rebuilds/tests, generates Rust/Android dependency evidence, loads the owner's signing identity, verifies native provenance, APK signature/fingerprint/version/non-debug state/16 KB alignment, and strictly verifies AAB entries against the expected public certificate. It uploads immutable candidate artifacts for the next job and removes temporary signing material.

A separate protected publication job receives repository write permission. It revalidates the external approval, manifest, package/evidence hashes and checksum inventory, creates the exact commit tag atomically, refuses an existing tag, and rechecks it before publishing. Only a whitelisted public approval projection is attached, not arbitrary extra fields from the protected record. A tag or draft left after a failure requires explicit inspection/reconciliation; the automation never force-replaces it.

### External approval, not a self-referential committed file

`releases/gates.json` is a visible **blocked status record**. Do not set a file inside a commit to that same commit's SHA: changing the file changes the commit. The real approval is created after review and stored separately as the protected environment secret `WINGMAN_RELEASE_APPROVAL_JSON`. It must contain:

- Schema1, canonical repository, `production_ready:true`, exact 40-character source commit, stable version tag, strictly increasing Android version code and expected owner certificate SHA-256.
- All G0–G11 set to passed, an empty blocker list, and S01–S23 set to passed.
- A passed independent production review naming that exact source and a repository evidence report.
- Exactly seven checksum-bound evidence categories: independent_review, security_review, end_to_end, device_performance, battery, live_providers and cloud_offline_sync. Every evidence file must be nonempty, stay inside the reviewed tree, and match its SHA-256.

The checked-in development record does not satisfy these conditions. Unit fixtures exercising acceptance do not count as an approval.

### Owner-controlled production environment

Configure the GitHub `production` environment with required reviewers, self-approval restrictions where supported, main-only deployment rules and protected release tags. Limit who can change release workflows, secrets and approvals. Configure these secrets directly in that protected environment; do not paste signing keys or API keys into issues, commits or chat:

| Secret | Purpose |
| --- | --- |
| WINGMAN_RELEASE_APPROVAL_JSON | Independently approved exact-source public release record, stored outside source |
| WINGMAN_ANDROID_KEYSTORE_BASE64 | Base64 of the long-lived owner-controlled signing/upload store |
| WINGMAN_ANDROID_STORE_PASSWORD | Store password |
| WINGMAN_ANDROID_KEY_ALIAS | Approved signing alias |
| WINGMAN_ANDROID_KEY_PASSWORD | Private-key password |

The app build also accepts `WINGMAN_ANDROID_KEYSTORE` as a temporary file path in the runner. `WINGMAN_VERSION_NAME` and `WINGMAN_VERSION_CODE` are derived only from the validated release record. No official key has been generated or provisioned by this task. Play App Signing/upload-key decisions and publisher/legal details remain owner prerequisites.

## Stable download contract for Xolver

The versioned manifest is schema1. It binds canonical repository, stable channel/tag/version, source SHA, signing certificate fingerprint and both Android formats with immutable GitHub asset URL, SHA-256, byte size, ABIs and minimum API26. `scripts/release_contract.py` and its tests reject noncanonical URLs, unsafe versions, missing artifacts and invalid integrity metadata.

| Item | Stable naming/behavior |
| --- | --- |
| Canonical repository | DecoyINDIA/Wingman |
| Stable tag | vMAJOR.MINOR.PATCH |
| Installable official APK | Wingman-{version}-android-universal-signed.apk |
| Play bundle | Wingman-{version}-android.aab |
| Discovery file | release-manifest.json |
| Integrity list | SHA256SUMS |
| Additional evidence | Rust/Android SBOMs, notices, advisory provenance and public approval/evidence reports |

A future Xolver allowlist entry can query canonical GitHub Releases and select only published, verified stable assets matching that naming contract. Draft, prerelease, debug and unsigned packages must remain ineligible. No Wingman entry has been added to Xolver and no stable release currently exists. Container images are currently built from source; canonical versioned image publication remains part of G11.

Primary references: [GitHub environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments), [JDK21 strict JAR verification](https://docs.oracle.com/en/java/javase/21/docs/specs/man/jarsigner.html), [Android signing](https://developer.android.com/studio/publish/app-signing).
