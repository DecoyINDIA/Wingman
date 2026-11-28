# Engineering and maintenance SOP

1. Read AGENTS, execution ledger, related ADR and existing implementation. Define behavior and failure-path acceptance before editing. Create a short-lived branch from current main.
2. Make a cohesive change. Keep state provider-independent, secrets separate, deterministic policy outside the model and migrations additive. Do not replace functioning code without evidence.
3. Run targeted tests and required CI checks; record exact outputs and constraints. Independent agent reviews requirements/code/tests. Fix confirmed findings and resubmit.
4. Update public docs/parity/status from evidence; never fill a status from UI appearance. Merge a verified increment, then continue the roadmap. Production release follows RELEASE only.

## Change recipes

| Change | Required procedure |
|---|---|
| Provider | verify current terms/pricing/data rules; model/capability discovery; protocol/error/stream/cancel fixtures; scope secret/endpoint; cost denial tests; two live tests with approved account before claim |
| Tool/integration | trusted schema/risk/timeout/retry/environment; OAuth/permissions; canonical args/approval binding; revocation and injection tests; receipt/reconciliation for effects |
| Memory schema | migration from realistic prior data, backup restore, FTS/vector/tombstone consistency, optimistic conflicts, export version; no destructive startup reset |
| Dependency | official source/compatibility/license/advisory review; pinned lock update; native ABI16KB/build/tests and size checks |
| Android component | lifecycle/state restore, accessibility/text scale, min/current API, permission denial, process death, off-main IO, battery/performance |
| Cloud | migration deploy order, auth scope, queue fencing, idempotency/outbox, single budget authority, TLS/secrets, readiness/rollback/restore test |
| Failure investigation | capture safe IDs/timings/normalized errors; protect personal data; reproduce deterministic case; fix cause; add a meaningful regression |
| Release | exact commit+version+changelog, all gates/evidence, protected official signing, APK/AAB+SBOM/checksums/metadata, install/upgrade checks, canonical GitHub Release |
| Rollback | pause risky dispatch; preserve receipts; restore compatible binary or isolated tested backup; never blindly downgrade a destructive schema or replay external effects |

## Downloads integration

The canonical release owns immutable assets and a machine-readable `release-manifest.json`. Xolver resolves the latest verified stable release of `DecoyINDIA/Wingman`, validates schema/channel/platform/checksums and links to those assets. Draft/prerelease/development artifacts must not replace stable downloads. The publisher updates code/tag/release once; the website discovers that release. Metadata format and validation script must be tested before launch.
