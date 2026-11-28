# Dot reference research

Research date: **2026-11-28**. Product requirement: **WINGMAN-MASTER-001**.

## Method and evidence boundary

This research inspected official public OpenAI documentation, the published product walkthrough, and the public launch announcement. Official Anthropic and xAI documentation provides secondary comparisons. No private implementation, authenticated product session, source extraction, access bypass, or proprietary asset copying was used. This is **documentary research**, not a hands-on usability test or proof of reliability under load. An official statement verifies what a supplier documents; it does not independently verify how consistently its product works.

Reference evidence and Wingman delivery are separate axes. `Verified` means a cited primary source documents the behavior. `Inferred` describes an interpretation that the source does not establish. `Unverified` means no adequate reference evidence was found. None of these labels means Wingman implements the capability. See [DOT_PARITY.md](../DOT_PARITY.md) for independent implementation, test, and review fields.

## Source register

All sources were accessed on 2026-11-28. Undated pages are living documentation; recheck before claiming present-day parity. Do not infer an original publication date from a crawler timestamp.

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
| C01 | [Get started with Claude Duet](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet) | Displayed “Updated yesterday” at access | Secondary experience and documented limitations |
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

The reference docs describe a conversation, profile, activity view, scheduled-work view, and browser takeover surface. Public illustrations are illustrative material, not measured screenshots from this research. No font, color, spacing, animation timing, Android frame rate, or exact layout was established. Wingman should implement its own visual system: one companion-centered home, a clear active-work summary, quiet progress, visible results, and a compact composer. These are original recommendations, not copied visual assets.

## Limits and useful differentiation

Dot's user-facing memory controls should not be assumed to support editing or deleting individual Dot-owned notes. The enterprise source documents whole-Dot deletion for that context, separate copies, and deletion windows. Wingman's inspectable, correctable, individually deletable memory is therefore a deliberate improvement, not a verified parity claim. [D09]

Voice documentation supports user-initiated calls and continuing assigned work after the call ends. Dot-initiated calls are described as planned after launch. Contact methods have separate availability and disclosure restrictions. Wingman must not advertise outbound calling as an existing reference requirement. [D05]

The Help Center distinguishes disconnection from deletion and warns that an unavailable or disconnected integration can block work. It also documents file/photo attachments. Those observations do not establish arbitrary file-format support or automatic deletion across third-party systems. [D07]

No cited Dot source establishes a public BYOK mode, a free-provider routing policy, on-device inference, a self-hosted Dot distribution, Rust implementation, SQLite/vector database design, embedding scheme, deterministic notification quota algorithm, or battery/latency SLO. Treat those as Wingman requirements or open design questions. Do not infer implementation from the product vocabulary.

## Secondary comparison

Claude Duet's documentation describes cloud work after closing the app, one main thread with shared memory across optional topic channels, a morning brief, and separate task/output views. It reserves final task completion to the user and documents interval-based checks, no user model picker, and no browser takeover during its preview. These are useful comparisons for reducing conversation noise and distinguishing “run finished” from “goal accepted.” Availability is invitation-based and subject to change. [C01]

Grok Bot's FAQ describes persistent cloud execution, multiple Bots with role context, and a cloud computer shared by an account's Bots. It explicitly warns against treating different Bots as security isolation. It also documents automatic model selection without a user picker. Wingman should borrow the clarity of environment visibility and handoffs, while enforcing per-agent permissions and retaining user control of provider choice. [X01]

Neither comparison changes Dot's status as the primary reference. None verifies Wingman's implementation.

## Unresolved research and verification work

1. Conduct a permitted hands-on Android comparison for setup, interruption, errors, state restoration, accessibility, and notification behavior. This research performed none.
2. Review a public demonstration visually if available; a textual walkthrough does not verify motion, layout, or interaction timing.
3. Test documented Dot control behavior in a consenting test account before claiming functional equivalence. Do not use the user's private conversations or connected data as an unapproved test fixture.
4. Recheck reference pages before each major parity milestone. Product docs can diverge by plan, region, app version, and rollout.
5. Keep architecture hypotheses separate from behavior. Wingman does not require the same database, agent framework, or model family to meet an observable acceptance criterion.

## Recommended acceptance approach

Use reproducible Wingman scenarios, not promotional claims: kill the Android process during an active task; disconnect the network during a stream; change providers and verify identity continuity; revoke a tool grant before a queued action; retry a crashed worker; delete a memory and its index entries; advance across a daylight-saving boundary; prove that a quiet-hour notification was suppressed; deny an unpriced fallback model. Record the build, environment, fixture, actual result, and reviewer for each scenario.

A documentary reference row can be `Verified` while Wingman is `Planned`, `Implemented`, or blocked. A mocked contract test cannot establish live-provider compatibility. A passing source review cannot establish a real-device performance or battery gate.
