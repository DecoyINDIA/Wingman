# Wingman Android design and verification ledger

Candidate branch: `feat/flagship-design`. Base: `f42c12c`, the verified G0–G1 foundation on canonical main.

## Direction

Three concepts were evaluated against recurring personal use and the need to make local ownership legible. A warm editorial journal made memories approachable but overlapped the existing app’s visual language. An instrument-panel concept was distinctive but made a personal companion feel like an operations tool. The chosen direction uses the wing mark and sparse signal arcs to express presence, with strong typography and clear reading order to give each screen a purpose.

The supplied palette guide establishes the visual hierarchy. Cloud Grey (`#F1F1F4`) leads light mode, Jet Black (`#16161C`) leads dark mode, and the supporting presence surface inverts the two. Electric Violet (`#7B4DFF`) is the sole brand accent, roughly one tenth of the composition. It provides 4.83:1 contrast with white on signature actions. Accessible violet tints are used for smaller labels. Error colors remain semantic. Layout caps content at 680 dp, with scrollable forms and standard Android controls. The route entrance uses a short-distance spring and reads Android’s animator enablement before setting its initial offset.

## Mobbin reference registry

All references below are iOS captures used to study interaction patterns for the native Android implementation. The connector supplied stills and ordered flow screens. It exposed no recording asset in these results.

| Observed reference | Pattern applied in Wingman |
| --- | --- |
| [Claude onboarding](https://mobbin.com/flows/b2b69e75-9b22-4e3e-8373-0efbffe8fedf?tab=screens), visible introduction and naming steps | Direct companion introduction, prominent title, labeled identity fields and a single creation action in Welcome. |
| [Microsoft Copilot onboarding](https://mobbin.com/flows/b83a3666-782d-4077-a2ad-8fee91eae1cd?tab=screens), visible welcome and account-detail steps | Lead with identity before configuration. Wingman keeps its existing account-free local creation. |
| [Sesame sending a message](https://mobbin.com/flows/259714f2-2892-4058-8178-ddc57fac22c2?tab=screens), visible waiting and reply steps | Persistent composer and visibly different conversation roles, with progress adjacent to the provider reply. |
| [Muse conversation](https://mobbin.com/screens/65cf51b5-b209-4154-a26b-f724b876cc4c) | Companion identity and provider work stay visible independently of controls. |
| [DeepSeek empty conversation](https://mobbin.com/screens/9d16c1a7-ff86-4d80-b717-4c903e92c785) | Sparse empty conversation focused on companion identity and a stable compose location. Wingman adds a direct provider-setup action when disconnected. |
| [Muse data controls](https://mobbin.com/screens/73dfc6d4-98a2-4af9-9f51-f3daa1a699be) | Separate memory and device-data controls from provider configuration in Settings. |
| [AllTrails saved items](https://mobbin.com/screens/3e8eac51-66a9-4c5d-b558-c6e011f702b7), structural reference | Creation and retrieval appear early in the saved-items destination, with result feedback kept separate. |
| [Slack Later](https://mobbin.com/screens/50e0695f-9503-45f9-b9b9-4ebb1e8067d2), structural reference | Scheduled items show status and time next to the reminder, with actionable controls attached to that item. |

## Implementation ledger

- Shared Material color, shape and typography roles unify system chrome, messages, fields, panels, dialogs, navigation, and feedback. The existing wing mark carries across Welcome, Home, empty Chat and Settings when source and target marks are visible. The system animation setting governs this transition. Tab changes request the platform's native tick feedback.
- Welcome and Home lead with companion identity. Home retains saved conversation, memory, reminders and activity entry points.
- Chat has a keyboard-aware composer, a direct disconnected-state action, and provider waiting feedback. History stays a native bottom sheet. Settings Back returns to the originating destination.
- Memory, Tasks, Activity and Settings have task-specific hierarchy and preserve their existing persistence, permissions and provider policies.
- The installed journey exercises onboarding, repeated memory correction, reminder review and save, Activity recreation and data reload. It now also captures empty chat, history, settings and profile editing. The installed runner collects a bounded MP4 where Android screen recording is available.
- The tribunal's findings led to a single prominent setup action on disconnected Home, a secondary route to saved chats, quicker access to Memory search, and flat record layouts for memories, reminders and activity. Reminder review uses the existing formatted next run and the typed trigger kind. The native-proposal JSON is passed back unchanged.

Compose's shared element uses the documented shared transition layout with animated content. [Android shared element documentation](https://developer.android.com/develop/ui/compose/animation/shared-elements)

## Verification and release status

Runtime evidence comes from installed candidate Android packages. Prior G1 evidence applies to the baseline only. The emulator scores below describe the inspected phone experience. Release verification has its own scope.

### Initial rendered tribunal

Initial candidate `9810f73` passed the strict Linux Android build and API 36 CI journey. Local API 34 night mode ran seven foundation tests and one Compose journey, retained twelve screenshots, and produced a 38.08 s recording. API 26 reached the profile editor but timed out on dismissal by injected Back. The journey now exercises the on-screen Cancel button and preserves more failure files. Runtime evidence for the initial candidate is distinct from the refinement. [Initial CI run](https://github.com/DecoyINDIA/Wingman/actions/runs/46161935376)

GPT-6.1 Terra inspected all twelve local screenshots, sampled recording frames and compared the baseline. GPT-6.2 Astra inspected the candidate renders, semantics, test results and sampled recording. Their independent initial phone-only scores are below. The hypothesized short animations, live-provider paths, physical performance, tablet and large-text paths remain unscored where evidence was absent.

| Category | Initial score | Independent evidence and limitation |
| --- | ---: | --- |
| Visual impact | 8 | Inverted companion band and electric action anchor opening screens. Utility screens have less visual character. |
| Artistic direction | 7.5 | Signal motif ties identity screens together, although the composition repeats. |
| Brand distinctiveness | 7 | Wing strokes and violet are recognizable. Utility screens are much closer to standard Material composition. |
| Typography and composition | 7 | Stronger headline hierarchy. Provider messaging and Memory introduction took too much viewport space. |
| Component craftsmanship | 6 | Coherent fields and editor. Review dialog exposed a raw timestamp and repeated zone. |
| Animation and motion | Unscored | The sampled video established the journey, not short animation timing. |
| User experience | 8 | Local create, memory correction and reminder paths completed. Home emphasized chat before provider readiness. |
| Design consistency | 7 | Coherent on the inspected dark phone. No complete initial light, large-text or tablet review. |
| Functional completeness | Unscored | Eight passing local emulator tests, one failed API 26 journey, and no live provider evidence. |
| Production engineering | Unscored | Strict package and host jobs passed. Device and production acceptance remain open. |

### Refinement and retest

- The first compact retest reproduced a zero-area provider setup button in Chat at 320 dp. The setup action now sits above the composer and the journey requires it to be displayed before tapping it. The test also waits for the onboarding field to leave before matching the companion's name, since animated destinations can briefly coexist.
- Revision `953ce00` passed seven foundation tests and one full Compose journey twice on local Android 14 at 320 by 640 dp. The dark run used system animation, and the light run set animator duration scale to zero. Both retained thirteen rendered screens and a recording. The diagnostic build reused both native libraries from the strict `d4da9fc` CI package and verified their packaged SHA-256 hashes. It used the installed Windows SDK AAPT2 and excluded the Linux-native Gradle verification task locally. Canonical CI still builds and verifies both ABIs before packaging. [Strict source package run](https://github.com/DecoyINDIA/Wingman/actions/runs/46163353622)
- The refined creative review confirmed the corrected reminder composition and visible Chat setup action. It identified remaining repetition in the inverse identity band and density in the initial narrow layouts. The next pass reserves that band for Home, uses an inline mark in Welcome and Chat, integrates the companion with its Settings controls, and tightens compact Welcome and Home spacing.

### Independent compact-phone scorecard

GPT-6.1 Terra scored the visual categories from revision `953ce00` dark renders and recording. GPT-6.2 Astra independently checked both theme evidence sets, the 168 by 48 dp Chat setup target, the Settings return path, the package hashes and sampled the dark recording. These scores concern the observed phone experience and do not transfer unchanged to the final composition pass or to release acceptance.

| Category | Score / 10 | Target | Independent evidence |
| --- | ---: | ---: | --- |
| Visual impact | 8 | 10 | Inverse band, bold title and concentrated violet make Home legible. Activity is quieter. |
| Artistic direction | 7 | 10 | Signal arcs convey presence. Repeating the inverse band on four screens reduced its impact. |
| Brand distinctiveness | 7 | 10 | Wing mark and radio geometry are recognizable. Utility views depend more on native controls. |
| Typography and composition | 7.5 | 10 | Stronger Home reading order. Compact onboarding and lower Home content still required scrolling. |
| Component craftsmanship | 7.5 | 10 | One-time review shows readable date and zone once. Dialog treatment remains close to Material defaults. |
| Animation and motion | 7 | 10 | Recording shows route, keyboard and sheet changes. Short shared-mark timing, frame pacing and physical haptics lack separate measurements. |
| User experience | 8.5 | 10 | Both 320 dp captures show a 168 by 48 dp setup target above the composer. The explanatory sentence below the full-size band was clipped at rest. |
| Design consistency | 7.5 | 10 | Coherent dark-phone controls, typography and color. Expressive identity and utility screens differ in emphasis. |
| Functional completeness | 8 | 10 | Both themes passed the seven foundation tests and the local UI journey. Live send/reply and process-death recovery remain unverified. |
| Production engineering | 7.5 | 10 | Package identity and native payload hashes were independently verified. Strict packaging for this exact revision and physical-device evidence were pending at review. |

Official production publication remains subject to the repository’s [release gates](../RELEASE.md).

### Exact-tree verification and independent reassessment

- CI for `4f18e68` passed the strict Android build, lint, native packaging, Rust checks and cloud container build. API 26 light mode and API 36 dark mode each passed seven foundation tests and one full UI journey and observed first-launch onboarding. Both used APK SHA-256 `e95333f4252250d69922c4fad3e583c622c7af1b28ffa126e07ad2fb68b9c36f`. The CI checkout `e1ad3d3` and PR head share Git tree `4ee8dedeafde80901454ee5290a9e835193f42f8`. Each emulator retained 13 journey screenshots and a playable recording. [CI run and downloadable evidence](https://github.com/DecoyINDIA/Wingman/actions/runs/46170505629)
- GPT-6.1 Terra independently inspected all 26 CI journey screenshots and sampled both MP4 recordings. It confirmed that limiting the prominent presence band to Home reduced repetition and that the compact provider action and reminder schedule were readable. The motion score is withheld for this revision because sampled frames could not establish short transition timing, haptics or frame pacing.
- In a separate API 34 manual check of the same CI APK, the 320 dp Welcome screen scrolled to a visible and operable creation button at system font scale 2.0. Tapping it reached Home. The 1280 by 800 landscape layout retained the Home actions and saved summaries. The stretched bottom bar in that capture prompted the expanded-width navigation rail.

| Category | Score / 10 | Independent observation at `4f18e68` |
| --- | ---: | --- |
| Visual impact | 8 | First-run and Home headlines and one violet action establish focus. Utility destinations are quieter. |
| Artistic direction | 7.5 | Wing and arcs convey presence. Reserving the inverse band for Home reduces repetition. |
| Brand distinctiveness | 7 | Wing and violet are recognizable. Utility screens draw more heavily on Material conventions. |
| Typography and composition | 7.5 | Strong reading order on Welcome, Home and empty Chat. Settings remains text-heavy. |
| Component craftsmanship | 7.5 | Review shows a readable next run and zone. Dialogs and controls use familiar Android treatments. |
| Animation and motion | Unscored | Recordings show screen and keyboard transitions. Timing, haptics and frame pacing lack sufficient evidence. |
| User experience | 8 | Provider readiness and reminder notification state are clear. Live conversation and full accessibility coverage remain open. |
| Design consistency | 7.5 | Both inspected themes carry the same hierarchy and control language. Theme and OS versions were paired in CI. |
| Functional completeness | 8, local journey | Both emulators passed the local journey. Process death and live provider send/reply remain unverified. |
| Production engineering | 7.5, CI and emulator scope | The exact source tree passed build, lint and both installed jobs. Physical performance and release approval remain open. |

These ratings remain below the requested 10/10 threshold. The emulator evidence does not satisfy the physical-device, live-provider or protected publishing gates.

### Expanded-width follow-up

Windows diagnostic builds with the verified CI native libraries rendered a Material navigation rail at 1,280 by 800 px and 160 dpi. Physical emulator taps selected Chat and Tasks and exposed their corresponding screen headings. The app uses the same four destinations and action handlers in both layouts, choosing the rail at an available width of 840 dp or more. The device simulation covers an expanded landscape window. Physical tablet posture, foldables and multitasking remain outside this check.

An independent before-and-after inspection confirmed that the rail groups navigation and frees vertical space while preserving the selected destination. On the API 34 emulator, both the expanded dark-mode journey and the compact light-mode journey passed seven foundation tests plus the full UI journey once the test explicitly dismissed the keyboard after editing the companion name. The first wide attempt had left the landscape keyboard open and failed to reach Create. That adjustment belongs to the test harness.

A separate 1280 by 800 emulator recording with Android's animator scale set to 1 captured actual Home–Chat navigation taps. Dense frame inspection established that the wing moves between its two placements in both directions. The reviewer scored **7.5/10 for observed motion** because the wing provided continuity while surrounding content changed more abruptly. The clip does not establish physical-device frame pacing or haptic behavior.
