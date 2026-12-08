# `evals/schedule-hi` — Multilingual Reminder Grammar Seed Set

Deterministic evaluation dataset for `wingman_core::schedule::propose_with_clarification` covering Hinglish (Latin script), Devanagari Hindi, and English reminder utterances.

## Coverage

- **Total utterances:** 180 (140 unambiguous parsed cases + 40 ambiguous clarification cases)
- **Languages:** Hinglish, Devanagari Hindi, English
- **Trigger kinds:**
  - `once` (relative offsets in minutes/hours/days; relative days `aaj`/`kal`/`parso`; Hindi clock idioms `baje`, `sava`, `saade`, `paune`, `dedh`, `dhai`, `bajkar`; Devanagari digits `०`–`९` and number words `ek`–`ikattis`)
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
  - `past_anchor`: explicit `aaj`/`today`/`आज` time that has already passed at `now_iso`
  - `vague_time`: uncertain ranges or indefinite delays (`8 ya 9 baje`, `thodi der mein`, `later`)
  - `missing_title`: schedule expression with no reminder subject

## Target Quality Bar

- **Unambiguous set:** >= 95% exact structured match (`title`, `trigger.kind`, schedule parameters, `next_run_at`, end conditions)
- **Ambiguous set:** 100% single clarifying question (`status == "clarify"`), 0 guesses
