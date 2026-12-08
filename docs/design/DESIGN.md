# Wingman design system: Quiet Intelligence

Status: **Implemented** and **Tested** on the API 34 emulator (see `EXECUTION_LEDGER.md`, 2026-12-08). The owner has not yet approved it as the product brand. It replaces the Cloud Grey / Jet Black / Electric Violet kit applied on 2026-11-29.

## Intent

Wingman is something you keep close: a companion that remembers, reminds and talks only when you want it to. The interface should feel like a well-made notebook kept on a desk, not a dashboard. It stays calm and warm, and it is specific about what stays on the phone.

Three rules carry the system:

1. **Sage belongs to the companion.** Raw sage marks the companion and where you are with it: the mark, the selected-tab dot, the "attending" motion and live status. It is never a button fill and never text. Its darker text form, sageInk, is the single text accent, used for links, category labels and focused field labels.
2. **Two voices.** The interface speaks in Poppins. The companion's own words (greeting, replies) use the device serif (Noto Serif on Android). That way you can always tell who is speaking. No font is downloaded at runtime.
3. **Graphite acts.** The primary action is a graphite fill. Each screen has one primary action at most.

## Palette

| Role | Light (Porcelain) | Dark (Graphite) | Use |
|---|---|---|---|
| canvas | `#F5F3EE` Warm Porcelain | `#1A1C1D` | Screen background |
| stone | `#E8E5DF` Soft Stone | `#242628` | Fields, secondary actions, user bubbles, panels |
| stoneDeep | `#DCD8D0` | `#2E3133` | Pressed stone |
| raised | `#FBFAF7` | `#202223` | Dialogs, sheets |
| ink | `#242628` Deep Graphite | `#ECE9E2` | Primary text, primary action fill |
| inkMuted | `#5E625F` | `#A7ABA6` | Secondary text |
| inkFaint | `#8B8E89` | `#7C807C` | Disabled content, unselected icons, borders. Never body text |
| line | `#DAD6CE` | `#363A3B` | Hairlines |
| sage | `#829A91` Muted Sage | `#829A91` | Companion presence only. Never text |
| sageInk | `#4D6359` | `#A9C1B7` | Text links, kind labels, focused field label |
| sageWash | `#E1E8E3` | `#26302C` | Companion-tinted surfaces |
| danger / dangerWash | `#A3392F` / `#F3E1DC` | `#E8A398` / `#3A2724` | Errors and destructive confirmations |

### Measured contrast (WCAG 2.x, computed from the hex values)

| Foreground | on canvas | on stone | on raised |
|---|---|---|---|
| ink (light) | 13.7 | 12.1 | 14.5 |
| inkMuted (light) | 5.6 | 4.9 | 5.9 |
| sageInk (light) | 5.8 | 5.1 | 6.2 |
| danger (light) | 5.9 | 5.2 | 6.3 |
| inkFaint (light) | 3.0 | 2.6 | 3.2 |
| sage (light) | 2.7 | 2.4 | 2.9 |
| ink (dark) | 14.1 | 12.5 | 13.2 |
| inkMuted (dark) | 7.3 | 6.5 | 6.9 |
| sageInk (dark) | 9.0 | 8.0 | 8.4 |
| inkFaint (dark) | 4.3 | 3.8 | 4.0 |

Body text uses ink, inkMuted, sageInk or danger only, and all of these are at least 4.5:1. inkFaint and sage fail as text, so they are kept for disabled states, icons and the mark. Primary action text is 13.7:1 (light) and 14.1:1 (dark).

## Type

- Interface: Poppins Regular / Medium / SemiBold, bundled under SIL OFL (`docs/licenses/upstream/google--poppins`). The scale steps by about 1.2: display 30, headline 26 / 22 / 19, title 18 / 16, body 16 / 14 / 13, plus labels.
- Companion voice: `FontFamily.Serif`, 17/27sp for replies and 30sp for the greeting.
- Times use tabular figures. All sizes are in sp and follow the system font scale.

## Space, shape, motion

- Space tokens (`Space` in `Theme.kt`): 2, 4, 8, 12, 16, 20 (screen margin), 24, 32, 44. Touch targets are at least 48 dp. Readable width is capped at 640 dp.
- Shape scale: 6 / 10 / 14 / 18 / 24. User bubbles use 18 dp corners with a 6 dp tail corner.
- Motion is for state changes only and lasts 150–250 ms. Screen changes fade and slide 6 dp. The mark's Attending breath runs only while a reply is streaming. Everything snaps instantly when the system animator scale is 0 (`Wingman.motion`). The busy bar appears only after 350 ms.

## The mark: "the pair"

A large graphite pebble (you) with a smaller sage stone leaning at its shoulder (the companion). The master is `wingman-mark.svg`. Explorations are in `sheet.html`.

| Presence | Drawing | When |
|---|---|---|
| Resting | Still | Default |
| Attending | The sage stone leans in and breathes (800 ms, reversing) | A reply is streaming, with animations enabled |
| Away | The sage stone dims to about 38% | No provider is connected, or Cloud AI is off |

Launcher: adaptive foreground (graphite on porcelain; porcelain on graphite at night), a monochrome layer for themed icons, and a white notification glyph. All are vectors.

## Glyphs

An original set (`ui/Glyphs.kt`, masters in `icons.json`, preview in `icons.html`). They are drawn on a 24-unit grid with a 1.7 stroke and round caps and joins. No icon library is used. Companion is the filled pair; Memory is a cairn; Reminders is a dial with a return arrow; Activity is a ledger; Settings is sliders. The utility glyphs are send, stop, add, search, edit, delete, back, close, history, pin, forward and lock.

## Structure

- Tabs: **Companion** (home and conversation together), **Memory**, **Reminders**, **Activity**. Settings is a pushed screen reached from each tab header; Back returns to the tab it came from. From 840 dp wide upward, a navigation rail replaces the bar. The selected tab is marked with a sage dot, not a pill.
- The Companion tab's resting state is anchored to the bottom, just above the composer. From top to bottom it shows what is kept on the phone, what is coming up, where you left off, a serif greeting and one action. Once a conversation starts, the transcript takes over that space.
- Components live in `ui/Components.kt`: PairMark, ScreenTitle, SectionLabel, PrimaryAction, StoneAction, QuietAction, GlyphButton, WingmanField, Panel, Hairline, StatusDot, EmptyState, SettingToggle, Choice and WingmanDialog.

## Voice

The copy is plain and specific, and every action label is a verb and an object: "Save reminder", "Delete memory", "Keep it". Empty states say what the surface is for and how to begin. Privacy statements name the exact boundary, for example "Private: kept out of AI context". Copy avoids em dashes, exclamation marks and emoji.

## Banned here

Side-stripe accents, gradient text, glass cards, hero metrics, uppercase eyebrow kickers, icon-library glyphs, emoji, sage text on light surfaces, and more than one primary action per screen.
