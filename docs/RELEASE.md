# Release status and checklist

**Production release: BLOCKED.** No signed official APK/AAB, no deployed production cloud and no G11 approval exist at this baseline. Development builds must identify themselves as development. Main may contain independently reviewed increments without implying the whole product is releasable.

## Required release evidence

These are the full-scope (`1.0` and `R3`) requirements. Other scopes (L1, U1–U5) use the scope table described in "Release scope (D35)" below.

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

### Release scope (D35)

Status: implemented and green in CI (merged in PR #6). The owner accepted D35 on 2026-12-09, so `releases/release_scopes.json` carries `"authority": {"decision_id": "D35", "status": "accepted"}`. Independent review of the gate is part of B06.

- **Scopes:** `L1`, `U1`, `U2`, `U3`, `U4`, `U5`, `1.0` and `R3`. Scope `1.0` means today's rule, with every gate G0–G11 and scenario S01–S23 passed and no deferrals. It is the same bar as `R3`. The MASTER_PLAN phrase "1.0 complete" (D27, section 5.3) means scope `U5`, which is accepted with the D08 items still deferred.
- **Scope table, `releases/release_scopes.json`:** lists the scopes and the required evidence per scope, the evidence each gate and scenario needs, the never-deferrable items, and every permitted deferral (item, optional part, scope, decision ID and target release). Decisions it may cite are D08, D27, D28 and D32. D09 and D15 are superseded and cannot be used. The table is validated on load; any defect raises an error.
- **Where it is loaded from:** `scripts/release_contract.py` loads the table from the trusted tooling checkout that the workflow runs (`release-tools`, at the workflow revision), never from the candidate source. The build-release step also checks that the candidate's table equals the trusted copy, and fails with "candidate scope table differs from trusted release tooling" otherwise. The canonical digest is the SHA-256 of the parsed object serialised with sorted keys, separators `,` and `:` and ASCII output, so CRLF and LF files give the same digest.
- **Approval record, schema 2:** the record must contain `schema_version: 2` (schema 1 fails closed), `release_scope`, `scope_table_sha256`, every gate and scenario as an item object, and `independent_review.release_scope`, which the reviewer must attest. Item shapes are strict: `passed` takes `evidence` and optional `deferred_parts`; `deferred` takes exactly `status`, `decision_id` and `target_release`. Any other status fails.
- **Evidence:** L1 through U4 require five categories: `device_performance`, `end_to_end`, `independent_review`, `live_providers` and `security_review`. U5 adds `battery`. `1.0` and `R3` require all seven, which also adds `cloud_offline_sync`. Battery cannot exist without a physical device (D28), and cloud sync cannot exist before R3 (D08).
- **Disclosure rule:** for non-full scopes, `disclosed_scope` in the table must equal `release_scope`, so a source tree that discloses L1 cannot approve U1. The check does not apply to `1.0` or `R3`, so a full-scope approval does not bind the in-app known-limitations text. The owner should confirm this exemption.
- **Owner acceptance:** a non-full scope fails while `authority.status` is `proposed`. Only the owner may change this field, in a reviewed commit. It was set to `accepted` on 2026-12-09 on the owner's explicit instruction; reverting it to `proposed` blocks every non-full approval again.
- **Outputs:** `approval.json` and `RELEASE_NOTES.md` record the scope. For non-full scopes, the release notes list each passed item and one line per deferral (`item[.part] -> target (decision)`), with a pointer to the in-app known limitations. The release manifest (schema 1, read by Xolver) is unchanged.
- **Owner decision on the deferral list:** L1 defers nine of twelve gates. Only G0, G1 and G10 pass, so the owner should accept that knowingly. The full L1 list is in `docs/KNOWN_LIMITATIONS.md`, section "L1 deferrals (D35)".
- **S19 restore:** restore from an export ships at L1, so there is no `S19.restore` deferral and S19 is never deferrable. S19 still needs `end_to_end` evidence and independent review before it can be recorded as passed.

## Closed-track channel (D35)

The closed track is a separate, manually dispatched workflow, `.github/workflows/closed-track.yml`. It produces a signed Android App Bundle for manual upload to the Play closed track, which the D31 closed test needs. It never creates a tag, a GitHub Release, a `release-manifest.json` or an approval record, so Xolver cannot consume it.

- **Stable workflow:** `release.yml` remains stable-only. Its tests assert that it contains no `closed`.
- **Dispatch (owner):** GitHub Actions, workflow `closed-track`, "Run workflow" on `main`. Inputs: `source_commit` (40 lowercase hex), `base_version` (MAJOR.MINOR.PATCH, with no leading `v`) and `version_code` (a positive integer above every code already uploaded). There is no `tag` input.
- **Version name:** `<base_version>-closed.<version_code>`, for example `1.0.0-closed.3`. Gradle reads `WINGMAN_RELEASE_CHANNEL=closed-track` and accepts only that version pattern. Stable versions are rejected on this channel, and any other channel value is an error.
- **Permissions:** the workflow and its single job are `contents: read` (plus `actions: read`). The platform therefore prevents tag or release creation, and the workflow contains no `gh release`, `git/refs`, `--latest`, approval secret or stable-manifest step.
- **Steps:** validate inputs, check that `source_commit` is an ancestor of `main` and that main CI passed for that commit, run the same source recheck as release, run the Gradle tasks for the closed track, run `verify-android-native.py`, run `scripts/prepare-closed-track.py` against the upload certificate, and upload one artifact named `wingman-closed-track-<run_id>` with 7-day retention. The keystore is removed in an `if: always()` step.
- **Output:** `prepare-closed-track.py` writes exactly three files: the `.aab`, `closed-track-metadata.json` and `CLOSED_TRACK_SHA256SUMS`. It does not write an APK, `release-manifest.json`, `approval.json` or `SHA256SUMS`. The metadata's distribution is `play-closed-track-manual-upload-only`, with `not_a_release: true`.
- **Owner setup:** create a GitHub environment named `closed-track` with required reviewers and main-only deployment. Add the four keystore secrets, which are the same upload key used by `production` because Play needs one upload key across tracks. Add the variable `WINGMAN_UPLOAD_CERTIFICATE_SHA256`. The environment must not hold `WINGMAN_RELEASE_APPROVAL_JSON`.
- **Upload (owner):** download the artifact and upload the AAB to the Play closed track by hand. Agents never use the Play account.
- **Upgrade and version-code notes:** real tester data sits on closed-track schemas, so they count as released for the D33 upgrade matrix. The production `version_code` must exceed every closed-track code uploaded. Play enforces this on upload, but the contract cannot check it.
- **Signing caveat:** under Play App Signing, the GitHub-release APK is signed with the upload key, while Play-installed copies carry Google's app-signing key. A sideloaded install and a Play install cannot update each other.

## External approval, not a self-referential committed file

`releases/gates.json` is a visible **blocked status record**. Do not set a file inside a commit to that same commit's SHA: changing the file changes the commit. The real approval is created after review and stored separately as the protected environment secret `WINGMAN_RELEASE_APPROVAL_JSON`. It must contain:

- Schema 2 (`schema_version` is the integer 2), canonical repository, `release_scope` (one of L1, U1–U5, `1.0`, R3), `scope_table_sha256`, `production_ready:true`, exact 40-character source commit, stable version tag, strictly increasing Android version code and expected owner certificate SHA-256. See "Release scope (D35)" above.
- Every gate G0–G11 and scenario S01–S23 as one item object, with exactly those keys: `passed` (with evidence, optionally `deferred_parts`) or `deferred` (with decision ID and target release). At `1.0` and `R3` nothing may be deferred. At other scopes only the table's permitted deferrals are accepted. An empty blocker list.
- A passed independent production review naming that exact source, the release scope and a repository evidence report.
- Checksum-bound evidence records whose categories cover the scope's required set: L1 to U4 need independent_review, security_review, end_to_end, device_performance and live_providers; U5 adds battery; `1.0` and R3 need all seven, which also includes cloud_offline_sync. Every evidence file must be nonempty, stay inside the reviewed tree, and match its SHA-256.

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
