# Dot reference research

Research date: **2026-11-28**. Product requirement: **WINGMAN-MASTER-001**.

## Method and evidence boundary

The initial Phase 0 research inspected official public OpenAI documentation, the published product walkthrough, and the public launch announcement. Official Anthropic and xAI documentation provides secondary comparisons. G0's documentary review was accepted before the follow-up visual inspection recorded below. No private implementation, authenticated product session, source extraction, or access bypass was used. Public images were temporarily retrieved for that follow-up; no proprietary media was added to Wingman. This is **documentary and public-media research**, not a hands-on usability test or proof of reliability under load. An official statement verifies what a supplier documents; it does not independently verify how consistently its product works.

Reference evidence and Wingman delivery are separate axes. `Verified` means a cited primary source documents the behavior. `Inferred` describes an interpretation that the source does not establish. `Unverified` means no adequate reference evidence was found. None of these labels means Wingman implements the capability. See [DOT_PARITY.md](../DOT_PARITY.md) for independent implementation, test, and review fields.

## Source register

All sources were accessed on 2026-11-28, except C02–C12, which were accessed on 2026-12-08 (C01 was re-read then). Undated pages are living documentation; recheck before claiming present-day parity. Do not infer an original publication date from a crawler timestamp.

| ID | Primary source | Date evidence | What this research uses it for |
| --- | --- | --- | --- |
| D01 | [Meet dots](https://learn.chatgpt.com/docs/dots) | Living documentation | Ongoing responsibility, interruption, background follow-through |
| D02 | [Get started with your dot](https://learn.chatgpt.com/docs/dots/getting-started) | Living documentation | Setup, optional connections, initial task, event setup |
| D03 | [Tasks and memory](https://learn.chatgpt.com/docs/dots/tasks-and-memory) | Living documentation | Memory/context distinction, delegated work, schedules |
| D04 | [Connect computers and apps](https://learn.chatgpt.com/docs/dots/computers-and-apps) | Living documentation | Cloud persistence, takeover, sign-in, app permissions |
| D05 | [Message your dot](https://learn.chatgpt.com/docs/dots/channels) | Living documentation | Voice, contact methods, audience boundaries |
| D06 | [Control your dot](https://learn.chatgpt.com/docs/dots/controls) | Living documentation | Action review, instructions, activity, stop semantics |
| D07 | [Getting started with your dot — Help Center](https://help.openai.com/en/articles/20001530-getting-started-with-your-dot) | Displayed “Updated: 2 days ago” at access | Mobile attachments, disconnection, troubleshooting |
| D08 | [Personalize your dot — published walkthrough](https://learn.chatgpt.com/training/walkthroughs/personalize-your-dot) | Undated; labelled a 15-minute walkthrough | Feedback, result review, responsibility definition |
| D09 | [Safety and security in dots](https://learn.chatgpt.com/docs/enterprise/dots-security) | Living enterprise documentation | Research permissions, retained context, deletion boundaries |
| D10 | [DevDay 2026](https://learn.chatgpt.com/docs/whats-new/devday-2026) | Published 2026-09-29 | Launch provenance |
| D11 | [Introducing dots — official launch page](https://openai.com/index/introducing-dots/) | Published 2026-09-29; retrieved 2026-11-28 | Follow-up visual inspection of three public desktop workspace illustrations; public video embed discovery |
| D12 | [The dots demo, take two — OpenAI DevDay 2026](https://www.youtube.com/watch?v=fHEIw5CcN5U) | OpenAI channel; published 2026-10-01 | Official demonstration discovered; only metadata retrieved, not visually reviewed |
| D13 | [Meet Dots: Personal AI Assistants — OpenAI Academy](https://academy.openai.com/public/clubs/k-12-education-aacga/videos/meet-dots-personal-ai-assistants) | Posted 2026-11-04 | Official walkthrough discovered; sign-in/join notice observed, video not reviewed |
| C01 | [Get started with Claude Duet](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet) | Displayed “Updated yesterday” at access; re-read 2026-12-08 (“Updated over a week ago”) | Secondary experience and documented limitations; channels, brief, Tasks/Make tabs, approvals, refused actions |
| C02 | [Introducing Claude Duet](https://claude.com/resources/articles/claude-duet) | Published 2026-10-21; accessed 2026-12-08 | Launch description, background work, check interval, approval and safety model |
| C03 | [Use Claude Duet to proactively handle your everyday tasks](https://academy.claude.com/tutorials/use-claude-duet) | Undated tutorial; accessed 2026-12-08 | Tabs, message types, task closing, scheduling, setup |
| C04 | [What are projects?](https://support.claude.com/en/articles/9517075-what-are-projects) | “Updated over a week ago” at access 2026-12-08 | Project instructions and knowledge; beta project version |
| C05 | [Retrieval augmented generation (RAG) for projects](https://support.claude.com/en/articles/11473015-retrieval-augmented-generation-rag-for-projects) | Dated 2026-10-30; accessed 2026-12-08 | Automatic retrieval when project knowledge is large |
| C06 | [Use Claude's chat search and memory](https://support.claude.com/en/articles/11817273-use-claude-s-chat-search-and-memory-to-build-on-previous-context) | “Updated this week” at access 2026-12-08 | Past-chat search, project-scoped memory, sensitive-topic and hard exclusions |
| C07 | [Use incognito chats](https://support.claude.com/en/articles/12260368-use-incognito-chats) | “Updated this week” at access 2026-12-08 | Incognito scope, retention, project restriction |
| C08 | [What are artifacts and how do I use them?](https://support.claude.com/en/articles/17153992-what-are-artifacts-and-how-do-i-use-them) | “Updated today” at access 2026-12-08 | Private-by-default outputs, editing, sharing |
| C09 | [Skill authoring best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices) | Living documentation, undated; accessed 2026-12-08 | Progressive disclosure, name/description limits, reference depth |
| C10 | [Use research on Claude](https://support.claude.com/en/articles/11088861-use-research-on-claude) | “Updated this week” at access 2026-12-08 | Multi-step search, connector use, limits |
| C11 | [Schedule recurring tasks in Claude Cowork](https://support.claude.com/en/articles/13854387-schedule-recurring-tasks-in-claude-cowork) | “Updated today” at access 2026-12-08 | Scheduled-task fields, approval mode, frequencies, run controls |
| C12 | [Use Claude Cowork safely](https://support.claude.com/en/articles/13364135-use-claude-cowork-safely) | “Updated today” at access 2026-12-08 | Warning against scheduling hard-to-undo actions |
| X01 | [Grok Bot FAQ](https://docs.x.ai/grok-bot/faq) | Living documentation | Secondary cloud work, identity, model choice, security boundaries |

The [ChatGPT and Codex changelog](https://learn.chatgpt.com/docs/changelog) was also consulted. Detailed capability claims below use the narrower product documentation above instead of treating a changelog headline as a complete specification.

## What makes the reference experience distinct

Dot's central promise is ownership of an ongoing responsibility. The documentation describes a companion that accepts changed priorities while work continues, decides when to resume, and returns with results or decisions. It is more persistent than a single completed request. This describes the experience; it reveals neither the scheduler implementation nor its resource consumption. [D01]

Setup combines naming and appearance with optional service connections. Users can start talking while context is gathered. Connecting a local computer is optional and requires that computer to remain available for its local work. A connected messaging channel is a separate permission boundary from a service connection. [D02]

The memory model visible to users has multiple sources: the current interaction, relevant ChatGPT memory, and Dot's own saved notes. Saved notes are neither a complete transcript nor guaranteed context for every delegated task. New tasks receive a selected handoff, so correcting the main conversation alone is not proof that all children have been updated. [D03]

The cloud computer has its own files and browser sessions. It can work while personal devices are off; personal-browser logins do not automatically transfer. Takeover and private sign-in are explicit interactions. Cloud-browser blocks, expired sessions, and human-only verification remain real failure paths. [D04]

Action review considers instructions, permissions, and applicable safeguards. Drafting does not itself authorize sending. Activity exposes running work and requests for input. Pausing the main companion, stopping a delegated task, and disabling recurrence are distinct controls; completed side effects are not undone by stopping. [D06]

Proactive research has a narrower documented authority than assigned action: it reads permitted information and keeps private notes. Follow-up writes need the applicable authorization. The enterprise documentation also distinguishes revoking future source access from erasing previously retained information. [D09]

These findings support Wingman's architecture choices: persist responsibility state independently of a provider; model work and outputs explicitly; keep context handoffs inspectable; enforce permissions in code; give users an accurate account of what is running and what will run later. These are **Wingman design conclusions**, not claims about Dot's internals.

## Observable journeys and Wingman design consequences

| Journey | Documented reference touchpoint | Wingman design consequence |
| --- | --- | --- |
| Begin | Name/customize, optionally connect apps, start a conversation [D02] | Short progressive setup; make provider selection understandable without forcing account creation for local use. |
| Delegate | State a responsibility, source material, desired result, and decisions requiring input [D08] | Persist a responsibility contract with scope, sources, termination condition, budget, and approval policy. |
| Continue | Add priorities while work proceeds [D01] | Version the task definition and record which execution version consumed a correction. |
| Review | Open Activity, results, and input requests [D06] | Link each result to evidence and each blocking state to a concrete recovery action. |
| Refine | Correct mistaken facts and clarify future preferences [D08] | Separate one-time corrections from proposed long-term memory updates. |
| Schedule | Save instructions, time zone, timing, destination [D03] | Display a normalized schedule preview and next run before enabling it. |
| Recover | Reconnect expired apps or respond to sign-in/approval requests [D07] | Preserve drafts and execution progress; never hide a failure behind a success toast. |
| Stop | Pause active work and cancel future runs separately [D06] | Offer both narrow controls and an explicit emergency stop that revokes new work globally. |

At G0, the reference docs established a conversation, profile, activity view, scheduled-work view, and browser takeover surface; the research had not visually inspected public demonstrations. The follow-up below adds narrowly scoped illustration observations. It does not establish Android layout, font specifications, spacing measurements, animation timing or frame rate. Wingman should implement its own visual system: one companion-centered home, a clear active-work summary, quiet progress, visible results, and a compact composer. These are original recommendations, not copied visual assets.

## Follow-up public visual inspection — 2026-11-28

After G0 approval, the research agent actually viewed three publicly embedded images from the official launch page [D11]. The lead agent separately viewed the same files and agreed with the observations. These are **desktop workspace illustrations**, not Android screenshots, executed-task evidence, or hands-on testing. Their surrounding promotional treatment and completed conversations do not establish whether an action ran, how long it took, or how the interface behaves during interaction.

| Public illustration | Narrowly observed presentation |
| --- | --- |
| Feedback and release workspace | Named avatar above a conversation beside a browser showing a release checklist; computer/call controls; a short status; a result link for reviewing a proposed fix. The pictured exchange distinguishes review from merging, but the image does not prove either action occurred. |
| Launch revision | Conversation beside a document with two design alternatives; colored user messages, neutral assistant messages, an in-thread preview and links to work products. |
| Analysis and email draft | Avatar/name with concise status; conversation links to a study and plot; a Gmail draft with an embedded chart in the adjacent pane. A visible Send button is not evidence that the email was sent. |

The original Wingman design implication is to keep identity visible and connect status messages to inspectable results and artifacts. Adapt that relationship to native mobile navigation; do not infer that Dot's Android application uses the illustrated desktop two-pane layout. None of the illustrations supplies verified memory editing, error recovery, notification delivery, accessibility or performance evidence.

### Exact image provenance

The URLs below are the launch page's public image assets, requested using their supported 1920-pixel rendition. SHA-256 values identify the bytes inspected on 2026-11-28. Temporary inspection files are outside the repository; Wingman does not distribute these images.

| Illustration | Public asset | SHA-256 |
| --- | --- | --- |
| Feedback | [introducing-dots-carousel-feedback](https://images.ctfassets.net/kftzwdyauwt9/1xROyxcQu9wVqdHbbOjetz/4598e195e1e8acb11b66dd7f340fde12/introducing-dots-carousel-feedback.png?w=1920&q=90&fm=webp) | `60a7d185a8fd49b0a3adc5761192e85d5fc07637d989c38c274b2711976be10a` |
| Launch | [introducing-dots-carousel-launch](https://images.ctfassets.net/kftzwdyauwt9/1NZB4F7BL01EyZAiEQdj12/40b5d5cc58214ea082c25d136fb08ebf/introducing-dots-carousel-launch.png?w=1920&q=90&fm=webp) | `8444c8e416d9d301b6f3d5f1c8acfc8552d54b605c367168db5441b2fe4f0d6d` |
| Analysis | [introducing-dots-carousel-analysis](https://images.ctfassets.net/kftzwdyauwt9/2ADI0hAjbA1bMau54PP90I/449d54baf7746f6f73a3c5fdfe5fecb3/introducing-dots-carousel-analysis.png?w=1920&q=90&fm=webp) | `067a7f8a7431a22dffd09ddc10af2bd9c17eacd39351c39853fa8630bc309d13` |

### Recorded demonstrations: discovered, not watched

The launch page publicly embeds [codex-example on Vimeo](https://player.vimeo.com/video/1231113706?h=9e51d5dd78). Public player metadata identifies a 17-second, 1920×1080 clip. One bounded playback/frame-retrieval attempt timed out after 40 seconds and produced no frames. Consequently this research makes no observation of its sequence, motion or task execution. The YouTube demonstration [D12] was located through official-channel metadata but not played. The Academy page [D13] presented a sign-in/join notice; no authenticated session was attempted.

This follow-up partially closes the public visual-reference gap. Recorded interaction review and permitted hands-on comparison remain open. It does not change a parity implementation status or any engineering/release gate.

## Limits and useful differentiation

Dot's user-facing memory controls should not be assumed to support editing or deleting individual Dot-owned notes. The enterprise source documents whole-Dot deletion for that context, separate copies, and deletion windows. Wingman's inspectable, correctable, individually deletable memory is therefore a deliberate improvement, not a verified parity claim. [D09]

Voice documentation supports user-initiated calls and continuing assigned work after the call ends. Dot-initiated calls are described as planned after launch. Contact methods have separate availability and disclosure restrictions. Wingman must not advertise outbound calling as an existing reference requirement. [D05]

The Help Center distinguishes disconnection from deletion and warns that an unavailable or disconnected integration can block work. It also documents file/photo attachments. Those observations do not establish arbitrary file-format support or automatic deletion across third-party systems. [D07]

No cited Dot source establishes a public BYOK mode, a free-provider routing policy, on-device inference, a self-hosted Dot distribution, Rust implementation, SQLite/vector database design, embedding scheme, deterministic notification quota algorithm, or battery/latency SLO. Treat those as Wingman requirements or open design questions. Do not infer implementation from the product vocabulary.

## Secondary comparison

Claude Duet's documentation describes cloud work after closing the app, one main thread with shared memory across optional topic channels, a morning brief, and separate task/output views. It reserves final task completion to the user (C03 later describes Duet closing tasks itself; see the follow-up below) and documents interval-based checks, no user model picker, and no browser takeover during its preview. These are useful comparisons for reducing conversation noise and distinguishing “run finished” from “goal accepted.” Availability is invitation-based and subject to change. [C01]

Grok Bot's FAQ describes persistent cloud execution, multiple Bots with role context, and a cloud computer shared by an account's Bots. It explicitly warns against treating different Bots as security isolation. It also documents automatic model selection without a user picker. Wingman should borrow the clarity of environment visibility and handoffs, while enforcing per-agent permissions and retaining user control of provider choice. [X01]

Neither comparison changes Dot's status as the primary reference. None verifies Wingman's implementation.

### Claude and Claude Duet follow-up (2026-12-08)

The owner asked for Wingman to combine Dot with Claude Duet. C01–C03 were read in full. C04–C12 were read to confirm the specific statements used in DOT_PARITY rows DP34–DP41. The design response is ADR-006, accepted on 2026-12-08 and not yet implemented. India-specific and free-AI research is in `INDIA_FREE_AI.md`.

What the sources document:

- **Duet surfaces.** One main thread; optional channels that share one memory; Tasks and Make tabs; a morning brief across email and calendar; updates through the day. Duet checks connected accounts at set intervals (C01) or every few hours (C02, C03), and its background work counts against plan limits. [C01–C03]
- **Duet approvals.** Duet asks before sending a message, making a payment, signing a document or deleting anything. If approval cannot be given right away, it finishes the rest and brings the approval back later. Trading securities, moving money between accounts and accessing someone else's account are refused even with approval. Content from email and web pages is treated as information, not instructions. [C01, C02]
- **Duet model choice.** Users cannot choose a model; Duet decides the effort. It runs in the cloud and keeps working after the app is closed. [C01, C02]
- **Projects.** Projects have instructions and uploaded knowledge, and switch to retrieval automatically when knowledge nears context limits (C04, C05). Each project has its own memory and never uses another project's memory (C06).
- **Memory controls.** Sensitive topics stay out of memory unless a setting is enabled. Some categories, such as government ID numbers, are never saved. Deleting a chat does not remove memory derived from it. [C06]
- **Incognito.** Incognito chats are not saved to history or memory and are excluded from search. They are unavailable in projects and still retained for a default period. [C07]
- **Artifacts.** Artifacts start private and can be viewed, edited and shared. Versioning is documented only for a beta in-artifact editing flow. [C08]
- **Skills.** Only a skill's name and description preload; its body is read when relevant. [C09]
- **Research and scheduling.** Research runs multiple searches that build on each other and can use connector tools without asking each time (C10). Scheduled tasks have a name, prompt, approval mode and frequency (C11). Safety guidance warns against scheduling tasks that send messages, make purchases or take hard-to-undo actions (C12).

Conflicts and evidence limits:

1. **Task completion.** C01 says only the user can mark a task completed. C03 says Duet can close a task it sees is over and the user can reopen it. Wingman adopts the stricter rule except where completion evidence is a deterministic receipt.
2. **Memory sharing.** Duet channels share memory, while Claude projects isolate it. Wingman makes this a per-space setting with shared as the default.
3. **Research output.** C10 does not state a report format, citations or a duration. Wingman's citation rule is a Wingman requirement (DP22, DP40), not a reference claim.
4. **Behaviors Wingman rejects.** Wingman does not copy automatic model choice, connector use without asking each time, or cloud-first execution. They conflict with BYOK, free-only routing, grant enforcement and local ownership.
5. **No hands-on use.** No Claude Duet session was used, and these are documentary observations only.

## Unresolved research and verification work

1. Conduct a permitted hands-on Android comparison for setup, interruption, errors, state restoration, accessibility, and notification behavior. This research performed none.
2. Review a publicly accessible recorded demonstration if playback becomes available; the three inspected desktop illustrations above do not verify motion, Android layout or interaction timing.
3. Test documented Dot control behavior in a consenting test account before claiming functional equivalence. Do not use the user's private conversations or connected data as an unapproved test fixture.
4. Recheck reference pages before each major parity milestone. Product docs can diverge by plan, region, app version, and rollout.
5. Keep architecture hypotheses separate from behavior. Wingman does not require the same database, agent framework, or model family to meet an observable acceptance criterion.

## Recommended acceptance approach

Use reproducible Wingman scenarios, not promotional claims: kill the Android process during an active task; disconnect the network during a stream; change providers and verify identity continuity; revoke a tool grant before a queued action; retry a crashed worker; delete a memory and its index entries; advance across a daylight-saving boundary; prove that a quiet-hour notification was suppressed; deny an unpriced fallback model. Record the build, environment, fixture, actual result, and reviewer for each scenario.

A documentary reference row can be `Verified` while Wingman is `Planned`, `Implemented`, or blocked. A mocked contract test cannot establish live-provider compatibility. A passing source review cannot establish a real-device performance or battery gate.
