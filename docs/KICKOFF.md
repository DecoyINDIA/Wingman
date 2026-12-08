# Kickoff: from plan to the L1 launch

Date: 2026-12-08 (W0). Governing plan: `docs/MASTER_PLAN.md` v2.1. Target: **L1 public launch on Play India at about W+10** (mid-February 2027), then monthly updates U1–U5.

This page is the working list. It says who does what this week, what the agents build in order, and the brief to hand each agent. Nothing here is `Implemented` or `Tested` until a CI run or review says so.

## 1. Owner actions (small, and mostly waiting time)

Agents never receive keys or accounts. Do these in your own browser or shell.

| When | Action | Why it matters | ID |
|---|---|---|---|
| **This week** | Create a Play Console developer account (one-time fee). Choose **personal** or **organization**; an organization account needs a free D-U-N-S number, which can take weeks | Starts the 14-day closed-test clock; the longest lead item | B02 |
| **This week** | Make a list of **12+ friends or family with Android phones** who will install from a Play link and keep the app for 14 days. They need not report anything | Play's closed-test rule for new personal accounts (re-check the number when you create the account) | B12 |
| **By W+3** | Create your own **free OpenRouter account**, create a key, and keep it in your own shell. Never paste it into chat, git or CI | The one live receipt that proves chat works | B01 |
| **By W+3** | Generate the **app signing key** in Play Console (Play App Signing). Keep any upload key offline | Agents never touch keys | B02 |
| **By W+8** | Decide the **publisher name**, a **support/grievance email** and a **privacy contact**, and host a one-page privacy policy URL (agents draft the text) | Play needs it before production. Do not create a LICENSE file until you decide | B05 |
| **Optional** | Create a free **Firebase project on the Spark plan, with no billing account**; share the project id | Free real-device runs (about 5 a day, to confirm) | B13 |
| **Optional** | Install every build on your own Android phone and use it daily | Cheapest real-device signal | n/a |

If you do nothing else this week, do the first two rows.

## 2. Engineering queue (MASTER_PLAN section 10)

Two workstreams run in parallel. Their files do not overlap. Each increment goes through the loop in MASTER_PLAN section 8: spec in the PR description, build with the checks, an adversarial test pass when it touches authority, effects, migrations or the detector, a **different-model independent review**, CI green, a ledger entry, then merge.

| Step | Stream A (core and data) | Stream B (product features) | Done when |
|---|---|---|---|
| 1 | **I2**: mechanical split of `store.rs` into `migrate`, `memory`, `conversation`, `context`, `export` | **E1 core**: daily brief v0 (`brief.rs`, brief trigger in `schedule.rs`) | Existing suite plus export-hash equality; one brief per day, quiet hours, cap, empty-day, restart, no network |
| 2 | **I3**: migration runner, backup lifecycle, v1 fixture | **E1 app**: FFI brief ops, Settings toggle, Companion card | Migration and canary tests; E1 journey on API 26 and 36. **Upload the first build to Play's closed track** |
| 3 | **I7**: sensitive-pattern detector and router | **I4**: Hinglish/Hindi reminder grammar, recurrence, `evals/schedule-hi` seed | Canary test green and no silent fallback; ≥ 95% on the seed set |
| 4 | **I8**: exact-alarm flow, OEM guidance, boot rescheduling, Reminder health, Report a problem | **I6**: India onboarding, OpenRouter free guided setup, EN/HI strings | Emulator reminder suite green; onboarding journey in EN and HI |
| 5 | **I11**: emulator matrix in CI, upgrade tests, fuzz targets | **I10**: share target, scam check v0, needs-you, forbidden registry | Matrix green in CI; scam fixtures ≥ 0.9 precision |
| 6 | **I12**: launch packaging (privacy text, store text, data-safety answers, release dry run) | | The L1 checklist in MASTER_PLAN 5.3, then the owner's go |

Rough pace is 1.5 weeks per step, so six steps reach about W+10 with slack for review fixes.

### Conflicts to watch

- `schedule.rs` is touched by E1 (step 1), I4 (step 3) and the Android side later. Merge E1 first.
- Migration numbers: I3 owns the runner and `001`; migration `002` (reminder `blocked` outcome) lands in I8; migration `003` (effects) is U4, not L1.
- Never open the core SQLite file from a second linked SQLite. Use the Rust owner.
- Anything that adds a dependency goes through the licence deny-list gate.

## 3. Briefs to hand each agent

Paste one of these as the first message of an implementation session. Each assumes the agent reads `AGENTS.md`, `docs/MASTER_PLAN.md` (sections 3, 5.2 and 8) and `docs/EXECUTION_LEDGER.md` first.

### Step 1, Stream A: I2 store split

> Split `crates/wingman-core/src/store.rs` (about 640 lines) into cohesive modules `migrate.rs`, `memory.rs`, `conversation.rs`, `context.rs` and `export.rs`, with no behaviour change. Keep every public item and re-export through `store.rs` or `lib.rs` so callers do not change. Gate: `cargo fmt --check`, `cargo clippy --locked --workspace -- -D warnings`, `cargo test --locked --workspace --lib --bins --tests`, plus a test that an export produced before and after the split is byte-identical for the same fixture. Do not touch `tasks.rs`, `schedule.rs` or the FFI crate. Write the ledger entry with exact commands, and request a different-model review.

### Step 1, Stream B: E1 brief v0 (core)

> Add a deterministic daily brief (MASTER_PLAN M7 item 1, decision D14). New `brief.rs` composes, with no model and no network, from today's reminders, unacknowledged or blocked notifications, paused tasks and failed runs, and completed work since the last brief. Add a `brief` task action: `save_task` currently denies any action other than `reminder`, so extend the allowed set deliberately, keep execution authority `device`, and store the result in `task_runs.result` (TEXT). Settings is a JSON body, so add fields with serde defaults (toggle, time default 08:00 local). Rules: one brief per local day, respect quiet hours and the notification cap, nothing if nothing is due, no duplicate after restart. Add `Trigger` support only as needed (existing variants are `Once` and `Daily`). Tests: one per rule above, plus a test proving no network call is made. FFI and Android UI are step 2; do not start them. Gate and review as in section 8.

### Step 2, Stream A: I3 migration runner

> Implement the step-wise migration runner (MASTER_PLAN M0 items 3 and 4): ordered `migrations/NNN.sql`, one transaction per step, a checksum table, `NewerSchema` refusal, and an engine-owned pre-migration backup (SQLite backup API or `VACUUM INTO` into `noBackupFilesDir`) with a free-space check and deletion after `integrity_check` plus one successful open. The schema is v1 today with no runner; use `user_version`. Add a closed `v1.sqlite` fixture, copied before any open, and tests: v1→v2 export-hash equality, interrupted migration, newer-schema refusal, low disk, and a delete-migrate canary scan. Android must not open the core file.

### Step 3, Stream A: I7 sensitive detector and router

> Add `sensitive.rs` (MASTER_PLAN M3 item 2): deterministic detection of Aadhaar (Verhoeff check), PAN, card numbers (Luhn check), bank account plus IFSC, OTP phrasing and UPI PIN phrasing, in English, Hindi and Hinglish. Redact before any remote request and surface a notice. Property tests, plus a canary test that no matched span reaches a mock remote. Then the router: local fast path, sensitive routing, user's route order, approved fallback only; no silent fallback and no priced or unknown-price route. Never log matched text.

### Step 3, Stream B: I4 reminder grammar

> Extend `schedule.rs` (M4 item 1, M7 item 2) with deterministic Hinglish and Hindi parsing: kal, parso, subah, dopahar, shaam, raat, "N baje", "saade N", "paune N", "sava N", Devanagari digits and words, "har roz", "har somvaar", "har mahine N tarikh", "har N din", and English equivalents. Add weekly, monthly-on-day with month-end clamping, and every-N-days recurrence with an end date or count. Ambiguous input returns one clarifying question and never a guess. Seed `evals/schedule-hi` with at least 150 utterances (target 500 by launch); require ≥ 95% exact structured match and 100% clarification on the ambiguous set.

### Steps 4–6

Briefs for I6, I8, I10, I11 and I12 are written when their predecessors merge, from MASTER_PLAN 5.2 items M2, M7, M4, M1a, M13 and M14, so they reflect what actually landed.

## 4. Weekly rhythm

1. Monday: pick the next step per stream; the owner confirms or reorders.
2. Daily: agents build; every merge needs CI run ID, ledger entry and review file.
3. Friday: update the ledger and this page's status column; owner reviews the Reminder health and onboarding builds on their own phone if available.
4. Any user-visible incident (duplicate effect, detector leak, data loss) stops merges until fixed (MASTER_PLAN kill criterion 1).

## 5. Status

| Item | Status |
|---|---|
| Plan v2.1 | `Planned`, on `main` at `7eb9b6a`; not independently reviewed |
| Step 1 (I2: `store.rs` split, E1: daily brief v0 core) | `Implemented` locally on `main` at `3eb17e1` (73 local workspace tests passed, same-family `Gemini 4 Hydrogen (XHigh)` reviews in `docs/reviews/{I2,E1_CORE}_REVIEW.md`); CI pending push, B06 different-family review pending |
| Step 2 (I3: migration runner & backup lifecycle, E1: brief v0 FFI & Android) | `Implemented` locally on `main` at `9df8b49` (85 local Rust workspace tests + 13 Android JVM tests + `lintDebug` + `androidTest` Kotlin compile passed; same-family `Gemini 4 Hydrogen (XHigh)` reviews in `docs/reviews/{I3,E1_APP}_REVIEW.md`); native `.so` build, API 26/36 emulator CI, B06 review, and Play closed-track owner upload (B02/B12) pending |
| Step 3 (I7: sensitive detector & router, I4: Hinglish/Hindi reminder grammar & `evals/schedule-hi`) | `Implemented` locally on `main` at `a5ec84c` (104 local Rust workspace tests & 180-utterance `evals/schedule-hi` seed passed, same-family `Gemini 4 Hydrogen (XHigh)` reviews in `docs/reviews/{I7,I4}_REVIEW.md`); CI pending push, B06 different-family review pending |
| Step 4 (I8: exact alarms, OEM guidance, Reminder health, Report a problem; I6: India onboarding, OpenRouter free setup, EN/HI strings) | `Implemented` locally on `main` at `63b1f46` (111 local Rust workspace tests + 27 Android JVM tests + `lintDebug` + `androidTest` Kotlin compile passed; same-family `Gemini 4 Hydrogen (XHigh)` reviews in `docs/reviews/{I8,I6}_REVIEW.md`); native `.so` build, API 26/36 emulator CI, live OpenRouter probe (B01), and B06 review pending |
| Step 5 (I11: CI emulator matrix, upgrade tests, fuzz targets, MASVS L1; I10: share target, scam check v0, needs-you, forbidden registry) | `Implemented` locally on `main` at `2148781` (136 local Rust workspace tests + 30 Android JVM tests + `lintDebug` + `androidTest` Kotlin compile passed; same-family `Gemini 4 Hydrogen (XHigh)` reviews in `docs/reviews/{I11,I10}_REVIEW.md`); CI emulator matrix, `cargo +nightly fuzz`, and B06 review pending |
| Step 6 (I12: launch packaging + `nativeSend` FFI router/redaction closure) | `Implemented` locally on `main` (EN/HI launch drafts in `docs/launch/`, `test_l1_launch_packaging.py` 6/6, `nativeSend` wired via `router::route` & `sensitive::redact_with_language`, 139 local Rust workspace tests + 30 Android JVM tests + `lintDebug` + `androidTest` Kotlin compile passed; same-family `Gemini 4 Hydrogen (XHigh)` review in `docs/reviews/I12_REVIEW.md`); Linux/emulator CI & B01/B02/B05/B06/B12 pending |
| Owner actions | Not started |
