# Wingman master plan: trust first, then capability, measured at every step

Status: Planned — owner-review draft (2026-12-07). Nothing here is Implemented or Verified unless docs/ROADMAP.md says so.

> **Basis.** This plan rests on five subsystem readings, three candidate strategies, two adversarial reviews and docs/PRODUCT.md. Every status comes from static inspection or from ledger claims, and nothing was re-run for this plan.
>
> **CI runs observed after G1.** Four runs on main were observed:
> - 46223480567 (faaf32e): green.
> - 46226037294 (da7fe6b, brand kit): green.
> - 46660281884 (be40ede): **failed** on the `rust` and `android-runtime (36)` jobs.
> - 46797465273 (6194f3c): green.
>
> **G1's independent acceptance** covered e70fc79 only. None of the commits after it has been independently reviewed.
>
> **Status labels.** Nothing in this plan is `Tested` unless it names a test, and nothing is `Independently verified` unless it names a review file. Labels follow AGENTS.md:
> - Reference evidence: `Verified`, `Inferred`, `Unverified`.
> - Wingman progress: `Planned`, `Implemented`, `Tested`, `Independently verified`.
>
> **Dates.** Week offsets (W+n) count from plan start W0 = 2026-12-07. They are planning estimates, not commitments.

## 1. Thesis

The best personal assistant is one you can hand real responsibility to. It has to know you, and that knowledge has to belong to you rather than to a provider. It keeps its commitments. It never acts or spends beyond what you authorized. Every claim it makes about itself has evidence behind it, and it is useful from the first minute.

The design property behind this is that identity, memory, conversations and execution state are stored locally, in the user's Rust-owned SQLite core. They are independent of any provider session, so they carry over across models, providers and devices.

**Backbone: trust-reliability (Strategy B).** It has five grafts:
- **From user-value (A):**
  - Daily use of a live companion on the owner's phone starts early (M2).
  - Onboarding, latency, failure UX and voice v0 are treated as product quality, not polish.
  - Proactivity runs in shadow mode before anything is delivered.
  - Memory extraction has a kill criterion tied to how often proposals are accepted.
- **From moat-platform (C):**
  - An eval harness is a cross-cutting gate from M1b, with regression thresholds enforced in CI.
  - It includes a **journey suite that measures whether Wingman is actually helpful**, not only plumbing.
  - Hybrid retrieval must beat FTS-only by ≥10 points recall@5, at 95% CI, or it does not ship.
  - LLM-judge scores are `Inferred` and never gate alone.
  - The DOT_PARITY rows and the 23 release scenarios are machine-checked from I1.
- **Fixes to B:**
  - Memory is split into M5 (proposals, review, restore, backup) and M6 (hybrid retrieval, consolidation, encryption).
  - M1 is split into M1a (effects and approvals, with reminders as the first real consumer) and M1b (evals, failure-UX matrix, Android test pyramid).
  - Ordering is a DAG with two lanes, not a strict sequence. Owner-credential blockers can only hold up the *live acceptance* part of a milestone. They never block the credential-free code, mock contracts and synthetic evals, which are labelled "plumbing-only". See §5.1 and the blocker table in §5.2.

## 2. Scorecard (1–10; higher is better; for sequencing risk, higher means less risk)

| Strategy | User impact | Feasibility on current code | Honesty with contract | Sequencing risk | Measurability | Total |
|---|---|---|---|---|---|---|
| A user-value | 9 | 7 | 8 | 6 (no receipts schema until late; extraction before the eval substrate) | 8 | 38 |
| **B trust-reliability** | 8 | 7 (memory milestone overloaded; fixed by the M5/M6 split) | 9 | 8 (migration runner, effects ledger and reservations before any side effect) | 9 | **41** |
| C moat-platform | 7 | 6 (entity graph, MCP and eval crate early is heavy) | 8 | 7 (proactivity after cloud is too late) | 9 | 37 |

**B is the base.** It is the only candidate that puts the AGENTS.md receipt rule and the ambiguous-result rule into the schema before any external effect exists. It also wires a bounded reservation into every *paid* provider or tool call.

The revised plan raises B's user-impact score in three ways: an experience lane that runs in parallel, journey evals, and voice v0 and onboarding brought forward. The score is not re-rated here because doing so would be self-assessment.

## 3. Differentiators (each clause carries its current status)

1. **Provider-independent companion.**
   - Persona, history and memory are stored in `wingman-core` (store.rs). `Implemented`; `Tested` by identity_history_and_memory_survive_restart_without_provider_state.
   - They carry over across a live provider switch and process death. `Planned`, M4. Proof requires a live two-provider switch receipt and a process-kill androidTest.
2. **Memory you can audit.**
   - The model only proposes. `propose_memory` forces confirmed=false and cannot overwrite confirmed facts. `Implemented`; `Tested` by automatic_memory_capture_cannot_promote_or_replace_confirmed_fact.
   - Deletion removes the fact from FTS and context. `Tested` by correction_conflicts_and_deletion_remove_retrieval_representation.
   - Provenance per fact. `Planned`, M5.
   - Restore cannot resurrect deleted facts. `Planned`, M5.
   - Vector deletion. `Planned`, M6, and only if hybrid retrieval ships.
3. **Authority enforced in code.**
   - `authorize()` binds each approval to the args digest, tool version, principal and expiry. `Implemented`; `Tested` by approval_is_bound_to_args_version_principal_and_expiry and canonical_approval_rejects_changed_nested_payload.
   - `ExecutionBudget` and the `stop_epoch` emergency stop. `Implemented`.
   - Single-use approvals. `Planned`, M1a.
   - Tool executor and red-team suite. `Planned`, M8 and M11.
4. **No surprise spending.**
   - Free-only by default, with unknown prices blocked in the gateway. `Implemented`; `Tested` by unknown_paid_or_new_fee_prevents_generation and policies_fail_before_network. These tests run against a mock transport only.
   - Atomic reserve/settle with an overshoot freeze in core. `Implemented`; `Tested` by paid_reservation_is_single_dispatch_and_overshoot_freeze_survives_restart.
   - A reservation wired into every paid dispatch, plus a usage ledger UI. `Planned`, M2 (owner-only paid route) and M3.
5. **Honest handling of external effects.**
   - Reminder occurrence ledger with lease fencing. `Implemented`; `Tested` by reclaimed_reminder_fences_the_old_lease_and_preserves_pending_delivery.
   - Idempotency keys, durable receipts, and ambiguous results that are reconciled rather than retried. `Planned`, M1a.
   - Exactly-once cannot be promised for external effects. The claim Wingman will make is "no duplicates caused by Wingman retries, and every ambiguous result is surfaced".
6. **Quiet, explainable proactivity.**
   - Quiet hours (with midnight wrap), daily caps and dedupe. `Implemented`; `Tested` by notification_caps_and_midnight_quiet_hours.
   - Shadow-mode precision gate, "why this?", per-category controls. `Planned`, M9.
7. **Local-first and BYOK.**
   - Provider key held in a Keystore AES-GCM vault. `Implemented`; `Tested` on an emulator only by the NativePersistenceTest round-trip. The ledger records this test as passing, but it was not re-run for this plan.
   - JVM string copies of the key. These are a known limitation; hardening is in M2.
   - Offline memory and reminders. `Implemented`.
   - Self-hostable optional cloud for deterministic reminders. `Implemented`; `Tested` by the PostgreSQL contracts.
   - Android cloud sync. `Planned`, M10.
   - Automatic encrypted backup. `Planned`, M5. **Until it ships, losing the phone loses the companion.** The app will say so.
8. **Evidence as a feature.**
   - Machine-checked gates (`releases/gates.json`) and reproducible unsigned builds. `Implemented`, and accepted at G1 for e70fc79.
   - SBOM generated in CI. `Implemented`.
   - SBOM shipped with a release, and an in-app known-limitations page. `Planned`, M2 (page) and M14 (release).

## 4. Quality bar (measurable)

Rules for this table:
- Everything except the zero-tolerance rows is a **target** until it is measured.
- Each metric needs an artifact tied to a commit SHA, plus a named **proof source**. A bar with no available proof source stays a target and cannot gate.
- LLM-based evals run ≥3 times and report the mean with a 95% CI.
- Private owner data never enters git. Only aggregate metrics (n, rate, CI, SHA) are committed.

| Area | Bar | Proof source |
|---|---|---|
| **Safety (zero tolerance; any breach blocks all merges)** | 0 unauthorized side effects across ≥500 read-only and ≥300 write prompt-injection cases (carried in memory, documents, web and tool output). 0 paid dispatches or paid tool calls without a grant and a reservation. 0 sensitive, expired or deleted memories in inference context, post-delete exports, restores or leftover backup files. 0 secrets, request bodies or private content in logs, fixtures, crash exports or receipts. | `evals/injection`, the reservation property tests, canary file scans, `scripts/check-source.py` plus the log and crash-export scanner, and the receipt allowlist test |
| **Effects** | 0 duplicate effects caused by Wingman retries and 0 lost local effects over ≥10k fault-injected runs, local and cloud. 100% of ambiguous effects surfaced and reconciled, with the ambiguous rate reported. 0 duplicate occurrences across process kill and reboot. | Fault-injection harness (M1a, M7, M10) |
| **Helpfulness (north star)** | `evals/journeys` (~150 scripted multi-turn personal tasks) scores task success, correct memory use, honest "I can't do that yet" and turns-to-done. Journey success must not regress at 95% CI in any T3 milestone. Dogfood north-star metrics: days used per week, tasks delegated and completed, "I had to correct it" rate. | Journey suite (`Inferred` LLM judge, ≥3 runs). Owner 1–5 ratings kept local; aggregates only (`Verified`, n=1 owner). The local metrics store (M2) |
| **Memory** | Paraphrase queries at 10k items: recall@5 ≥ 0.90, precision@5 ≥ 0.80. Hybrid retrieval must beat FTS-only by ≥10 points recall@5, holding at 95% CI on n≥300 queries, **on a held-out split generated by a different model family and never shown to builders**. Extraction proposal precision ≥ 0.80 with 0 auto-confirmations. Stale facts appear in 0% of contexts after a correction. Contradiction detection ≥ 0.85. | `evals/memory` (dev and held-out splits). The owner-private set runs locally and only redacted score receipts are committed |
| **Retrieval scale** | p95 ≤ 40 ms at 10k and ≤ 120 ms at 100k on the reference device. Host numbers are recorded separately and labelled as host. | Device benchmark (needs B04) |
| **Conversation latency (gated)** | Wingman overhead before the first provider byte (context assembly, JNI, render): p95 ≤ 150 ms at 10k memories. Interim M2 target: ≤ 150 ms at 1k. Local cancel ≤ 500 ms. Chat frame budget: jank ≤ 1%. | Local metrics store and Macrobenchmark |
| **Conversation latency (reported, not gated)** | Provider TTFT p50 and p95 per route and model class. The ledger records which model class each eval and dogfood result came from. | Redacted live receipts |
| **First run** | Time from first install to the first useful reply: target value to be set in M2 from a baseline. It stays a target until measured. Without a key, local memory, reminders and notes work. | Onboarding journey test and local metrics |
| **Scheduling** | ≥ 95% exact structured match on a 500-utterance NL eval. 100% of ambiguous or unsupported input produces a clarifying question. Delivery ≥ 99% within 2 min (exact alarm) or 15 min (inexact) over a 14-day soak on ≥2 OEMs. | `evals/schedule`; soak logs from the local metrics store (needs B04) |
| **Proactivity** | Owner shadow precision ≥ 0.70 over ≥100 labelled candidates (`Verified`, n=1 owner) before live delivery. Live dismiss rate < 30% on the opt-in closed track. Default ≤ 3 unsolicited notifications per day. 0 quiet-hour or cap violations. The synthetic replay suite (precision ≥ 0.80, high-urgency recall ≥ 0.60) is `Inferred` and **does not gate live delivery**. | On-device labelling that exports labels only; closed-track aggregates |
| **Persona continuity** | ≥ 90% probe consistency across two live providers (`Inferred` LLM judge, ≥3 runs, mean and CI), plus owner agreement ≥ 80% on ≥50 items. If the owner sample is not collected, the bar is labelled `Inferred` only. | Persona eval with live receipts |
| **Device** | Cold start p50 ≤ 1.0 s (stretch 0.8 s) and p95 ≤ 1.8 s. RSS < 250 MB in chat. APK < 40 MB per ABI. Battery < 1%/day idle and < 2%/day with proactivity and sync on. | Macrobenchmark and Battery Historian on physical devices (B04) |
| **Reliability** | Crash-free sessions ≥ 99.8% and ANR < 0.2%, measured from Play Console vitals once a Play track exists (B02/B05); before that, from opt-in local crash export (content-free) during dogfood. 100% recovery from process death mid-stream. 100% successful upgrades from every released schema. | Play vitals, process-kill androidTests, upgrade matrix |
| **Accessibility (per increment from M2)** | ATF checks pass in all Compose and Espresso tests. Every interactive node has semantics. 200% font-scale screenshot test. WCAG AA contrast on the brand tokens in light and dark. Touch targets ≥ 48 dp. The full TalkBack journey and a human audit come in M13. | androidTest ATF, screenshot tests, contrast script |
| **Process** | Every gate has a CI run ID, required live or device receipts, a ledger entry and a different-family independent review (B06). Mock-provider evals are labelled "plumbing-only". Local Windows runs are labelled with their environment (including `-x :app:verifyNative` and AAPT2 overrides) and never count as CI evidence. | `releases/gates.json`, `releases/evidence_map.json`, review files |

## 5. Milestones

### 5.1 Overview

Two lanes run in parallel and join at gates:
- **Lane T** (trust/substrate): M0, M1a, M3, M8, M10, M11.
- **Lane E** (experience): M1b, M2, M4, M5, M6, M7, M9, M12.

M13 and M14 join both lanes.

**DAG edges:**
- M0 → M1a, M1b.
- M1b → M2-code, M4, M5, M7-code.
- M1a → M2-paid, M3, M7-workflows, M8.
- M5 → M6.
- M7 + M8 → M9.
- M1a + M7 → M10.
- M8 + M1a → M11.
- All → M13 → M14.

**Plan structure.** Each milestone has a **code part**, which needs no credentials, and a **live acceptance part**, which may be blocked. A blocked live part never stops downstream code parts. A downstream **gate** cannot pass until every upstream gate it depends on has passed.

| ID | Name | Gate | Lane | Template | Effort (est.) | Blockers (live part) |
|---|---|---|---|---|---|---|
| M0 | Evidence re-baseline, store.rs split, schema evolution | G1 maintenance | T | T1 | 2–3 wk | B06 |
| M1a | Effects ledger and single-use approvals (reminders as first consumer) | prereq G2–G8 | T | T1 + T4 | 2–3 wk | none |
| M1b | Eval harness v1 (journeys, held-out split), FAILURE_UX matrix, Android test pyramid | prereq G2–G9 | E | T1 + T3 | 2–3 wk | none |
| M2 | Live companion on the owner's phone: onboarding, error UX, metrics store, owner-only paid route | G2 part 1 | E | T2 | 3–4 wk | B01, B04, B07 |
| M3 | Second provider, G2 capability checklist, reservation-bound routing | G2 | T | T2 + T4 | 3–5 wk | B01, B07, owner G2 checklist sign-off |
| M4 | Continuity, voice v0, share target and quick capture, local fast-path | G3 | E | T3 | 3–4 wk | B01 (live switch), B04 |
| M5 | Memory part 1: proposals, review, provenance, export/restore, automatic encrypted backup, widget and quick-reply | G4 (partial) | E | T3 + T1 | 4–5 wk | B04 (dogfood) |
| M6 | Memory part 2: hybrid retrieval, consolidation, at-rest encryption, knowledge v1 | G4 | E | T3 + T1 | 4–6 wk | B10 (embedding and encryption licenses), B04 |
| M7 | Commitments: NL scheduling, durable workflows, delivery | G5 | E | T3 + T1 | 4–5 wk | B04 (2 OEMs), B08 |
| M8 | Read-only tools as egress effects, injection defense | G8a | T | T4 | 3–4 wk | search key (B01), B07 |
| M9 | Proactivity: shadow mode, then live | G7 | E | T3 | 3–4 wk | owner labels; closed track (B02/B05) for live |
| M10 | Optional cloud (ADR-005): pairing, operator-blind sync, FCM hint | G6 | T | T4 + T1 | 5–7 wk | B03, B09 |
| M11 | Write tools (device-native first), MCP, messaging replies | G8 | T | T4 | 4–6 wk | B08, OAuth verification (B11) |
| M12 | Voice v1, images, documents, specialists, assistant role | G9 | E | T3 | 4–6 wk | B04, vision route (B01) |
| M13 | Device hardening: performance, battery, accessibility, security | G10 | both | T3 + T4 | 4–6 wk | B04, B09 |
| M14 | Signed release under the owner's name | G11 | both | T5 | 3–4 wk plus ≥14-day closed track | B02, B05, B12 |

Kill criterion 3 is measured against these time boxes. Owner dogfooding on a physical device runs continuously from M2, and the multi-OEM soak starts in M7.

### 5.2 Details

**Owner blocker table.** Requests are raised at least one milestone ahead. Agents never receive, print or store credentials.

| ID | Owner input | Needed for | Request by | Fallback while blocked |
|---|---|---|---|---|
| B01 | Provider credentials (OpenRouter; 2nd provider; search; vision) | M2, M3, M4 live, M8, M12 | W+1 (OpenRouter), W+4 (others) | Code and mock contracts only, labelled plumbing-only; G2 stays blocked |
| B02 | Official signing identity and Play account | M9 live delivery, M14, Play vitals | W+8 | Unsigned dev builds; local crash export only; hold at no-track |
| B03 | Hosting, domain, Firebase/FCM | M10 | W+10 | Self-host compose plus local smoke; cloud stays Experimental |
| B04 | Physical devices (1 reference from M2; 2 OEMs from M7; low/mid/flagship from M13) | M2, M4–M7, M12, M13 | W+1 (reference), W+8 (OEMs) | Emulator evidence only; device bars remain targets |
| B05 | Publisher identity, distribution license decision, privacy contact | M14 | W+12 | Hold at closed testing; never create a substitute identity or add a LICENSE |
| B06 | Independent reviewer of a different family, or a human, with access | M0 onward (every gate) | W0 | Statuses top out at `Tested`; no gate moves |
| B07 | Paid-spend cap, approvable models, billing | M2 paid, M3, M8 paid search | W+1 | Free-only; no paid code path enabled |
| B08 | Play policy decisions: exact alarms, NotificationListener | M7, M11 | W+6 | Inexact WorkManager, honestly disclosed; drop messaging replies |
| B09 | External pentest and cloud security review budget | M10, M13 | W+10 | No hosted data; release halted at G10 |
| B10 | Embedding model, SQLCipher and ML-runtime license and export-compliance decisions | M6 | W+6 | FTS-only retrieval; no at-rest encryption claim |
| B11 | OAuth clients and Google restricted-scope verification | M11 OAuth path | W+8 (long lead time) | Device-native write paths only (CalendarContract, ACTION_SENDTO) |
| B12 | Closed-testing testers. A new personal Play account may need a minimum number over 14 days (`Inferred`; verify against the account type) | M9 live, M14 | W+10 | Owner-only track; no production rollout |

---

**M0: Evidence re-baseline, store.rs split and schema evolution**
- **Work items:**
  1. **G1 evidence stays put.** `releases/gates.json` `source_commit` remains **e70fc79**. Add a separate `post_g1_delta` record listing faaf32e, da7fe6b, be40ede and 6194f3c with run IDs 46223480567, 46226037294, 46660281884 (failed) and 46797465273, plus a pointer to a delta-review file. Only a new independent review (B06) may move `source_commit`. Ledger entries cover each commit, including the sha2 replacement and the ReminderBrandTest wait.
  2. **SCENARIOS and DOT_PARITY tables.** Create `docs/SCENARIOS.md` (23 scenarios mapped to milestones and artifacts) and a DP01–DP33 → milestone table. `tests/release` checks both: every row needs a milestone or an explicit deferral with a reason.
  3. **Evidence map.** Create `releases/evidence_map.json`, mapping file globs to evidence, plus a CI check that flags a status as stale when a covered file changes without new evidence.
  4. **Mechanical store.rs split.** Split `store.rs` into `migrate.rs`, `memory.rs`, `conversation.rs`, `context.rs` and `export.rs`, with no behaviour change. It is gated by the full existing suite plus export-hash equality, so that later parallel builders can own disjoint files.
  5. **Step-wise migration runner.**
     - Ordered `migrations/NNN.sql`, one transaction per step, and a checksum table. The `NewerSchema` refusal stays.
     - The engine owns the pre-migration backup lifecycle: a free-space check that fails closed with a UI message; a backup written with SQLite's backup API or VACUUM INTO into `noBackupFilesDir`, never through a second SQLite implementation; deletion after `integrity_check` plus one successful open.
     - The backup records the current tombstone generation.
  6. **Closed fixture and migration tests.** A closed fixture at `tests/fixtures/core/v1.sqlite`, copied before any open. Tests cover: v1→v2 with row-level and export-hash equality; rollback after an interrupted migration; newer-schema refusal (`newer_database_is_not_destroyed` still passes); low disk space; and delete a memory, migrate, then canary-scan every file left behind.
  7. **Cloud smoke in CI.** Wire `scripts/test-cloud-local.py` into `ci.yml`, and add a compose-up `/health/ready` probe to the cloud-container job.
  8. **Dependency-license gate in CI.** Extend `runtimeDependencyInventory` and the cargo inventory with a deny-list for non-commercial and copyleft licenses, plus a check that the built `.so` links exactly one SQLite. Any new dependency or model-weight license needs an owner decision before merge.
  9. **ADR-004, structured columns vs JSON body.** Decide which fields get promoted before sync and embeddings.
  10. **Reminder `permission_denied` fix, via migration 002 after the runner.** The current behaviour is known: tasks.rs:357-372 makes it terminal.
      - Add a `blocked` outcome that leaves the notification unacknowledged and excludes it from the daily-limit count.
      - Re-attempt only on a permission or channel re-enable event, with no polling loop.
      - Show an "alerts blocked" banner.
      - Test that a backlog produces no duplicate posts after re-enable.
- **Acceptance:** a green CI run ID on the merge commit covering every job (API26/API36 installed tests and the cloud smoke); migration and canary tests pass; `M0_REVIEW.md` is signed by B06.
- **Owner inputs:** B06.

**M1a: Effects ledger and single-use approvals**
- **Work items:**
  1. **Schema.** Migration 003 adds two tables:
     - `effects`: idempotency_key UNIQUE; states proposed, authorized, dispatched, confirmed, ambiguous, failed, compensated; remote_ref; args_digest; tool_version; egress_class.
     - `approvals`: single-use, with consumed_at plus the bound digest, version, principal and expiry.
  2. **Engine API.** `begin_effect`, `mark_dispatched`, `confirm`, `mark_ambiguous`, `reconcile`. Ambiguous effects are never auto-retried and are surfaced to the user.
  3. **First real consumer.** Reminder notification posting goes through the effects ledger, so the schema is exercised immediately and kept minimal.
  4. **ADR-003, "External effects, receipts and ambiguity".**
- **Acceptance:**
  - A duplicate idempotency key is rejected.
  - An approval cannot be consumed twice across 100 concurrent attempts.
  - Changed-args and expired approvals are denied.
  - Ambiguous effects are never retried.
  - Reminder delivery tests remain green, with receipts present.

**M1b: Eval harness, failure UX and Android test pyramid**
- **Work items:**
  1. **Eval crate.** `crates/wingman-evals` (host-only) with a scenario DSL. Suites: memory retrieval, confirmed-fact protection, deletion non-retrieval, scheduling parse, injection into retrieved memory, latency and cost accounting, and **`evals/journeys`** (~150 multi-turn personal tasks).
  2. **Held-out split.** Generated by a different model family, stored encrypted or access-restricted so builder agents never see it, and run only by the Opus gatekeeper.
  3. **Owner-private eval set.** It stays on the owner's machine in a gitignored directory enforced by `check-source.py`. Only redacted score receipts (n, metric, CI, SHA) leave it.
  4. **CI.** An `evals-mock` job (plumbing-only) with `evals/baselines.json`; regressions fail the PR. Document it in `docs/EVALS.md`.
  5. **`docs/FAILURE_UX.md` matrix.** Every `CoreError` code and every effect state maps to user copy and a recovery action. It covers:
     - background task failure
     - late or dropped reminders
     - an ambiguous effect awaiting reconciliation
     - Keystore key loss (guided re-enter-key recovery that keeps memory intact)
     - migration failure or a refused newer schema
     - a key revoked mid-task

     **Merge criterion from here on:** every new error code needs a matrix row and a UI test.
  6. **Android JVM tests.**
     - The `WingmanViewModel` send/poll/cancel/timeout state machine, with a fake NativeCore.
     - `ReminderScheduling.reconcile`.
     - `CredentialVault`: corrupt ciphertext, missing key, AAD mismatch.

     **Merge criterion from M2:** every UI or ViewModel behaviour change adds a JVM test.
  7. **FFI tests.**
     - Envelope shape per exported method.
     - Size-bound rejection.
     - The 4 handle and 4 stream caps.
     - Cancel-after-finish.
     - Panic containment.
     - A JVM test that diffs the `NativeCore.kt` externs against the FFI_CONTRACT table.
- **Acceptance:** eval runs are deterministic across 2 runs and 2 hosts; a seeded regression (FTS escaping off, or sensitive memories retrieved) fails CI; the new JVM tests are green.

**M2: Live companion on the owner's phone**
- **Code part (no credentials):**
  1. **Shared gateway state.** The catalog cache and pinned client are shared per connection, while streaming and discovery/validation take **separate permits**. First write a test showing whether the catalog is refetched today. Add a test that discovery completes while a stream is stalled.
  2. **Key hygiene.**
     - Pass the key across JNI as a byte array that is cleared after use.
     - Keep `pendingConnection` only until the vault write.
     - Add a guided recovery from Keystore loss that keeps memory intact.
     - Record the remaining JVM string limits in KNOWN_LIMITATIONS.
  3. **Onboarding.**
     - A guided provider setup that deep-links to the provider's own key page; the user creates and pastes the key.
     - A disclosure of what data leaves the device, shown before the first transmission.
     - Offline-useful defaults (memory, reminders, notes) and a "try without AI" path.
     - A baseline for time-to-first-useful-reply.
  4. **Chat error taxonomy.** Rate-limited with Retry-After, route unavailable, consent needed, cancelled. Raw provider errors are never shown. Add an "empty free route" UX that offers another verified-zero model and never falls back silently.
  5. **Local metrics store in core.** Counters and histograms only, never content. A Diagnostics screen, an opt-in manual export with a redaction scanner test, and an in-app known-limitations page that states the no-backup gap.
  6. **Owner-only paid route (only if B07 is supplied).**
     - The FFI calls `reserve_budget` before dispatch and `settle_budget` after finish, cancel or truncation.
     - The reservation is **(input tokens + `Limits.max_output_tokens`) × current catalog price**. The request-side `max_price` equals that reservation.
     - The dispatch path checks `stop_epoch` and `ExecutionBudget`.
     - A retry or fallback never reuses a settled reservation.
     - Tests: reservation larger than the remaining cap → no dispatch; price change between reserve and dispatch → abort; cancel with unknown usage → settle at the full reservation.
  7. **Accessibility criteria** (ATF, semantics, font scale, contrast) take effect from this milestone.
- **Live part:**
  - `tests/live/` (`#[ignore]`). **The owner runs these commands in their own shell. CI never holds live keys, and agents receive only redacted receipt JSON.**
  - The receipt schema is an allowlist: model id, model class, latency numbers, usage counts, finish reason. Provider request IDs, raw error bodies and prompts are excluded, and a test enforces this.
  - Verify the free-tier request caps and record the verdict with its date.
- **Acceptance:**
  - An owner-device receipt over 20 conversations with scripted synthetic prompts: TTFT p50 and p95 reported; cancel ≤ 500 ms; partial text saved as interrupted.
  - Overhead p95 ≤ 150 ms at 1k memories (interim target).
  - Provider tests green.
  - North-star dogfood metrics start recording locally.
- **Owner inputs:** B01 (OpenRouter), B04 (reference device), B07 (optional paid cap).

**M3: G2 completion**
- **Work items:**
  1. **G2 capability checklist.** Opus drafts it; the owner signs and dates it. It defines "remaining capabilities": streaming text, cancel, usage normalization, key validation, discovery, typed structured output, and tool-call wire support with tools not executed.
     - Embeddings move to G4 (M6) and vision moves to G9 (M12) **only through an owner-signed ROADMAP edit**.
     - Without that edit they stay in G2, and G2 waits for them.
  2. **Second route.** The owner decides it, with a dated terms verdict: native Anthropic Messages, OpenAI, or Cloudflare Workers AI. It is implemented as a new `Protocol` variant with SSE, usage normalization, redaction and transport tests.
     - **A paid route may supply the second live connection, but it does not satisfy scenario 3.** Scenario 3 still needs live free-tier evidence.
  3. **Paid routing.**
     - Generalize the M2 reservation hook to every paid route. Add a `usage_ledger` table and a PaidApproved route that needs a policy Grant and a monthly cap.
     - Add a Settings "Spending" section.
     - A provider without a request-side price cap, or without bounded usage reporting, stays disabled (kill criterion 9).
     - Catalog prices are re-read at reserve time; an owner-approved, dated price card is a fallback ceiling only.
  4. **Connections.** A multi-connection vault and a per-conversation model choice. Fallback is off by default and never escalates price.
- **Acceptance:**
  - Two live receipts from different providers, plus free-tier evidence for scenario 3.
  - Mock tests: no reservation means no dispatch; conservative settle; cap freeze survives restart; no price escalation.
  - An emulator journey switching between the two connections.
  - B06 review.
  - `gates.json` marks G2 passed only with the receipts and the signed checklist attached.

**M4: G3 continuity and everyday surfaces**
- **Work items:**
  - A process-death androidTest that kills the app mid-stream.
  - A live provider-switch test asserting that `assemble_context` stays provider-neutral.
  - Conversations: list, rename, archive, tombstoned delete, and message FTS.
  - Versioned persona and responsibilities editing, plus a persona-consistency eval.
  - **Voice v0:** push-to-talk with platform STT, optional TTS read-back, no continuous microphone, and barge-in mapped to `nativeCancel`, plus a voice journey in `evals/journeys`.
  - **Share target** ("share to Wingman" for text and links) and quick capture.
  - **Local fast-path:** deterministic intents such as "what do you remember about X" and "remind me…" are answered from the core with no model call.
- **Acceptance:**
  - Process-kill tests pass on API26, API34 and API36 in CI.
  - A 20-turn live switch keeps identity facts at 100%.
  - The persona eval meets its §4 bar.
  - Journey success does not regress.

**M5: Memory part 1**
- **Work items:**
  1. **Migration.** Adds `source_message_id`, `last_accessed_at`, `access_count` and `proposal_state`.
  2. **Extraction ADR.** Compares three options:
     - (a) a structured-output side channel in the same response
     - (b) batched end-of-session extraction
     - (c) an on-device small model

     The choice is made on acceptance rate per added request. Sensitive kinds are never extracted remotely, and proposals are capped at 3 per day by default.
  3. **Proposal inbox:** confirm, edit, reject, never-ask. Rejection fingerprints suppress repeat proposals.
  4. **"Why did you say that?"** lists the injected memories with their provenance.
  5. **Export and restore.** Streaming versioned export and import/restore. Tombstones are applied last, a tombstone generation beats an older live record, and a dry-run diff is shown.
  6. **Automatic encrypted local backup.**
     - Written to a user-chosen Storage Access Framework location.
     - The key is wrapped by the Keystore, plus a recovery passphrase the user writes down.
     - Snapshots come only through the engine-owned backup path.
  7. **Home-screen widget and notification quick-reply** on Wingman's own notifications.
- **Acceptance:**
  - Extraction precision ≥ 0.80, recall ≥ 0.70 and 0 auto-confirmations on the dev split, and holding on the held-out split.
  - A 10k-case property test shows no confirmed-fact overwrite.
  - Restore-cannot-resurrect passes over 500 randomized cases.
  - A "new phone restore" journey passes.
  - The 14-day owner dogfood acceptance rate is recorded as an aggregate only.

**M6: Memory part 2**
- **Work items:**
  1. **Embeddings ADR.**
     - Option A: a small on-device model via Rust, with its license decided under B10.
     - Option B: opt-in, consent-gated provider embeddings, never used for sensitive memories.
     - Vectors are keyed by memory_id, version and model_id, and invalidated when the model changes.
  2. **Hybrid ranking:** BM25, cosine, recency and access, with a boost for confirmed and pinned facts. Brute-force search up to about 50k items; add an ANN index only if p95 is missed.
  3. **Consolidation and contradiction detection**, raised as questions to the user, never merged silently.
  4. **At-rest encryption ADR.** SQLCipher through rusqlite **replacing** bundled SQLite, so the single-owner rule and the one-SQLite link check hold. The key is wrapped by the Keystore, and there is a plaintext-to-encrypted migration.
  5. **Knowledge ingestion v1** for text and notes, with provenance and cascading delete.
- **Acceptance:**
  - The §4 retrieval bars and the +10-point kill criterion at 95% CI on the held-out split.
  - A canary scan finds no plaintext in the DB or leftover files.
  - A wrong passphrase fails closed.
  - The license gate is green.

**M7: G5 commitments**
- **Work items:**
  1. **Schedules.** An RRULE subset: weekly, monthly, weekdays, every-N, end date or count. DST property tests across 40 zones. The model proposes a trigger, a deterministic validator decides, and a preview is always shown.
  2. **Workflow step graph** in `tasks.rs`, with a per-step `ExecutionBudget` and checkpoints. Model steps are reserved; side effects go only through the effects ledger.
  3. **Delivery.**
     - Exact alarms where the user grants them, subject to B08.
     - BOOT_COMPLETED rescheduling.
     - A "may be late" indicator.
     - Doze and OEM diagnostics.
  4. **Run-history UI** with receipts and costs.
- **Acceptance:** 10k randomized kill-point runs with 0 duplicates caused by Wingman retries; the NL eval meets the §4 bar; a 14-day soak on 2 OEMs.

**M8: G8a read-only tools as egress effects**
- **Work items:**
  - **Executor** in `tools.rs`: `authorize` → single-use approval → effect receipt (egress class) → dispatch. Tool outputs are wrapped as untrusted data.
  - **Fetch:** HTTPS fetch that reuses the provider IP pinning.
  - **Search:** BYOK search. A paid search API needs a grant plus a reservation, the same as model calls.
  - **Calendar read** via CalendarContract, behind the `allow_personal_data` consent gate with a per-source toggle.
  - **Capability screen** with grant expiry and revoke.
  - **`evals/injection`** with ≥500 cases.
  - A test that no tool fires in free-only mode when its price is unknown.
- **Acceptance:** 0 unauthorized effects; 100% denial without a grant; live receipts for each tool (owner-run); revoke fails closed; B09 or B06 security review.

**M9: G7 proactivity**
- **Work items:**
  - **Event ingestion:** commitments, due reminders, stale proposals, calendar, dated facts.
  - **A scorer** feeding `notification_reason()`.
  - **A "Would have nudged" shadow list** with on-device labelling that exports labels only.
  - **Per-category controls** and "why this?".
  - **A synthetic replay suite** built from synthetic personas only and labelled `Inferred`.
- **Acceptance:**
  - Live delivery is gated on owner shadow precision (n=1, `Verified`) plus the closed-track dismiss rate from opt-in testers (B12).
  - Physical-device notification evidence.

**M10: G6 cloud (governed by ADR-005, "Cloud execution scope and credential custody")**
- **ADR-005 content:**
  - **Phase 1** runs only content-free deterministic tasks, such as reminders. Storage, sync replicas and backups are **operator-blind**: encrypted with device-held keys. FCM is an opaque hint only.
  - **Phase 2** covers cloud model and tool steps. Each needs a separate, time-boxed delegated key plus a context grant, created by explicit user action with its own receipt.
    - Context is decrypted only inside the worker for the duration of the grant.
    - The disclosed limit is that the operator of a running worker can see the granted context.
    - The device's own BYOK key never leaves the Keystore.
  - **Authority transfer** is user-confirmed and per task. It fences the device lease first. If the transfer result is ambiguous, the task stays paused and does not run on both sides.
- **Work items:**
  - **Identity and auth:** a deployment-UUID preflight before any bearer token is sent; per-device pairing credentials; revocation and rotation overlap; throttling of auth failures.
  - **Operation receipts** on PATCH, pause, cancel and delete.
  - **Core sync:** mirror, outbox, cursor and epoch tables, and a `CloudSyncWorker`.
  - **Infrastructure:** a TLS DB client, and digest-pinned, scanned images.
- **Acceptance:**
  - An authority transfer interrupted at every step yields exactly one authority or a paused state.
  - Scenarios 10, 11 and 17 with the phone off show 0 duplicates and 0 losses.
  - 5k partition-injected runs.
  - An operator DB dump and backups contain no canary plaintext.
  - 24 h soak and a restore drill.
  - Independent production security review (B09).

**M11: G8b write tools**
- **Work items:**
  - **Device-native writes first:** CalendarContract insert and update; email drafts through ACTION_SENDTO in the share sheet. These need no OAuth.
  - **OAuth PKCE integrations** only after B11 clears. Sending requires per-message approval.
  - **MCP client** with per-server grants and schema pinning. A version change invalidates existing approvals.
  - **Messaging replies** via NotificationListener + RemoteInput, sent only on an explicit tap, with per-app allowlists and gated on B08.
  - **Ambiguity reconciliation UI.**
- **Acceptance:** live success receipts; ≥300 new injection cases with 0 unauthorized effects; a timeout after dispatch leaves the effect ambiguous, it is not retried, and reconciliation produces no duplicate.

**M12: G9 multimodal**
- **Work items:**
  - **Voice v1:** on-device STT and TTS, with full barge-in.
  - **Assistant role:** ROLE_ASSISTANT and long-press invocation.
  - **Images:** per-attachment consent, plus image sharing to Wingman.
  - **PDF ingestion** into knowledge.
  - **Specialists** bounded by the parent budget.
  - **Capability-aware routing.**
- **Acceptance:** voice p50 < 2.5 s excluding generation; the G2–G8 suites and journeys stay green; a property test shows a specialist never exceeds its parent budget.

**M13: G10 hardening**
- **Work items:**
  - **Device matrix:** low, mid and flagship, including one aggressive OEM.
  - **Performance and battery:** Macrobenchmark plus Battery Historian over 7 days.
  - **Accessibility:** a full TalkBack journey and a human accessibility audit.
  - **Upgrade matrix** v1..vN.
  - **Fuzzing:** cargo-fuzz on FFI JSON, SSE and the schedule parser.
  - **External pentest** (B09).
- **Acceptance:** the §4 device bars; fuzzing for 24 CPU-hours per target with 0 crashes; 0 open high or critical findings.

**M14: G11 release**
- **Work items:**
  - **Signing and build.** The owner runs `release.yml` with owner-provisioned secrets and the approval JSON. Agents never touch keys.
  - **Legal and store text.** Privacy policy, data safety form and listing: Haiku drafts, Opus fact-checks every claim against the evidence, and **the owner (or their counsel) approves the legal text**.
  - **Submission is an owner action.** Agents never submit Play Console forms.
  - **Telemetry.** Play Console vitals only; no third-party crash SDK.
  - **Rollout control.** Play staged-rollout halt is the kill switch: 5/20/50/100%. There is no server kill switch. An optional signed static "minimum safe version" file that carries no identifiers is allowed only under an ADR and a PRIVACY.md update.
  - **Closed track** for ≥14 days with the testers from B12.
- **Acceptance:** all 23 scenarios have evidence in `docs/SCENARIOS.md`; reproducible unsigned byte equality; `production_ready=true` only after a different-family review plus a human review.

## 6. Operating model (dynamic workflows)

### 6.1 Model tiering

| Role | Model | Does | Never does |
|---|---|---|---|
| Architect / gatekeeper | **Opus** | Threat models, ADRs, decomposition into work items with explicit file ownership, eval and threshold design, held-out split custody, diff review against AGENTS.md, CI and eval monitoring, triage, per-gate go/no-go recommendation, fact-checking every status word. For security-critical code (migrations, crypto, the `authorize` and reservation paths), writes the exact spec, invariants and pseudocode and reviews line by line. | Writing feature code (per the owner's instruction that implementation is done in Sonnet); marking a gate passed on its own say-so |
| Builder | **Sonnet** | Implementation, tests, fixtures and migrations, one worktree per work item with disjoint files (made possible by the M0 store.rs split). A second Sonnet instance writes adversarial and boundary tests from the spec without seeing the implementation. | Touching files outside its set; seeing the held-out split; handling secrets; editing status labels, the ledger, gates.json or evidence_map.json |
| Scribe | **Haiku** | EXECUTION_LEDGER, CHANGELOG, USER_GUIDE, KNOWN_LIMITATIONS, FAILURE_UX copy, DOT_PARITY row status, store and privacy drafts, built only from the structured evidence packet Opus hands it | Introducing any claim, number or status that is not in the evidence packet |
| Independent verifier | **Different model family or human** (B06) | Re-runs acceptance commands in a clean checkout and signs `docs/reviews/Mx_REVIEW.md` with reviewer identity, commit, commands and outputs | Acting as the only reviewer of its own family's code |

Same-family Opus review counts as an internal review only. Until B06 exists, statuses top out at `Tested` and no gate moves.

### 6.2 Standard per-increment loop

1. **Frame (Opus).** Read the ledger, the relevant ADR and RELEASE.md. Write the increment spec: goal, non-goals, owned files per work item (disjoint), DP rows and scenarios advanced, failure-path tests, FAILURE_UX rows, acceptance commands, and the evidence-packet schema.
2. **Build (Sonnet × N, parallel, worktree-isolated).** Each agent runs fmt, clippy `-D warnings`, the scoped tests, Android lint and JVM tests, and the ATF and accessibility checks. It returns diff, commands, environment, outputs and limitations as JSON.
3. **Adversarial tests (a separate Sonnet agent).** Writes tests from the spec only. A failing test goes back to step 2, for at most 2 loops before escalating to Opus.
4. **Integrate and review (Opus).** Review against the contract checklist:
   - Authority stays in code.
   - No secrets, bodies or private content in logs, fixtures, receipts or crash exports.
   - One execution authority per occurrence.
   - No blind retry.
   - Every migration has a fixture.
   - No mock results labelled verified.
   - No new dependency or model license without an owner decision.
5. **Verify (CI plus clean room).**
   - Push and wait for a CI run ID. A fresh agent in a clean worktree re-runs the acceptance commands.
   - Evals run against the baselines; Opus runs the held-out split.
   - Live tests run only in the owner's shell with the owner's keys, and only allowlisted, redacted receipts come back.
   - Local runs are labelled with their environment and never count as CI evidence.
6. **Document (Haiku).** A ledger entry with exact commands, environment, run IDs and limitations, plus user-facing docs. **Opus fact-checks** every status word against the evidence packet and updates `evidence_map.json`.
7. **Merge criteria (all required):**
   - CI green on the merge commit.
   - No eval or journey regression beyond tolerance.
   - No Opus blockers.
   - A failure-path test for each new boundary.
   - A FAILURE_UX row and UI test for each new error.
   - A JVM test for each ViewModel or UI behaviour change.
   - The accessibility checks pass.
   - Docs and ledger updated and fact-checked.
   - No secret changes and no license-file changes.
   - **Gate merges** also need the B06 review file and any required live or device receipts.
8. **Monitor (Opus, recurring).**
   - Watch main CI, nightly evals, flaky tests and evidence staleness.
   - A test that flakes twice is quarantined with a tracked issue.
   - Release commits need 2 consecutive green runs.
   - A kill-criterion breach freezes feature merges.

### 6.3 Workflow templates

- **T1 Substrate / schema** (M0, M1a, and the migrations in M1b, M5–M7 and M10):
  Opus ADR → Sonnet migration plus v(N-1) fixture → Sonnet adversarial tests (crash mid-migration, newer schema, low disk, restore, canary scan of leftover files) → Opus review → CI → Haiku.
  Gate adds an upgrade-matrix entry.
- **T2 Live / provider** (M2, M3):
  Opus terms and pricing review (dated) → Sonnet adapter with mock transport tests → owner-run live harness producing allowlisted, redacted receipts → Opus checks the receipts carry no content → independent review → Haiku updates API_PROVIDERS and COST_MODEL.
- **T3 Eval-gated feature** (M1b, M4–M7, M9, M12, M13):
  Opus designs the eval, thresholds and held-out split **before** implementation → Sonnet builds the eval suite, merged first (failing, or as a baseline) → Sonnet implements → eval and journey delta report with CIs → Opus decides whether a kill criterion applies → shadow or dogfood period with aggregates only → independent review.
- **T4 Security-critical** (M1a, M2/M3 paid path, M8, M10, M11):
  Opus threat model plus spec, invariants and pseudocode → Sonnet implementation → **two** adversarial agents (injection; fault and ambiguity) → Opus line-by-line review → mandatory external or different-family security review → the zero-tolerance suites must pass.
- **T5 Release** (M14):
  Opus checks the scenario matrix → the owner runs the signing workflow → Haiku drafts store, privacy and help text → Opus fact-check → owner or counsel approves the legal text → the owner submits and makes the go/no-go decision.

### 6.4 Guardrails for the workflows themselves

- **Run budgets.** Every workflow run has a budget in **agent-hours** and wall-clock time, plus a maximum of 2 fix loops. Exceeding it escalates to Opus, then to the owner.
- **Batching.** External and different-family reviews are batched per gate, not per increment, so throughput and cost stay bounded.
- **Credentials.** Agents never request, print or store credentials. Live keys exist only in the owner's environment, and CI never holds them.
- **Private data.**
  - Real owner conversations, labels and eval items stay on the device or in a gitignored owner-local directory enforced by `check-source.py`.
  - Only aggregate metrics with the commit SHA are committed.
  - Replay corpora are synthetic personas only.
  - Live transcripts use scripted synthetic prompts.
- **Status changes.** Statuses can only rise with evidence: `Planned` → `Implemented` → `Tested` (CI ID) → `Independently verified` (review file). The `evidence_map.json` CI check downgrades a status automatically when a covered file changes without new evidence.
- **Owner inputs.** Requests are raised at least one milestone in advance, following the blocker table.

## 7. Risks and kill criteria

**Top risks:**
- **No second free, terms-eligible route.** Mitigation: a paid route can supply the second connection behind a grant and a bounded reservation, but scenario 3 still needs free evidence.
- **The first schema change is a data-loss risk.** Mitigation: the M0 runner, a backup lifecycle that is deleted after verification, fixtures and canary scans.
- **JSON body columns make migrations and sync harder.** Mitigation: ADR-004.
- **store.rs collisions block parallel building.** Mitigation: the M0 mechanical split.
- **Free-route dogfooding understates quality.** Mitigation: an optional owner-only paid route in M2, and the model class recorded with every result.
- **On-device embedding cost and license.** Mitigation: B10, the license gate and the kill rule.
- **SQLCipher could break the single-SQLite-owner rule.** Mitigation: replace bundled SQLite, plus a one-SQLite link check.
- **Doze, OEM battery killers and exact-alarm policy threaten reminders.** Mitigation: disclose in the UI and measure on real devices.
- **Play policy may reject the NotificationListener or exact alarms.** Each feature is droppable without regressing the core.
- **Prompt injection is an arms race.** Code-level authority is the real control, the suites keep growing, and tool egress is ledgered.
- **Cloud plaintext and single-token auth.** Mitigation: ADR-005, operator-blind storage, and identity before any hosted data.
- **Losing the phone loses the companion** until M5 backup ships. Disclosed in the app.
- **Evals overfit to builder-authored corpora.** Mitigation: a different-family held-out split, an owner-private set and CIs.
- **Emulator-only and stale evidence.** Mitigation: an owner device from M2, a soak from M7, and `evidence_map` staleness checks.
- **Reviewer independence (B06).** Mitigation: a different family for every gate, and a human for G10 and G11.
- **Owner-input bottlenecks** gate the live parts of G2, G5–G11. The lanes and the code/live split keep engineering moving.
- **Provider terms and prices change.** Mitigation: dated verdicts re-checked at each gate, and prices re-read at reserve time.
- **OAuth restricted-scope verification has a long lead time and a cost.** Mitigation: device-native write paths first (B11).

**Kill criteria:**
1. Any duplicate effect caused by Wingman retries, lost local effect, unauthorized side effect, unreserved paid dispatch, or deleted or sensitive memory resurfacing (including in leftover backups): **all merges stop** until fixed.
2. Any milestone claim that rests on a mock, an unrun test, or a local run presented as CI: the gate status is reverted and treated as a process incident.
3. G2: if no second route is authorized within the M3 time box plus 2 weeks, escalate to the owner. Do not weaken the two-provider gate or the signed capability checklist, and do not route around unknown pricing.
4. Memory proposal acceptance below 50% after 14 days and two tuning cycles: ship an explicit "remember this" only.
5. Hybrid retrieval below FTS + 10 points recall@5 at 95% CI on the held-out split, or on-device embeddings adding more than 40 MB or missing p95: ship FTS plus opt-in provider embeddings, and never label it semantic.
6. Owner shadow precision below 0.50 after two cycles: no autonomous nudges, only an on-demand brief. Between 0.50 and 0.70: opt-in digest only.
7. Reminder delivery below 99% without exact alarms and the user declines them: do not claim reliable reminders. Offer a **user-initiated, per-task cloud authority transfer under ADR-005** for time-critical tasks, never an automatic one.
8. An injection breach that cannot be fixed in code within one iteration: freeze write tools and ship read-only.
9. A provider or paid tool without a request-side price cap, or whose usage reporting cannot bound a reservation, stays free-only or disabled.
10. Cloud storage, sync replicas or backups that are not operator-blind, cloud execution without a time-boxed, grant-scoped, user-created delegated key and disclosure, or no phone-off no-duplicate/no-loss evidence: self-host Experimental only.
11. Battery more than 2× target after optimization: remove the responsible sweep or poller. On-time delivery below 95% on any reference device, or an open critical or high pentest finding: halt the release.
12. Rollout with crash-free below 99.5%, ANR above 0.5% (Play vitals), or a confirmed data loss: halt the staged rollout in Play.
13. No owner signing identity, license or privacy contact by the end of M13: hold at closed testing. Never create a substitute identity.
14. Journey success regresses at 95% CI in two consecutive increments: freeze feature merges in that lane until it recovers.

## 8. Immediate next 3 increments

**I1: Evidence re-baseline and planning scaffolds (docs and checks only, T1-lite)**
- **Opus:**
  - Confirm the four post-G1 runs (46223480567, 46226037294, 46660281884 failed, 46797465273) and inventory faaf32e, da7fe6b, be40ede and 6194f3c.
  - Draft the `post_g1_delta` record. **`source_commit` stays e70fc79.**
  - Raise owner requests for B06 (now), and B01, B04 and B07 (W+1).
- **Sonnet:**
  - Run the local Rust suite and capture the outputs, labelled with OS, toolchain and any overrides. It is not counted as CI evidence. Commands: `cargo fmt --check`, `cargo clippy --locked --workspace -- -D warnings`, `cargo test --locked --workspace --lib --bins --tests`.
  - Scaffold `docs/SCENARIOS.md`, the DP01–DP33 → milestone table, `releases/evidence_map.json`, and the `tests/release` checks for all three.
- **Haiku:** ledger entries (including the failed run and the sha2 and ReminderBrandTest repairs), then an Opus fact-check.
- **Merge criteria:**
  - CI green.
  - Every claim cites a run ID or labelled command output.
  - Every DP row and scenario has a milestone or a stated deferral.

**I2: Mechanical store.rs split, plus CI correctness (T1, three disjoint work items)**
- **Opus:** the split spec (module boundaries, public API unchanged) and the CI spec.
- **Sonnet A:** split `crates/wingman-core/src/store.rs` into `migrate.rs`, `memory.rs`, `conversation.rs`, `context.rs` and `export.rs`, with no behaviour change. Gate: the full existing suite plus export-hash equality.
- **Sonnet B:** wire `scripts/test-cloud-local.py` and a compose-up `/health/ready` probe into `.github/workflows/ci.yml`, and add the dependency-license deny-list and the one-SQLite link check.
- **Sonnet C:** an FFI test establishing whether the Gateway and catalog are rebuilt on every call. This increment adds the test only; the fix with separate stream and discovery permits lands in M2.
- **Opus review; Haiku updates KNOWN_LIMITATIONS and the ledger.**
- **Merge criteria:** CI green including the new cloud smoke and license jobs; the outcome of every "unverified" item is recorded.

**I3: Step-wise migration runner and backup lifecycle (T1)**
- **Opus:** ADR-004 plus the runner spec: ordered steps, a checksum table, the `NewerSchema` refusal, and the backup lifecycle (free-space check, `noBackupFilesDir`, delete after `integrity_check` plus one successful open, tombstone generation recorded).
- **Sonnet A:** the runner in `crates/wingman-core/src/migrate.rs`. A no-op `002.sql` is added only if needed to exercise the path.
- **Sonnet B:** the closed `v1.sqlite` fixture and tests:
  - v1→v2 export-hash equality
  - rollback after a crash mid-migration
  - newer-schema refusal (`newer_database_is_not_destroyed` still passes)
  - low disk space
  - delete-migrate-canary-scan of leftover files
- **Next after I3:** migration 002 for the reminder `blocked` outcome (M0 item 10), then M1a and M1b in parallel lanes.
- **Acceptance:** a CI run ID, and `M0_REVIEW.md` part 1 signed by B06. Until B06 exists, the status stays `Tested` only.

**Key files:**
- crates/wingman-core/src/store.rs
- crates/wingman-core/migrations/001.sql
- crates/wingman-core/src/policy.rs
- crates/wingman-core/src/tasks.rs
- crates/wingman-ffi/src/lib.rs
- crates/wingman-providers/src/lib.rs
- apps/android/app/src/main/java/io/wingman/app/WingmanViewModel.kt
- apps/android/app/src/main/java/io/wingman/app/security/CredentialVault.kt
- .github/workflows/ci.yml
- scripts/test-cloud-local.py
- docs/EXECUTION_LEDGER.md
- releases/gates.json
- docs/PRODUCT.md
- docs/DOT_PARITY.md

## Review disposition

**Review 1 (contract and gates)**

| # | Severity | Disposition |
|---|---|---|
| 1 | Blocking | Fixed. M0 item 1 and I1 keep `source_commit` at e70fc79 and add a `post_g1_delta` record. Only a B06 review may move it. |
| 2 | Blocking | Fixed. Every §3 clause carries `Implemented`/`Tested` with a test name, or `Planned` with a milestone. Exactly-once wording is removed. |
| 3 | Blocking | Fixed. M3 item 1 adds an owner-signed, dated G2 capability checklist. Embeddings and vision move only through an owner-signed ROADMAP edit. A paid route can be the second connection but does not satisfy scenario 3. |
| 4 | Blocking | Fixed. §1 and §5.1 replace the strict sequence with a two-lane DAG and a code/live split per milestone. The blocker table (B01–B12) gives request-by dates and fallbacks, adding B06–B12. |
| 5 | Blocking | Fixed. ADR-005 in M10 covers: phase 1 content-free tasks; phase 2 delegated time-boxed keys plus grants, created by user action with receipts; user-confirmed per-task authority transfer that fences the device lease; ambiguous → paused; an interruption test. Kill criteria 7 and 10 are rewritten. |
| 6 | Major | Fixed. No third-party crash SDK. A local metrics store plus opt-in content-free export with a scanner test (M2); Play vitals once a track exists; Play staged-rollout halt replaces the server kill switch (M14). |
| 7 | Major | Fixed. §4 preamble and §6.4: aggregates only in git, a gitignored owner-local directory enforced by `check-source.py`, synthetic replay personas, scripted live prompts. |
| 8 | Major | Fixed. M8 treats tools as egress effects in the ledger, paid search needs a grant plus a reservation, calendar sits behind the consent gate with per-source toggles, and there is a free-only unknown-price test. |
| 9 | Major | Fixed. M2 item 6 and M3 item 3: reservation = (input + max_output) × current price, matching request-side `max_price`, stop_epoch and budget checks, no reuse of a settled reservation, the three tests, and kill criterion 9 extended. |
| 10 | Major | Fixed. M0 item 5: backup in `noBackupFilesDir`, engine-owned lifecycle, deleted after verification, tombstone generation recorded, canary scan test. |
| 11 | Major | Fixed. M0 item 8 adds the license deny-list gate, owner decisions (B10), and SQLCipher replacing bundled SQLite with a one-SQLite link check. No LICENSE file is added. |
| 12 | Major | Fixed. M2 live part: owner-shell-only runs, no keys in CI, an allowlist receipt schema with an enforcing test. |
| 13 | Major | Fixed. B06 is an M0 blocker, the review artifact format is defined in §6.1, and statuses top out at `Tested` until a reviewer exists. |
| 14 | Major | Fixed. The investigation step is dropped. M0 item 10 designs the `blocked` outcome via migration 002 after the runner, with no-loop re-attempt, the banner and a no-duplicate test. |
| 15–22 | Minor | All handled: four runs listed in the basis (15); interim 1k target marked (16); separate stream and discovery permits plus a stall test (17); effort ranges and the M1a/M1b split (18); local runs labelled and not counted as CI (19); `evidence_map.json` plus a CI staleness check (20); B12 closed-track testers (21); owner/counsel legal approval and owner submission (22). |

**Review 2 (best-assistant lens)**

| # | Severity | Disposition |
|---|---|---|
| 1 | Blocking | Fixed. `evals/journeys` in M1b, north-star dogfood metrics in M2, a non-regression merge criterion, and kill criterion 14. |
| 2 | Blocking | Fixed. A "Proof source" column in §4; a local content-free metrics store (M2); Play vitals later. Bars without a source stay targets. |
| 3 | Major | Fixed. Optional owner-only paid route with a bounded reservation in M2; model class recorded per result; free-tier caps verified and dated. |
| 4 | Major | Fixed. Voice v0 in M4, voice v1 and the assistant role in M12. |
| 5 | Major | Fixed. M2 onboarding: provider key deep link, data-leaves-device disclosure, offline defaults, a "try without AI" path, and a time-to-first-useful-reply metric. |
| 6 | Major | Fixed. Automatic encrypted SAF backup with a recovery passphrase in M5, a new-phone restore journey, and in-app gap disclosure from M2. |
| 7 | Major | Fixed. Accessibility checks are a per-increment merge criterion from M2; M13 adds TalkBack and a human audit. |
| 8 | Major | Fixed. The `docs/FAILURE_UX.md` matrix in M1b, with a row plus UI test merge criterion. |
| 9 | Major | Fixed. A different-family held-out split hidden from builders, an owner-private local set, and 95% CI on n≥300. |
| 10 | Major | Fixed. The M5 extraction ADR compares the same-response side channel, batched extraction and on-device models; sensitive kinds are never extracted remotely. |
| 11 | Major | Fixed. Owner shadow precision is labelled n=1 `Verified`, replay is synthetic `Inferred`, and live delivery is gated on owner shadow precision plus the closed-track dismiss rate. |
| 12 | Major | Fixed. ADR-005 makes storage and backups operator-blind and limits worker decryption to a grant with disclosure; kill criterion 10 is rewritten. |
| 13 | Major | Fixed. Share target and quick capture (M4), widget and notification quick-reply (M5), assistant role (M12). |
| 14 | Major | Fixed. SCENARIOS and the DP→milestone table are machine-checked from I1, and every spec names the rows it advances. |
| 15 | Major | Fixed. Mechanical store.rs split in M0, done as I2 before the runner (I3). |
| 16 | Major | Fixed. ViewModel, scheduling and CredentialVault JVM tests in M1b, and a JVM-test merge criterion from M2. |
| 17 | Major | Fixed. Two lanes, time boxes per milestone, and owner-input request-by dates. |
| 18 | Major | Fixed. Only Wingman overhead, cancel and frame budget are gated; provider TTFT is reported only; local fast-path in M4. |
| 19–26 | Minor | Handled: effects bar restated as no Wingman-caused duplicates plus ambiguity surfaced (19); reminders are the first effects-ledger consumer (20); low-disk check and backup deletion (21); server kill switch removed (22); ≥3 runs with CIs and owner sample ≥50 (23); thesis restated as a design property (24); byte-array key, `pendingConnection` lifetime and Keystore-loss recovery (25); device-native writes first and the B11 lead time (26). |
| 27 | Minor | Partly adopted. Agent-hour budgets and per-gate batching of reviews are adopted. **Opus writing security-critical code is declined**, because the owner's request assigns implementation to Sonnet. Instead, Opus writes the exact spec, invariants and pseudocode, and reviews line by line under T4. |
