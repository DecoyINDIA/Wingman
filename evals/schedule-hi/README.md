# `evals/schedule-hi` — Multilingual Reminder Grammar Seed Set

Deterministic evaluation dataset for `wingman_core::schedule::propose_with_clarification` covering Hinglish (Latin script), Devanagari Hindi, and English reminder utterances.

## Coverage

- **Total utterances:** 725 in `seed.json` (395 unambiguous parsed cases + 330 ambiguous clarification cases), plus 82 in the provisional `heldout.json` (54 + 28). 807 across both files.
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
- Fail-closed leftover check (a clarifying question is cheap, a silent wrong-day reminder is not), now context-aware: after a successful parse, a leftover title token blocks the schedule only if it could change WHEN the reminder fires. Date-class leftovers (`ambiguous_date`) win over time-class ones (`ambiguous_time`).
  - **Still blocks:** digit tokens that can be a date or time (`25/12`, `5 tarikh`, `15`, `on 12`, `2nd`/`5th`, `25dec`, `2026`, `10:30`, `10am`, `5 baje`, `5 o'clock`, `at 930`, `2 hours`, `3 days`); weekday/month names, `aaj`/`kal`/`parso`, `every`/`har`/`roz`/`weekday(s)`/`weekend(s)`, `alternate`/`doosre`, `baad`/`later`/`ago`, `week`/`month`/`fortnight` words, `tarikh`, `from`/`se` next to a temporal word, `year`/`saal` next to a modifier; a second clock idiom (`half past five`, `quarter to six`, `saade paanch`, `sava do`, `paune chaar`, `dedh baje`); `kaal`/`kl` (maybe `kal`, so never guessed); ordinals next to date context (`the first`, `on the 2nd`, `first of`, `first monday`, `pehli ko`, `mahine ki pehli`, next to a month), all ordinals above tenth (`twenty-fifth`) and Hindi `-vi` ordinals (`paanchvi`, `पांचवीं`).
  - **Content (kept in the title):** a number followed by a unit/currency/quantity word (`2 kg`, `500 rs`, `50 %`, `4 people`, `3 pcs`) or preceded by a content noun/currency marker (`room 302`, `flat 12`, `Rs 1500`, `order 4521`); `%`/`₹`/`$` tokens; a value above 31 that is not a 4-digit HHMM time (any connector), a 3-digit HHMM after a date connector, a leading-zero number, a compact DDMM/DDMMYY/DDMMYYYY/YYYYMMDD date, or a year-like number (`call 40`, `call 100`; `0930`, `1730`, `by 1730`, `2512`, `20261225` clarify); a 10+ digit phone number; mixed alphanumerics that match a short allow-list: a letter prefix then digits (`Q3`, `v2`, `i5`, `covid19`) or digits then one quantity unit (`4k`, `3pcs`, `2kg`); every other glued letter run clarifies (`5p.m.`, `5bje`, `15ko`, `१५को`, `21h30`, `5hrs`, `2weeks`, `5d`, `2nite`, `2mrw`); ordinal words first..tenth and Hindi `pehli`/`doosri`/`teesri`/`chauthi` without date context (`first aid kit`, `second hand`, `pehli baar`); an ordinal that ends the utterance, is followed by `tak`/`se`/`by`/`till`, or follows `twenty`/`thirty` (`pay rent fifth`, `tenth tak`, `twenty fifth`) is a date and clarifies; day-part words that match the resolved hour (morning 4-11, afternoon 12-16, evening 16-20, night 19-23 or 0-3: `morning walk at 7 AM` is content, `night walk at 7 AM` clarifies as `ambiguous_time`; with no clock hour, e.g. an offset reminder, day-parts still clarify).
  - **Frequency adjectives** (`weekly`, `monthly`, `daily`, `yearly`, `annual(ly)`, `quarterly`, `hourly`, `nightly`, `fortnightly`, `biweekly`, `dainik`, `saptahik`, `masik`, `varshik`, `rozana` variants, Devanagari equivalents) are content only when a recurrence was already parsed, a noun follows, and the adjective is no more frequent than that recurrence (`every Monday at 10 AM send weekly update`, `har roz ... dainik jagran`, `daily wage`); a more frequent adjective (`every Monday 9 AM daily medicine`, `rozana` under a weekly rule) clarifies; without a parsed recurrence they clarify, because `weekly report at 5pm` may mean the reminder itself repeats. A `monthly` with no day number no longer hides a later recurrence phrase.
  - Digit tokens stay clarify-by-default: the content rules above are an allow-list.
- Misspelled and short relative days (`tmrw`, `tmr`, `tmw`, `tmrow`, `tmro`, `tomo`, `tommorow`, `2moro`, `kall`, `parsu`, `parsun`, `parsoo`; `kl` and `kaal` are not aliased and clarify) are aliased to `tomorrow`/`kal`/`parso` in the anchor parser, so `tmrw 11 AM call mom` schedules tomorrow. A trailing possessive (`tomorrow's`, `tomorrow’s`) is stripped for the leftover vocabulary check only, so it clarifies instead of scheduling.
- Leftover day units and offsets (`day`, `days`, `din`, `after`, `hence`, `couple`, `following`) clarify. Spelled numbers clarify next to `ko`/`tarikh`/`din`/`day(s)`/`on`/`the`/`after`/`in`, and every part of `-`/`/` joined tokens (`har-roz`, `roz-roz`) is checked.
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
