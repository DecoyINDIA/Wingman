# Independent G0 plan review

**Approved for foundation implementation on 2026-11-28.** Independent reviewer GPT-6.2 Sol reviewed the plan and its revisions before application code existed in the worktree. The implementation agent authored the architecture and addressed the findings. G1–G11 remain separately gated.

## Reviewed baseline

The working branch was `feat/production-foundation`, based on `5163ccb67e80f1e84d04f57663bdb094e063f65b`. `git ls-tree --name-only HEAD` listed only `README.md`, and `git status --porcelain --untracked-files=all` listed the new documentation. The reviewed documents had yet to be committed. Their ordered SHA-256 manifest digest was `651882a4d53c72ed19e2787900b4d97e37f8ba498389716accb5ea0fe7a86288`.

```sh
sha256sum AGENTS.md docs/PRODUCT.md docs/ARCHITECTURE.md docs/DOT_PARITY.md \
  docs/research/DOT_RESEARCH.md docs/research/TECHNICAL_DISCOVERY.md \
  docs/PERFORMANCE.md docs/SECURITY.md docs/COST_MODEL.md docs/ROADMAP.md \
  docs/RELEASE.md | sha256sum
```

The plan ties provider-neutral identity, memory lifecycle, authenticated offline-phone execution, scoped tools, usage budgets and Android performance to observable delivery gates. The Dot report distinguishes documented reference behavior from hands-on verification. All Wingman parity rows remain planned at this review. The task model proposes one authority per occurrence, fenced retries and a pause for uncertain external effects. Sync specifies deletion tombstones, stale-client recovery and a deletion epoch for backup restore. These mechanisms have corresponding test requirements.

## Findings and disposition

| Finding | Severity | Resolution independently checked |
| --- | --- | --- |
| An initial provider protocol choice could be read as consumer launch eligibility. Gemini's terms constrain consumer use and unpaid personal data, directly affecting Wingman. | Blocking | Architecture, technical discovery, cost and G2 now require eligibility for the actual audience, use, region and data. Gemini consumer configuration remains disabled pending clearance. Synthetic protocol tests can proceed. G2 requires two distinct authorized, eligible live connections. OpenAI's backend key handling guidance is recorded. |
| SQLite and PostgreSQL could each reserve against the same paid billing account and exceed a shared cap. | Blocking | One authority owns reservations. For a shared account, both device and worker reserve through the cloud and paid calls stop during loss of access. Disjoint offline allowances require a separate replay-safe mechanism. Wingman limits cover its own calls. |
| The 23 scenario table alone omitted evidence ownership for documented browser takeover and audience-scoped continuity. Repository instructions also pointed to a missing release checklist. | Blocking | The roadmap assigns DP15 to G8 and DP19 to G6/G8. Product requirements and P0/P1 parity rows need dispositions and evidence alongside the 23 scenarios. The new release checklist records the prerequisites and blocked status. |

Provider findings checked against [Gemini API Additional Terms](https://ai.google.dev/gemini-api/terms) and [OpenAI API key safety guidance](https://help.openai.com/en/articles/5112595-best-practices-for-api-key-safety). Platform design checked against [WorkManager request constraints](https://developer.android.com/develop/background-work/background-tasks/persistent/getting-started/define-work), [Android Keystore](https://developer.android.com/privacy-and-security/keystore), and [16 KB page compatibility](https://developer.android.com/guide/practices/page-sizes).

## Evidence required at later gates

- Run release-build UI, startup, rendering, battery, accessibility and migration measurements on representative physical Android devices. Validate 16 KB ELF and package alignment for native libraries.
- Exercise execution ownership, leases, cancellation, uncertain external effects, account-budget concurrency and memory deletion under restart, reconnect and restore. Test a deployed worker completing authorized work with the phone powered off, then reconcile results on reconnect.
- Run two authorized live provider connections, including eligible free-tier evidence, and verify that switching preserves local companion state. Retain contract fixtures for protocol failure modes.
- Produce and verify official signed APK and AAB with owner-provisioned signing, provenance, security findings and their dispositions. Independently review the exact candidate revision and all release evidence before approving G11.
