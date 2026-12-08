# ADR-006 — Workspace model: spaces, outputs, skills, daily brief and acceptance

Status: **Accepted** by the owner's delegate on 2026-12-08, under the owner's directive to take ownership. MASTER_PLAN v2 decisions D11–D14, D18 and D23 settle the open points. Date: 2026-12-08. Nothing in this ADR is `Implemented`. It adds DOT_PARITY rows DP34–DP41 and places their work in existing MASTER_PLAN milestones. It adds no milestone. MASTER_PLAN v2 section 4 assigns each item to R1, 1.0 or R3.

## Context

Dot remains the primary behavioral reference. The owner asked for Wingman to combine Dot with Claude and Claude Duet. Their public documentation describes workspace behaviors that Wingman's plan covers only partly:

- **Claude Duet:**
  - one main thread plus optional topic channels that share one memory;
  - a morning brief;
  - Tasks and Make tabs, which keep routine progress and finished work out of the chat;
  - approvals before sending, paying, signing or deleting, while the rest of the work continues;
  - actions that are refused even with approval;
  - checks of connected accounts at intervals.
- **Claude:**
  - projects with their own instructions, knowledge and memory, where large knowledge is retrieved rather than loaded whole;
  - past-chat search;
  - incognito chats;
  - artifacts that are viewed, edited and shared, and start private;
  - skills that load on demand;
  - research made of searches that build on each other;
  - scheduled tasks that each have an approval mode.

Sources, access dates and conflicts between them are in `research/DOT_RESEARCH.md` (C01–C10). These are documented behaviors of other products, not their internals. Wingman copies observable behavior only, never names, branding or interface.

Wingman's constraints still apply unchanged. That covers:

- local-first Rust ownership of identity, memory and execution state;
- BYOK with free-only routing by default and bounded reservations for paid routes;
- one execution authority per occurrence;
- grants and receipts for every external effect;
- external content handled as data;
- no claim without evidence.

Where a reference product conflicts with these constraints, the constraint wins. For example, Duet picks a model and effort for the user, research uses connector tools without asking each time, and Duet runs cloud-first. Wingman does none of these.

## Decision

### 1. Spaces (DP34)

- A space has a name, its own instructions and a memory mode. The **main thread** is the default conversation, with no space.
- **Memory mode** settles a conflict between the references. Duet channels share one memory; Claude projects keep project memory away from other projects.
  - `shared` (the default): facts learned in the space go to the global memory.
  - `isolated`: facts learned in the space default to space scope. They are never assembled into another space or the main thread.
- Context assembly order:
  1. companion identity and instructions;
  2. space instructions (bounded);
  3. global memory plus current-space memory;
  4. space knowledge (M6, retrieved by FTS or hybrid search, never loaded whole);
  5. recent messages.

  Every part stays inside the existing `max_bytes` budget.
- Schema direction (exact columns per ADR-004):
  - a `spaces` table;
  - `conversations.space_id`, where NULL means the main thread;
  - `memories.scope_space_id`, where NULL means global.
- Deleting a space tombstones its conversations and space-scoped memories. Its shared facts stay, and the user can review them.

### 2. Incognito conversations (DP35)

- An incognito conversation:
  - never produces memory proposals;
  - never appears in conversation search, the brief, export or sync.
- It is hard-deleted when closed, or after 24 hours at the latest. The engine deletes it, and `secure_delete` plus a WAL checkpoint follow.
- This is stricter than the reference, which retains incognito chats server-side for a default period. Local ownership makes the stricter rule cheap.
- Incognito is not offered inside an isolated space in v1. An isolated space already gives that separation.

### 3. Past-conversation search (DP36)

- Message FTS (M4) answers "what did we say about X" through the local fast path, with no model call.
- From M8, the same search is a read-only tool. It searches only allowed scopes:
  - the main thread and shared spaces, or the current isolated space;
  - never incognito conversations, deleted conversations or other isolated spaces.
- Results enter context as untrusted data.
- Deleting a conversation offers to delete memories whose provenance points to it. The M5 `source_message_id` makes this possible. The reference keeps memory derived from a deleted chat.

### 4. Outputs (DP38)

- An output is a versioned document produced by a task, a research run or the brief: `outputs` plus immutable `output_versions`.
- Each version records:
  - its author (`companion` or `user`);
  - a body;
  - structured `sources`: entity references and fetched URLs with their fetch receipts.
- A user edit creates a version. A companion revision is a proposal shown as a diff until the user accepts it.
- v1 formats:
  - a Markdown subset;
  - checklists and tables as structured JSON, rendered natively in Compose.
- **No HTML or script execution in v1.** Markup is rendered as text. Any later interactive format needs its own ADR, covering a sandboxed WebView with JavaScript off and no network.
- Outputs start private. Sharing uses the Android share sheet or SAF export, as an explicit user action. Outputs are included in the versioned export.

### 5. Task acceptance and the "needs you" queue (extends DP32)

- A finished **run** differs from a **task** the user accepts.
- New task state `awaiting_acceptance`:
  - the companion may propose that a task looks finished and attach evidence;
  - the user accepts it, or reopens it with a note.
- **Auto-complete is allowed only** when the completion evidence is a deterministic receipt, such as a delivered reminder. The references conflict here: one Duet page says only the user marks tasks complete; another says Duet can close a task and the user can reopen it. Wingman takes the stricter rule wherever evidence is not deterministic.
- A **needs-you** queue in the core lists the following, each linked to its source record:
  - pending approvals;
  - ambiguous effects (M1a);
  - `awaiting_acceptance` tasks;
  - memory proposals (M5);
  - blocked reminders (M0 item 10).

### 6. Daily brief (DP37)

- The brief is an opt-in system commitment: a task with action `brief` and a `Daily` trigger.
  - It runs at the user's time, by default 08:00 local. It is never sent during quiet hours.
  - It counts as one notification against the daily cap.
- **v0 is deterministic and needs no model or network.**
  - It composes from local state:
    - the needs-you queue;
    - today's reminders and scheduled runs;
    - work finished since the last brief;
    - stale threads.
  - Its result is stored as the run result in `task_runs.result`. The app shows it on the Companion resting state, and it sends one notification.
  - Once outputs (DP38) and the main thread exist, the brief also writes one `brief` output and one post in the main thread.
  - If there is nothing to report, it sends nothing.
- **v1** may add a model-written summary. By default it runs on the on-device model (ADR-007 rung 1) and uses OpenRouter free only if the user grants that for the brief. Its limits:
  - only on an eligible route inside a reservation;
  - it falls back to v0 on any failure;
  - every line must link to a source record.
- Later sources, each behind its own consent and grant:
  - calendar read (M8);
  - email and messages (M11);
  - relevance scoring and the "something I noticed" category (M9 shadow mode first).

### 7. Skills (DP39)

- A skill is a named procedure: a name of at most 64 characters, a description of at most 1,024 characters and a bounded body. It has:
  - an origin: `user`, `bundled` or `imported`;
  - a declared `required_tools` list;
  - a `reviewed_digest`.
- **Progressive disclosure.** Only the names and descriptions of enabled skills go into context, bounded in count and bytes. A body loads only when selected.
- Selection, in two steps:
  - **Up to M8:** deterministic. FTS match of the user message against skill descriptions above a threshold, or explicit invocation. This works on free models without tool calling.
  - **From M8:** a `load_skill` tool call is added for models that support tools.
- **A skill is never authority.**
  - Its `required_tools` still need grants.
  - Text in a skill that claims permission is ignored by policy, and a test proves it.
- **Review and pinning.**
  - Imported skills are untrusted until the user has read the full text.
  - Any change to the body or tool list clears `reviewed_digest` and disables the skill until it is reviewed again, the same pinning rule as MCP schemas.
- Skills are separate from `Procedural` memory. Learned procedures can be offered as skill proposals later. They never become skills silently.

### 8. Research reports (DP40)

- A research task follows a fixed pipeline:
  1. plan;
  2. bounded fetch steps (M8 tools, each an egress effect with a receipt). In 1.0 the sources are the links, text and documents the user shares, plus Wikipedia. Open-web search waits until a free, consumer-eligible search API is verified (MASTER_PLAN D18);
  3. claim extraction with source spans;
  4. synthesis;
  5. **deterministic citation check**.
- Citation check rules:
  - every claim paragraph cites at least one source that was actually fetched;
  - a citation to an unfetched URL fails validation;
  - a report that runs out of budget is marked incomplete, not finished.
- `ExecutionBudget` bounds steps, tools, tokens and wall time. Free-only refuses a search or model of unknown price.
- **Where it runs:**
  - On the device, it runs as checkpointed steps (M7 step graph), each within WorkManager's execution window.
  - Long runs need cloud authority (M10 phase 2) and are never moved there silently.
- The result is an output that lands in `awaiting_acceptance`.

### 9. Approvals that do not block, and refused actions (DP41)

- An effect that waits for approval parks only its own step. Independent steps continue, and the approval appears in the needs-you queue and the next brief.
- The trusted tool registry gains a **forbidden** risk class that no grant, approval or pre-approval can unlock:
  - trading securities or crypto;
  - moving money between accounts;
  - acting in an account that is not the user's;
  - typing passwords or payment credentials into fields.
- **Scheduled pre-approval.** A scheduled occurrence may carry a grant that is pre-approved, revocable and time-limited, and bound to a fixed argument digest. Forbidden, payment and deletion effects cannot be pre-approved. Sends need per-message approval unless the user creates a fixed-reply rule, as in the ROADMAP messaging-replies section.

### 10. Things deliberately not copied

- **Model choice and effort.** A user model picker and automatic effort are not copied. Wingman keeps provider and model choice with the user. "Think harder" is a per-request option, available only when the route supports it, and its cost sits inside the reservation (M3).
- **Cloud-first execution.** Not copied; cloud stays optional (ADR-005, M10).
- **Payments.** Purchase flows are not planned.
- **Background checks** at an interval belong to M9. Each check counts against a separate background budget shown under Spending. Duet notes that its own background checks consume plan limits.

## Android information architecture (target, staged)

- Tabs become **Companion**, **Tasks**, **Outputs** and **Memory**.
  - Companion is the main thread, with a space switcher in its header.
  - Tasks holds the needs-you queue, work in progress, scheduled items (reminders included) and history. Activity becomes this history.
  - Outputs is the versioned output list.
  - Settings stays a pushed screen.
- **Staging:**
  - "Reminders" is renamed "Tasks" only when non-reminder tasks exist (M7).
  - The Outputs tab appears only when DP38 ships.
  - Until then the current four tabs stay.
- Copy and visuals follow `design/DESIGN.md`. No reference product's names, iconography or layout are reproduced.

## Alternatives considered

- **One memory for everything** (Duet only). Rejected as the only mode. Users who keep work for different clients need separation that is enforced in code, not just suggested in a prompt.
- **Isolated memory per space by default** (Claude projects only). Rejected as the default. It fragments what the companion knows about its single owner.
- **Executable HTML outputs from v1.** Rejected. WebView script execution enlarges the attack surface before the tool and injection defenses of M8 exist.
- **Skill selection only through tool calls.** Rejected. Free models often lack reliable tool calling, and deterministic selection is cheaper and testable.
- **Agent-closed tasks.** Rejected except where a deterministic receipt exists, because AGENTS.md forbids claims without evidence.

## Consequences

- New schema arrives through the migration runner (M0) in the milestones that own each part: spaces and conversation flags in M4, memory scope in M5, outputs, acceptance state and the brief in M7, skills in M5.
- `assemble_context` gains space and skill sections. Their byte limits need eval coverage (M1b) and a persona-consistency eval per space (M4).
- The needs-you queue becomes a core query that the Android Tasks tab and the brief share. It is not duplicated in Kotlin.
- Every new error code needs a FAILURE_UX row and a UI test (M1b merge criterion).
- Reopen DP04, DP05, DP21, DP22 and DP32 evidence when these changes land (DOT_PARITY maintenance rule 6).

## Decisions (settled 2026-12-08, MASTER_PLAN v2)

1. **Priorities.** DP41 is P0 and DP34–DP40 are P1. MASTER_PLAN v2 section 4 places each in 1.0 or R3. R3 placements are explicit, recorded deferrals (D13).
2. **Brief v0 early.** Approved as increment E1, starting now in parallel with I2 (D14). It needs no model, no network and no new table: the task body is JSON and the result fits `task_runs.result`. Brief settings are new fields with defaults in the JSON settings body. Its only external effect is a notification through the existing reminder path, so it joins the effects ledger when M1a moves that path. Text follows the user's language (English, Hindi or Hinglish).
3. **Defaults.** `shared` is the default memory mode (D11). The stricter task-acceptance rule applies (D12).

## Revisit

Revisit when:

- the reference products change these behaviors (recheck C01–C10 before each parity milestone);
- dogfood shows the brief is ignored, using a dismiss and open-rate aggregate from the local metrics store (M2);
- skill selection precision falls below the M1b eval bar.
