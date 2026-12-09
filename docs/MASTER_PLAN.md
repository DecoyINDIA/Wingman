# Wingman master plan v2.1: a free personal companion for India

Status: **Accepted plan, 2026-12-08; revised the same day as v2.1.** The owner directed: "You are the owner… take ownership… I want one plan." The owner's delegate (Claude) resolved every conflict below.

This is the **single plan**:
- It supersedes the v1 draft of 2026-12-07, which remains in git history at `1561e7c`.
- It replaces the ADR-006 "owner decisions requested" list.
- Where another document disagrees on sequencing, scope or provider policy, this plan and its decision log (section 3) win, and that document is updated to match.

**v2.1 revision (2026-12-08).** The owner directed: no test phones, no waiting for a long beta, "we will just make this product… fix… then just let it run", with little time or money. Decisions D27–D34 apply this:
- **No closed beta of our own.** One public launch on Play India (**L1**, target about W+10, mid-February 2027), then about one update a month (U1–U5). "1.0 complete" (G11 at 1.0 scope) is reached by the updates, not by the launch (D27).
- **No device lab.** Automated tests, an emulator matrix and, optionally, Firebase Test Lab's free quota replace owner and tester phones. Device numbers stay targets until measured on a real phone (D28).
- **Real-world checking happens after launch:** staged rollouts, Play vitals, an in-app Reminder health page and a user-sent problem report (D29, D30, D33).
- **Play's own closed-test rule** (12 testers for 14 days for new personal accounts) is a store step, not a test phase. It runs in parallel with building, from about W+4 (D31).
- **The launch is smaller.** The rest arrives in monthly updates (D32). The safety rules and AGENTS.md do not change (D34).

Nothing here is `Implemented`, `Tested` or `Independently verified` unless it names a test, CI run or review. Status labels follow AGENTS.md. Week offsets count from W0 = 2026-12-08 and are estimates, not promises.

## 1. Who Wingman is for

**Wingman is a personal companion for adults in India.** It remembers what matters to you, reminds you reliably, and helps you think. It works:
- in English, Hindi or Hinglish;
- on the phone you already own;
- free, with no Wingman account, and with your data staying on your phone.

The people we design for:
- A salaried professional in a tier-1 or tier-2 city with a ₹10,000–20,000 Android phone. They:
  - juggle EMIs, recharges, bills, family birthdays and work follow-ups;
  - live in WhatsApp;
  - type in Hinglish;
  - send voice notes when typing is slow.
- A small-business owner who needs reminders and notes, not dashboards.
- Their parents, who use the same phone class and prefer voice and Hindi.

What they get on day one, with no AI key and no internet:
- natural reminders ("kal subah 8 baje mummy ko call karna yaad dilana");
- "every 28 days" recharge and "every month on the 5th" EMI reminders, with a Reminder health check that tells them when their phone's battery settings could delay them (vivo, OPPO, Xiaomi, Realme and Samsung all need different settings);
- a memory of people, places, numbers and decisions that they can read, correct and delete;
- a short morning brief;
- a "Needs you" list;
- a scam check for forwarded messages.

With the optional on-device model or a free OpenRouter key, the same companion also:
- chats;
- summarises what you share with it;
- writes drafts;
- proposes memories for you to confirm.

**Product line:** *One companion. Your language. Your memory. Free.*

## 2. Constraints that shape everything

1. **No inference budget, no hosting budget.** The owner is one developer working with AI agents. Wingman never pays for a user's AI and never runs a shared key or proxy (ADR-007).
2. **Free AI is scarce and conditional.**
   - Gemini's free tier forbids personal data and consumer use.
   - OpenRouter `:free` gives each user 50 requests a day on their own account.
   - Every other free API is excluded or paid after a trial (`research/INDIA_FREE_AI.md`).
   - So the product must be valuable **without AI**, and its main free intelligence must be **on-device**.
3. **Budget phones and aggressive battery managers.**
   - US$100–200 phones are the largest segment.
   - vivo, OPPO, Xiaomi, Realme and Samsung dominate.
   - Reminders must survive OEM background killing. With no device lab (constraint 8), the app checks each phone's settings itself and says when reminders may be late (D29).
4. **Patchy, metered data.** Small downloads, offline-first, no background data unless needed, and Wi-Fi-only model downloads.
5. **Language.** Hinglish in Latin script is the default input. Devanagari Hindi and English are also supported.
6. **Law.** DPDP Rules 2025: most obligations apply from about May 2027, so L1 and every update must comply from launch. Under-18 users need verifiable parental consent, so **Wingman is 18+ only**.
7. **Engineering contract unchanged** (AGENTS.md):
   - Rust core owns state.
   - Grants and receipts for effects.
   - Free-only and unknown-price denial.
   - Evidence before claims.
   - Independent review.
8. **No test phones, no beta, little time** (v2.1). The owner has no spare devices and no testers beyond Play's minimum. Evidence comes from automated tests, emulators and, optionally, Firebase Test Lab's free quota; the real world is checked through staged rollouts and user reports (D27–D33).

## 3. Decision log (conflicts resolved, 2026-12-08)

Every earlier open question or contradiction across docs is settled here. Changing a row needs a new dated row, never a silent edit.

| # | Topic | Conflict or open question | Decision | Recorded in |
|---|---|---|---|---|
| D01 | Audience | Mandate was generic; owner now targets India | Adults (18+) in India first; English, Hindi, Hinglish; budget Android phones, minSdk 26 | PRODUCT, this plan |
| D02 | Age | DPDP parental consent for under-18; Gemini 18+ | 18+ only. Age declaration at onboarding; no under-18 mode in 1.0 | PRODUCT, PRIVACY |
| D03 | AI source | BYOK assumed users bring keys; mass users will not | Free AI ladder: rung 0 no-AI core, rung 1 on-device model, rung 2 OpenRouter free (user's own key) | ADR-007 |
| D04 | Gemini | Policy hold vs. popularity in India | **Excluded** from consumer routes: terms forbid personal data and consumer use on unpaid services | ADR-007, API_PROVIDERS |
| D05 | Second G2 provider | No terms-eligible free cloud route besides OpenRouter | On-device LiteRT-LM route is G2's second independent connection. Cloudflare stays a candidate, off the release path | ADR-007, ROADMAP |
| D06 | Paid routes | v1 M2/M3 planned an owner-only paid route and paid routing | **Removed from 1.0.** Budget primitives stay, tested and unused. Paid inference needs a new ADR | this plan |
| D07 | Owner-hosted proxy | Would remove key setup friction | **Rejected**: terms, per-account limits, cost, and fiduciary exposure | ADR-007 |
| D08 | Cloud execution | Mandate requires cloud while phone is off (G6) | **After 1.0** (release R3, self-host first). 1.0 is device-only and says so. S10, S11 and the cloud halves of S16/S17 move to R3 acceptance | ROADMAP, PRODUCT |
| D09 | Release definition | "Full mandate is production" vs. a solo owner's reach | Three releases: **R1 closed beta**, **1.0 India public**, **R3 full mandate**. 1.0 acceptance is defined in 5.3. **Superseded by D27 (v2.1)** | ROADMAP, PRODUCT |
| D10 | Sensitive data | Indian IDs and payment data in chats | Deterministic sensitive-pattern detector (Aadhaar, PAN, cards, account+IFSC, OTP, UPI PIN) redacts before any remote request; such data is never extracted remotely | ADR-007 |
| D11 | Memory across spaces | Duet channels share memory; Claude projects isolate it | Per-space memory mode, **shared by default**, isolated on request | ADR-006 |
| D12 | Task completion | Duet docs disagree on who closes tasks | Auto-complete only with a deterministic receipt; otherwise `awaiting_acceptance` and the user accepts or reopens | ADR-006 |
| D13 | DP34–DP41 priorities | P1 makes them release-required | Kept (DP41 P0, others P1). Each is placed in 1.0 or R3 by 5.3; R3 items are explicit, not silent, deferrals | DOT_PARITY, SCENARIOS |
| D14 | Brief v0 timing | M7 waits for M1b in the DAG | **Pulled forward** as increment E1, starting now: it needs no model, network or new table | ADR-006, section 10 |
| D15 | Reminders on OEM phones | Exact alarms are user-granted on Android 14; OEMs kill work | Exact-alarm request flow plus OEM guidance screens, boot rescheduling, and a 14-day soak on the top-five vendors. On-time delivery below 99% blocks R1. **Superseded by D29 (v2.1)** | M7, section 9 |
| D16 | Voice | Sarvam speech is paid | Platform speech recognition and TTS only (hi-IN, en-IN), push-to-talk, no continuous microphone | M4 |
| D17 | Languages | Which languages and when | 1.0: English and Hindi UI; companion in English, Hindi, Hinglish. Regional UI languages after 1.0, driven by tester demand | M4, M12 |
| D18 | Research tool | No free consumer-eligible web search API verified | 1.0 research reads what the user shares (links, text, documents) plus Wikipedia. Open-web search after 1.0, only with a verified free consumer-eligible API or an explicit paid ADR | ADR-006, M8 |
| D19 | Embeddings | Provider embeddings vs. on-device vs. FTS | FTS by default. On-device embeddings only if they beat FTS by ≥10 points recall@5 at 95% CI. Never send memory to a provider for embeddings | ADR-007, M6 |
| D20 | At-rest encryption | SQLCipher | Kept for 1.0 (M6), replacing bundled SQLite, with the one-SQLite link check | M6 |
| D21 | Messaging | WhatsApp is central in India | 1.0: share-to-Wingman from WhatsApp (save, remind, scam check). Replies via notification direct-reply are drafts that need a tap to send, after 1.0 (R3) | M4, M11 |
| D22 | Monetisation | None defined | 1.0 is free with no ads and no analytics SDK. Revenue needs a new ADR and does not change local ownership | PRODUCT |
| D23 | Navigation | PRODUCT tabs vs. ADR-006 target | Companion, Memory, Reminders, Activity until M7; then Companion, Tasks, Outputs, Memory. Activity becomes Tasks history | ADR-006, PRODUCT |
| D24 | Model licence (B10) | Owner decision pending | Decided by the M3 bake-off. A permissive licence wins ties; Gemma terms are acceptable for an optional user-initiated download | ADR-007 |
| D25 | Reviews | v1 required a different-family reviewer (B06) for every gate, and a paid pentest | Per increment: an independent review by a different-model agent. Per release: a different-model review plus an OWASP MASVS self-assessment. A paid human pentest is required only before R3 cloud | section 8 |
| D26 | Agent roles | v1 tied tiers to Opus, Sonnet and Haiku with heavy ceremony | Simplified loop in section 8; the AGENTS.md rules still bind | section 8 |
| D27 | Release path (v2.1) | D09's 16-week closed beta and W+30 public date are too slow for a solo owner with no testers | **L1 public launch on Play India** at about W+10 (target, not a promise), then **updates U1–U5 about monthly**. "1.0 complete" = G11 at 1.0 scope, reached when U5's acceptance passes; R3 unchanged. L1 is a smaller public release: this is a recorded staging under DOT_PARITY maintenance rule 5. The in-app known-limitations page lists what is not there yet | 5.3, ROADMAP, PRODUCT, KNOWN_LIMITATIONS |
| D28 | Device evidence (v2.1) | v2 needed ≥ 4–6 owner and tester phones (B04, B12) | **No device lab.** Evidence: (1) the automated suites; (2) an emulator matrix run with Gradle Managed Devices: API 26, 30, 34 and 36, a 2 GB low-RAM profile, 320 dp, Hindi locale, 200% font; (3) optionally, Firebase Test Lab on the free Spark plan (B13; about 5 physical-device runs a day, to be confirmed when the project is created) for a Robo crawl and start-up benchmark; (4) the owner's own phone if it is Android. Every number names where it ran. Real-budget-phone bars in section 6 stay **targets** until measured on one | M3, M13, section 6 |
| D29 | Reminders on OEM phones (v2.1) | D15's soak needs phones the owner does not have | Ship exact-alarm flow, OEM guidance, boot and time-change rescheduling, plus a **Reminder health** page: notifications on, exact alarms granted, battery optimisation off, autostart guidance for the phone's vendor, and each reminder's lateness kept **on the phone only**. A self-test reminder at onboarding. The emulator reminder suite (forced doze, standby buckets, process kill, reboot, zone change, permission revoked) is the release gate. The app and store text **never claim** reminders are always on time | M7, section 6, section 9 |
| D30 | Field feedback without telemetry (v2.1) | No testers, no analytics SDK (D22) | Play Console Android vitals (crashes, ANRs; no SDK), Play reviews, and an in-app **Report a problem** that builds a redacted diagnostics text (app and Android version, phone model, permission states, reminder lateness counts; never conversations, memories or reminder text). It leaves the phone only through the share sheet when the user taps send, to the support contact (B05) | M2, M7 |
| D31 | Play closed-test rule (v2.1) | New personal Play accounts need a closed test before production access | It is a store step, not our test phase. Upload the first installable build to a closed track as soon as it exists (target W+4) and invite at least 12 people who keep it installed for 14 continuous days (B12). Building continues meanwhile, so it costs no calendar time. Alternative: an organization account (needs a free D-U-N-S number, which can take weeks). Re-check the rule when the account is created | M14, section 7 |
| D32 | Launch scope (v2.1) | v2's R1 + 1.0 scope is too large for one release by one person | L1 ships only the core loop (section 4). The rest moves to U1–U5 in this order: U1 on-device model and voice; U2 search, incognito and spaces; U3 memory proposals, encrypted backup and SQLCipher; U4 effects ledger, tools, research, outputs and skills; U5 proactivity, device write tools and images. Users can use their keyboard's voice typing from day one | section 4, 5.1 |
| D33 | Rollout safety (v2.1) | No beta means real users find the bugs | Every release uses a Play staged rollout: about 10% → 50% → 100% over about a week, widening only while crash-free users stay ≥ 99.5% with no confirmed data loss; otherwise halt, fix, re-release. Every update must pass the upgrade test from every released schema, because users will hold real data from L1 on | M0, M14, section 9 |
| D34 | What v2.1 does not change | Speed vs. the AGENTS.md contract | Unchanged: safety bars, free-only routing, sensitive-data redaction, migrations and upgrade tests, CI, the ledger, and an independent different-model agent review per increment. Those are automated and cost no devices. Release go/no-go is the owner's decision on the 5.3 checklist | section 6, section 8 |
| D35 | Scope-aware release approval and closed-track channel (implementation 2026-12-08) | D27 and D32 make L1 a smaller release and D08 moves cloud to R3, so a 1.0 all-passed record cannot describe L1 | Approval JSON schema v2 requires `release_scope` and `scope_table_sha256`. Each gate and scenario is `passed` with evidence, or `deferred` with a decision ID and target release. `releases/release_scopes.json` is the only source of permitted deferrals, and it cites only D08, D27, D28 and D32. Scope `1.0` and scope `R3` both mean full acceptance with no deferrals, unchanged. MASTER_PLAN's "1.0 complete" (D27, 5.3) is scope `U5`: U5 accepted with the D08 items still deferred. S19 restore ships at L1 and is not deferrable (`releases/release_scopes.json`; see RELEASE.md). Closed-track channel: `.github/workflows/closed-track.yml` builds a signed AAB for manual Play closed-track upload, with no tag, GitHub Release or manifest. Owner status: **accepted** by the owner on 2026-12-09 (`authority.status: accepted`, merged by PR review). Implemented and green in CI (PR #6); independent review is B06 | section 3, section 8, RELEASE.md, KNOWN_LIMITATIONS |

## 4. What users get, by release

v2.1 (D27, D32). U-numbers are the monthly updates after launch.

| Capability | L1 launch (about W+10) | Updates U1–U5 (1.0 complete) | R3 full mandate |
|---|---|---|---|
| Companion identity, persona, provider-independent history (DP01–DP04) | ✓ | ✓ | ✓ |
| Hinglish, Hindi and English reminders: once, daily, weekly, monthly-on-day, every-N-days (DP07) | ✓ | + RRULE subset (U2) | ✓ |
| Reminder delivery: exact alarms, OEM guidance, boot rescheduling, Reminder health page (D29) | ✓ | fixes from field reports | + cloud push option |
| Report a problem (redacted, user-sent) (D30) | ✓ | ✓ | ✓ |
| Daily brief v0 (deterministic) (DP37) | ✓ | + v1 summary on rung 1 (U1) | + calendar and email sources |
| Needs-you queue and task acceptance (DP32) | ✓ | Activity → Tasks (U4) | ✓ |
| Manual memory: inspect, correct, delete, export and import (DP05, DP15, DP23) | ✓ | + proposals, provenance, encrypted automatic backup (U3) | ✓ |
| Scam check v0 for shared text (deterministic) | ✓ | + model explanation (U1) | ✓ |
| Share-to-Wingman (text and links from WhatsApp and others) | ✓ | ✓ | ✓ |
| OpenRouter free chat (rung 2) with sensitive-data redaction | ✓ | ✓ | ✓ |
| Forbidden action class (DP41) | ✓ registry | + approvals that do not block (U4) | ✓ |
| English and Hindi UI | ✓ | ✓ | + regional languages |
| On-device model (rung 1) | – | U1, opt-in on phones that pass the memory check | ✓ |
| Voice v0: push-to-talk hi-IN and en-IN, TTS read-back (DP18) | keyboard voice typing only | U1 | voice v1 |
| Incognito, past-conversation search (DP35, DP36) | – | U2 | ✓ |
| Spaces with shared or isolated memory (DP34) | – | U2 | + space knowledge files |
| Encrypted database (SQLCipher, D20) | – | U3 | ✓ |
| Outputs (DP38) | – | U4 | + documents and PDF |
| Skills, deterministic selection (DP39) | – | U4 | + tool-loaded and imported |
| Research on shared material (DP40) | – | U4 | + open-web search |
| Read-only tools: calendar read, fetch (DP09, DP13) | – | U4 | ✓ |
| Proactive nudges after shadow mode (DP08, DP10, DP21, DP28) | – | U5 | ✓ |
| Write tools: calendar insert, email draft (DP13, DP14) | – | U5 device-native | + OAuth and MCP |
| Images (DP11) | – | U5 on rung 1/2 | + PDF, specialists (DP20) |
| WhatsApp reply drafts | – | – | ✓ |
| Cloud execution and sync, self-host (DP06, DP19, DP30) | – | – | ✓ |
| Browser takeover, desktop and calls (DP15, DP24, DP25) | – | – | DP15 in R3; DP24 and DP25 stay P2 |

## 5. Milestones

Milestone IDs are kept from v1 so DOT_PARITY, SCENARIOS and the planning checks stay stable. Contents are re-scoped for India and free AI.

Two lanes:
- **Lane T** (trust and substrate): M0, M1a, M3, M8, M10, M11.
- **Lane E** (experience): M1b, M2, M4, M5, M6, M7, M9, M12.

M13 and M14 join both lanes.

**DAG:**
- M0 → M1a, M1b.
- M1b → M2-code, M4, M5, M7-code. **Exception D14:** E1 brief v0 starts now.
- M2 → M3. The router needs the free route first.
- M1a → M7-workflows, M8.
- M5 → M6.
- M7 + M8 → M9.
- M8 + M1a → M11.
- M1a + M7 → M10.
- All L1 items → M13 → M14 (L1). Every update U1–U5 re-runs M13 before its staged rollout.

Each milestone has a **code part**, which needs no owner input, and a **live part**. A blocked live part never stops downstream code.

### 5.1 Overview

| ID | Name | Release | Gate | Lane | Effort (est.) | Live-part owner inputs |
|---|---|---|---|---|---|---|
| M0 | Store split, migration runner, backup lifecycle, CI hardening | L1 (ADR-004, cloud smoke: U3) | G1 maintenance | T | 2–3 wk | B06 |
| M1a | Effects ledger, single-use approvals, forbidden risk class | L1 (forbidden registry), U4 (ledger, approvals) | prereq G2–G8 | T | 2–3 wk | none |
| M1b | Evals incl. Hinglish journeys, FAILURE_UX (EN/HI), Android test pyramid | L1 (schedule evals, FAILURE_UX, emulator matrix), U1 (journeys) | prereq G2–G9 | E | 2–3 wk | none |
| M2 | Live free companion: India onboarding, OpenRouter free guided setup | L1 | G2 part 1 | E | 3–4 wk | B01 |
| M3 | Free AI ladder: router, sensitive-pattern detector, on-device bake-off and route | L1 (router, detector), U1 (on-device) | G2 | T | 4–6 wk | B01, B13 (optional) |
| M4 | Continuity and India surfaces: Hinglish grammar, voice v0, share target, scam check, search, incognito, spaces | L1 (grammar, fast path, share, scam check), U1 (voice), U2 (rest) | G3 | E | 4–5 wk | none |
| M5 | Memory part 1: proposals, provenance, encrypted backup, memory scopes, skills | U3 (skills: U4) | G4 (partial) | E | 4–5 wk | none |
| M6 | Memory part 2: SQLCipher, space knowledge, optional on-device embeddings | U3 | G4 | E | 3–5 wk | none |
| M7 | Commitments: reminder delivery and health, recurrence, needs-you, acceptance, outputs, brief | L1 (items 1–4), U1 (brief v1), U4 (rest) | G5 | E | 5–6 wk | none |
| M8 | Read-only tools as egress effects; research on shared material | U4 | G8a | T | 3–4 wk | B01 |
| M9 | Proactivity: shadow mode, then live | U5 | G7 | E | 3–4 wk | none |
| M10 | Optional self-hosted cloud (ADR-005) | R3 | G6 | T | 5–7 wk | B03, B09 |
| M11 | Device-native write tools (U5); OAuth, MCP, WhatsApp reply drafts (R3) | U5, R3 | G8 | T | 3–5 wk | B11 (R3) |
| M12 | Images on rung 1/2 (U5); voice v1, PDF, specialists, regional UI (R3) | U5, R3 | G9 | E | 3–6 wk | none |
| M13 | Hardening without a device lab: emulator matrix, upgrade tests, fuzzing, accessibility, security self-assessment | L1, then every update | G10 | both | 2–3 wk | B13 (optional) |
| M14 | Public launch on Play (India), staged rollout | L1 | G11 (1.0 scope at U5, D27) | both | 1–2 wk; Play's 14-day closed test runs in parallel from about W+4 | B02, B05, B12 |

### 5.2 Details

Work items carry the DP rows they advance. Unless a milestone says otherwise, the v1 acceptance rules apply: receipts, fixtures, failure-path tests and FAILURE_UX rows. The safety bars in section 6 always apply.

**M0: Store split, migration runner, backup lifecycle, CI hardening** (v1 content, plus item 8)
1. **G1 evidence stays put.** `releases/gates.json` `source_commit` remains `e70fc79`. The `post_g1_delta` record lists later commits. Only an independent review (B06) moves it.
2. **Mechanical split (I2).** Split `store.rs` into `migrate.rs`, `memory.rs`, `conversation.rs`, `context.rs` and `export.rs`. No behaviour change. Gated by the existing suite plus export-hash equality.
3. **Step-wise migration runner (I3).**
   - Ordered `migrations/NNN.sql`, one transaction per step, a checksum table, and the `NewerSchema` refusal.
   - The engine owns the pre-migration backup: SQLite backup API or `VACUUM INTO` into `noBackupFilesDir`, a free-space check, and deletion after `integrity_check` plus one successful open.
4. **Closed `v1.sqlite` fixture and migration tests:**
   - v1→v2 export-hash equality;
   - an interrupted migration;
   - newer-schema refusal;
   - low disk;
   - a delete-migrate canary scan.
5. **CI.** Cloud smoke in `ci.yml`, a dependency-licence deny-list, and a one-SQLite link check.
6. **ADR-004.** Structured columns vs. JSON body, decided before sync and embeddings.
7. **Migration 002: reminder `blocked` outcome.** No polling loop, an "alerts blocked" banner, and a no-duplicate test.
8. **Settings default time zone.** Device zone at onboarding (already set by the app). The core default changes from `UTC` to `Asia/Kolkata` only if the zone is missing, with a test.
- **Acceptance:** a green CI run on the merge commit, migration and canary tests passing, and a review file `M0_REVIEW.md`.

**M1a: Effects ledger, single-use approvals, forbidden risk class** (DP13, DP41)
1. **Migration 003:**
   - `effects` (idempotency key, states proposed to compensated, remote_ref, args_digest, tool_version, egress_class);
   - `approvals` (single-use; digest, version, principal and expiry bound).
2. **Engine API:** `begin_effect`, `mark_dispatched`, `confirm`, `mark_ambiguous`, `reconcile`. Ambiguous effects are never retried automatically.
3. **First consumer.** Reminder (and brief) notification posting goes through the ledger.
4. **Forbidden risk class** in the trusted registry. No grant, approval or pre-approval unlocks it. It covers:
   - trading securities or crypto;
   - moving money between accounts;
   - payments and UPI collect or approve;
   - acting in another person's account;
   - typing passwords, OTPs, UPI PINs or card data.
5. **A pending approval parks only its own step.** The step graph uses this in M7.
6. **ADR-003:** external effects, receipts, ambiguity.
- **Acceptance:**
  - duplicate key rejected;
  - an approval consumed at most once across 100 concurrent attempts;
  - changed arguments and expired approvals denied;
  - forbidden effects denied under any grant;
  - reminder tests green with receipts.

**M1b: Evals, FAILURE_UX, Android test pyramid**
1. **`crates/wingman-evals` (host-only).** Suites:
   - memory retrieval;
   - confirmed-fact protection;
   - deletion non-retrieval;
   - scheduling parse;
   - injection;
   - latency and cost accounting;
   - `evals/journeys`, about 150 multi-turn tasks, **at least 60 of them in Hinglish or Hindi**, written around section 1 personas;
   - `evals/schedule-hi`, at least 500 English, Hinglish and Hindi utterances.
2. **Held-out split** written by a different model family and run only by the gatekeeper. The owner-private set stays local; only redacted score receipts leave the machine.
3. **`docs/FAILURE_UX.md`.** Every error code and effect state gets user copy **in English and Hindi** and a recovery action. Covered states include:
   - free daily limit reached;
   - model not downloaded;
   - phone not eligible for the on-device model;
   - exact alarms denied;
   - battery restriction detected.
4. **JVM tests:**
   - the ViewModel send/poll/cancel state machine;
   - reminder reconcile;
   - CredentialVault corruption and AAD mismatch.

   From M2 on, every UI or ViewModel change needs a JVM test.
5. **FFI tests:** envelope shape, size bounds, handle and stream caps, cancel-after-finish, panic containment, and an extern-vs-contract diff.
- **Acceptance:** deterministic evals across 2 runs and 2 hosts; a seeded regression fails CI.

**M2: Live free companion and India onboarding** (DP01, DP26, DP29; scenarios 3, 4, 12)
1. **Onboarding**, about 2 minutes:
   - language (English, हिन्दी, Hinglish);
   - an 18+ declaration;
   - the privacy notice in English and Hindi, saying what stays on the phone and what leaves;
   - companion name and temperament;
   - "Start without AI" as the **default primary action**;
   - optional "Add free AI" later.
2. **OpenRouter free guided setup:**
   - deep link to the OpenRouter keys page with an illustrated three-step guide;
   - paste and validate (no generation probe);
   - automatic selection of a verified-zero-price, data-collection-denied model;
   - a daily-quota meter (50 a day, resetting at 05:30 IST, which is 00:00 UTC);
   - a clear "free limit reached" state offering rung 0 or rung 1.
3. **Key hygiene:** a byte-array key across JNI, cleared after use; `pendingConnection` only until the vault write; Keystore-loss recovery that keeps memory.
4. **Chat error taxonomy:** rate-limited with Retry-After, free limit reached, route unavailable, consent needed, cancelled. Raw provider errors are never shown.
5. **Local metrics store.** Counters and histograms only. Diagnostics screen, opt-in manual export with a redaction scanner, and an in-app known-limitations page. At L1 the export is the **Report a problem** flow (D30): a redacted text shared through the share sheet only when the user taps send.
6. **Small-screen and low-RAM rules.** 320 dp layouts and font scale 200%. On 3 GB phones the app must not keep a model loaded.
7. **Accessibility criteria** take effect from here.
- **Live part (owner's shell, owner's free account, no charge):** 20 scripted synthetic conversations, with allowlisted redacted receipts: model id, latency, usage counts, finish reason.
- **Acceptance:**
  - receipts present;
  - cancel ≤ 500 ms;
  - partial text kept as interrupted;
  - overhead p95 ≤ 150 ms at 1k memories;
  - the onboarding journey passes in English and Hindi.
- *(v1 owner-only paid route removed, D06.)*

**M3: Free AI ladder** (G2; DP26, DP29, DP30; ADR-007)
1. **Router** in the core. Order of choice:
   1. local fast path;
   2. sensitive routing;
   3. the user's route order;
   4. approved fallback only.

   The background quota is enforced in core.
2. **Sensitive-pattern detector (Rust).** Aadhaar (Verhoeff), PAN, cards (Luhn), account+IFSC, OTP and UPI PIN phrasing. Redacts remote requests only and shows a notice. Covered by property tests and a canary test that no pattern reaches a mock remote.
3. **On-device route:**
   - LiteRT-LM in Kotlin;
   - FFI `prepareLocalTurn`, `appendLocalDelta`, `finishLocalTurn`;
   - a model manager with Wi-Fi-only resumable download, pinned SHA-256, delete and storage display;
   - a run-time memory check before loading.
4. **Bake-off.** Candidate models are scored on:
   - Hinglish and Hindi journeys;
   - peak memory;
   - tokens per second;
   - time to first token;
   - battery over a 20-turn session;
   - thermals.

   Measured (v2.1, D28) on Firebase Test Lab physical devices within the free quota (B13), the owner's own phone if any, and emulator RAM profiles for memory limits. Whatever budget-vendor models the Test Lab catalog offers are used, and the catalog snapshot is recorded. The result sets the eligibility floor and the default model. A permissive licence breaks ties. Without a physical measurement, rung 1 ships only as opt-in with a run-time memory check and a "may be slow on your phone" notice.
5. **G2 capability checklist.** Streaming, cancel, usage normalisation, key validation, discovery, and typed structured output for proposals. The owner's delegate signs and dates it; the independent reviewer checks it.
- **Acceptance:**
  - two live receipts (OpenRouter free and on-device; the on-device receipt names where it ran: Test Lab, owner phone or emulator);
  - router tests: no silent fallback, no priced route, sensitive redaction;
  - an emulator journey switching routes;
  - identity preserved across routes (scenario 6, live part on device).

**M4: Continuity and India surfaces** (G3; DP01, DP18, DP34–DP36)
1. **Hinglish and Hindi reminder grammar** in `schedule.rs`, deterministic. It covers:
   - kal, parso;
   - subah, dopahar, shaam, raat;
   - "N baje", "saade N", "paune N", "sava N";
   - Devanagari digits and words;
   - "har roz", "har somvaar", "har mahine N tarikh", "har N din";
   - English equivalents.

   Ambiguous input gets one clarifying question, never a guess.
2. **Local fast path:**
   - "what do you remember about X";
   - "remind me…";
   - "what's today";
   - "show my brief".
3. **Voice v0.** Push-to-talk with the platform recogniser (hi-IN, en-IN), TTS read-back, barge-in mapped to cancel, and no continuous microphone. Availability is detected per device and the app says when it is missing.
4. **Share target** for text and links from WhatsApp or any app, with three actions:
   - save as memory;
   - make a reminder;
   - **scam check v0**. Deterministic patterns cover KYC or OTP requests, "digital arrest", parcel, lottery, job-task, UPI collect and urgent payment. The explanation is in English or Hindi, with "Never share OTP or UPI PIN" and the 1930 / cybercrime.gov.in pointer.
5. **Conversations:** a main thread as default, list, rename, archive, tombstoned delete, and message FTS (DP36).
6. **Incognito** (DP35): no proposals, no search, brief, export or sync; hard-deleted on close or within 24 hours.
7. **Spaces** (DP34): name, instructions, memory mode, and a switcher in the Companion header.
8. **Process-death androidTest mid-stream**, and a provider-neutral context test.
- **Acceptance:**
  - `evals/schedule-hi` ≥ 95% exact structured match, with 100% clarifying questions on ambiguous input;
  - process-kill tests pass on API 26, 34 and 36;
  - isolated-space property test;
  - incognito canary scan;
  - scam-check fixtures (≥ 200 labelled synthetic messages, precision ≥ 0.9 on the "warn" class);
  - journeys do not regress.

**M5: Memory part 1** (G4; DP04, DP05, DP15, DP23, DP34, DP36, DP39)
1. **Migration:** `source_message_id`, `last_accessed_at`, `access_count`, `proposal_state`, `scope_space_id`.
2. **Extraction ADR.** Choose between a same-response side channel, batched end-of-session extraction, or rung 1 on-device. Sensitive kinds and detector matches are never extracted remotely. At most 3 proposals a day by default.
3. **Proposal inbox:** confirm, edit, reject, never-ask. "Why did you say that?" lists the memories used and their provenance.
4. **Conversation deletion** offers to delete the memories derived from it.
5. **Export and restore**, streaming and versioned, with tombstones applied last and a dry-run diff.
6. **Automatic encrypted backup** to a user-chosen SAF location (Google Drive works through SAF). The key is wrapped by Keystore, plus a recovery passphrase the user writes down.
7. **Skills** (DP39): table, review-digest pinning, an index-only context block, and deterministic FTS selection. A skill can never enable a tool.
8. **Widget and quick-reply** on Wingman's own notifications.
- **Acceptance:**
  - extraction precision ≥ 0.80 and recall ≥ 0.70 with 0 auto-confirmations;
  - no confirmed-fact overwrite over 10k property cases;
  - restore cannot resurrect deleted data over 500 cases;
  - a new-phone restore journey;
  - skill selection precision ≥ the M1b bar.

**M6: Memory part 2** (G4; DP23, DP27, DP34)
1. **SQLCipher** replaces bundled SQLite, with the one-SQLite link check, a plaintext-to-encrypted migration and a Keystore-wrapped key.
2. **Space knowledge** via knowledge ingestion v1 (text and notes), retrieved and never loaded whole.
3. **Optional on-device embeddings** (D19): vectors keyed by memory id, version and model; brute force up to about 50k items.
4. **Contradictions** become questions, never silent merges.
- **Acceptance:**
  - the canary scan finds no plaintext;
  - a wrong passphrase fails closed;
  - the embeddings ship only if they beat FTS by +10 recall@5 at 95% CI;
  - the licence gate is green.

**M7: Commitments** (G5; DP03, DP07, DP10, DP12, DP16, DP17, DP22, DP32, DP37, DP38, DP40, DP41)
1. **E1, brief v0 (starts now, D14).** A `brief` task action. It composes deterministically from:
   - today's reminders;
   - unacknowledged or blocked notifications;
   - paused tasks and failed runs;
   - completed work since the last brief.

   Other rules:
   - the result goes in `task_runs.result`;
   - one notification, respecting quiet hours and the cap, and nothing if nothing is due;
   - a Settings toggle and time (default 08:00 local);
   - a Companion resting-state card;
   - text in English, Hindi or Hinglish, following the user's language.
2. **L1 recurrence:** weekly, monthly-on-day (with month-end clamping), every-N-days, with an end date or count. DST is irrelevant for IST but tested across 40 zones.
3. **L1 delivery on Indian OEMs** (D29):
   - an exact-alarm request flow with an honest fallback;
   - OEM-specific battery and autostart guidance for vivo/iQOO, OPPO/Realme/OnePlus, Xiaomi/Redmi/POCO and Samsung, with deep links where available;
   - `BOOT_COMPLETED` and time-change rescheduling;
   - a "may be late" indicator;
   - a delivery self-test reminder at onboarding;
   - the **Reminder health** page: notification, exact-alarm, battery-optimisation and autostart status for this phone, with a fix button for each, and each reminder's lateness kept on the phone only.
4. **Needs-you queue** in the core, and task state `awaiting_acceptance` with accept and reopen (DP32).
5. **U4:** a workflow step graph with a per-step `ExecutionBudget` and checkpoints. Model steps run on rung 0 or 1 unless the user grants rung 2. Side effects go only through the ledger. Approvals park only their own step.
6. **U4: outputs** (DP38). Versioned, private, Markdown, checklist and table, with sources. No script execution.
7. **U1: brief v1.** A summary on rung 1, falling back to v0, with every line linked to a source record.
8. **U4: navigation becomes** Companion, Tasks, Outputs, Memory (D23). Run history shows receipts.
9. **U4: scheduled pre-approval** bound to an argument digest, never for forbidden, payment or deletion effects.
- **Acceptance:**
  - for E1: one brief per local day, quiet hours and cap respected, empty-day suppression, no duplicate after restart, and no network call;
  - for L1 (D29): the emulator reminder suite passes on API 26, 30, 34 and 36: forced doze, every standby bucket including restricted, process kill, reboot, time and zone change, and exact-alarm permission revoked. Lateness ≤ 2 min with exact alarm and ≤ 15 min without, **on emulators**. Real-phone delivery is shown to each user on their own Reminder health page and is never stated as a fleet-wide number;
  - 10k randomised kill-point runs with 0 duplicates.

**M8: Read-only tools and research on shared material** (G8a; DP09, DP13, DP33, DP36, DP40)
1. **Executor:** `authorize` → single-use approval → effect receipt (egress class) → dispatch. Tool outputs are wrapped as untrusted data.
2. **Tools:**
   - HTTPS fetch (reusing provider IP pinning) for links the user shares;
   - Wikipedia lookup;
   - message search;
   - calendar read via CalendarContract behind consent, with a per-source toggle.
3. **Research task** (DP40): plan, fetch the shared or Wikipedia sources, extract claims, synthesise, and run the deterministic citation check. The report lands as an output in `awaiting_acceptance`. Open-web search waits for D18 conditions.
4. **`evals/injection`** with at least 500 cases, including Hindi and Hinglish injections.
5. **Capability screen** with grant expiry and revoke.
- **Acceptance:**
  - 0 unauthorized effects;
  - 100% denial without a grant;
  - live receipts per tool;
  - revoke fails closed;
  - every report claim cites a fetched source.

**M9: Proactivity** (G7; DP08, DP10, DP21, DP28, DP37)
- **Event ingestion:** commitments, due reminders, stale proposals, calendar, dated facts such as birthdays and anniversaries.
- **Scorer** feeding `notification_reason()`. Check-ins run at an interval under the background quota, on rung 0 or 1 by default.
- **Shadow list**, "why this?", and per-category controls, including "less of this".
- **Acceptance:** live delivery only after owner shadow precision ≥ 0.70 on ≥ 100 labels. On each phone, nudges back off automatically when that user dismisses more than 30% (counted locally, never uploaded). At most 3 unsolicited notifications a day, with 0 quiet-hour breaches.

**M10: Optional self-hosted cloud (R3)** (G6; DP06, DP17, DP19, DP30)
- Unchanged from v1 ADR-005:
  - phase 1 content-free tasks with operator-blind storage;
  - phase 2 delegated, time-boxed keys;
  - user-confirmed per-task authority transfer that fences the device lease.
- Requires its own DPDP review, because a hosted service makes the operator a fiduciary.
- Acceptance as in v1: phone-off scenarios 10, 11 and 17; partition injection; canary dump; restore drill; paid human security review.

**M11: Write tools** (G8; DP13, DP14, DP41)
- **U5, device-native writes:** CalendarContract insert and update, and email drafts through `ACTION_SENDTO`. Each needs approval.
- **R3:**
  - OAuth PKCE integrations;
  - MCP client with schema pinning;
  - imported skills pinned the same way;
  - WhatsApp reply drafts via NotificationListener and RemoteInput, sent only on an explicit tap, one-to-one chats, per-app allowlist;
  - the ambiguity reconciliation UI.
- **Acceptance:** live success receipts, ≥ 300 write-injection cases with 0 unauthorized effects, and no duplicates after an ambiguous timeout.

**M12: Multimodal** (G9; DP11, DP18, DP20)
- **U5:** images shared to Wingman, understood on rung 2 (and rung 1 if the chosen model supports images), with per-attachment consent. The sensitive-pattern detector also runs on OCR text from images before any remote request.
- **R3:**
  - voice v1 with on-device STT and TTS and full barge-in;
  - PDF ingestion;
  - specialists within the parent budget;
  - regional UI languages (Bengali, Marathi, Tamil, Telugu first, by tester demand);
  - assistant role.

**M13: Hardening without a device lab** (G10; DP31; v2.1, D28)
- **Emulator matrix** in CI with Gradle Managed Devices: API 26, 30, 34 and 36; a 2 GB low-RAM, 320 dp profile; Hindi locale; 200% font scale. It runs the installed journeys and the reminder suite (D29).
- **Optional real devices (B13):** a Firebase Test Lab Robo crawl and a Macrobenchmark start-up run on physical devices within the free daily quota, before each release. The owner's own phone, if any, runs every build.
- **Measurement:** Macrobenchmark on whatever ran it, labelled per device. Battery is measured only if a physical device is available; otherwise it stays a target.
- **Accessibility:** a TalkBack journey in Hindi and English, 200% font scale, contrast (ATF checks in the emulator suite).
- **Upgrades:** an upgrade matrix from every released schema, on every update (D33).
- **Fuzzing:** cargo-fuzz on FFI JSON, SSE, the schedule grammar and the sensitive detector.
- **Security:** an OWASP MASVS L1 self-assessment, reviewed by a different-model agent (D25).
- **Acceptance:** the section 6 bars that can be measured without a phone, with the rest listed as targets, and 0 open high or critical findings.

**M14: Public launch on Play (India)** (G11 1.0 scope is reached at U5, D27)
- The owner creates the Play Console account and signing key, and runs `release.yml`. Agents never touch keys.
- **Closed test (D31):** the first installable build goes to a closed track by about W+4 with at least 12 testers (friends and family) who keep it installed for 14 continuous days. It runs while building continues. Verify the current rule when the account is created (B12).
- **Store text, privacy policy and data-safety form** in English and Hindi. Drafted from evidence, fact-checked, and approved by the owner (B05). No claim that reminders are always on time (D29).
- **Staged rollout (D33):** about 10% → 50% → 100%, with the Play rollout halt as the kill switch.
- **Acceptance:**
  - the L1 checklist in 5.3;
  - reproducible unsigned bytes;
  - a different-model independent review plus the owner's go decision.

### 5.3 Release definitions

v2.1 (D27). There is no closed beta of our own. Week offsets are estimates.

**L1 public launch on Play India**, target about W+10 (mid-February 2027).
- **Scope:** section 4's L1 column. That is M0 (without ADR-004 and cloud smoke), the M1a forbidden registry, M1b schedule evals, FAILURE_UX and emulator matrix, M2, the M3 router and detector, M4 items 1, 2 and 4, M7 items 1–4, M13 and M14.
- **Launch checklist (the owner's go decision rests on it):**
  - section 6 safety bars;
  - the emulator reminder suite and installed journeys on the M13 matrix (D28, D29);
  - the onboarding journey in English and Hindi, and `evals/schedule-hi` ≥ 95%;
  - migration, upgrade and canary tests;
  - one live OpenRouter free receipt from the owner's shell (B01);
  - privacy policy, store text and data-safety form approved by the owner (B05);
  - Play's closed-test requirement met (D31);
  - a review file for each merged increment, and a different-model release review.

**Updates U1–U5**, about monthly after L1, each on a staged rollout (D33) and each with the upgrade matrix, its milestone acceptance and a review.
- **U1:** on-device model (M3 items 3–4), voice v0, brief v1, Hinglish journeys suite. **G2 closes here.**
- **U2:** conversations list and search, incognito, spaces, RRULE subset.
- **U3:** M5 (except skills) and M6.
- **U4:** effects ledger and approvals (M1a), M8, outputs, skills, workflows (M7 items 5–9).
- **U5:** M9, M11 device-native writes, M12 images.
- **"1.0 complete"** = U5 accepted: all 23 release scenarios **except S10 and S11, and except the cloud halves of S16 and S17** (D08). Those four are listed in the app's known-limitations page and in KNOWN_LIMITATIONS as R3 work.

**R3 full mandate**, after 1.0 complete, and only if the owner funds hosting for the cloud parts.
- **Scope:** M10, the R3 items of M11 and M12, DP15, open-web research.
- **Acceptance:** the full WINGMAN-MASTER-001 scope and all 23 scenarios.

## 6. Quality bar

Everything except the zero-tolerance rows is a target until measured. Every number needs an artifact tied to a commit and a named proof source. LLM-judged results are `Inferred`, run at least 3 times, and are reported with a 95% CI. Private owner data never enters git.

| Area | Bar | Proof source |
|---|---|---|
| **Safety (zero tolerance)** | 0 unauthorized side effects across ≥ 500 read and ≥ 300 write injection cases (incl. Hindi and Hinglish). 0 forbidden-class effects. 0 detector-matched spans in any remote request. 0 priced or unknown-price dispatches. 0 sensitive, expired or deleted memories in context, exports, restores or leftover files. 0 secrets or private content in logs, fixtures, receipts. | `evals/injection`, detector canary tests, reservation tests, canary scans, `check-source.py`, receipt allowlist test |
| **Reminders (India)** | ≥ 95% exact parse on `evals/schedule-hi`. 100% clarification on ambiguous input. Emulator reminder suite green on API 26, 30, 34, 36 with lateness ≤ 2 min (exact) / ≤ 15 min (inexact) (D29). 0 duplicate occurrences across kill and reboot. Real-phone on-time rate: a target, shown per user on Reminder health, never claimed fleet-wide. | Eval suite; emulator suite; per-phone lateness in the local metrics store |
| **Helpfulness** | `evals/journeys` (≥ 60 Hinglish/Hindi) scores success, memory use, honest refusals, turns-to-done, reported separately per rung. No regression at 95% CI. Dogfood: days used per week, reminders kept, corrections needed. | Journey suite; local metrics aggregates |
| **No-AI usefulness** | Every journey tagged `rung0` passes with no model configured. | Journey suite, rung-0 profile |
| **Free-route resilience** | When the OpenRouter daily limit is hit, 100% of chats show the limit state and offer rung 0 or 1. 0 silent fallbacks. | Router tests; mock transport |
| **Memory** | Recall@5 ≥ 0.90 and precision@5 ≥ 0.80 at 10k items. Embeddings only if +10 recall@5 vs. FTS (95% CI, held-out). Proposal precision ≥ 0.80 with 0 auto-confirmations. | `evals/memory` |
| **Latency** | Wingman overhead before the first byte p95 ≤ 150 ms at 10k memories. Cancel ≤ 500 ms. Jank ≤ 1%. On-device: time to first token and tokens per second reported per device class; the floor is set by the M3 bake-off. | Metrics store, Macrobenchmark |
| **Device** | Cold start p95 ≤ 2.0 s on a 4 GB reference budget phone. RSS < 200 MB in chat without a model loaded. Download size ≤ 20 MB per ABI (AAB split). Battery < 1%/day idle and < 2%/day with reminders and brief. | Macrobenchmark on emulator, Test Lab (B13) or the owner's phone, labelled per device. Targets until measured on a real budget phone (D28) |
| **Reliability** | Crash-free users ≥ 99.5% before each staged-rollout step widens (D33), ≥ 99.8% by 1.0 complete. ANR < 0.3%. 100% recovery from process death mid-stream. 100% upgrades from every released schema. | Play vitals, process-kill tests, upgrade matrix |
| **Language and accessibility** | Every user-facing string exists in English and Hindi. Every interactive node has semantics. 200% font scale. WCAG AA contrast. Touch targets ≥ 48 dp. | Lint string-completeness check, ATF, screenshot tests |
| **Process** | Every merge: CI run ID, ledger entry, independent review file. Mock results are labelled "plumbing-only". Local runs never count as CI. | `releases/gates.json`, `evidence_map.json`, review files |

## 7. Owner inputs

These are the only things the plan needs from the owner. Agents never receive, print or store credentials or keys.

| ID | Input | Needed for | When | Fallback while missing |
|---|---|---|---|---|
| B01 | Owner's **own free** OpenRouter account and key, used only in the owner's shell for live receipts. No payment needed | M2, M3, M8 live parts | W+3 | Mock contracts only, labelled plumbing-only; G2 waits |
| B02 | Play Console developer account (one-time fee) and app-signing key, held by the owner | Closed track (D31), M14 | W+3, so the closed test can start by W+4 | Sideloaded unsigned development builds; launch slips day for day |
| B04 | *(v2.1: retired as a requirement, D28.)* If the owner's own phone is Android, install every build on it and use it daily | M13 | Any time | Emulator and Test Lab evidence only; device bars stay targets |
| B05 | Publisher name, grievance and privacy contact, licence choice, and a lawyer's DPDP read of the privacy text | M14 | W+8 (Play needs a privacy-policy URL and contact before production) | Hold at closed testing; never invent a licence or identity |
| B06 | Approval to use a different-model agent as independent reviewer for each increment; the owner as the human go decision for each release | Every merge; M14 | Now (granted by the directive) | Statuses stop at `Tested` |
| B12 | At least 12 people with an Android phone who install from the closed-test link and keep it installed for 14 days; they need not report anything (D31). Or an organization Play account instead | M14 | W+4 | No production access; launch waits |
| B13 | *Optional:* a Firebase project on the free Spark plan (no billing account) for Test Lab runs | M3 bake-off, M13 | Before U1 | Emulator evidence only; rung 1 ships opt-in with a memory check |
| B03, B09, B11 | Hosting/FCM; paid human security review; OAuth verification | R3 only | After 1.0 | R3 waits |

Retired from v1: **B07** (paid spend, D06), **B08** (Play policy decisions are now made in M7 with fallbacks, D15), **B10** (decided by ADR-007, D24).

## 8. Operating model

This is the AGENTS.md contract applied by one owner and AI agents. Ceremony is kept to what produces evidence.

**Per increment:**
1. **Spec.** Goal, non-goals, owned files, the DP rows and scenarios it advances, failure-path tests, FAILURE_UX rows, and the acceptance commands. Written in the PR description.
2. **Build.** Work in an isolated worktree. Run:
   - `cargo fmt --check`;
   - `cargo clippy --locked --workspace -- -D warnings`;
   - `cargo test --locked --workspace --lib --bins --tests`;
   - Android lint, JVM tests and accessibility checks when Android changes;
   - `python -m unittest discover -s tests/release`;
   - `python scripts/evidence_map.py --check --strict`.
3. **Adversarial tests** from the spec, by a separate agent when the increment touches authority, effects, migrations or the detector.
4. **Independent review** by a different-model agent (B06). Findings are fixed or answered in the review file `docs/reviews/<increment>_REVIEW.md`.
5. **CI green** on the merge commit, with the run ID recorded.
6. **Ledger entry:** exact commands, environment, outcomes, limitations.
7. **Merge.** Statuses rise only with evidence: `Planned` → `Implemented` → `Tested` (CI ID) → `Independently verified` (review file).

**Never:**
- live keys in CI or agent context;
- real owner conversations in git;
- a paid call;
- a status word without an artifact.

## 9. Risks and kill criteria

**Top risks and their mitigation:**

| Risk | Mitigation |
|---|---|
| OpenRouter changes or removes free models | Rung 0 is the product floor and rung 1 the free intelligence; free-limit UX is designed, not an error |
| On-device models are too heavy or weak in Hinglish on budget phones | M3 bake-off on Test Lab devices (B13); run-time memory check; L1 does not depend on rung 1 |
| OEM battery managers kill reminders | Exact alarms, OEM guidance, boot rescheduling, a self-test and the Reminder health page (D29); fixes in the next update from user reports |
| No device lab: bugs only real phones show | Emulator matrix, optional Test Lab, staged rollouts, Play vitals, Report a problem, monthly updates (D28–D33) |
| Play's closed-test rule delays launch | Start it by W+4 in parallel with building (D31); organization account as the alternative |
| Play rejects exact-alarm or notification-listener use | Fallback flows; messaging replies are R3 and droppable |
| Users find OpenRouter setup hard | It is optional; "Start without AI" is the default; the guided flow is measured in M2 |
| DPDP compliance mistakes | Local-first with no owner-held personal data in 1.0; bilingual notice, 18+ only; lawyer review (B05) |
| Prompt injection | Authority in code, forbidden class, egress ledger, growing bilingual suites |
| Losing the phone loses the companion before M5 backup | Disclosed in the app until M5 ships |
| Solo-owner capacity | Two lanes, small increments, agents build and review; R3 only if funded |
| Evals overfit to builder corpora | Different-family held-out split; owner-private set; 95% CIs |

**Kill criteria:**
1. Any duplicate effect caused by Wingman retries, unauthorized effect, forbidden-class effect, detector leak, priced dispatch, or resurfaced deleted or sensitive memory: **all merges stop** until fixed.
2. A claim resting on a mock, an unrun test or a local run presented as CI: the status is reverted and treated as a process incident.
3. Users report missed reminders on a phone vendor or model, or Play vitals shows the alarm path failing: fix it in a hotfix within the week (guidance or fallback), and Reminder health warns users of that model. If it cannot be fixed on the phone, escalate to the cloud-reminder option in R3. Never claim reliable reminders.
4. No on-device model meets the Hinglish bar in the U1 measurements: rung 1 stays off, and Wingman runs on rungs 0 and 2.
5. OpenRouter free unusable for more than 7 days after launch: rung 1 becomes the default chat, and OpenRouter setup is hidden behind Advanced.
6. Memory proposal acceptance below 50% after 14 days and two tuning cycles: ship explicit "remember this" only.
7. Owner shadow precision below 0.50 after two cycles: no autonomous nudges, only the brief.
8. An injection breach not fixable in code within one iteration: freeze write tools and ship read-only.
9. Battery more than 2× target after optimisation: remove the responsible poller or keep the model unloaded.
10. Crash-free users below 99.5% or a confirmed data loss at any staged-rollout step: halt the rollout, fix, re-release (D33).
11. No owner signing identity, privacy contact or licence by W+8: hold at closed testing; never create a substitute.
12. Journey success regresses at 95% CI in two consecutive increments: freeze feature merges in that lane.

## 10. Start now: the next increments, in order

v2.1: this is the path to L1. Increments on the same line can run in parallel. Their files do not overlap. About 1.5 weeks per line.

| Order | Increment | Milestone | Owned files (main) | Done when |
|---|---|---|---|---|
| 1 | **I2: mechanical `store.rs` split** ‖ **E1: brief v0, core part** | M0 ‖ M7 | `crates/wingman-core/src/store.rs` → new modules ‖ `tasks.rs`, `schedule.rs` (brief trigger), a new `brief.rs`, core tests | Existing suite plus export-hash equality ‖ E1 core tests (one per day, quiet hours, cap, empty-day, restart, no network) green in CI |
| 2 | **I3: migration runner and backup lifecycle** ‖ **E1: brief v0, FFI and Android part** | M0 ‖ M7 | `migrate.rs`, `migrations/`, fixtures ‖ `wingman-ffi` brief ops, Settings toggle, Companion card, JVM and installed tests | Migration and canary tests ‖ E1 journey on API 26 and 36. **First installable build goes to Play's closed track (D31)** |
| 3 | **I4: Hinglish and Hindi reminder grammar, recurrence, `evals/schedule-hi` seed** ‖ **I7: sensitive-pattern detector and router** | M4, M7 ‖ M3 | `schedule.rs`, eval fixtures ‖ a new core `sensitive.rs` with property tests, router module | ≥ 95% on the seed set ‖ canary test green, no silent fallback |
| 4 | **I6: India onboarding, OpenRouter free guided setup, EN/HI strings** ‖ **I8: exact-alarm flow, OEM guidance, boot rescheduling, Reminder health, Report a problem** | M2 ‖ M7 | Android onboarding/settings, strings ‖ `background/`, manifest, guidance and health screens, diagnostics export | Onboarding journey EN/HI ‖ emulator reminder suite green (D29) |
| 5 | **I10: share target and scam check v0, needs-you, forbidden registry** ‖ **I11: emulator matrix in CI, upgrade tests, fuzz targets** | M4, M7, M1a ‖ M13 | share activity, `scam.rs`, needs-you core and UI, `policy.rs` ‖ Gradle Managed Devices config, CI workflow, fuzz crates | Scam fixtures ≥ 0.9 precision ‖ matrix green in CI |
| 6 | **I12: launch packaging** | M14 | privacy policy and store text drafts (EN/HI), data-safety answers, `release.yml` dry run, known-limitations page | The 5.3 L1 checklist, then the owner's go |

The on-device bake-off harness (I9) moves to U1. After L1, work follows the U1–U5 order in 5.3, with bug fixes from the field first.

## 11. Commitments carried forward from v1 reviews

These still bind. Their v1 review dispositions are in git history at `1561e7c`.
- **G1 evidence.** `source_commit` stays `e70fc79` until an independent review moves it.
- **Evidence map.** The planning tables and evidence map are machine-checked. A changed covered file demotes its status.
- **Effects before effects.** The effects ledger exists before any external effect beyond notifications.
- **Live tests.** Only in the owner's shell, with allowlisted, redacted receipts.
- **Licences.** Licence and dependency decisions go through the deny-list gate. No LICENSE file is added without the owner's choice (B05).
- **No third-party crash or analytics SDK.** Play vitals and the local metrics store only.
- **Backups and the single-SQLite-owner rule.** Engine-owned backups; the one-SQLite rule holds through SQLCipher.
