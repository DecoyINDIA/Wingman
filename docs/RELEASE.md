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

Build/test candidate branch → independent review → merge verified source → tag candidate → protected signing/build → install/upgrade/signature/checksum verification → owner-controlled production environment gate → publish canonical GitHub Release → verify downloads and metadata → staged store submission. The publication workflow must fail closed if evidence or protected signing inputs are missing.

Owner has authorized preparing the product and repository. Missing credentials, signing identities, paid resources and legal selections remain explicit blockers; do all nonblocked work before asking for them. No production release may be created merely to make the checklist look complete.
