# Quiet Intelligence redesign: review record

Date: 2026-12-08. Branch `SJ/recursing-engelbart-a253ed`, based on main `6194f3c`. Status: **Implemented** and **Tested** on one API 34 x86-64 emulator. It is not independently verified and not approved for release.

## What changed

- A new design system. See `../design/DESIGN.md`.
- The Electric Violet kit and its PNG marks are replaced by the vector "pair" mark (launcher, monochrome, notification and in-app). The new mark draws three presence states.
- Navigation is now Companion, Memory, Reminders and Activity.
  - Home and Chat are merged into one Companion tab.
  - Tasks is renamed Reminders.
  - Settings becomes a pushed screen.
  - A navigation rail is used from 840 dp wide.
- Every screen was rewritten in Compose: `WelcomeScreen`, `CompanionScreen`, `MemoryScreen`, `RemindersScreen`, `ActivityScreen` and `SettingsScreen`, with shared `Components` and an original `Glyphs` set.
  - `HomeScreens.kt`, `ConversationScreen.kt` and `TasksScreen.kt` are removed.
  - `WingmanViewModel` and the core/FFI layer are unchanged.
- Onboarding now offers temperament presets and a free-text option, and reveals standing instructions on request.
- Behaviour fixes made along the way:
  - The memory editor's retention choice now stays selected.
  - The app refreshes on resume, but never while a reply is streaming.
  - The busy bar is delayed by 350 ms.
- Copy was rewritten to be plain and specific, with verb-and-object action labels.

## Tools used and not used

- **Used:**
  - Skills: impeccable (product register), taste-skill (redesign-existing-projects mode), design:ux-copy and ckm:ui-styling. Their instructions were read and applied.
  - A Python WCAG script measured contrast.
  - Emulator screenshots were reviewed visually.
- **Not used:** Mobbin. The connector needs authentication in this environment, so no Mobbin references were collected for this pass. Earlier Mobbin research is recorded in `FLAGSHIP_DESIGN.md`. No research is claimed beyond that.

## Independent review

A separate agent (Claude Sonnet, a different model from the author) reviewed the full diff statically, along with the emulator screenshots and instrumentation logs. It did not build or run anything.

**Verdict:** approve with fixes. It found no behavioural regression: every ViewModel action, consent gate, free-only rule, reminder confirmation, retention control, export path and notification-permission path is preserved.

Findings and their resolution:

| Severity | Finding | Resolution |
|---|---|---|
| Major | The "Private: never sent to AI" label overclaimed, because text typed in chat still reaches the provider | Changed to "Private: kept out of AI context" |
| Major | Unselected nav icons used inkFaint, which is 3.0:1 on canvas and 2.6:1 on stone | Changed to inkMuted (5.6:1) |
| Major | The memory and reminder count links on Today were below 48 dp | Now at least 48 dp, in a wrapping FlowRow |
| Major | Fixed 76 dp and 64 dp time columns would wrap at large font scales | The width now scales with `fontScale` |
| Major | Sage was used as a general accent | The rule is restated: raw sage marks presence and place only; sageInk is the single text accent. DESIGN.md is updated |
| Minor | Resume refresh could run while a reply streams | Guarded with `rememberUpdatedState(state.sending)` |
| Minor | Model rows looked tappable without consent | Rows are dimmed and a hint is shown |
| Minor | Message semantics overrides replaced the text for TalkBack | Overrides removed |
| Minor | Unguarded `ZoneId.of` | `zoneOrDevice()` falls back to the device zone |
| Minor | The "Earlier" reminder list was unsorted and unbounded | Sorted newest first and capped at 20 |
| Minor | The composer accepted typing when no reply was possible | Disabled unless a reply is possible or a draft exists |
| Minor | Snackbar action colour had low contrast in dark mode | Uses the canvas colour |
| Minor | The settings mark floated in the middle of the card | Top-aligned |
| Minor | The reminder dialog wrapped "7:09 / AM" | No-break space between time and AM/PM |
| Minor | The `material-icons-core` dependency is unused | Left in place; not part of this UI change |
| Minor | `Wingman.motion` is not live-updating | Accepted: it is read on each composition |

## Verification

The commands and results are recorded in `../EXECUTION_LEDGER.md` under 2026-12-08.

**Still unverified:**
- 200% font scale
- tablet or rail layout on a device
- TalkBack walkthrough
- the transcript and streaming with a real provider, because no credentials were supplied
- Attending motion on screen
- physical devices
- themed monochrome icon rendering

## CI result and follow-ups

- **CI:** PR #5 passed all five jobs (`rust`, `android`, `android-runtime (26)`, `android-runtime (36)`, `cloud-container`) at `6e4ec9b`, run `47976339256`, and was squash-merged as `71ac40a` with identical `apps/android` content. The `android-app-ci` entry in `releases/evidence_map.json` cites this run at status `Tested`.
- **What the first CI run found:**
  - The `rust` job failed on new `serde_json` advisories and a yanked `pin-project-lite`; the lockfile was updated.
  - Both `android-runtime` jobs failed because the Companion home opened at the top of a lazy list on CI's 320x640 screens, which left "Connect a provider" off screen. Today is now a scroll column that opens at its end.
  - Neither was visible on the larger local emulator. A small-screen local run is now part of the checks.
- **Open follow-ups, none done:**
  - 200% font scale, tablet or rail layout and TalkBack walkthroughs.
  - A conversation transcript captured with a real provider. This needs credentials supplied by the owner.
  - A unit test over the palette contrast values, so the figures in DESIGN.md are enforced, not just documented.
  - The unused `material-icons-core` dependency.
  - Mobbin reference research. The connector needs to be authorized.
  - Owner approval of the brand direction. The review above was by a different model but is not the B06 independent review.
