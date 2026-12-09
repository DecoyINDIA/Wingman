# Held-out evaluation kit for `evals/schedule-hi`

Audience: the author of an independent held-out split for Wingman's reminder parser. The author must come from a **different model family than Claude** (or be a human). The parser, the seed set and the current `evals/schedule-hi/heldout.json` were all written by Claude-family models; that file is marked `"provisional": true` and does not meet this requirement.

## 1. What you produce

One UTF-8 JSON file, `evals/schedule-hi/heldout_independent.json`, with at least **60 cases**, of which at least **20 must expect a clarifying question**. Aim for 100 or more. The test `eval_schedule_hi_independent_heldout_when_present` in `crates/wingman-core/tests/schedule_hi.rs` runs it whenever the file exists.

## 2. Rules

1. **Do not read** `evals/schedule-hi/seed.json`, `evals/schedule-hi/heldout.json`, `crates/wingman-core/src/schedule.rs` or `crates/wingman-core/tests/schedule_hi.rs` before you finish writing. Write from how people in India actually phrase reminders, not from the parser. You may read this kit and `evals/schedule-hi/README.md` sections on scope only.
2. Mix languages: English, Hinglish (Hindi in Latin script) and Hindi in Devanagari. Include code-mixing, informal spelling, missing punctuation and typos where people would make them.
3. Cover: delays ("in 20 minutes", "2 ghante baad"), today/tomorrow/day after, weekdays, calendar dates, daily, weekly, monthly on a day, every N days, bounded recurrences ("for 5 days", "till 31 Dec"), morning/evening words with and without a clock time, 12-hour and 24-hour times, and reminder titles that contain numbers or time-like words as plain content ("room 302", "₹500", "first aid kit").
4. Include genuinely ambiguous requests that a careful assistant must ask about instead of guessing: no time given, "5 baje" without morning/evening when both are plausible, conflicting anchors ("kal Monday"), past times, vague times ("thodi der baad"), two different times or dates in one sentence, an ordinal or number that could be a date.
5. Expected answers must be what a careful human assistant would schedule, not what you guess the parser does. If two readings are plausible, the expected outcome is a clarification.
6. Never put real personal data (real names with phone numbers, real addresses, account numbers) in utterances.
7. After you submit, the file is frozen. Nobody may edit it to make the parser pass; misses are fixed in the parser.

## 3. File format

```json
{
  "version": 1,
  "split": "heldout_independent",
  "provisional": false,
  "author": "<model name and version, or human name>",
  "authored_by_model_family": "<family, for example gemini, gpt, llama, human>",
  "authored_on": "YYYY-MM-DD",
  "seed_not_consulted": true,
  "anchor_now_iso": "2026-12-08T04:30:00Z",
  "default_timezone": "Asia/Kolkata",
  "description": "<one line>",
  "cases": [ ... ]
}
```

`authored_by_model_family` must not contain "claude" or "anthropic". `seed_not_consulted: true` is your statement that you did not read the files listed in section 2, rule 1.

Each case:

| Field | Meaning |
| --- | --- |
| `id` | Unique string, for example `ind-001` |
| `language` | `english`, `hinglish` or `hindi` |
| `category` | Free text label, for example `weekly`, `ambiguous_time` |
| `utterance` | What the user types. Unique within the file |
| `timezone` | IANA zone, normally `Asia/Kolkata` |
| `now_iso` | The moment the user types it, UTC, for example `2026-12-08T04:30:00Z` (10:00 in India, a Tuesday) |
| `expected` | One of the shapes below |

Expected shapes (copy exactly; field names and values are case-sensitive):

```json
{"status": "parsed", "title": "Stretch", "trigger": {"kind": "once", "offset_seconds": 600}}
{"status": "parsed", "title": "call mummy", "trigger": {"kind": "once", "local_datetime": "2026-12-09T18:00:00"}}
{"status": "parsed", "title": "dawai lena", "trigger": {"kind": "daily", "hour": 7, "minute": 0}}
{"status": "parsed", "title": "team meeting join karna", "trigger": {"kind": "weekly", "weekday": 1, "hour": 9, "minute": 0}}
{"status": "parsed", "title": "rent bhejna", "trigger": {"kind": "monthly_on_day", "day": 5, "hour": 10, "minute": 0}}
{"status": "parsed", "title": "antibiotic lena", "trigger": {"kind": "every_n_days", "interval_days": 1, "hour": 8, "minute": 0, "first_local_datetime": "2026-12-09T08:00:00", "remaining_runs": 5}}
{"status": "clarify", "reason": "missing_time"}
```

- `offset_seconds` is for delays relative to `now_iso`; `local_datetime` is wall-clock time in `timezone`.
- `weekday`: 1 = Monday ... 7 = Sunday.
- `weekly`, `monthly_on_day` and `every_n_days` also accept optional `end_date` (`YYYY-MM-DD`) and `remaining_runs` (integer) for bounded recurrences; `every_n_days` accepts optional `first_local_datetime`.
- `title` is compared exactly: write the task as the user would see it, without "remind me to", the time or the date words. Keep the user's words and casing.
- Clarification `reason` must be one of: `missing_time`, `bare_day_part`, `ambiguous_meridiem`, `conflicting_day_part`, `past_anchor`, `vague_time`, `missing_title`, `ambiguous_date`, `ambiguous_time`. If unsure which reason applies, pick the closest; a clarification with the wrong reason counts as a miss and is reviewed by hand.

## 4. Validate and run

From a checkout with the Rust toolchain in `rust-toolchain.toml`:

```sh
cargo test --locked -p wingman-core --test schedule_hi -- --nocapture
```

The output includes `heldout_independent: parsed X/Y, clarify X/Y`. The bars are at least **95%** exact on parsed cases and **100%** on clarify cases. Report the numbers as they are; do not edit cases after seeing them.

## 5. Submit

Send the file and the command output to the owner. The owner commits it unchanged, in its own commit, with a message naming the author and family. Misses become parser work items; the file is never edited to pass.
