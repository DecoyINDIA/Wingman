# `evals/schedule-hi` — Multilingual Reminder Grammar Seed Set

Deterministic evaluation dataset for `wingman_core::schedule::propose_with_clarification` covering Hinglish (Latin script), Devanagari Hindi, and English reminder utterances.

## Coverage

- **Total utterances:** 556 in `seed.json` (332 unambiguous parsed cases + 224 ambiguous clarification cases), plus 82 in the provisional `heldout.json` (54 + 28). 638 across both files.
- **Languages:** Hinglish, Devanagari Hindi, English (including Indian-English phrasings such as `Kindly remind me ...`, `Please set a reminder for ...`)
- **Trigger kinds:**
  - `once` (relative offsets in minutes/hours/days, including `dedh`/`dhai ghante`; absolute dates as `YYYY-MM-DD`, `DD/MM/YYYY`, `DD-MM-YYYY`, and `DD Month YYYY` with English or Devanagari month names; one-off weekday anchors such as `somvaar ko`, `is shanivaar`, `on Friday`, or a bare full weekday name; relative days `aaj`/`kal`/`parso`; Hindi clock idioms `baje`, `sava`, `saade`, `paune`, `dedh`, `dhai`, `bajkar`; Devanagari digits `०`–`९` and number words `ek`–`ikattis`)
  - `daily` (`har roz`, `rozana`, `every day`, `daily`, `हर रोज़`, `प्रतिदिन`)
  - `weekly` (all 7 weekdays in English, Hinglish, and Hindi)
  - `monthly_on_day` (days `1..=31` including month-end clamping targets `29`, `30`, `31`)
  - `every_n_days` (`har N din`, `every N days`, `हर N दिन`, alternate-day idioms, plus bounded daily recurrences)
- **End conditions:** occurrence counts (`N baar`, `N बार`, `for N times`) and calendar end dates (`till YYYY-MM-DD`, `DD/MM/YYYY tak`, `DD Month YYYY तक`)
- **Ambiguity rules (100% clarification, never guess):**
  - `missing_time`: date or recurrence without time, or bare task
  - `bare_day_part`: `subah`/`dopahar`/`shaam`/`raat` without clock hour
  - `ambiguous_meridiem`: 12h clock time (`8 baje`, `saade 8`, `at 8`) without AM/PM or day-part
  - `conflicting_day_part`: incompatible day-part and hour/meridiem (`dopahar 9 baje`, `subah 8 pm`)
  - `past_anchor`: explicit `aaj`/`today`/`आज` time, or an explicit calendar date, that has already passed at `now_iso`
  - `vague_time`: uncertain ranges or indefinite delays (`8 ya 9 baje`, `thodi der mein` / `थोड़ी देर में`, `later`)
  - `missing_title`: schedule expression with no reminder subject
  - `ambiguous_date`: monthly recurrence with no day number (`har mahine subah 9 baje ...`); more than one weekday (`Sunday Monday 9 AM`, `every Monday and Tuesday ...`, `every Monday and wed ...`, `every Monday, sat ...`, since a weekly trigger holds one weekday; short `sat`/`sun`/`wed` count only after a connector or another weekday); an exact date or day offset whose weekday contradicts it (`25 December 2026 Monday 9 AM`, `2 din baad Monday 9 AM`); a relative day that contradicts the weekday (`kal Monday 9 AM` when kal is Wednesday); a possessive weekday followed by a noun (`Monday ki report 9 AM`), whereas `Monday ki subah/shaam ...` anchors to that weekday
  - `missing_time`: also interval recurrences with no clock time (`har dedh ghante mein ...`); `dedh`/`dhai` before `ghante` is a duration, never a clock hour; `har 2 ghante mein ...` (hour-interval recurrence is unsupported) also clarifies
  - Day offset plus clock time (`2 din baad 9 AM ...`, `3 din baad subah 9 baje ...`) anchors that calendar day at that time; without a clock time it stays now + N days

## Target Quality Bar

- **Unambiguous set:** >= 95% exact structured match (`title`, `trigger.kind`, schedule parameters, `next_run_at`, end conditions)
- **Ambiguous set:** 100% single clarifying question (`status == "clarify"`), 0 guesses

## Authoring Notes

- Every case uses `now_iso = 2026-12-08T04:30:00Z` (Tuesday 10:00 IST, `Asia/Kolkata`) so relative days, weekday anchors, and `past_anchor` outcomes are reproducible.
- Expected values were written from the grammar semantics (day-part to 24h mapping, `sava`/`saade`/`paune`, first-occurrence rules), not copied from parser output. When a new case failed, it was classified as a parser bug (fixed in `crates/wingman-core/src/schedule.rs` with a unit test) or a wrong expectation (expectation fixed).
- Titles are the reminder subject after wrapper phrases (`remind me`, `yaad dilana`, `kindly`, ...), schedule tokens, and adjacent connectors are removed.
- Fail-closed leftover check (deliberately broad: a clarifying question is cheap, a silent wrong-day reminder is not): after a successful parse, any leftover title token that contains a digit (`25/12`, `25th`, `5 tarikh`, `10:30`), or that is in the temporal vocabulary (weekday names and `mon-fri` style ranges, month names, `aaj`/`kal`/`parso`, `every`/`har`/`roz`/`daily`/`weekday(s)`/`weekend(s)`, `alternate`/`doosre`, `baad`/`later`/`ago`, `week`/`month` words, `tarikh`, `from`/`se` next to a temporal word, `year`/`saal` next to a modifier, Devanagari equivalents) yields `ambiguous_date`; leftover clock tokens (`am`/`pm`/`baje`, `10:30`, `5 PM`) and day-parts (`subah`/`shaam`/`raat`/`dopahar`, `morning`/`evening`/`night`/`tonight`/`noon`) with no date-class leftover yield `ambiguous_time`. Consequence: digits or words like `month` in a reminder title now ask a question instead of scheduling (e.g. `mahine ka hisab banana`). `on/ko <Weekday> <exact date>` anchors to the date when they agree and clarifies when they conflict.
- Misspelled and short relative days (`tmrw`, `tmr`, `tomo`, `tommorow`, `2moro`, `kl`, `kall`, `parsu`, `parsoo`) are aliased to `tomorrow`/`kal`/`parso` in the anchor parser, so `tmrw 11 AM call mom` schedules tomorrow. A trailing possessive (`tomorrow's`, `tomorrow’s`) is stripped for the leftover vocabulary check only, so it clarifies instead of scheduling.
- Leftover recurrence words (`weekly`, `nightly`, `yearly`, `annually`, `fortnightly`, `biweekly`, `hourly`, `monthly`, `each`, `pratyek`) and every part of `-`/`/` joined tokens (`har-roz`, `roz-roz`) clarify. Day units and offsets (`day`, `days`, `din`, `after`, `hence`, `couple`, `following`) clarify. Spelled numbers clarify next to `ko`/`tarikh`/`din`/`day(s)`/`on`/`the`/`after`/`in`, and ordinal words (`first` ... `thirty-first`) always clarify.
- `next`/`agle` + weekday means the following week: the weekday of today schedules +7 days (`next Tuesday` on a Tuesday), an earlier weekday schedules in the following Monday-Sunday week (`next Monday`), and a later weekday this week (`next Wednesday` on a Tuesday) is ambiguous and clarifies. Bare `Monday` is unchanged.
- A spelled-out second time left in the title (`at five`, `five o'clock`, `saat baje`) yields `ambiguous_time`.
- `ambiguous_time`: a second clock time or day-part left over after the schedule was built (`kal 9 AM call 5 PM`, `kal 9 AM call shaam ko`, `tonight 9 PM call`)
- Not covered on purpose: weeks/months as relative offsets, year-less dates, `raat 12 baje` (midnight date is genuinely unclear), and festival names.

## Held-out Split (provisional)

`heldout.json` uses the same schema and is wired into `crates/wingman-core/tests/schedule_hi.rs` with the same bars. It was authored by a Claude model, the same family as the grammar work, so it is marked `"authorship": "claude-authored provisional"` in its metadata. `docs/launch/PRODUCTION_RELEASE_PLAN.md` requires the held-out split to be authored by a different model family; **that requirement is not met yet**. Re-author or replace `heldout.json` with a different model family's output before treating it as a true held-out set.

## Running

```
cargo test -p wingman-core --test schedule_hi -- --nocapture
```

The test prints `parsed exact/total` and `clarify exact/total` for each split.
