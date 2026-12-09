use crate::{CoreError, Result, text_valid};
use jiff::{
    Span, Timestamp,
    civil::{Date, Time},
    tz::TimeZone,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trigger {
    Once {
        at: i64,
    },
    Daily {
        hour: u8,
        minute: u8,
    },
    Weekly {
        /// ISO weekday: 1 = Monday .. 7 = Sunday.
        weekday: u8,
        hour: u8,
        minute: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end_at: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remaining_runs: Option<u32>,
    },
    MonthlyOnDay {
        /// Calendar day 1..=31; clamped to the target month's last day (e.g. 31 -> 28/29 Feb, 30 Apr).
        day: u8,
        hour: u8,
        minute: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end_at: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remaining_runs: Option<u32>,
    },
    EveryNDays {
        /// Recurrence stride in local calendar days (>= 1).
        interval_days: u32,
        /// Epoch seconds whose local date in `timezone` establishes the phase anchor.
        anchor_at: i64,
        hour: u8,
        minute: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end_at: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remaining_runs: Option<u32>,
    },
}

impl Trigger {
    pub fn next_after(&self, after: i64, timezone: &str) -> Result<Option<i64>> {
        let zone = TimeZone::get(timezone)
            .map_err(|_| CoreError::Invalid("Use a valid IANA time zone".into()))?;
        match *self {
            Self::Once { at } => Ok((at > after).then_some(at)),
            Self::Daily { hour, minute } => {
                let time = valid_wall_time(hour, minute)?;
                let mut date = local_date_at(after, &zone)?;
                // DST: one occurrence per local day. Choose the first instant in a fold; skip a nonexistent wall time.
                for day in 0..=3 {
                    if day > 0 {
                        date = date.tomorrow().map_err(|_| CoreError::Limit)?;
                    }
                    if let Some(ts) = resolve_wall_time(&zone, date, time, after)? {
                        return Ok(Some(ts));
                    }
                }
                Err(CoreError::Invalid("No valid next occurrence".into()))
            }
            Self::Weekly {
                weekday,
                hour,
                minute,
                end_at,
                remaining_runs,
            } => {
                if !(1..=7).contains(&weekday) {
                    return Err(CoreError::Invalid("Weekday must be 1 to 7".into()));
                }
                let time = valid_wall_time(hour, minute)?;
                if bounds_exhausted(after, end_at, remaining_runs) {
                    return Ok(None);
                }
                let local_date = local_date_at(after, &zone)?;
                let current_wd = local_date.weekday().to_monday_one_offset() as u8;
                let offset_days = ((weekday as i64 - current_wd as i64).rem_euclid(7)) as i64;
                let mut date = add_days(local_date, offset_days)?;
                for step in 0..=16 {
                    if step > 0 {
                        date = add_days(date, 7)?;
                    }
                    if let Some(ts) = resolve_wall_time(&zone, date, time, after)? {
                        return Ok(within_end_at(ts, end_at));
                    }
                }
                Err(CoreError::Invalid("No valid next occurrence".into()))
            }
            Self::MonthlyOnDay {
                day,
                hour,
                minute,
                end_at,
                remaining_runs,
            } => {
                if !(1..=31).contains(&day) {
                    return Err(CoreError::Invalid("Monthly day must be 1 to 31".into()));
                }
                let time = valid_wall_time(hour, minute)?;
                if bounds_exhausted(after, end_at, remaining_runs) {
                    return Ok(None);
                }
                let local_date = local_date_at(after, &zone)?;
                let mut year = local_date.year();
                let mut month = local_date.month();
                for step in 0..=48 {
                    if step > 0 {
                        (year, month) = next_year_month(year, month)?;
                    }
                    let date = clamped_month_date(year, month, day)?;
                    if let Some(ts) = resolve_wall_time(&zone, date, time, after)? {
                        return Ok(within_end_at(ts, end_at));
                    }
                }
                Err(CoreError::Invalid("No valid next occurrence".into()))
            }
            Self::EveryNDays {
                interval_days,
                anchor_at,
                hour,
                minute,
                end_at,
                remaining_runs,
            } => {
                if !(1..=366).contains(&interval_days) {
                    return Err(CoreError::Invalid(
                        "Interval days must be between 1 and 366".into(),
                    ));
                }
                let time = valid_wall_time(hour, minute)?;
                if bounds_exhausted(after, end_at, remaining_runs) {
                    return Ok(None);
                }
                let anchor_date = local_date_at(anchor_at, &zone)?;
                let after_date = local_date_at(after, &zone)?;
                let delta_days = anchor_date
                    .until(after_date)
                    .map_err(|_| CoreError::Limit)?
                    .get_days() as i64;
                let stride = i64::from(interval_days);
                let start_index = if delta_days <= 0 {
                    0
                } else {
                    delta_days / stride
                };
                for step_index in start_index..=start_index + 16 {
                    let offset = step_index.checked_mul(stride).ok_or(CoreError::Limit)?;
                    let date = add_days(anchor_date, offset)?;
                    if let Some(ts) = resolve_wall_time(&zone, date, time, after)? {
                        return Ok(within_end_at(ts, end_at));
                    }
                }
                Err(CoreError::Invalid("No valid next occurrence".into()))
            }
        }
    }

    pub(crate) fn consume_occurrence(&mut self) {
        let remaining = match self {
            Self::Weekly { remaining_runs, .. }
            | Self::MonthlyOnDay { remaining_runs, .. }
            | Self::EveryNDays { remaining_runs, .. } => remaining_runs,
            Self::Once { .. } | Self::Daily { .. } => return,
        };
        if let Some(count) = remaining {
            *count = count.saturating_sub(1);
        }
    }
}

fn valid_wall_time(hour: u8, minute: u8) -> Result<Time> {
    if hour > 23 || minute > 59 {
        return Err(CoreError::Invalid("Invalid schedule time".into()));
    }
    Time::new(hour as i8, minute as i8, 0, 0)
        .map_err(|_| CoreError::Invalid("Invalid schedule time".into()))
}

fn local_date_at(at: i64, zone: &TimeZone) -> Result<Date> {
    Ok(Timestamp::from_second(at)
        .map_err(|_| CoreError::Invalid("Invalid timestamp".into()))?
        .to_zoned_datetime(zone.clone())
        .date())
}

fn add_days(date: Date, days: i64) -> Result<Date> {
    date.checked_add(Span::new().days(days))
        .map_err(|_| CoreError::Limit)
}

fn next_year_month(year: i16, month: i8) -> Result<(i16, i8)> {
    if month == 12 {
        let next_year = year.checked_add(1).ok_or(CoreError::Limit)?;
        Ok((next_year, 1))
    } else {
        Ok((year, month + 1))
    }
}

fn clamped_month_date(year: i16, month: i8, day: u8) -> Result<Date> {
    let first = Date::new(year, month, 1).map_err(|_| CoreError::Limit)?;
    let clamped = (day as i8).min(first.days_in_month());
    Date::new(year, month, clamped).map_err(|_| CoreError::Limit)
}

fn resolve_wall_time(zone: &TimeZone, date: Date, time: Time, after: i64) -> Result<Option<i64>> {
    let wall_time = date.to_datetime(time);
    let candidate = zone
        .to_ambiguous_zoned_datetime(wall_time)
        .earlier()
        .map_err(|_| CoreError::Limit)?;
    // Jiff resolves gaps to a nearby instant; round-trip equality distinguishes
    // those from real wall times without depending on platform time-zone files.
    if candidate.datetime() == wall_time && candidate.timestamp().as_second() > after {
        Ok(Some(candidate.timestamp().as_second()))
    } else {
        Ok(None)
    }
}

fn bounds_exhausted(after: i64, end_at: Option<i64>, remaining_runs: Option<u32>) -> bool {
    remaining_runs == Some(0) || end_at.is_some_and(|end| after >= end)
}

fn within_end_at(candidate: i64, end_at: Option<i64>) -> Option<i64> {
    if end_at.is_some_and(|end| candidate > end) {
        None
    } else {
        Some(candidate)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskProposal {
    pub title: String,
    pub instructions: String,
    pub timezone: String,
    pub trigger: Trigger,
    pub next_run_at: i64,
    pub action: String,
    pub execution_authority: String,
    pub interpretation: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClarificationReason {
    MissingTime,
    BareDayPart,
    AmbiguousMeridiem,
    ConflictingDayPart,
    PastAnchor,
    VagueTime,
    MissingTitle,
    AmbiguousDate,
    AmbiguousTime,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ScheduleParseOutcome {
    Parsed {
        proposal: TaskProposal,
    },
    Clarify {
        question: String,
        reason: ClarificationReason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DayPart {
    Morning,
    Afternoon,
    Evening,
    Night,
}

impl DayPart {
    fn label(self) -> &'static str {
        match self {
            Self::Morning => "morning (subah)",
            Self::Afternoon => "afternoon (dopahar)",
            Self::Evening => "evening (shaam)",
            Self::Night => "night (raat)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Meridiem {
    Am,
    Pm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RecurrenceKind {
    Daily,
    Weekly { weekday: u8 },
    MonthlyOnDay { day: u8 },
    EveryNDays { interval_days: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DateAnchor {
    OffsetDays(i64),
    ExactDate(Date),
    Weekday(u8),
    /// "next Monday" / "agle somvaar": the occurrence in the following week.
    NextWeekday(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ParsedClock {
    Resolved {
        hour: u8,
        minute: u8,
    },
    NeedsMeridiem {
        hour: u8,
        minute: u8,
        is_paune: bool,
    },
    Conflict,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TimeSpanMatch {
    end_idx: usize,
    clock: ParsedClock,
}

#[derive(Clone, Debug)]
struct Token {
    start: usize,
    end: usize,
    norm: String,
    consumed: bool,
}

/// Deliberately bounded grammar for English, Hinglish, and Devanagari Hindi reminders.
/// Unsupported research/action requests fail closed, and ambiguous reminders return a
/// single clarifying question rather than guessing.
pub fn propose(text: &str, timezone: &str, now: i64) -> Result<TaskProposal> {
    match propose_with_clarification(text, timezone, now)? {
        ScheduleParseOutcome::Parsed { proposal } => Ok(proposal),
        ScheduleParseOutcome::Clarify { question, .. } => Err(CoreError::Invalid(question)),
    }
}

/// Parse a natural-language English, Hinglish, or Hindi reminder utterance.
///
/// Clarification rules (never guesses):
/// - Missing time when a date, recurrence, or bare task is supplied -> `Clarify(MissingTime)`
/// - Bare day-part (`subah`/`dopahar`/`shaam`/`raat`/`morning`/...) without a clock time -> `Clarify(BareDayPart)`
/// - Bare 12h time (`8 baje`, `saade 8`, `paune 9`, `sava 7`, `8:30`) without AM/PM or day-part -> `Clarify(AmbiguousMeridiem)`
/// - Conflicting day-part and hour/meridiem (`dopahar 9 baje`, `subah 8 pm`) -> `Clarify(ConflictingDayPart)`
/// - Explicit `aaj`/`today` time that already passed -> `Clarify(PastAnchor)`
/// - Vague/uncertain time (`later`, `baad mein`, `8 ya 9 baje`, `around 8`) -> `Clarify(VagueTime)`
/// - Empty reminder subject after parsing schedule tokens -> `Clarify(MissingTitle)`
/// - Missing day number in monthly recurrence (`har mahine tarikh`) -> `Clarify(AmbiguousDate)`
pub fn propose_with_clarification(
    text: &str,
    timezone: &str,
    now: i64,
) -> Result<ScheduleParseOutcome> {
    text_valid(text, 4096, "Task instruction")?;
    let zone = TimeZone::get(timezone)
        .map_err(|_| CoreError::Invalid("Use a valid IANA time zone".into()))?;
    let now_local = Timestamp::from_second(now)
        .map_err(|_| CoreError::Invalid("Invalid timestamp".into()))?
        .to_zoned_datetime(zone.clone());
    let normalized = text.trim();

    if has_unsupported_research_intent(normalized) {
        return Err(CoreError::Invalid(
            "Supported reminders must be deterministic time-based schedules. Research and autonomous workflows are not available yet.".into(),
        ));
    }

    let mut tokens = tokenize(normalized);
    if tokens.is_empty() {
        return Ok(clarify(
            ClarificationReason::MissingTitle,
            "What would you like me to remind you about, and at what time?",
        ));
    }

    strip_intent_wrappers(&mut tokens);

    // 1. Relative offset ("in 10 minutes", "10 minute mein", "2 घंटे बाद").
    // A day offset followed by a clock time ("2 din baad 9 AM") anchors that day at that
    // time instead of meaning now + 48h; it continues through the date-anchor pipeline.
    let mut day_offset_anchor: Option<i64> = None;
    if let Some((offset, whole_days)) = extract_relative_offset(&mut tokens)? {
        if whole_days.is_some() {
            consume_today_base(&mut tokens);
        }
        // "2 din baad subah call" has a day-part but no hour: clarify instead of now + 48h.
        let has_clock = whole_days.is_some() && {
            let mut probe = tokens.clone();
            matches!(extract_clock_time(&mut probe), Ok(Some(_)))
                || find_bare_day_part(&probe).is_some()
        };
        if has_clock {
            day_offset_anchor = whole_days;
        } else {
            strip_adjacent_connectors(&mut tokens);
            if let Some(kind) = leftover_temporal_kind(normalized, &tokens, &LeftoverCtx::default())
            {
                return Ok(leftover_anchor_clarification(kind));
            }
            let title = extract_title(normalized, &tokens);
            if title.is_empty() {
                return Ok(clarify(
                    ClarificationReason::MissingTitle,
                    "What should I remind you to do?",
                ));
            }
            text_valid(&title, 256, "Reminder title")?;
            let at = now.checked_add(offset).ok_or(CoreError::Limit)?;
            let trigger = Trigger::Once { at };
            let next_run_at = trigger
                .next_after(now, timezone)?
                .ok_or_else(|| CoreError::Invalid("The reminder must be in the future".into()))?;
            let interpretation = format_interpretation(&trigger, timezone, &zone)?;
            return Ok(ScheduleParseOutcome::Parsed {
                proposal: TaskProposal {
                    title,
                    instructions: normalized.into(),
                    timezone: timezone.into(),
                    trigger,
                    next_run_at,
                    action: "reminder".into(),
                    execution_authority: "device".into(),
                    interpretation,
                },
            });
        }
    }

    // 2. Optional end condition ("5 baar", "till 2026-12-31", "31/12/2026 tak")
    let (end_at, remaining_runs) = extract_end_condition(&mut tokens, &zone)?;

    // 3. Recurrence ("har roz", "har somvaar", "har mahine 5 tarikh", "har 28 din")
    let recurrence = match extract_recurrence(&mut tokens)? {
        RecurrenceParse::Found(r) => Some(r),
        RecurrenceParse::MissingMonthlyDay => {
            return Ok(clarify(
                ClarificationReason::AmbiguousDate,
                "Which day of the month (1-31) should I set this reminder for? (for example, '5 tarikh' or 'on the 5th')",
            ));
        }
        RecurrenceParse::None => None,
    };
    // Weekly triggers hold a single weekday; "every Monday and Tuesday" must not silently drop one.
    // Ambiguous short forms ("sat" is also the number seven, "sun"/"wed" are common words) only
    // count as a second weekday after a connector or another weekday.
    if matches!(recurrence, Some(RecurrenceKind::Weekly { .. }))
        && (0..tokens.len()).any(|i| {
            let t = &tokens[i];
            !t.consumed
                && parse_weekday(&t.norm).is_some()
                && (!matches!(t.norm.as_str(), "sat" | "sun" | "wed")
                    || follows_connector_or_weekday(normalized, &tokens, i))
        })
    {
        return Ok(clarify(
            ClarificationReason::AmbiguousDate,
            "A reminder can repeat on one weekday only. Which single weekday should it repeat on (or should I set one reminder per day)?",
        ));
    }
    if day_offset_anchor.is_some() && recurrence.is_some() {
        return Ok(clarify(
            ClarificationReason::AmbiguousDate,
            "Should this repeat, or happen once after that many days? Please say one or the other.",
        ));
    }

    // 4. Date anchor if not recurring ("aaj", "kal", "parso", "2026-12-20", "on Monday")
    if recurrence.is_none() && has_multiple_weekdays(&tokens) {
        return Ok(clarify(
            ClarificationReason::AmbiguousDate,
            "I found more than one weekday. Which day should I set this reminder for?",
        ));
    }
    if recurrence.is_none() && has_ambiguous_weekday_possessive(&tokens) {
        return Ok(clarify(
            ClarificationReason::AmbiguousDate,
            "Do you want this reminder on that weekday (for example, 'Monday ki subah 9 baje'), or is the weekday just part of what to remind you about? Please say the day and time.",
        ));
    }
    let mut date_anchor = if recurrence.is_none() {
        extract_date_anchor(&mut tokens, now_local.date())?
    } else {
        None
    };
    if let Some(days) = day_offset_anchor {
        let anchor_date = add_days(now_local.date(), days)?;
        match date_anchor {
            None => date_anchor = Some(DateAnchor::OffsetDays(days)),
            Some(DateAnchor::Weekday(wd))
                if wd == anchor_date.weekday().to_monday_one_offset() as u8 =>
            {
                date_anchor = Some(DateAnchor::OffsetDays(days));
            }
            // A conflicting weekday or a second date: never guess which one was meant.
            Some(_) => {
                return Ok(clarify(
                    ClarificationReason::AmbiguousDate,
                    "That day and the other day or weekday you named do not match. Which day should I set this reminder for?",
                ));
            }
        }
    }
    // "kal Monday 9 AM" / "25 December 2026 Monday 9 AM": a named day plus a weekday must agree.
    let anchor_date = match date_anchor {
        Some(DateAnchor::OffsetDays(days)) => Some(add_days(now_local.date(), days)?),
        Some(DateAnchor::ExactDate(date)) => Some(date),
        _ => None,
    };
    if let Some(anchor_date) = anchor_date
        && let Some(idx) = tokens
            .iter()
            .position(|t| !t.consumed && is_anchorable_weekday(&t.norm))
    {
        let anchor_wd = anchor_date.weekday().to_monday_one_offset() as u8;
        if parse_weekday(&tokens[idx].norm) == Some(anchor_wd) {
            mark_consumed(&mut tokens, idx, idx + 1);
        } else {
            return Ok(clarify(
                ClarificationReason::AmbiguousDate,
                "That weekday does not match the date you named. Which day should I set this reminder for?",
            ));
        }
    }

    // 5. Check explicit uncertainty/range phrasing before resolving clock times
    if has_vague_time_range(&tokens) {
        return Ok(clarify(
            ClarificationReason::VagueTime,
            "Which exact time should I pick for this reminder? (for example, 'subah 8 baje' or '8:00 AM')",
        ));
    }

    // 6. Clock time (with optional adjacent day-part / AM/PM)
    let clock = extract_clock_time(&mut tokens)?;

    if let Some(ParsedClock::Conflict) = clock {
        return Ok(clarify(
            ClarificationReason::ConflictingDayPart,
            "That time and part of day do not match. Could you confirm the exact time with AM/PM or subah/dopahar/shaam/raat?",
        ));
    }
    if let Some(ParsedClock::NeedsMeridiem {
        hour,
        minute,
        is_paune,
    }) = clock
    {
        let hint = if is_paune {
            let prev_hour = if hour == 1 { 12 } else { hour - 1 };
            format!("paune {hour} ({prev_hour:02}:45 AM or PM)")
        } else {
            format!("{hour}:{minute:02} AM or PM")
        };
        return Ok(clarify(
            ClarificationReason::AmbiguousMeridiem,
            &format!(
                "Did you mean {hint} — morning (subah), afternoon (dopahar), evening (shaam), or night (raat)?"
            ),
        ));
    }

    // 7. If no clock time was found, check for a bare day-part or vague timing
    if clock.is_none() {
        if let Some(dp) = find_bare_day_part(&tokens) {
            return Ok(clarify(
                ClarificationReason::BareDayPart,
                &format!(
                    "What exact time in the {} should I set this reminder? (for example, '8 baje' or '8:00')",
                    dp.label()
                ),
            ));
        }
        if has_vague_delay(&tokens) {
            return Ok(clarify(
                ClarificationReason::VagueTime,
                "When exactly should I remind you? Tell me a specific time or delay like 'in 30 minutes' or 'shaam 6 baje'.",
            ));
        }
        if recurrence.is_some() || date_anchor.is_some() {
            return Ok(clarify(
                ClarificationReason::MissingTime,
                "What time should I set this reminder for? (for example, 'subah 8 baje' or '8:00 AM')",
            ));
        }
        return Ok(clarify(
            ClarificationReason::MissingTime,
            "When and at what time should I remind you? (for example, 'kal subah 8 baje' or 'in 15 minutes')",
        ));
    }

    let Some(ParsedClock::Resolved { hour, minute }) = clock else {
        unreachable!();
    };

    // 8. Extract reminder title after stripping adjacent schedule connectors
    strip_adjacent_connectors(&mut tokens);
    let ctx = LeftoverCtx {
        hour: Some(hour),
        recurrence,
    };
    if let Some(kind) = leftover_temporal_kind(normalized, &tokens, &ctx) {
        return Ok(leftover_anchor_clarification(kind));
    }
    let title = extract_title(normalized, &tokens);
    if title.is_empty() {
        return Ok(clarify(
            ClarificationReason::MissingTitle,
            "What would you like me to remind you about at that time?",
        ));
    }
    text_valid(&title, 256, "Reminder title")?;

    let wall_time = valid_wall_time(hour, minute)?;

    // 9. Build Trigger and compute next_run_at
    let trigger = if let Some(rec) = recurrence {
        match rec {
            RecurrenceKind::Daily => {
                if end_at.is_some() || remaining_runs.is_some() {
                    let first_at = first_daily_occurrence(now, now_local.date(), &zone, wall_time)?;
                    Trigger::EveryNDays {
                        interval_days: 1,
                        anchor_at: first_at,
                        hour,
                        minute,
                        end_at,
                        remaining_runs,
                    }
                } else {
                    Trigger::Daily { hour, minute }
                }
            }
            RecurrenceKind::Weekly { weekday } => Trigger::Weekly {
                weekday,
                hour,
                minute,
                end_at,
                remaining_runs,
            },
            RecurrenceKind::MonthlyOnDay { day } => Trigger::MonthlyOnDay {
                day,
                hour,
                minute,
                end_at,
                remaining_runs,
            },
            RecurrenceKind::EveryNDays { interval_days } => {
                let first_at = first_daily_occurrence(now, now_local.date(), &zone, wall_time)?;
                Trigger::EveryNDays {
                    interval_days,
                    anchor_at: first_at,
                    hour,
                    minute,
                    end_at,
                    remaining_runs,
                }
            }
        }
    } else {
        // Non-recurring: check if end conditions were placed on a one-off reminder without recurrence
        if remaining_runs.is_some() || end_at.is_some() {
            return Ok(clarify(
                ClarificationReason::MissingTime,
                "How often should this reminder repeat? (for example, 'har roz', 'har somvaar', or 'har 3 din')",
            ));
        }
        let target_at = match date_anchor {
            Some(DateAnchor::OffsetDays(0)) => {
                let today = now_local.date();
                match resolve_wall_time(&zone, today, wall_time, now)? {
                    Some(ts) => ts,
                    None => {
                        return Ok(clarify(
                            ClarificationReason::PastAnchor,
                            &format!(
                                "{hour:02}:{minute:02} today has already passed. Did you mean tomorrow (kal) at {hour:02}:{minute:02}?"
                            ),
                        ));
                    }
                }
            }
            Some(DateAnchor::OffsetDays(days)) => {
                let date = add_days(now_local.date(), days)?;
                resolve_wall_time(&zone, date, wall_time, now)?.ok_or_else(|| {
                    CoreError::Invalid(
                        "That local time does not exist due to a daylight saving time transition."
                            .into(),
                    )
                })?
            }
            Some(DateAnchor::ExactDate(date)) => {
                if date < now_local.date() {
                    return Ok(clarify(
                        ClarificationReason::PastAnchor,
                        "That date is already in the past. Which future date should I set this reminder for?",
                    ));
                }
                match resolve_wall_time(&zone, date, wall_time, now)? {
                    Some(ts) => ts,
                    None if date == now_local.date() => {
                        return Ok(clarify(
                            ClarificationReason::PastAnchor,
                            &format!(
                                "{hour:02}:{minute:02} on {date} has already passed. Which future date should I use?"
                            ),
                        ));
                    }
                    None => {
                        return Err(CoreError::Invalid(
                            "That local time does not exist due to a daylight saving time transition."
                                .into(),
                        ));
                    }
                }
            }
            Some(DateAnchor::Weekday(weekday)) => {
                let today = now_local.date();
                let current_wd = today.weekday().to_monday_one_offset() as u8;
                let delta = (weekday as i64 - current_wd as i64).rem_euclid(7);
                let mut date = add_days(today, delta)?;
                if let Some(ts) = resolve_wall_time(&zone, date, wall_time, now)? {
                    ts
                } else {
                    date = add_days(date, 7)?;
                    resolve_wall_time(&zone, date, wall_time, now)?.ok_or_else(|| {
                        CoreError::Invalid("No valid upcoming weekday occurrence".into())
                    })?
                }
            }
            Some(DateAnchor::NextWeekday(weekday)) => {
                let today = now_local.date();
                let current_wd = today.weekday().to_monday_one_offset() as u8;
                // "next Wednesday" said on Tuesday could mean this week's or the following
                // week's Wednesday: ask. Today's weekday means the one a week away, and an
                // earlier weekday can only be next week's.
                // On a Sunday, calendars that start the week on Sunday make every
                // "next <weekday>" ambiguous between this coming one and the one after: ask.
                if weekday > current_wd || (current_wd == 7 && weekday != 7) {
                    return Ok(clarify(
                        ClarificationReason::AmbiguousDate,
                        "Do you mean that weekday this week or the one next week? Please give the date (for example, 'on 16 December 2026').",
                    ));
                }
                let delta = match (weekday as i64 - current_wd as i64).rem_euclid(7) {
                    0 => 7,
                    d => d,
                };
                let mut date = add_days(today, delta)?;
                if let Some(ts) = resolve_wall_time(&zone, date, wall_time, now)? {
                    ts
                } else {
                    date = add_days(date, 7)?;
                    resolve_wall_time(&zone, date, wall_time, now)?.ok_or_else(|| {
                        CoreError::Invalid("No valid upcoming weekday occurrence".into())
                    })?
                }
            }
            None => first_daily_occurrence(now, now_local.date(), &zone, wall_time)?,
        };
        Trigger::Once { at: target_at }
    };

    let next_run_at = trigger
        .next_after(now, timezone)?
        .ok_or_else(|| CoreError::Invalid("The end date has already passed.".into()))?;
    let interpretation = format_interpretation(&trigger, timezone, &zone)?;

    Ok(ScheduleParseOutcome::Parsed {
        proposal: TaskProposal {
            title,
            instructions: normalized.into(),
            timezone: timezone.into(),
            trigger,
            next_run_at,
            action: "reminder".into(),
            execution_authority: "device".into(),
            interpretation,
        },
    })
}

fn first_daily_occurrence(
    now: i64,
    start_date: Date,
    zone: &TimeZone,
    wall_time: Time,
) -> Result<i64> {
    let mut date = start_date;
    for day in 0..=3 {
        if day > 0 {
            date = date.tomorrow().map_err(|_| CoreError::Limit)?;
        }
        if let Some(ts) = resolve_wall_time(zone, date, wall_time, now)? {
            return Ok(ts);
        }
    }
    Err(CoreError::Invalid("No valid next occurrence".into()))
}

/// "aaj se 2 din baad" / "from today in 2 days": today is the base of the offset, not a second anchor.
fn consume_today_base(tokens: &mut [Token]) {
    let n = tokens.len();
    for i in 0..n.saturating_sub(2) {
        if !tokens[i].consumed
            && !tokens[i + 1].consumed
            && tokens[i + 2].consumed
            && matches!(tokens[i].norm.as_str(), "aaj" | "आज" | "today")
            && matches!(tokens[i + 1].norm.as_str(), "se" | "से" | "from")
        {
            mark_consumed(tokens, i, i + 2);
            return;
        }
    }
}

/// Day offset for a relative-day word, including common misspellings and short forms.
fn relative_day_offset(norm: &str) -> Option<i64> {
    match norm {
        "aaj" | "today" | "आज" => Some(0),
        "kal" | "kall" | "tomorrow" | "tmrw" | "tmr" | "tmrrw" | "tomo" | "tommorow"
        | "tomorow" | "tommorrow" | "tmorrow" | "2moro" | "tmw" | "tmrow" | "tmro" | "कल" => {
            Some(1)
        }
        "parso" | "parsoo" | "parsu" | "parsun" | "parsoon" | "parson" | "परसों" | "परसो" => {
            Some(2)
        }
        _ => None,
    }
}

fn is_relative_day_word(norm: &str) -> bool {
    // "kl" is not aliased to kal (it collides with KL abbreviations), but a leftover
    // "kl" still fails closed rather than silently scheduling today.
    relative_day_offset(norm).is_some() || matches!(norm, "kl" | "kaal")
}

fn is_day_or_longer_unit(norm: &str) -> bool {
    matches!(
        norm,
        "din"
            | "dino"
            | "day"
            | "days"
            | "दिन"
            | "hafte"
            | "hafta"
            | "haftey"
            | "week"
            | "weeks"
            | "हफ्ते"
            | "हफ्ता"
            | "सप्ताह"
            | "mahine"
            | "mahina"
            | "month"
            | "months"
            | "महीने"
    )
}

/// Why a leftover title token blocks a schedule.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LeftoverKind {
    Date,
    Time,
}

/// Parse-time facts that decide whether a leftover title token is content or a schedule hint.
#[derive(Clone, Copy, Default)]
struct LeftoverCtx {
    /// Resolved 24-hour clock hour, when the reminder has a clock time.
    hour: Option<u8>,
    /// The recurrence (daily/weekly/monthly/every-N-days) already parsed, if any.
    recurrence: Option<RecurrenceKind>,
}

/// Broad fail-closed check: after parsing, no leftover title token may change WHEN the
/// reminder fires. A clarifying question is cheap; silently dropping a day, date, or clock
/// token would schedule the wrong moment. Tokens that clearly cannot be a date or time in
/// context (`room 302`, `2 kg`, `Rs 500`, `50%`, a phone number, `Q3`, `first aid`, a day-part
/// word that matches the resolved hour) are content and stay in the title; everything else
/// that contains a digit or is temporal vocabulary blocks the schedule. Date-class leftovers
/// win over time-class ones.
fn leftover_temporal_kind(text: &str, tokens: &[Token], ctx: &LeftoverCtx) -> Option<LeftoverKind> {
    let n = tokens.len();
    let live = |j: usize| j < n && !tokens[j].consumed;
    let mut found = None;
    for i in 0..n {
        if tokens[i].consumed {
            continue;
        }
        // "tomorrow's", "Monday’s": match the vocabulary on the stem.
        let w = strip_possessive(tokens[i].norm.as_str());
        let next = if live(i + 1) {
            strip_possessive(tokens[i + 1].norm.as_str())
        } else {
            ""
        };
        let prev = if i > 0 && !tokens[i - 1].consumed {
            strip_possessive(tokens[i - 1].norm.as_str())
        } else {
            ""
        };
        let is_clock_word = |t: &str| matches!(t, "am" | "pm" | "baje" | "बजे");
        let kind = if w.contains(is_any_digit) {
            classify_digit_token(&ascii_digits(w), prev, next)
        } else if let Some(dp) = leftover_day_part(w) {
            // "morning walk at 7 am" is content; "night walk at 7 am" conflicts with the hour.
            match ctx.hour {
                Some(h) if day_part_content_window(dp, h) => None,
                _ => Some(LeftoverKind::Time),
            }
        } else if is_time_word(w)
            || is_clock_idiom_leftover(w, prev, next)
            || (parse_number_or_word(w).is_some()
                && (prev == "at"
                    || is_clock_word(next)
                    || matches!(next, "o'clock" | "oclock" | "o\u{2019}clock")))
        {
            // A spelled number next to "at"/"baje"/"o'clock", "half past five" or
            // "saade paanch" is a second clock time.
            Some(LeftoverKind::Time)
        } else if is_temporal_date_word(text, tokens, i, w, prev, next, ctx) {
            Some(LeftoverKind::Date)
        } else {
            None
        };
        match kind {
            Some(LeftoverKind::Date) => return Some(LeftoverKind::Date),
            Some(k) => found = Some(k),
            None => {}
        }
    }
    found
}

/// Connectors that introduce a date or time ("at 5", "on 12", "ko", "tak", ...).
fn is_date_connector(t: &str) -> bool {
    matches!(
        t,
        "at" | "on"
            | "by"
            | "the"
            | "till"
            | "til"
            | "until"
            | "before"
            | "after"
            | "from"
            | "in"
            | "of"
            | "ko"
            | "se"
            | "tak"
            | "baje"
            | "को"
            | "से"
            | "तक"
            | "बजे"
    )
}

/// Unit, currency, and quantity words that make a preceding number a quantity ("2 kg",
/// "500 rs", "50 %"). Time units (hours, din, weeks, ...) are deliberately absent.
fn is_content_unit(t: &str) -> bool {
    matches!(
        t,
        "kg" | "kgs"
            | "kilo"
            | "kilos"
            | "किलो"
            | "g"
            | "gm"
            | "gms"
            | "gram"
            | "grams"
            | "ग्राम"
            | "mg"
            | "l"
            | "ltr"
            | "litre"
            | "litres"
            | "liter"
            | "liters"
            | "लीटर"
            | "ml"
            | "rs"
            | "inr"
            | "rupee"
            | "rupees"
            | "rupaye"
            | "रुपये"
            | "रुपए"
            | "रुपया"
            | "₹"
            | "$"
            | "usd"
            | "dollar"
            | "dollars"
            | "%"
            | "percent"
            | "प्रतिशत"
            | "x"
            | "pcs"
            | "pc"
            | "piece"
            | "pieces"
            | "पीस"
            | "nos"
            | "packet"
            | "packets"
            | "item"
            | "items"
            | "people"
            | "person"
            | "persons"
            | "लोग"
            | "log"
            | "guests"
            | "members"
            | "km"
            | "kms"
            | "cm"
            | "mm"
            | "meter"
            | "meters"
            | "metre"
            | "metres"
            | "tablet"
            | "tablets"
            | "pill"
            | "pills"
            | "capsule"
            | "capsules"
            | "dose"
            | "doses"
            | "copies"
            | "bottle"
            | "bottles"
            | "glass"
            | "glasses"
            | "cup"
            | "cups"
            | "can"
            | "cans"
            | "box"
            | "boxes"
            | "bag"
            | "bags"
            | "dozen"
            | "darjan"
            | "seat"
            | "seats"
            | "ticket"
            | "tickets"
            | "mb"
            | "gb"
            | "tb"
            | "kb"
    )
}

/// Nouns and currency markers that make a following number an identifier or amount
/// ("room 302", "flat 12", "Rs 500", "invoice 4521").
fn is_content_noun_before_number(t: &str) -> bool {
    matches!(
        t,
        "room"
            | "flat"
            | "floor"
            | "apt"
            | "apartment"
            | "block"
            | "gate"
            | "bus"
            | "route"
            | "no"
            | "number"
            | "nambar"
            | "नंबर"
            | "seat"
            | "table"
            | "platform"
            | "plot"
            | "house"
            | "shop"
            | "door"
            | "cabin"
            | "ward"
            | "batch"
            | "level"
            | "grade"
            | "class"
            | "chapter"
            | "page"
            | "pg"
            | "step"
            | "unit"
            | "section"
            | "item"
            | "ticket"
            | "invoice"
            | "order"
            | "id"
            | "ref"
            | "flight"
            | "train"
            | "locker"
            | "code"
            | "model"
            | "version"
            | "lane"
            | "building"
            | "tower"
            | "wing"
            | "sector"
            | "phase"
            | "exit"
            | "bay"
            | "hall"
            | "pin"
            | "otp"
            | "account"
            | "kamra"
            | "कमरा"
            | "फ्लैट"
            | "rs"
            | "inr"
            | "usd"
            | "rupees"
            | "rupaye"
            | "₹"
            | "$"
    )
}

fn is_hour_or_minute_unit(t: &str) -> bool {
    matches!(
        t,
        "hour"
            | "hours"
            | "hr"
            | "hrs"
            | "ghanta"
            | "ghante"
            | "घंटा"
            | "घंटे"
            | "minute"
            | "minutes"
            | "min"
            | "mins"
            | "मिनट"
            | "second"
            | "seconds"
            | "sec"
            | "secs"
    )
}

fn is_year_unit(t: &str) -> bool {
    matches!(t, "year" | "years" | "saal" | "sal" | "साल")
}

/// A token containing a digit: a clock or date token, or content (quantity, identifier,
/// phone number, product code). Returns `None` for content.
fn classify_digit_token(w: &str, prev: &str, next: &str) -> Option<LeftoverKind> {
    use LeftoverKind::{Date, Time};
    let clockish = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_digit() || c == ':' || c == '.')
    };
    let clock_word_next = matches!(
        next,
        "am" | "pm" | "baje" | "बजे" | "o'clock" | "oclock" | "o\u{2019}clock"
    );
    // Clock forms: "10:30", "10am", "9baje", "5 PM", "9 baje".
    if w.contains(':')
        || w.strip_suffix("am")
            .or_else(|| w.strip_suffix("pm"))
            .or_else(|| w.strip_suffix("baje"))
            .or_else(|| w.strip_suffix("बजे"))
            .is_some_and(clockish)
        || (clockish(w) && clock_word_next)
    {
        return Some(Time);
    }
    // Symbol-marked quantities and amounts: "50%", "₹500", "$20".
    if w.contains(['%', '₹', '$']) {
        return None;
    }
    // "2 hours", "3 din", "1 year": another offset, never content.
    if is_hour_or_minute_unit(next) {
        return Some(Time);
    }
    if is_day_or_longer_unit(next) || is_year_unit(next) {
        return Some(Date);
    }
    let digits_only = w.chars().all(|c| c.is_ascii_digit());
    let digit_count = w.chars().filter(char::is_ascii_digit).count();
    let has_letter = w.chars().any(char::is_alphabetic);
    // Ordinal dates: "2nd", "5th", "22nd".
    if let Some(stem) = ["st", "nd", "rd", "th"]
        .iter()
        .find_map(|s| w.strip_suffix(s))
        && !stem.is_empty()
        && stem.chars().all(|c| c.is_ascii_digit())
    {
        return Some(Date);
    }
    if has_letter {
        return classify_mixed_alphanumeric(w);
    }
    if !digits_only {
        // "15/12", "2026-12-20", "1.5", "98765-43210", "+919876543210".
        return if digit_count >= 10 || is_content_unit(next) || is_content_noun_before_number(prev)
        {
            None
        } else {
            Some(Date)
        };
    }
    let value = w.parse::<u64>().unwrap_or(u64::MAX);
    if value <= 31 && is_date_connector(prev) {
        return Some(Date);
    }
    if is_content_unit(next) || is_content_noun_before_number(prev) {
        return None;
    }
    // A 10+ digit number is a phone number or account number.
    if digit_count >= 10 {
        return None;
    }
    // A leading zero on a multi-digit token is never a quantity: "0930", "0530", "05".
    let hhmm_shaped = (3..=4).contains(&digit_count) && value / 100 <= 23 && value % 100 <= 59;
    if digit_count >= 2 && w.starts_with('0') {
        return Some(if hhmm_shaped { Time } else { Date });
    }
    // HHMM after "at" or before "hrs": "at 930", "1830 hrs".
    if hhmm_shaped && (prev == "at" || matches!(next, "hrs" | "hr" | "hours" | "h")) {
        return Some(Time);
    }
    // A bare 4-digit year-like number.
    if (1900..=2200).contains(&value) {
        return Some(Date);
    }
    // 4-digit 24-hour times ("1730", "by 1730", "se 1730") and any 3-digit HHMM after a
    // date connector. A bare 3-digit number stays content ("call 100", "500 steps").
    if hhmm_shaped && (digit_count == 4 || is_date_connector(prev)) {
        return Some(Time);
    }
    // Compact numeric dates: DDMM ("2512"), DDMMYY ("251226"), DDMMYYYY / YYYYMMDD.
    if compact_date_shaped(w) {
        return Some(Date);
    }
    if value > 31 { None } else { Some(Date) }
}

/// "2512", "251226", "25122026", "20261225": a day-month(-year) squashed into digits.
fn compact_date_shaped(w: &str) -> bool {
    let num = |r: std::ops::Range<usize>| w.get(r).and_then(|p| p.parse::<u32>().ok());
    let dm = |d: Option<u32>, m: Option<u32>| matches!((d, m), (Some(d), Some(m)) if (1..=31).contains(&d) && (1..=12).contains(&m));
    match w.len() {
        4 => dm(num(0..2), num(2..4)),
        6 => dm(num(0..2), num(2..4)),
        8 => {
            dm(num(0..2), num(2..4))
                || (num(0..4).is_some_and(|y| (1900..=2200).contains(&y))
                    && dm(num(6..8), num(4..6)))
        }
        _ => false,
    }
}

fn is_any_digit(c: char) -> bool {
    c.is_ascii_digit() || ('\u{966}'..='\u{96F}').contains(&c)
}

/// Devanagari digits mapped to ASCII so `१५को` classifies like `15ko`.
fn ascii_digits(w: &str) -> String {
    w.chars()
        .map(|c| match c {
            '\u{966}'..='\u{96F}' => char::from(b'0' + (c as u32 - 0x966) as u8),
            _ => c,
        })
        .collect()
}

/// Letter runs that carry schedule meaning when glued to a number ("5bje", "15ko", "2hr",
/// "21h30", "2day", "5p.m").
fn temporal_letter_run(run: &str) -> Option<LeftoverKind> {
    use LeftoverKind::{Date, Time};
    if parse_month_name(run).is_some()
        || parse_weekday(run).is_some()
        || is_relative_day_word(run)
        || is_day_or_longer_unit(run)
        || is_year_unit(run)
        || is_date_connector(run)
        || matches!(
            run,
            "vi" | "vin"
                | "va"
                | "wi"
                | "win"
                | "wa"
                | "वीं"
                | "वी"
                | "वां"
                | "वा"
                | "tarikh"
                | "tareekh"
                | "तारीख"
                | "d"
                | "w"
                | "wk"
                | "wks"
                | "yr"
                | "yrs"
                | "mo"
                | "mos"
                | "ke"
                | "ki"
                | "के"
                | "की"
                | "nite"
                | "mrw"
                | "morrow"
                | "moro"
                | "morow"
                | "tommorow"
                | "tomorow"
        )
    {
        return Some(Date);
    }
    if is_hour_or_minute_unit(run)
        || matches!(
            run,
            "am" | "pm"
                | "a"
                | "p"
                | "h"
                | "hh"
                | "baje"
                | "bje"
                | "baj"
                | "bajkar"
                | "bajke"
                | "बजे"
                | "बजकर"
        )
    {
        return Some(Time);
    }
    None
}

/// A token with digits and letters. Fail closed: only a short allow-list of product and
/// quantity shapes ("Q3", "v2", "i5", "covid19", "4k", "3pcs") is content; any other glued
/// letter run is a clarification, whatever it spells.
fn classify_mixed_alphanumeric(w: &str) -> Option<LeftoverKind> {
    // "5p.m.", "7a.m": dots inside the letter run belong to the clock word.
    let squashed: String = if w.contains('.') {
        w.chars().filter(|&c| c != '.').collect()
    } else {
        w.to_string()
    };
    let is_digit = |c: char| c.is_ascii_digit();
    let runs: Vec<&str> = squashed
        .split(is_digit)
        .map(|r| r.trim_matches(|c: char| c.is_ascii_punctuation()))
        .filter(|r| !r.is_empty())
        .collect();
    let mut kind = None;
    for run in &runs {
        match temporal_letter_run(run) {
            Some(LeftoverKind::Date) => return Some(LeftoverKind::Date),
            Some(k) => kind = Some(k),
            None => {}
        }
    }
    if kind.is_some() {
        return kind;
    }
    let first_is_digit = squashed.starts_with(is_digit);
    let content_suffix = |r: &str| {
        is_content_unit(r) || matches!(r, "k" | "bhk" | "gb" | "mb" | "tb" | "kb" | "kw" | "mah")
    };
    if first_is_digit {
        // "4k", "3pcs", "2kg": a single trailing quantity unit.
        if runs.len() == 1 && content_suffix(runs[0]) {
            return None;
        }
        // "5k10": digit-first with an unknown suffix could be anything temporal.
        return Some(LeftoverKind::Date);
    }
    // Letters then digits ("Q3", "v2", "i5", "covid19", "mp3"): one prefix run only.
    let digits_start = squashed.find(is_digit).unwrap_or(0);
    let tail_has_letters = squashed[digits_start..].chars().any(char::is_alphabetic);
    if runs.len() == 1 && !tail_has_letters {
        None
    } else {
        Some(LeftoverKind::Date)
    }
}

/// Day-part words that are also clock vocabulary when they are left in the title.
fn leftover_day_part(w: &str) -> Option<DayPart> {
    match w {
        "subah" | "सुबह" | "morning" => Some(DayPart::Morning),
        "dopahar" | "दोपहर" | "afternoon" => Some(DayPart::Afternoon),
        "shaam" | "sham" | "शाम" | "evening" => Some(DayPart::Evening),
        "raat" | "रात" | "night" => Some(DayPart::Night),
        _ => None,
    }
}

/// Hour windows (24h, inclusive) in which a day-part word left in the title is just
/// content: morning 4-11, afternoon 12-16, evening 16-20, night 19-23 or 0-3.
fn day_part_content_window(dp: DayPart, hour: u8) -> bool {
    match dp {
        DayPart::Morning => (4..=11).contains(&hour),
        DayPart::Afternoon => (12..=16).contains(&hour),
        DayPart::Evening => (16..=20).contains(&hour),
        DayPart::Night => hour >= 19 || hour <= 3,
    }
}

/// A second clock time spelled as an idiom: "half past five", "quarter to six",
/// "saade paanch", "sava do", "paune chaar", "dedh baje".
fn is_clock_idiom_leftover(w: &str, prev: &str, next: &str) -> bool {
    match w {
        "saade" | "sade" | "sadhe" | "साढे" | "sava" | "sawa" | "सवा" | "paune" | "pone" | "पौने" => {
            parse_hour_1_to_12(next).is_some()
        }
        "dedh" | "डेढ" | "डेढ़" | "dhai" | "ढाई" => {
            matches!(next, "baje" | "बजे")
        }
        "half" | "quarter" => matches!(next, "past" | "to"),
        "past" => {
            parse_number_or_word(next).is_some()
                && (matches!(prev, "half" | "quarter") || parse_number_or_word(prev).is_some())
        }
        _ => false,
    }
}

fn is_schedule_connector(t: &str) -> bool {
    is_date_connector(t)
        || matches!(
            t,
            "and" | "or" | "aur" | "ya" | "to" | "am" | "pm" | "और" | "या"
        )
}

/// Recurrence adjectives. With a recurrence already parsed they describe the task
/// ("weekly update"); without one they may mean the reminder itself repeats.
fn is_frequency_adjective(w: &str) -> bool {
    matches!(
        w,
        "weekly"
            | "nightly"
            | "yearly"
            | "annually"
            | "annual"
            | "fortnightly"
            | "biweekly"
            | "hourly"
            | "monthly"
            | "daily"
            | "everyday"
            | "quarterly"
            | "rozana"
            | "rojana"
            | "rozaana"
            | "rojaana"
            | "dainik"
            | "दैनिक"
            | "saptahik"
            | "सप्ताहिक"
            | "साप्ताहिक"
            | "masik"
            | "मासिक"
            | "varshik"
            | "वार्षिक"
            | "pakshik"
            | "पाक्षिक"
            | "रोजाना"
    )
}

/// Days between occurrences implied by a frequency adjective (hourly counts as 0).
fn frequency_period_days(w: &str) -> u32 {
    match w {
        "hourly" => 0,
        "daily" | "everyday" | "nightly" | "rozana" | "rojana" | "rozaana" | "rojaana"
        | "रोजाना" | "dainik" | "दैनिक" => 1,
        "weekly" | "saptahik" | "सप्ताहिक" | "साप्ताहिक" => 7,
        "fortnightly" | "biweekly" | "pakshik" | "पाक्षिक" => 14,
        "monthly" | "masik" | "मासिक" => 30,
        "quarterly" => 91,
        _ => 365,
    }
}

fn recurrence_period_days(r: RecurrenceKind) -> u32 {
    match r {
        RecurrenceKind::Daily => 1,
        RecurrenceKind::Weekly { .. } => 7,
        RecurrenceKind::MonthlyOnDay { .. } => 30,
        RecurrenceKind::EveryNDays { interval_days } => interval_days,
    }
}

/// Fixed noun phrases whose frequency word is part of the name ("daily wage").
fn is_frequency_compound_noun(adj: &str, next: &str) -> bool {
    match adj {
        "daily" | "hourly" => matches!(next, "wage" | "wages" | "rate" | "rates" | "newspaper"),
        "dainik" | "दैनिक" => matches!(next, "jagran" | "bhaskar" | "जागरण" | "भास्कर"),
        _ => false,
    }
}

/// Hindi ordinals: "pehli", "doosra", "paanchvi", "पहली", "दूसरी", "पांचवीं". The first
/// four are common content words; `-vi` forms (5th and up) are date-like.
fn is_hindi_ordinal_low(w: &str) -> bool {
    matches!(
        w,
        "pehli"
            | "pehla"
            | "pahli"
            | "pahla"
            | "पहली"
            | "पहला"
            | "doosri"
            | "doosra"
            | "dusri"
            | "dusra"
            | "दूसरी"
            | "दूसरा"
            | "teesri"
            | "teesra"
            | "तीसरी"
            | "तीसरा"
            | "chauthi"
            | "chautha"
            | "चौथी"
            | "चौथा"
    )
}

fn is_hindi_ordinal_high(w: &str) -> bool {
    if matches!(w, "chhathi" | "chhatha" | "छठी" | "छठा" | "छठवीं") {
        return true;
    }
    [
        "vi",
        "vin",
        "wi",
        "win",
        "va",
        "wa",
        "ve",
        "we",
        "वीं",
        "वी",
        "वां",
        "वा",
        "वें",
        "वे",
    ]
    .iter()
    .any(|suffix| {
        w.strip_suffix(suffix).is_some_and(|stem| {
            !stem.is_empty()
                && !stem.chars().all(|c| c.is_ascii_digit())
                && parse_number_or_word(stem).is_some_and(|n| n >= 5)
        })
    })
}

fn is_spelled_tens(w: &str) -> bool {
    matches!(w, "twenty" | "thirty" | "bees" | "tees" | "बीस" | "तीस")
}

fn is_weekday_or_month(t: &str) -> bool {
    parse_weekday(t).is_some() || parse_month_name(t).is_some()
}

/// "the first", "on the 2nd", "first of", "first monday", "pehli ko", "mahine ki pehli",
/// an ordinal next to a month: date context. "first aid", "second hand" is not.
fn ordinal_has_date_context(tokens: &[Token], i: usize, prev: &str, next: &str) -> bool {
    // A weekday or month already consumed as the date anchor ("first monday", "dec first")
    // still gives the ordinal a date context.
    let raw_next = tokens.get(i + 1).map_or("", |t| t.norm.as_str());
    let raw_prev = i.checked_sub(1).map_or("", |j| tokens[j].norm.as_str());
    let live_prev2 = if i > 1 && !tokens[i - 1].consumed && !tokens[i - 2].consumed {
        tokens[i - 2].norm.as_str()
    } else {
        ""
    };
    // "twenty fifth", "thirty first": a spelled tens word makes one compound ordinal.
    if is_spelled_tens(raw_prev) {
        return true;
    }
    if matches!(
        next,
        "of" | "ko"
            | "को"
            | "tak"
            | "se"
            | "तक"
            | "से"
            | "till"
            | "until"
            | "by"
            | "before"
            | "tarikh"
            | "tareekh"
            | "तारीख"
            | "date"
            | "tithi"
            | "week"
            | "hafte"
            | "hafta"
            | "day"
            | "din"
            | "दिन"
            | "month"
            | "mahine"
            | "महीने"
    ) || is_weekday_or_month(raw_next)
        || is_weekday_or_month(raw_prev)
    {
        return true;
    }
    // "the first aid kit", "on the first floor": the noun makes the ordinal content.
    if matches!(
        next,
        "aid"
            | "floor"
            | "class"
            | "draft"
            | "round"
            | "edition"
            | "place"
            | "prize"
            | "gear"
            | "step"
            | "chapter"
            | "page"
            | "half"
            | "term"
            | "lesson"
            | "semester"
            | "person"
            | "time"
            | "baar"
            | "बार"
    ) {
        return false;
    }
    // A trailing ordinal with nothing after it ("pay rent fifth") is a day of the month.
    if next.is_empty() {
        return true;
    }
    matches!(
        prev,
        "the"
            | "on"
            | "of"
            | "every"
            | "har"
            | "हर"
            | "is"
            | "इस"
            | "by"
            | "till"
            | "until"
            | "before"
            | "after"
            | "from"
    ) || (matches!(prev, "ki" | "ke" | "की" | "के")
        && matches!(
            live_prev2,
            "mahine" | "mahina" | "महीने" | "महीना" | "month" | "hafte" | "हफ्ते"
        ))
}

fn strip_possessive(w: &str) -> &str {
    for suffix in ["'s", "\u{2019}s", "'", "\u{2019}"] {
        if let Some(stem) = w.strip_suffix(suffix)
            && !stem.is_empty()
        {
            return stem;
        }
    }
    w
}

fn is_time_word(w: &str) -> bool {
    matches!(
        w,
        "am" | "pm"
            | "baje"
            | "बजे"
            | "subah"
            | "सुबह"
            | "shaam"
            | "sham"
            | "शाम"
            | "raat"
            | "रात"
            | "dopahar"
            | "दोपहर"
            | "morning"
            | "evening"
            | "night"
            | "tonight"
            | "noon"
            | "midnight"
            | "afternoon"
    )
}

fn is_ordinal_word(w: &str) -> bool {
    matches!(
        w,
        "first"
            | "second"
            | "third"
            | "fourth"
            | "fifth"
            | "sixth"
            | "seventh"
            | "eighth"
            | "ninth"
            | "tenth"
            | "eleventh"
            | "twelfth"
            | "thirteenth"
            | "fourteenth"
            | "fifteenth"
            | "sixteenth"
            | "seventeenth"
            | "eighteenth"
            | "nineteenth"
            | "twentieth"
            | "thirtieth"
    ) || w.strip_prefix("twenty-").is_some_and(is_ordinal_word)
        || w == "thirty-first"
}

fn is_temporal_date_word(
    text: &str,
    tokens: &[Token],
    i: usize,
    w: &str,
    prev: &str,
    next: &str,
    ctx: &LeftoverCtx,
) -> bool {
    // "sat"/"sun"/"wed" are also ordinary words: only temporal next to another anchor.
    if matches!(w, "sat" | "sun" | "wed") {
        return follows_connector_or_weekday(text, tokens, i)
            || parse_weekday(next).is_some()
            || parse_month_name(next).is_some()
            || matches!(prev, "on" | "is" | "इस" | "every" | "har" | "हर");
    }
    // "mon-fri", "har-roz": any part of a joined token may carry the date.
    if w.contains(['-', '/'])
        && w.split(['-', '/'])
            .any(|p| !p.is_empty() && is_vocab_date_word(p))
    {
        return true;
    }
    // "weekly update" is content once a recurrence was parsed and a noun follows; without
    // a parsed recurrence "weekly report at 5pm" may mean the reminder itself repeats.
    if is_frequency_adjective(w) {
        let noun_follows = !next.is_empty() && !is_schedule_connector(next);
        let content = noun_follows
            && ctx.recurrence.is_some_and(|r| {
                // "daily medicine" inside a weekly rule conflicts with it; "weekly update"
                // inside a daily rule, or a known compound noun, is just the task's name.
                frequency_period_days(w) >= recurrence_period_days(r)
                    || is_frequency_compound_noun(w, next)
            });
        return !content;
    }
    // "twenty fifth": the tens word of a space-separated compound ordinal.
    if is_spelled_tens(w) && (is_ordinal_word(next) || is_hindi_ordinal_high(next)) {
        return true;
    }
    // "first aid kit" is content; "the first", "first of", "pehli ko" are dates. Ordinals
    // above tenth ("twenty-fifth", "pandrahvi") are always date-like.
    if is_ordinal_word(w) || is_hindi_ordinal_low(w) || is_hindi_ordinal_high(w) {
        let low = matches!(
            w,
            "first"
                | "second"
                | "third"
                | "fourth"
                | "fifth"
                | "sixth"
                | "seventh"
                | "eighth"
                | "ninth"
                | "tenth"
        ) || is_hindi_ordinal_low(w);
        return !low || ordinal_has_date_context(tokens, i, prev, next);
    }
    if is_vocab_date_word(w) {
        return true;
    }
    // Spelled numbers are dates only next to a date connector or unit: "paanch ko",
    // "on five", "the twenty five", "do din". Connectors that introduce a number only
    // count before it, so "do the needful" stays a title.
    if parse_number_or_word(w).is_some() {
        let before = |t: &str| matches!(t, "ko" | "को" | "on" | "the" | "after" | "in");
        let after = |t: &str| {
            matches!(
                t,
                "ko" | "को" | "tarikh" | "tareekh" | "तारीख" | "din" | "दिन" | "day" | "days"
            )
        };
        if before(prev) || after(next) {
            return true;
        }
    }
    // "from"/"se" only next to a temporal word ("2 days from now", "aaj se").
    if matches!(w, "from" | "se" | "से") {
        return is_relative_day_word(next)
            || matches!(next, "now" | "अब")
            || is_relative_day_word(prev)
            || is_day_or_longer_unit(prev)
            || parse_weekday(next).is_some();
    }
    // "new year", "saal bhar": a year word is temporal only next to a modifier.
    if matches!(w, "year" | "years" | "saal" | "sal" | "साल") {
        let modifier = |t: &str| {
            matches!(
                t,
                "next"
                    | "last"
                    | "this"
                    | "every"
                    | "in"
                    | "after"
                    | "a"
                    | "an"
                    | "agle"
                    | "agla"
                    | "pichle"
                    | "pichla"
                    | "har"
                    | "is"
                    | "ek"
                    | "अगले"
                    | "अगला"
                    | "पिछले"
                    | "हर"
                    | "इस"
                    | "एक"
            )
        };
        return modifier(prev)
            || modifier(next)
            || matches!(next, "baad" | "later" | "ago" | "बाद");
    }
    false
}

/// Context-free temporal vocabulary: a leftover token in this set can change the day.
fn is_vocab_date_word(w: &str) -> bool {
    is_frequency_adjective(w)
        || parse_weekday(w).is_some()
        || parse_month_name(w).is_some()
        || is_relative_day_word(w)
        || matches!(
            w,
            "fortnight"
                | "fortnights"
                | "pakhwada"
                | "पखवाडा"
                | "each"
                | "pratyek"
                | "प्रत्येक"
                | "day"
                | "days"
                | "din"
                | "दिन"
                | "after"
                | "hence"
                | "couple"
                | "following"
                | "weekday"
                | "weekdays"
                | "weekend"
                | "weekends"
                | "roz"
                | "roj"
                | "रोज"
                | "प्रतिदिन"
                | "pratidin"
                | "every"
                | "har"
                | "हर"
                | "alternate"
                | "doosre"
                | "dusre"
                | "दूसरे"
                | "baad"
                | "bad"
                | "बाद"
                | "later"
                | "ago"
                | "now"
                | "पहले"
                | "agle"
                | "agla"
                | "अगले"
                | "अगला"
                | "pichle"
                | "pichla"
                | "पिछले"
                | "next"
                | "last"
                | "week"
                | "weeks"
                | "hafte"
                | "hafta"
                | "haftey"
                | "हफ्ते"
                | "हफ्ता"
                | "सप्ताह"
                | "month"
                | "months"
                | "mahine"
                | "mahina"
                | "महीने"
                | "महीना"
                | "tarikh"
                | "tareekh"
                | "तारीख"
                | "tithi"
        )
}

fn leftover_anchor_clarification(kind: LeftoverKind) -> ScheduleParseOutcome {
    match kind {
        LeftoverKind::Date => clarify(
            ClarificationReason::AmbiguousDate,
            "I found a day, date, or offset I could not combine with the rest of the schedule. Which single day or date should I set this reminder for? (for example, 'on 25 December 2026' or 'kal')",
        ),
        LeftoverKind::Time => clarify(
            ClarificationReason::AmbiguousTime,
            "I found a second time or time of day I could not combine with the rest of the schedule. What single time should I set this reminder for? (for example, '9:00 AM')",
        ),
    }
}

fn clarify(reason: ClarificationReason, question: &str) -> ScheduleParseOutcome {
    ScheduleParseOutcome::Clarify {
        question: question.into(),
        reason,
    }
}

fn format_interpretation(trigger: &Trigger, timezone: &str, zone: &TimeZone) -> Result<String> {
    Ok(match trigger {
        Trigger::Once { at } => format!(
            "One reminder at {} ({timezone}). Android may deliver late while idle.",
            Timestamp::from_second(*at)
                .map_err(|_| CoreError::Limit)?
                .to_zoned_datetime(zone.clone())
        ),
        Trigger::Daily { hour, minute } => format!(
            "Daily at {hour:02}:{minute:02} in {timezone}. In a DST fold use the first instant; skip a nonexistent wall time. Android timing is approximate."
        ),
        Trigger::Weekly {
            weekday,
            hour,
            minute,
            end_at,
            remaining_runs,
        } => {
            let suffix = format_bounds_suffix(*end_at, *remaining_runs, zone)?;
            format!(
                "Weekly on {} at {hour:02}:{minute:02} in {timezone}{suffix}. Android timing is approximate.",
                weekday_name(*weekday)
            )
        }
        Trigger::MonthlyOnDay {
            day,
            hour,
            minute,
            end_at,
            remaining_runs,
        } => {
            let suffix = format_bounds_suffix(*end_at, *remaining_runs, zone)?;
            format!(
                "Monthly on day {day} (clamped to month end) at {hour:02}:{minute:02} in {timezone}{suffix}. Android timing is approximate."
            )
        }
        Trigger::EveryNDays {
            interval_days,
            hour,
            minute,
            end_at,
            remaining_runs,
            ..
        } => {
            let suffix = format_bounds_suffix(*end_at, *remaining_runs, zone)?;
            format!(
                "Every {interval_days} day(s) at {hour:02}:{minute:02} in {timezone}{suffix}. Android timing is approximate."
            )
        }
    })
}

fn format_bounds_suffix(
    end_at: Option<i64>,
    remaining_runs: Option<u32>,
    zone: &TimeZone,
) -> Result<String> {
    let mut parts = Vec::new();
    if let Some(count) = remaining_runs {
        parts.push(format!("for {count} time(s)"));
    }
    if let Some(end) = end_at {
        let end_date = Timestamp::from_second(end)
            .map_err(|_| CoreError::Limit)?
            .to_zoned_datetime(zone.clone())
            .date();
        parts.push(format!("until {end_date}"));
    }
    if parts.is_empty() {
        Ok(String::new())
    } else {
        Ok(format!(" ({})", parts.join(", ")))
    }
}

fn weekday_name(weekday: u8) -> &'static str {
    match weekday {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        7 => "Sunday",
        _ => "Unknown",
    }
}

fn has_unsupported_research_intent(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let has_reminder_framing = ["remind", "reminder", "yaad", "रिमाइंडर", "याद"]
        .iter()
        .any(|w| lower.contains(w) || text.contains(w));
    if has_reminder_framing {
        return false;
    }
    [
        "research the news",
        "search the web",
        "browse ",
        "summarize the news",
    ]
    .iter()
    .any(|prefix| lower.contains(prefix))
}

fn normalize_token_str(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            // Devanagari digits ०..९
            '\u{0966}'..='\u{096F}' => {
                let digit = (ch as u32 - '\u{0966}' as u32) as u8;
                out.push((b'0' + digit) as char);
            }
            // Strip Devanagari nukta (e.g. रोज़ -> रोज, साढ़े -> साढे)
            '\u{093C}' => {}
            // Precomposed nukta letters (some keyboards emit these instead of base + nukta)
            '\u{0958}' => out.push('\u{0915}'),
            '\u{0959}' => out.push('\u{0916}'),
            '\u{095A}' => out.push('\u{0917}'),
            '\u{095B}' => out.push('\u{091C}'),
            '\u{095C}' => out.push('\u{0921}'),
            '\u{095D}' => out.push('\u{0922}'),
            '\u{095E}' => out.push('\u{092B}'),
            '\u{095F}' => out.push('\u{092F}'),
            _ => out.push(ch.to_ascii_lowercase()),
        }
    }
    match out.as_str() {
        "a.m." | "a.m" => "am".into(),
        "p.m." | "p.m" => "pm".into(),
        _ => out,
    }
}

fn is_trim_punct(ch: char) -> bool {
    matches!(
        ch,
        ',' | '.' | '!' | '?' | ';' | '"' | '\'' | '(' | ')' | '[' | ']' | '।' | '॥' | '-'
    )
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && text[i..].chars().next().is_some_and(char::is_whitespace) {
            i += text[i..].chars().next().unwrap().len_utf8();
        }
        if i >= bytes.len() {
            break;
        }
        let word_start = i;
        while i < bytes.len() && !text[i..].chars().next().is_some_and(char::is_whitespace) {
            i += text[i..].chars().next().unwrap().len_utf8();
        }
        let word_end = i;
        let slice = &text[word_start..word_end];
        let trimmed_start = slice
            .char_indices()
            .find(|&(_, c)| !is_trim_punct(c))
            .map(|(idx, _)| idx);
        let Some(rel_start) = trimmed_start else {
            continue;
        };
        let rel_end = slice
            .char_indices()
            .rev()
            .find(|&(_, c)| !is_trim_punct(c))
            .map(|(idx, c)| idx + c.len_utf8())
            .unwrap_or(slice.len());
        let core_slice = &slice[rel_start..rel_end];
        // "Monday/Wednesday" is a weekday list, not one word: split it so each weekday is seen.
        if core_slice.contains('/') {
            let parts: Vec<&str> = core_slice.split('/').collect();
            if parts.len() > 1
                && parts
                    .iter()
                    .all(|p| parse_weekday(&normalize_token_str(p)).is_some())
            {
                let mut offset = word_start + rel_start;
                for part in parts {
                    tokens.push(Token {
                        start: offset,
                        end: offset + part.len(),
                        norm: normalize_token_str(part),
                        consumed: false,
                    });
                    offset += part.len() + 1;
                }
                continue;
            }
        }
        let norm = normalize_token_str(core_slice);
        if !norm.is_empty() {
            tokens.push(Token {
                start: word_start + rel_start,
                end: word_start + rel_end,
                norm,
                consumed: false,
            });
        }
    }
    tokens
}

fn mark_consumed(tokens: &mut [Token], from: usize, to: usize) {
    for tok in tokens[from..to].iter_mut() {
        tok.consumed = true;
    }
}

fn strip_intent_wrappers(tokens: &mut [Token]) {
    let len = tokens.len();
    if len == 0 {
        return;
    }
    let prefixes: &[&[&str]] = &[
        &["please", "remind", "me"],
        &["pls", "remind", "me"],
        &["kindly", "remind", "me"],
        &["do", "remind", "me"],
        &["mujhe", "yaad", "dila", "dena"],
        &["mujhe", "yaad", "dilana"],
        &["मुझे", "याद", "दिला", "देना"],
        &["मुझे", "याद", "दिलाना"],
        &["set", "a", "reminder"],
        &["remind", "me"],
        &["set", "reminder"],
        &["yaad", "dila", "dena"],
        &["yaad", "dilana"],
        &["याद", "दिला", "देना"],
        &["याद", "दिलाना"],
        &["रिमाइंडर", "सेट", "करो"],
        &["रिमाइंडर", "लगाना"],
        &["रिमाइंडर", "लगाओ"],
        &["mujhe"],
        &["मुझे"],
        &["please"],
        &["pls"],
        &["kindly"],
    ];
    // Wrappers may stack ("please set a reminder ...", "kindly remind me ...").
    let mut start = 0;
    while start < tokens.len() {
        let matched = prefixes.iter().find(|pat| {
            tokens.len() >= start + pat.len()
                && tokens[start..start + pat.len()]
                    .iter()
                    .zip(pat.iter())
                    .all(|(t, p)| t.norm == *p)
        });
        let Some(pat) = matched else { break };
        mark_consumed(tokens, start, start + pat.len());
        start += pat.len();
    }

    let suffixes: &[&[&str]] = &[
        &["yaad", "dila", "dena"],
        &["yaad", "karwa", "dena"],
        &["remind", "kar", "dena"],
        &["reminder", "set", "karo"],
        &["याद", "दिला", "देना"],
        &["याद", "करवा", "देना"],
        &["yaad", "dilana"],
        &["yaad", "karwana"],
        &["remind", "karna"],
        &["reminder", "lagana"],
        &["ka", "reminder"],
        &["याद", "दिलाना"],
        &["याद", "करवाना"],
        &["का", "रिमाइंडर"],
        &["रिमाइंडर", "लगाना"],
        &["रिमाइंडर", "लगाओ"],
    ];
    for pat in suffixes {
        if tokens.len() >= pat.len() {
            let start = tokens.len() - pat.len();
            if tokens[start..]
                .iter()
                .zip(pat.iter())
                .all(|(t, p)| !t.consumed && t.norm == *p)
            {
                mark_consumed(tokens, start, tokens.len());
                break;
            }
        }
    }
}

fn parse_number_or_word(norm: &str) -> Option<u32> {
    if let Ok(n) = norm.parse::<u32>() {
        return Some(n);
    }
    if let Some(stem) = norm
        .strip_suffix("st")
        .or_else(|| norm.strip_suffix("nd"))
        .or_else(|| norm.strip_suffix("rd"))
        .or_else(|| norm.strip_suffix("th"))
        && let Ok(n) = stem.parse::<u32>()
    {
        return Some(n);
    }
    match norm {
        "ek" | "एक" | "one" | "first" => Some(1),
        "do" | "दो" | "two" | "second" => Some(2),
        "teen" | "तीन" | "three" | "third" => Some(3),
        "chaar" | "char" | "चार" | "four" | "fourth" => Some(4),
        "paanch" | "panch" | "पांच" | "पाँच" | "five" | "fifth" => Some(5),
        "chhe" | "chhah" | "che" | "छह" | "छे" | "छः" | "six" | "sixth" => Some(6),
        "saat" | "sat" | "सात" | "seven" | "seventh" => Some(7),
        "aath" | "ath" | "आठ" | "eight" | "eighth" => Some(8),
        "nau" | "नौ" | "nine" | "ninth" => Some(9),
        "das" | "दस" | "ten" | "tenth" => Some(10),
        "gyarah" | "gyara" | "ग्यारह" | "eleven" | "eleventh" => Some(11),
        "barah" | "bara" | "बारह" | "twelve" | "twelfth" => Some(12),
        "terah" | "तेरह" | "thirteen" | "thirteenth" => Some(13),
        "chaudah" | "चौदह" | "fourteen" | "fourteenth" => Some(14),
        "pandrah" | "पंद्रह" | "पन्द्रह" | "fifteen" | "fifteenth" => {
            Some(15)
        }
        "solah" | "सोलह" | "sixteen" | "sixteenth" => Some(16),
        "satrah" | "सत्रह" | "seventeen" | "seventeenth" => Some(17),
        "atharah" | "अठारह" | "eighteen" | "eighteenth" => Some(18),
        "unnis" | "उन्नीस" | "nineteen" | "nineteenth" => Some(19),
        "bees" | "बीस" | "twenty" | "twentieth" => Some(20),
        "ikkis" | "इक्कीस" | "twenty-first" => Some(21),
        "bais" | "बाईस" | "twenty-second" => Some(22),
        "teis" | "तेईस" | "twenty-third" => Some(23),
        "chaubis" | "चौबीस" | "twenty-fourth" => Some(24),
        "pachchis" | "पच्चीस" | "twenty-fifth" => Some(25),
        "chhabbis" | "छब्बीस" | "twenty-sixth" => Some(26),
        "sattais" | "सत्ताईस" | "twenty-seventh" => Some(27),
        "atthais" | "अट्ठाईस" | "twenty-eighth" => Some(28),
        "untis" | "उनतीस" | "twenty-ninth" => Some(29),
        "tees" | "तीस" | "thirty" | "thirtieth" => Some(30),
        "ikattis" | "इकतीस" | "thirty-first" => Some(31),
        _ => None,
    }
}

fn parse_weekday(norm: &str) -> Option<u8> {
    match norm {
        "monday" | "mondays" | "mon" | "somvaar" | "somvar" | "somwar" | "सोमवार" => {
            Some(1)
        }
        "tuesday"
        | "tuesdays"
        | "tue"
        | "tues"
        | "mangalvaar"
        | "mangalvar"
        | "mangalwar"
        | "मंगलवार" => Some(2),
        "wednesday" | "wednesdays" | "wed" | "budhvaar" | "budhvar" | "budhwar" | "बुधवार" => {
            Some(3)
        }
        "thursday"
        | "thursdays"
        | "thu"
        | "thur"
        | "thurs"
        | "guruvaar"
        | "guruvar"
        | "guruwar"
        | "brihaspativaar"
        | "brihaspatiwar"
        | "veervar"
        | "वीरवार"
        | "गुरुवार"
        | "बृहस्पतिवार" => Some(4),
        "friday" | "fridays" | "fri" | "shukravaar" | "shukravar" | "shukrawar" | "शुक्रवार" => {
            Some(5)
        }
        "saturday" | "saturdays" | "sat" | "shanivaar" | "shanivar" | "shaniwar" | "शनिवार" => {
            Some(6)
        }
        "sunday" | "sundays" | "sun" | "ravivaar" | "ravivar" | "raviwar" | "itvaar" | "itwar"
        | "रविवार" | "इतवार" => Some(7),
        _ => None,
    }
}

fn parse_day_part(norm: &str) -> Option<DayPart> {
    match norm {
        "subah" | "sabere" | "savere" | "morning" | "सुबह" | "सवेरे" => {
            Some(DayPart::Morning)
        }
        "dopahar" | "dopaher" | "afternoon" | "दोपहर" => Some(DayPart::Afternoon),
        "shaam" | "sham" | "evening" | "शाम" | "सांझ" => Some(DayPart::Evening),
        "raat" | "rat" | "night" | "रात" => Some(DayPart::Night),
        _ => None,
    }
}

/// True when token `i` follows "har"/"every"/"हर", looking past filler such as "ek" ("har ek dedh ghante").
fn preceded_by_har(tokens: &[Token], i: usize) -> bool {
    let mut j = i;
    while j > 0 && !tokens[j - 1].consumed && matches!(tokens[j - 1].norm.as_str(), "ek" | "एक")
    {
        j -= 1;
    }
    j > 0
        && !tokens[j - 1].consumed
        && matches!(tokens[j - 1].norm.as_str(), "har" | "every" | "हर")
}

/// Returns the offset in seconds plus, when the unit was days, the whole-day count.
fn extract_relative_offset(tokens: &mut [Token]) -> Result<Option<(i64, Option<i64>)>> {
    let n = tokens.len();
    for i in 0..n {
        if tokens[i].consumed {
            continue;
        }
        // English: "in <N> minutes/hours/days"
        if tokens[i].norm == "in" && i + 2 < n && !tokens[i + 1].consumed && !tokens[i + 2].consumed
        {
            if let Some(amount) = parse_number_or_word(&tokens[i + 1].norm)
                && let Some(factor) = offset_unit_factor(&tokens[i + 2].norm)
            {
                let secs = validate_offset(i64::from(amount), factor)?;
                mark_consumed(tokens, i, i + 3);
                return Ok(Some((secs, (factor == 86400).then_some(i64::from(amount)))));
            }
            if tokens[i + 1].norm == "half"
                && (tokens[i + 2].norm == "hour" || tokens[i + 2].norm == "an")
            {
                if tokens[i + 2].norm == "an" && i + 3 < n && tokens[i + 3].norm == "hour" {
                    mark_consumed(tokens, i, i + 4);
                    return Ok(Some((1800, None)));
                }
                if tokens[i + 2].norm == "hour" {
                    mark_consumed(tokens, i, i + 3);
                    return Ok(Some((1800, None)));
                }
            }
        }
        // Hinglish/Hindi half-hour: "aadha ghanta mein/baad", "आधा घंटे में/बाद"
        if i + 2 < n
            && !tokens[i + 1].consumed
            && !tokens[i + 2].consumed
            && matches!(tokens[i].norm.as_str(), "aadha" | "adha" | "आधा")
            && matches!(
                tokens[i + 1].norm.as_str(),
                "ghanta" | "ghante" | "घंटा" | "घंटे"
            )
            && matches!(
                tokens[i + 2].norm.as_str(),
                "mein" | "me" | "baad" | "bad" | "में" | "बाद"
            )
        {
            mark_consumed(tokens, i, i + 3);
            return Ok(Some((1800, None)));
        }
        // Hinglish/Hindi one-and-a-half / two-and-a-half hours: "dedh ghante mein", "ढाई घंटे बाद"
        // (unless preceded by "har"/"every"/"हर", which is recurrence and falls through)
        let preceded_by_har = preceded_by_har(tokens, i);
        if !preceded_by_har
            && i + 2 < n
            && !tokens[i + 1].consumed
            && !tokens[i + 2].consumed
            && matches!(
                tokens[i + 1].norm.as_str(),
                "ghanta" | "ghante" | "घंटा" | "घंटे"
            )
            && matches!(
                tokens[i + 2].norm.as_str(),
                "mein" | "me" | "baad" | "bad" | "में" | "बाद"
            )
            && let Some(secs) = match tokens[i].norm.as_str() {
                "dedh" | "डेढ" => Some(5400),
                "dhai" | "ढाई" => Some(9000),
                _ => None,
            }
        {
            mark_consumed(tokens, i, i + 3);
            return Ok(Some((secs, None)));
        }
        // Hinglish/Hindi: "<N> <unit> mein/baad" (unless preceded by "har"/"every"/"हर", which is recurrence)
        if !preceded_by_har
            && i + 2 < n
            && !tokens[i + 1].consumed
            && !tokens[i + 2].consumed
            && let Some(amount) = parse_number_or_word(&tokens[i].norm)
            && let Some(factor) = offset_unit_factor(&tokens[i + 1].norm)
            && matches!(
                tokens[i + 2].norm.as_str(),
                "mein" | "me" | "baad" | "bad" | "में" | "बाद"
            )
        {
            let secs = validate_offset(i64::from(amount), factor)?;
            mark_consumed(tokens, i, i + 3);
            return Ok(Some((secs, (factor == 86400).then_some(i64::from(amount)))));
        }
    }
    Ok(None)
}

fn offset_unit_factor(norm: &str) -> Option<i64> {
    match norm {
        "minute" | "minutes" | "min" | "mins" | "मिनट" => Some(60),
        "hour" | "hours" | "hr" | "hrs" | "ghanta" | "ghante" | "घंटा" | "घंटे" => {
            Some(3600)
        }
        "day" | "days" | "din" | "दिन" => Some(86400),
        _ => None,
    }
}

fn validate_offset(amount: i64, factor: i64) -> Result<i64> {
    if !(1..=525600).contains(&amount) {
        return Err(CoreError::Invalid(
            "Reminder amount is outside the supported range".into(),
        ));
    }
    let offset = amount.checked_mul(factor).ok_or(CoreError::Limit)?;
    if offset > 366 * 86400 {
        return Err(CoreError::Invalid(
            "Choose a reminder within one year".into(),
        ));
    }
    Ok(offset)
}

fn extract_end_condition(
    tokens: &mut [Token],
    zone: &TimeZone,
) -> Result<(Option<i64>, Option<u32>)> {
    let mut end_at: Option<i64> = None;
    let mut remaining_runs: Option<u32> = None;
    let n = tokens.len();
    let mut i = 0;
    while i < n {
        if tokens[i].consumed {
            i += 1;
            continue;
        }
        // Count: "for <N> times" / "<N> baar" / "<N> बार" / "<N> times"
        if tokens[i].norm == "for"
            && i + 2 < n
            && !tokens[i + 1].consumed
            && !tokens[i + 2].consumed
            && matches!(
                tokens[i + 2].norm.as_str(),
                "time" | "times" | "baar" | "bar" | "बार"
            )
            && let Some(count) = parse_number_or_word(&tokens[i + 1].norm)
        {
            if count == 0 || count > 1000 {
                return Err(CoreError::Invalid(
                    "Occurrence count must be between 1 and 1000".into(),
                ));
            }
            remaining_runs = Some(count);
            mark_consumed(tokens, i, i + 3);
            i += 3;
            continue;
        }
        if i + 1 < n
            && !tokens[i + 1].consumed
            && matches!(
                tokens[i + 1].norm.as_str(),
                "baar" | "bar" | "बार" | "times"
            )
            && let Some(count) = parse_number_or_word(&tokens[i].norm)
        {
            if count == 0 || count > 1000 {
                return Err(CoreError::Invalid(
                    "Occurrence count must be between 1 and 1000".into(),
                ));
            }
            remaining_runs = Some(count);
            mark_consumed(tokens, i, i + 2);
            i += 2;
            continue;
        }
        // End date prefix: "till|until|upto <DATE>"
        if matches!(tokens[i].norm.as_str(), "till" | "until" | "upto")
            && i + 1 < n
            && let Some((date, end_idx)) = parse_date_at(tokens, i + 1)?
        {
            end_at = Some(end_of_day_ts(date, zone)?);
            mark_consumed(tokens, i, end_idx);
            i = end_idx;
            continue;
        }
        // End date suffix: "<DATE> tak|तक"
        if let Some((date, end_idx)) = parse_date_at(tokens, i)?
            && end_idx < n
            && !tokens[end_idx].consumed
            && matches!(tokens[end_idx].norm.as_str(), "tak" | "तक")
        {
            end_at = Some(end_of_day_ts(date, zone)?);
            mark_consumed(tokens, i, end_idx + 1);
            i = end_idx + 1;
            continue;
        }
        i += 1;
    }
    Ok((end_at, remaining_runs))
}

fn end_of_day_ts(date: Date, zone: &TimeZone) -> Result<i64> {
    let wall = date.to_datetime(Time::new(23, 59, 59, 0).map_err(|_| CoreError::Limit)?);
    Ok(zone
        .to_ambiguous_zoned_datetime(wall)
        .later()
        .map_err(|_| CoreError::Limit)?
        .timestamp()
        .as_second())
}

fn parse_date_at(tokens: &[Token], start: usize) -> Result<Option<(Date, usize)>> {
    if start >= tokens.len() || tokens[start].consumed {
        return Ok(None);
    }
    let s = &tokens[start].norm;
    // YYYY-MM-DD
    if let Some(d) = parse_iso_date(s)? {
        return Ok(Some((d, start + 1)));
    }
    // DD/MM/YYYY or DD-MM-YYYY
    if let Some(d) = parse_dmy_slash_or_dash(s)? {
        return Ok(Some((d, start + 1)));
    }
    // DD <Month> YYYY
    if start + 2 < tokens.len()
        && !tokens[start + 1].consumed
        && !tokens[start + 2].consumed
        && let Some(day) = parse_number_or_word(s)
        && let Some(month) = parse_month_name(&tokens[start + 1].norm)
        && let Ok(year) = tokens[start + 2].norm.parse::<i16>()
        && (1970..=2100).contains(&year)
    {
        let date = Date::new(year, month, day as i8)
            .map_err(|_| CoreError::Invalid("Invalid calendar date".into()))?;
        return Ok(Some((date, start + 3)));
    }
    // <Month> DD YYYY
    if start + 2 < tokens.len()
        && !tokens[start + 1].consumed
        && !tokens[start + 2].consumed
        && let Some(month) = parse_month_name(s)
        && let Some(day) = parse_number_or_word(&tokens[start + 1].norm)
        && let Ok(year) = tokens[start + 2].norm.parse::<i16>()
        && (1970..=2100).contains(&year)
    {
        let date = Date::new(year, month, day as i8)
            .map_err(|_| CoreError::Invalid("Invalid calendar date".into()))?;
        return Ok(Some((date, start + 3)));
    }
    Ok(None)
}

fn parse_iso_date(s: &str) -> Result<Option<Date>> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 {
        return Ok(None);
    }
    let Ok(year) = parts[0].parse::<i16>() else {
        return Ok(None);
    };
    let Ok(month) = parts[1].parse::<i8>() else {
        return Err(CoreError::Invalid("Invalid date month".into()));
    };
    let Ok(day) = parts[2].parse::<i8>() else {
        return Err(CoreError::Invalid("Invalid date day".into()));
    };
    let date = Date::new(year, month, day)
        .map_err(|_| CoreError::Invalid("Invalid calendar date".into()))?;
    Ok(Some(date))
}

fn parse_dmy_slash_or_dash(s: &str) -> Result<Option<Date>> {
    let sep = if s.contains('/') {
        '/'
    } else if s.contains('-') {
        '-'
    } else {
        return Ok(None);
    };
    let parts: Vec<&str> = s.split(sep).collect();
    if parts.len() != 3 || parts[2].len() != 4 {
        return Ok(None);
    }
    let Ok(day) = parts[0].parse::<i8>() else {
        return Ok(None);
    };
    let Ok(month) = parts[1].parse::<i8>() else {
        return Err(CoreError::Invalid("Invalid date month".into()));
    };
    let Ok(year) = parts[2].parse::<i16>() else {
        return Err(CoreError::Invalid("Invalid date year".into()));
    };
    let date = Date::new(year, month, day)
        .map_err(|_| CoreError::Invalid("Invalid calendar date".into()))?;
    Ok(Some(date))
}

fn parse_month_name(norm: &str) -> Option<i8> {
    match norm {
        "jan" | "january" | "जनवरी" => Some(1),
        "feb" | "february" | "फरवरी" => Some(2),
        "mar" | "march" | "मार्च" => Some(3),
        "apr" | "april" | "अप्रैल" => Some(4),
        "may" | "मई" => Some(5),
        "jun" | "june" | "जून" => Some(6),
        "jul" | "july" | "जुलाई" => Some(7),
        "aug" | "august" | "अगस्त" => Some(8),
        "sep" | "sept" | "september" | "सितंबर" | "सितम्बर" => Some(9),
        "oct" | "october" | "अक्टूबर" => Some(10),
        "nov" | "november" | "नवंबर" | "नवम्बर" => Some(11),
        "dec" | "december" | "दिसंबर" | "दिसम्बर" => Some(12),
        _ => None,
    }
}

enum RecurrenceParse {
    None,
    Found(RecurrenceKind),
    MissingMonthlyDay,
}

fn extract_recurrence(tokens: &mut [Token]) -> Result<RecurrenceParse> {
    let n = tokens.len();
    let mut missing_monthly = false;
    for i in 0..n {
        if tokens[i].consumed {
            continue;
        }
        let w = tokens[i].norm.as_str();

        // Single-word daily
        if matches!(
            w,
            "daily"
                | "everyday"
                | "rozana"
                | "rojana"
                | "rozaana"
                | "rojaana"
                | "roz"
                | "roj"
                | "रोज"
                | "रोजाना"
                | "प्रतिदिन"
                | "pratidin"
        ) {
            mark_consumed(tokens, i, i + 1);
            return Ok(RecurrenceParse::Found(RecurrenceKind::Daily));
        }

        // Plural English weekday ("mondays", "sundays")
        if w.ends_with("days")
            && let Some(wd) = parse_weekday(w)
        {
            mark_consumed(tokens, i, i + 1);
            return Ok(RecurrenceParse::Found(RecurrenceKind::Weekly {
                weekday: wd,
            }));
        }

        // Monthly starting with "monthly"
        if w == "monthly" {
            if let Some((day, end_idx)) = parse_monthly_tail(tokens, i + 1)? {
                mark_consumed(tokens, i, end_idx);
                return Ok(RecurrenceParse::Found(RecurrenceKind::MonthlyOnDay { day }));
            }
            // "monthly report every Monday ...": keep scanning, a later recurrence wins.
            missing_monthly = true;
            continue;
        }

        // Phrases starting with "har" / "every" / "हर"
        if matches!(w, "har" | "every" | "हर") && i + 1 < n && !tokens[i + 1].consumed {
            let next = tokens[i + 1].norm.as_str();
            // Daily: "har roz", "har din", "every day", "हर रोज", "हर दिन"
            if matches!(next, "roz" | "roj" | "day" | "din" | "रोज" | "दिन") {
                mark_consumed(tokens, i, i + 2);
                return Ok(RecurrenceParse::Found(RecurrenceKind::Daily));
            }
            // Weekly: "har somvaar", "every Monday", "हर सोमवार"
            if let Some(wd) = parse_weekday(next) {
                mark_consumed(tokens, i, i + 2);
                return Ok(RecurrenceParse::Found(RecurrenceKind::Weekly {
                    weekday: wd,
                }));
            }
            // Monthly: "har mahine [ki] N [tarikh]", "every month [on] [the] Nth", "हर महीने [की] N [तारीख]"
            if matches!(next, "mahine" | "mahina" | "month" | "महीने" | "माह") {
                let Some((day, end_idx)) = parse_monthly_tail(tokens, i + 2)? else {
                    return Ok(RecurrenceParse::MissingMonthlyDay);
                };
                mark_consumed(tokens, i, end_idx);
                return Ok(RecurrenceParse::Found(RecurrenceKind::MonthlyOnDay { day }));
            }
            // Alternate day: "har doosre din" / "every alternate day"
            if matches!(next, "doosre" | "dusre" | "alternate" | "other" | "दूसरे")
                && i + 2 < n
                && !tokens[i + 2].consumed
                && matches!(tokens[i + 2].norm.as_str(), "din" | "day" | "दिन")
            {
                mark_consumed(tokens, i, i + 3);
                return Ok(RecurrenceParse::Found(RecurrenceKind::EveryNDays {
                    interval_days: 2,
                }));
            }
            // Every N days: "har N din", "every N days", "हर N दिन"
            if let Some(interval) = parse_number_or_word(next)
                && i + 2 < n
                && !tokens[i + 2].consumed
                && matches!(
                    tokens[i + 2].norm.as_str(),
                    "din" | "dino" | "day" | "days" | "दिन" | "दिनों"
                )
            {
                if !(1..=366).contains(&interval) {
                    return Err(CoreError::Invalid(
                        "Every-N-days interval must be between 1 and 366".into(),
                    ));
                }
                let mut end = i + 3;
                if end < n
                    && !tokens[end].consumed
                    && matches!(
                        tokens[end].norm.as_str(),
                        "mein" | "me" | "par" | "pe" | "में" | "पर"
                    )
                {
                    end += 1;
                }
                mark_consumed(tokens, i, end);
                return Ok(RecurrenceParse::Found(RecurrenceKind::EveryNDays {
                    interval_days: interval,
                }));
            }
        }
    }
    Ok(if missing_monthly {
        RecurrenceParse::MissingMonthlyDay
    } else {
        RecurrenceParse::None
    })
}

fn parse_monthly_tail(tokens: &[Token], start: usize) -> Result<Option<(u8, usize)>> {
    let mut idx = start;
    while idx < tokens.len()
        && !tokens[idx].consumed
        && matches!(
            tokens[idx].norm.as_str(),
            "ki" | "ke" | "ka" | "ko" | "on" | "the" | "of" | "की" | "के" | "को"
        )
    {
        idx += 1;
    }
    if idx >= tokens.len() || tokens[idx].consumed {
        return Ok(None);
    }
    let Some(day) = parse_number_or_word(&tokens[idx].norm) else {
        return Ok(None);
    };
    if !(1..=31).contains(&day) {
        return Err(CoreError::Invalid(
            "Monthly reminder day must be between 1 and 31".into(),
        ));
    }
    let mut end = idx + 1;
    if end < tokens.len()
        && !tokens[end].consumed
        && matches!(
            tokens[end].norm.as_str(),
            "tarikh" | "tareekh" | "date" | "तारीख"
        )
    {
        end += 1;
    }
    Ok(Some((day as u8, end)))
}

/// True when token `i` directly follows another weekday or an "and"/"aur"/"&"/comma connector.
fn follows_connector_or_weekday(text: &str, tokens: &[Token], i: usize) -> bool {
    let Some(prev) = i.checked_sub(1).map(|j| &tokens[j]) else {
        return false;
    };
    parse_weekday(&prev.norm).is_some()
        || matches!(
            prev.norm.as_str(),
            "and" | "aur" | "or" | "ya" | "और" | "&" | "/"
        )
        || text[prev.end..tokens[i].start].contains([',', '/'])
}

/// True when more than one unconsumed full weekday name is present (short forms like "sat" are ignored).
fn has_multiple_weekdays(tokens: &[Token]) -> bool {
    tokens
        .iter()
        .filter(|t| !t.consumed && is_full_weekday(&t.norm))
        .count()
        > 1
}

fn is_weekday_possessive(norm: &str) -> bool {
    matches!(
        norm,
        "ki" | "ka"
            | "ke"
            | "wali"
            | "wala"
            | "wale"
            | "vali"
            | "vala"
            | "की"
            | "का"
            | "के"
            | "वाली"
            | "वाला"
            | "वाले"
    )
}

/// Full weekday names plus short forms that are not also ordinary words (mon, tue, thu, fri).
fn is_anchorable_weekday(norm: &str) -> bool {
    is_full_weekday(norm)
        || matches!(
            norm,
            "mon" | "tue" | "tues" | "thu" | "thur" | "thurs" | "fri"
        )
}

fn is_full_weekday(norm: &str) -> bool {
    !matches!(
        norm,
        "mon" | "tue" | "tues" | "wed" | "thu" | "thur" | "thurs" | "fri" | "sat" | "sun"
    ) && parse_weekday(norm).is_some()
}

/// A full weekday followed by a possessive that is NOT followed by a day-part
/// ("Monday ki report", "Monday wali meeting") could mean "on Monday" or "the Monday
/// thing, remind me now"; we ask instead of guessing.
fn has_ambiguous_weekday_possessive(tokens: &[Token]) -> bool {
    let n = tokens.len();
    (0..n).any(|i| {
        !tokens[i].consumed
            && is_full_weekday(&tokens[i].norm)
            && i + 1 < n
            && !tokens[i + 1].consumed
            && is_weekday_possessive(&tokens[i + 1].norm)
            && !(i + 2 < n
                && !tokens[i + 2].consumed
                && parse_day_part(&tokens[i + 2].norm).is_some())
    })
}

fn extract_date_anchor(tokens: &mut [Token], _today: Date) -> Result<Option<DateAnchor>> {
    let n = tokens.len();
    for i in 0..n {
        if tokens[i].consumed {
            continue;
        }
        // "day after tomorrow"
        if i + 2 < n
            && !tokens[i + 1].consumed
            && !tokens[i + 2].consumed
            && tokens[i].norm == "day"
            && tokens[i + 1].norm == "after"
            && relative_day_offset(&tokens[i + 2].norm) == Some(1)
        {
            mark_consumed(tokens, i, i + 3);
            return Ok(Some(DateAnchor::OffsetDays(2)));
        }
        if let Some(days) = relative_day_offset(&tokens[i].norm) {
            mark_consumed(tokens, i, i + 1);
            return Ok(Some(DateAnchor::OffsetDays(days)));
        }
        if let Some((date, end_idx)) = parse_date_at(tokens, i)? {
            mark_consumed(tokens, i, end_idx);
            return Ok(Some(DateAnchor::ExactDate(date)));
        }
        // One-off weekday: "on Monday", "is somvaar", "somvaar ko", "सोमवार को"
        if matches!(tokens[i].norm.as_str(), "on" | "is" | "इस")
            && i + 1 < n
            && !tokens[i + 1].consumed
            && let Some(wd) = parse_weekday(&tokens[i + 1].norm)
        {
            // "on Monday 25 December 2026": the exact date is the anchor; the weekday stays
            // unconsumed so it is checked against that date.
            if parse_date_at(tokens, i + 2)?.is_some() {
                mark_consumed(tokens, i, i + 1);
                continue;
            }
            mark_consumed(tokens, i, i + 2);
            return Ok(Some(DateAnchor::Weekday(wd)));
        }
        if let Some(wd) = parse_weekday(&tokens[i].norm)
            && i + 1 < n
            && !tokens[i + 1].consumed
            && matches!(tokens[i + 1].norm.as_str(), "ko" | "को")
        {
            if parse_date_at(tokens, i + 2)?.is_some() {
                mark_consumed(tokens, i + 1, i + 2);
                continue;
            }
            mark_consumed(tokens, i, i + 2);
            return Ok(Some(DateAnchor::Weekday(wd)));
        }
    }
    // Bare full weekday name with no other anchor ("somvaar subah 9 baje", "Monday 9 AM").
    // Short forms (mon, sat, sun, ...) stay in the title: "sat" is also the number seven.
    for i in 0..n {
        if tokens[i].consumed
            || matches!(
                tokens[i].norm.as_str(),
                "mon" | "tue" | "tues" | "wed" | "thu" | "thur" | "thurs" | "fri" | "sat" | "sun"
            )
        {
            continue;
        }
        if let Some(wd) = parse_weekday(&tokens[i].norm) {
            // "Monday ki subah 9 baje" is "Monday morning": anchor and drop the possessive.
            // "Monday ki report" is ambiguous and is rejected earlier by
            // `has_ambiguous_weekday_possessive`, so it never reaches this point.
            let mut end = i + 1;
            if i + 2 < n
                && !tokens[i + 1].consumed
                && is_weekday_possessive(&tokens[i + 1].norm)
                && !tokens[i + 2].consumed
                && parse_day_part(&tokens[i + 2].norm).is_some()
            {
                end = i + 2;
            }
            let mut start = i;
            let mut next_week = false;
            if i > 0
                && !tokens[i - 1].consumed
                && matches!(
                    tokens[i - 1].norm.as_str(),
                    "next" | "agle" | "agla" | "अगले" | "अगला"
                )
            {
                start = i - 1;
                next_week = true;
            }
            mark_consumed(tokens, start, end);
            return Ok(Some(if next_week {
                DateAnchor::NextWeekday(wd)
            } else {
                DateAnchor::Weekday(wd)
            }));
        }
    }
    Ok(None)
}

fn has_vague_time_range(tokens: &[Token]) -> bool {
    let n = tokens.len();
    for i in 0..n {
        if tokens[i].consumed {
            continue;
        }
        if matches!(
            tokens[i].norm.as_str(),
            "around" | "approx" | "approximately"
        ) && i + 1 < n
            && !tokens[i + 1].consumed
            && parse_number_or_word(&tokens[i + 1].norm).is_some()
        {
            return true;
        }
        if i + 2 < n
            && !tokens[i + 1].consumed
            && !tokens[i + 2].consumed
            && matches!(tokens[i + 1].norm.as_str(), "ya" | "or" | "या")
            && parse_number_or_word(&tokens[i].norm).is_some()
            && parse_number_or_word(&tokens[i + 2].norm).is_some()
        {
            return true;
        }
        if i + 2 < n
            && !tokens[i + 1].consumed
            && !tokens[i + 2].consumed
            && tokens[i].norm == "ke"
            && matches!(tokens[i + 1].norm.as_str(), "aas" | "aaspass" | "aaspaas")
        {
            return true;
        }
        if tokens[i].norm == "aaspaas" || tokens[i].norm == "aaspass" {
            return true;
        }
    }
    false
}

fn has_vague_delay(tokens: &[Token]) -> bool {
    let active: Vec<&str> = tokens
        .iter()
        .filter(|t| !t.consumed)
        .map(|t| t.norm.as_str())
        .collect();
    if active.iter().any(|w| {
        matches!(
            *w,
            "later" | "sometime" | "kabhi" | "कभी" | "soon" | "jaldi"
        )
    }) {
        return true;
    }
    for win in active.windows(2) {
        if matches!(
            win,
            ["thodi", "der"]
                | ["kuch", "der"]
                | ["baad", "mein"]
                | ["baad", "me"]
                | ["थोडी", "देर"]
                | ["कुछ", "देर"]
                | ["बाद", "में"]
        ) {
            return true;
        }
    }
    false
}

fn find_bare_day_part(tokens: &[Token]) -> Option<DayPart> {
    tokens
        .iter()
        .filter(|t| !t.consumed)
        .find_map(|t| parse_day_part(&t.norm))
}

fn extract_clock_time(tokens: &mut [Token]) -> Result<Option<ParsedClock>> {
    let n = tokens.len();
    for i in 0..n {
        if tokens[i].consumed {
            continue;
        }
        if let Some(m) = try_match_time_at(tokens, i)? {
            mark_consumed(tokens, i, m.end_idx);
            return Ok(Some(m.clock));
        }
    }
    Ok(None)
}

fn skip_time_connectors(tokens: &[Token], mut idx: usize) -> usize {
    while idx < tokens.len()
        && !tokens[idx].consumed
        && matches!(
            tokens[idx].norm.as_str(),
            "at" | "ko" | "ke" | "ki" | "me" | "mein" | "in" | "the" | "on" | "को" | "के" | "में"
        )
    {
        idx += 1;
    }
    idx
}

fn try_match_time_at(tokens: &[Token], start: usize) -> Result<Option<TimeSpanMatch>> {
    let n = tokens.len();
    let mut idx = start;
    let mut leading_dp: Option<DayPart> = None;

    // Optional leading day-part ("subah [ke] 8 baje", "evening at 6")
    if let Some(dp) = parse_day_part(&tokens[idx].norm) {
        let after_dp = skip_time_connectors(tokens, idx + 1);
        if after_dp < n
            && !tokens[after_dp].consumed
            && let Some(core) = try_match_core_time(tokens, after_dp)?
        {
            leading_dp = Some(dp);
            idx = after_dp;
            let _ = core;
        } else {
            return Ok(None);
        }
    } else if tokens[idx].norm == "at" {
        let after_at = idx + 1;
        if after_at < n && !tokens[after_at].consumed {
            if let Some(dp) = parse_day_part(&tokens[after_at].norm) {
                let after_dp = skip_time_connectors(tokens, after_at + 1);
                if after_dp < n
                    && !tokens[after_dp].consumed
                    && try_match_core_time(tokens, after_dp)?.is_some()
                {
                    leading_dp = Some(dp);
                    idx = after_dp;
                } else {
                    return Ok(None);
                }
            } else if try_match_core_time(tokens, after_at)?.is_some() {
                idx = after_at;
            } else {
                return Ok(None);
            }
        } else {
            return Ok(None);
        }
    }

    let had_at_prefix = idx > start && tokens[start].norm == "at";
    let Some(core) = try_match_core_time(tokens, idx)? else {
        return Ok(None);
    };

    // Bare "at 8" (no baje, no colon, no am/pm): only treat as a time if prefixed with "at"
    if core.bare_integer_only && !had_at_prefix && leading_dp.is_none() {
        // Check trailing meridiem or trailing day-part ("8 am", "8 in the evening")
        let mut peek = core.end_idx;
        let has_trailing_meridiem =
            peek < n && !tokens[peek].consumed && parse_meridiem(&tokens[peek].norm).is_some();
        let peek_dp = skip_time_connectors(tokens, peek);
        let has_trailing_dp = peek_dp < n
            && !tokens[peek_dp].consumed
            && parse_day_part(&tokens[peek_dp].norm).is_some();
        if !has_trailing_meridiem && !has_trailing_dp {
            peek = core.end_idx;
            let _ = peek;
            return Ok(None);
        }
    }

    let mut end_idx = core.end_idx;
    let mut meridiem = core.meridiem;
    let mut trailing_dp: Option<DayPart> = None;

    // Optional trailing meridiem ("8:30 pm", "paune 8 pm")
    if meridiem.is_none()
        && end_idx < n
        && !tokens[end_idx].consumed
        && let Some(m) = parse_meridiem(&tokens[end_idx].norm)
    {
        meridiem = Some(m);
        end_idx += 1;
    }

    // Optional trailing day-part ("8 baje shaam ko", "8 in the morning")
    let after_conn = skip_time_connectors(tokens, end_idx);
    if after_conn < n
        && !tokens[after_conn].consumed
        && let Some(dp) = parse_day_part(&tokens[after_conn].norm)
    {
        trailing_dp = Some(dp);
        end_idx = after_conn + 1;
        if end_idx < n
            && !tokens[end_idx].consumed
            && matches!(
                tokens[end_idx].norm.as_str(),
                "ko" | "me" | "mein" | "को" | "में"
            )
        {
            end_idx += 1;
        }
    }

    let day_part = match (leading_dp, trailing_dp) {
        (Some(a), Some(b)) if a != b => {
            return Ok(Some(TimeSpanMatch {
                end_idx,
                clock: ParsedClock::Conflict,
            }));
        }
        (Some(a), _) | (_, Some(a)) => Some(a),
        (None, None) => None,
    };

    let clock = resolve_clock_with_context(
        core.hour,
        core.minute,
        core.is_24h_unambiguous,
        core.is_paune,
        meridiem,
        day_part,
    );

    Ok(Some(TimeSpanMatch { end_idx, clock }))
}

struct CoreTimeMatch {
    end_idx: usize,
    hour: u8,
    minute: u8,
    meridiem: Option<Meridiem>,
    is_24h_unambiguous: bool,
    is_paune: bool,
    bare_integer_only: bool,
}

fn parse_meridiem(norm: &str) -> Option<Meridiem> {
    match norm {
        "am" => Some(Meridiem::Am),
        "pm" => Some(Meridiem::Pm),
        _ => None,
    }
}

/// "dedh ghante" / "ढाई घंटे" is a duration, never a clock time.
fn is_duration_unit_at(tokens: &[Token], idx: usize) -> bool {
    idx < tokens.len()
        && !tokens[idx].consumed
        && matches!(
            tokens[idx].norm.as_str(),
            "ghanta" | "ghante" | "घंटा" | "घंटे"
        )
}

fn try_match_core_time(tokens: &[Token], idx: usize) -> Result<Option<CoreTimeMatch>> {
    let n = tokens.len();
    if idx >= n || tokens[idx].consumed {
        return Ok(None);
    }
    let w = tokens[idx].norm.as_str();

    // 1. Hindi idiomatic prefixes: sava / saade / paune / dedh / dhai
    if matches!(w, "sava" | "sawa" | "सवा")
        && idx + 1 < n
        && !tokens[idx + 1].consumed
        && let Some(h) = parse_hour_1_to_12(&tokens[idx + 1].norm)
    {
        let end_idx = consume_optional_baje(tokens, idx + 2);
        return Ok(Some(CoreTimeMatch {
            end_idx,
            hour: h,
            minute: 15,
            meridiem: None,
            is_24h_unambiguous: false,
            is_paune: false,
            bare_integer_only: false,
        }));
    }

    if matches!(w, "saade" | "sadhe" | "sade" | "साढे")
        && idx + 1 < n
        && !tokens[idx + 1].consumed
        && let Some(h) = parse_hour_1_to_12(&tokens[idx + 1].norm)
    {
        let end_idx = consume_optional_baje(tokens, idx + 2);
        return Ok(Some(CoreTimeMatch {
            end_idx,
            hour: h,
            minute: 30,
            meridiem: None,
            is_24h_unambiguous: false,
            is_paune: false,
            bare_integer_only: false,
        }));
    }

    if matches!(w, "paune" | "pone" | "पौने")
        && idx + 1 < n
        && !tokens[idx + 1].consumed
        && let Some(h) = parse_hour_1_to_12(&tokens[idx + 1].norm)
    {
        let end_idx = consume_optional_baje(tokens, idx + 2);
        return Ok(Some(CoreTimeMatch {
            end_idx,
            hour: h,
            minute: 45,
            meridiem: None,
            is_24h_unambiguous: false,
            is_paune: true,
            bare_integer_only: false,
        }));
    }

    if matches!(w, "dedh" | "डेढ" | "डेढ़") && !is_duration_unit_at(tokens, idx + 1) {
        let end_idx = consume_optional_baje(tokens, idx + 1);
        return Ok(Some(CoreTimeMatch {
            end_idx,
            hour: 1,
            minute: 30,
            meridiem: None,
            is_24h_unambiguous: false,
            is_paune: false,
            bare_integer_only: false,
        }));
    }

    if matches!(w, "dhai" | "ढाई") && !is_duration_unit_at(tokens, idx + 1) {
        let end_idx = consume_optional_baje(tokens, idx + 1);
        return Ok(Some(CoreTimeMatch {
            end_idx,
            hour: 2,
            minute: 30,
            meridiem: None,
            is_24h_unambiguous: false,
            is_paune: false,
            bare_integer_only: false,
        }));
    }

    // 2. Attached suffixes: "8am", "8:30pm", "8बजे", "8:30बजे"
    if let Some((prefix, m)) = w
        .strip_suffix("am")
        .map(|p| (p, Meridiem::Am))
        .or_else(|| w.strip_suffix("pm").map(|p| (p, Meridiem::Pm)))
        && let Some((h, min, _)) = parse_hh_or_hhmm(prefix)?
    {
        return Ok(Some(CoreTimeMatch {
            end_idx: idx + 1,
            hour: h,
            minute: min,
            meridiem: Some(m),
            is_24h_unambiguous: false,
            is_paune: false,
            bare_integer_only: false,
        }));
    }
    if let Some(prefix) = w.strip_suffix("baje").or_else(|| w.strip_suffix("बजे"))
        && let Some((h, min, _)) = parse_hh_or_hhmm(prefix)?
    {
        return Ok(Some(CoreTimeMatch {
            end_idx: idx + 1,
            hour: h,
            minute: min,
            meridiem: None,
            is_24h_unambiguous: h >= 13 || h == 0,
            is_paune: false,
            bare_integer_only: false,
        }));
    }

    // 3. "HH:MM"
    if w.contains(':')
        && let Some((h, min, _)) = parse_hh_or_hhmm(w)?
    {
        let end_idx = consume_optional_baje(tokens, idx + 1);
        return Ok(Some(CoreTimeMatch {
            end_idx,
            hour: h,
            minute: min,
            meridiem: None,
            is_24h_unambiguous: h >= 13 || h == 0,
            is_paune: false,
            bare_integer_only: false,
        }));
    }

    // 4. "<N> bajkar <M> [minute]" / "<N> baje" / "<N>" (number word or integer)
    if let Some(h_u32) = parse_number_or_word(w)
        && h_u32 <= 23
    {
        let h = h_u32 as u8;
        // "<N> bajkar <M> [minute]"
        if idx + 2 < n
            && !tokens[idx + 1].consumed
            && !tokens[idx + 2].consumed
            && matches!(
                tokens[idx + 1].norm.as_str(),
                "bajkar" | "bajke" | "बजकर" | "बजके"
            )
            && let Some(m_u32) = parse_number_or_word(&tokens[idx + 2].norm)
            && m_u32 <= 59
        {
            let mut end_idx = idx + 3;
            if end_idx < n
                && !tokens[end_idx].consumed
                && matches!(
                    tokens[end_idx].norm.as_str(),
                    "minute" | "minutes" | "min" | "mins" | "मिनट"
                )
            {
                end_idx += 1;
            }
            return Ok(Some(CoreTimeMatch {
                end_idx,
                hour: h,
                minute: m_u32 as u8,
                meridiem: None,
                is_24h_unambiguous: h >= 13 || h == 0,
                is_paune: false,
                bare_integer_only: false,
            }));
        }

        // "<N> baje" / "<N> बजे"
        if idx + 1 < n
            && !tokens[idx + 1].consumed
            && matches!(tokens[idx + 1].norm.as_str(), "baje" | "bje" | "बजे")
        {
            return Ok(Some(CoreTimeMatch {
                end_idx: idx + 2,
                hour: h,
                minute: 0,
                meridiem: None,
                is_24h_unambiguous: h >= 13 || h == 0,
                is_paune: false,
                bare_integer_only: false,
            }));
        }

        // Bare number (only valid with "at", day-part, or trailing am/pm — enforced by caller)
        if !w.ends_with("st") && !w.ends_with("nd") && !w.ends_with("rd") && !w.ends_with("th") {
            return Ok(Some(CoreTimeMatch {
                end_idx: idx + 1,
                hour: h,
                minute: 0,
                meridiem: None,
                is_24h_unambiguous: h >= 13 || h == 0,
                is_paune: false,
                bare_integer_only: true,
            }));
        }
    }

    Ok(None)
}

fn consume_optional_baje(tokens: &[Token], idx: usize) -> usize {
    if idx < tokens.len()
        && !tokens[idx].consumed
        && matches!(tokens[idx].norm.as_str(), "baje" | "bje" | "बजे")
    {
        idx + 1
    } else {
        idx
    }
}

fn parse_hour_1_to_12(norm: &str) -> Option<u8> {
    let n = parse_number_or_word(norm)?;
    (1..=12).contains(&n).then_some(n as u8)
}

fn parse_hh_or_hhmm(s: &str) -> Result<Option<(u8, u8, bool)>> {
    if s.is_empty() {
        return Ok(None);
    }
    if let Some((h_str, m_str)) = s.split_once(':') {
        let Ok(hour) = h_str.parse::<u8>() else {
            return Ok(None);
        };
        let Ok(minute) = m_str.parse::<u8>() else {
            return Err(CoreError::Invalid("Invalid minute".into()));
        };
        if hour > 23 || minute > 59 {
            return Err(CoreError::Invalid("Invalid time".into()));
        }
        Ok(Some((hour, minute, true)))
    } else {
        let Ok(hour) = s.parse::<u8>() else {
            return Ok(None);
        };
        if hour > 23 {
            return Err(CoreError::Invalid("Hour must be 0 to 23".into()));
        }
        Ok(Some((hour, 0, false)))
    }
}

fn resolve_clock_with_context(
    raw_hour: u8,
    minute: u8,
    is_24h_unambiguous: bool,
    is_paune: bool,
    meridiem: Option<Meridiem>,
    day_part: Option<DayPart>,
) -> ParsedClock {
    // Compute the 24-hour target hour `target_h` (1..=24 for paune, or 0..=23 otherwise).
    let resolved_24h: Option<u8> = if is_24h_unambiguous {
        if meridiem.is_some() {
            return ParsedClock::Conflict;
        }
        if let Some(dp) = day_part
            && !day_part_matches_24h(dp, raw_hour)
        {
            return ParsedClock::Conflict;
        }
        Some(raw_hour)
    } else if let Some(m) = meridiem {
        if !(1..=12).contains(&raw_hour) {
            return ParsedClock::Conflict;
        }
        let h24 = match (raw_hour, m) {
            (12, Meridiem::Am) => {
                if is_paune {
                    24
                } else {
                    0
                }
            }
            (12, Meridiem::Pm) => 12,
            (h, Meridiem::Am) => h,
            (h, Meridiem::Pm) => h + 12,
        };
        if let Some(dp) = day_part {
            let adjusted_h = if is_paune {
                ((u16::from(h24) + 23) % 24) as u8
            } else {
                h24 % 24
            };
            if !day_part_matches_24h(dp, adjusted_h) {
                return ParsedClock::Conflict;
            }
        }
        Some(h24)
    } else if let Some(dp) = day_part {
        match apply_day_part(dp, raw_hour, is_paune) {
            Some(h24) => Some(h24),
            None => return ParsedClock::Conflict,
        }
    } else {
        None
    };

    match resolved_24h {
        Some(h24) => {
            let final_hour = if is_paune {
                ((u16::from(h24) + 23) % 24) as u8
            } else {
                h24 % 24
            };
            ParsedClock::Resolved {
                hour: final_hour,
                minute,
            }
        }
        None => ParsedClock::NeedsMeridiem {
            hour: raw_hour,
            minute,
            is_paune,
        },
    }
}

fn apply_day_part(dp: DayPart, hour: u8, is_paune: bool) -> Option<u8> {
    if !(1..=12).contains(&hour) {
        return None;
    }
    match dp {
        DayPart::Morning => {
            if is_paune {
                (2..=12).contains(&hour).then_some(hour)
            } else {
                (1..=11).contains(&hour).then_some(hour)
            }
        }
        DayPart::Afternoon => match hour {
            12 => Some(12),
            1..=5 => Some(hour + 12),
            _ => None,
        },
        DayPart::Evening => (4..=9).contains(&hour).then_some(hour + 12),
        DayPart::Night => match hour {
            7..=11 => Some(hour + 12),
            1..=3 => Some(hour),
            12 if is_paune => Some(24),
            _ => None,
        },
    }
}

fn day_part_matches_24h(dp: DayPart, hour24: u8) -> bool {
    match dp {
        DayPart::Morning => (1..=11).contains(&hour24),
        DayPart::Afternoon => (12..=17).contains(&hour24),
        DayPart::Evening => (16..=21).contains(&hour24),
        DayPart::Night => (19..=23).contains(&hour24) || (0..=3).contains(&hour24),
    }
}

fn strip_adjacent_connectors(tokens: &mut [Token]) {
    let n = tokens.len();
    for i in 0..n {
        if tokens[i].consumed {
            continue;
        }
        let prev_consumed = i > 0 && tokens[i - 1].consumed;
        let next_consumed = i + 1 < n && tokens[i + 1].consumed;
        let w = tokens[i].norm.as_str();
        // Strip Hindi/Hinglish postpositions right AFTER a consumed schedule token,
        // or English prepositions ("to", "for") right AFTER a consumed schedule token,
        // or "the" between consumed tokens.
        let is_post_connector = prev_consumed
            && matches!(
                w,
                "ko" | "pe"
                    | "par"
                    | "mein"
                    | "me"
                    | "se"
                    | "to"
                    | "for"
                    | "को"
                    | "पे"
                    | "पर"
                    | "में"
                    | "से"
            );
        let is_between_connector = prev_consumed
            && next_consumed
            && matches!(
                w,
                "at" | "on" | "in" | "the" | "ke" | "ki" | "ka" | "के" | "की"
            );
        if is_post_connector || is_between_connector {
            tokens[i].consumed = true;
        }
    }
}

fn extract_title(original: &str, tokens: &[Token]) -> String {
    let mut parts = Vec::new();
    for tok in tokens {
        if !tok.consumed {
            parts.push(&original[tok.start..tok.end]);
        }
    }
    parts.join(" ")
}

pub fn day_key(at: i64, timezone: &str) -> Result<String> {
    let zone =
        TimeZone::get(timezone).map_err(|_| CoreError::Invalid("Unknown time zone".into()))?;
    let t = Timestamp::from_second(at)
        .map_err(|_| CoreError::Limit)?
        .to_zoned_datetime(zone);
    Ok(t.date().to_string())
}

/// Returns `[start_of_day, next_day_start)` in epoch seconds for `at` in `timezone`.
pub fn local_day_bounds(at: i64, timezone: &str) -> Result<(i64, i64)> {
    let zone =
        TimeZone::get(timezone).map_err(|_| CoreError::Invalid("Unknown time zone".into()))?;
    let local = Timestamp::from_second(at)
        .map_err(|_| CoreError::Invalid("Invalid timestamp".into()))?
        .to_zoned_datetime(zone.clone());
    let start = local
        .start_of_day()
        .map_err(|_| CoreError::Limit)?
        .timestamp()
        .as_second();
    let end = local
        .date()
        .tomorrow()
        .map_err(|_| CoreError::Limit)?
        .to_zoned_datetime(zone)
        .map_err(|_| CoreError::Limit)?
        .timestamp()
        .as_second();
    Ok((start, end))
}

/// Build a deterministic `Daily` proposal for the device-local daily brief.
pub fn propose_daily_brief(
    timezone: &str,
    brief_time_minutes: u16,
    now: i64,
) -> Result<TaskProposal> {
    if brief_time_minutes >= 24 * 60 {
        return Err(CoreError::Invalid(
            "Brief time must be within 00:00 to 23:59".into(),
        ));
    }
    TimeZone::get(timezone).map_err(|_| CoreError::Invalid("Use a valid IANA time zone".into()))?;
    let hour = (brief_time_minutes / 60) as u8;
    let minute = (brief_time_minutes % 60) as u8;
    let trigger = Trigger::Daily { hour, minute };
    let next_run_at = trigger
        .next_after(now, timezone)?
        .ok_or_else(|| CoreError::Invalid("The brief time must be in the future".into()))?;
    Ok(TaskProposal {
        title: "Daily brief".into(),
        instructions: "Compose deterministic daily brief from local Wingman state".into(),
        timezone: timezone.into(),
        trigger,
        next_run_at,
        action: "brief".into(),
        execution_authority: "device".into(),
        interpretation: format!(
            "Daily brief at {hour:02}:{minute:02} in {timezone}. Composed locally with no model or network call."
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_reminders_not_fictional_research() {
        let p = propose("Remind me in 10 minutes to Stretch", "Asia/Kolkata", 1000).unwrap();
        assert_eq!(p.next_run_at, 1600);
        assert_eq!(p.title, "Stretch");
        assert!(
            propose(
                "Every morning at 6 AM research the news",
                "Asia/Kolkata",
                1000
            )
            .is_err()
        );
        assert!(propose("remind me in 0 minutes to stretch", "UTC", 1000).is_err());
        assert!(propose("remind me in 10 minutes to stretch", "invented/zone", 1000).is_err());
    }

    #[test]
    fn daily_is_local_calendar_time() {
        let now = "2026-11-28T00:00:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        let p = propose("remind me every day at 6 AM to Plan", "Asia/Kolkata", now).unwrap();
        assert_eq!(p.next_run_at - now, 1800);
        assert_eq!(
            p.trigger
                .next_after(p.next_run_at, "Asia/Kolkata")
                .unwrap()
                .unwrap()
                - p.next_run_at,
            86400
        );
    }

    #[test]
    fn dst_gap_skips_and_fold_runs_once() {
        let spring = "2026-03-08T05:00:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        let t = Trigger::Daily {
            hour: 2,
            minute: 30,
        };
        let next = t.next_after(spring, "America/New_York").unwrap().unwrap();
        assert_eq!(
            next,
            "2026-03-09T06:30:00Z"
                .parse::<Timestamp>()
                .unwrap()
                .as_second()
        );
        let fold = "2026-11-01T04:00:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        let t = Trigger::Daily {
            hour: 1,
            minute: 30,
        };
        let first = t.next_after(fold, "America/New_York").unwrap().unwrap();
        assert_eq!(first - fold, 5400);
        assert_eq!(
            t.next_after(first, "America/New_York").unwrap().unwrap() - first,
            90000
        );
    }

    #[test]
    fn review_regressions_dedh_har_weekday_modifiers() {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        let run = |t: &str| propose_with_clarification(t, "Asia/Kolkata", now).unwrap();
        for text in [
            "har dedh ghante mein paani peena",
            "हर ढाई घंटे बाद पानी पीना",
        ] {
            assert!(
                matches!(run(text), ScheduleParseOutcome::Clarify { .. }),
                "{text}"
            );
        }
        assert!(matches!(
            run("Sunday Monday 9 AM call"),
            ScheduleParseOutcome::Clarify {
                reason: ClarificationReason::AmbiguousDate,
                ..
            }
        ));
        // Possessive reading is ambiguous: ask, never silently schedule the next occurrence.
        assert!(matches!(
            run("Monday ki report shaam 6 baje bhejna"),
            ScheduleParseOutcome::Clarify {
                reason: ClarificationReason::AmbiguousDate,
                ..
            }
        ));
        let ScheduleParseOutcome::Parsed { proposal } = run("next Monday 9 AM meeting") else {
            panic!("expected parse");
        };
        assert_eq!(proposal.title, "meeting");
        let ScheduleParseOutcome::Parsed { proposal } =
            run("please please please please remind me kal 9 AM call")
        else {
            panic!("expected parse");
        };
        assert_eq!(proposal.title, "call");
    }

    #[test]
    fn weekday_possessive_daypart_anchors_and_noun_possessive_clarifies() {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        let run = |t: &str| propose_with_clarification(t, "Asia/Kolkata", now).unwrap();
        let ts = |s: &str| s.parse::<Timestamp>().unwrap().as_second();
        // Today is Tuesday 2026-12-08; Monday is 2026-12-14.
        let ScheduleParseOutcome::Parsed { proposal } = run("Monday ki subah 9 baje gym jana")
        else {
            panic!("expected parse");
        };
        assert_eq!(proposal.title, "gym jana");
        assert_eq!(proposal.next_run_at, ts("2026-12-14T03:30:00Z"));
        let ScheduleParseOutcome::Parsed { proposal } = run("agle Monday ki shaam 6 baje call")
        else {
            panic!("expected parse");
        };
        assert_eq!(proposal.title, "call");
        assert_eq!(proposal.next_run_at, ts("2026-12-14T12:30:00Z"));
        for text in [
            "Monday ki report 9 AM bhejna",
            "सोमवार की रिपोर्ट सुबह 9 बजे भेजना",
            "Monday wali meeting 9 AM prep",
        ] {
            assert!(
                matches!(
                    run(text),
                    ScheduleParseOutcome::Clarify {
                        reason: ClarificationReason::AmbiguousDate,
                        ..
                    }
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn relative_day_and_weekday_must_agree_and_multi_weekday_recurrence_clarifies() {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        let run = |t: &str| propose_with_clarification(t, "Asia/Kolkata", now).unwrap();
        // Tomorrow is Wednesday.
        assert!(matches!(
            run("kal Monday 9 AM call"),
            ScheduleParseOutcome::Clarify {
                reason: ClarificationReason::AmbiguousDate,
                ..
            }
        ));
        let ScheduleParseOutcome::Parsed { proposal } = run("kal Wednesday 9 AM call") else {
            panic!("expected parse");
        };
        assert_eq!(proposal.title, "call");
        for text in [
            "every Monday and Tuesday 9 AM standup",
            "har somvaar aur mangalvaar subah 9 baje standup",
        ] {
            assert!(
                matches!(
                    run(text),
                    ScheduleParseOutcome::Clarify {
                        reason: ClarificationReason::AmbiguousDate,
                        ..
                    }
                ),
                "{text}"
            );
        }
        assert!(matches!(
            run("har ek dedh ghante mein paani peena"),
            ScheduleParseOutcome::Clarify {
                reason: ClarificationReason::MissingTime,
                ..
            }
        ));
    }

    #[test]
    fn short_weekdays_after_connectors_and_day_offsets_with_clock_times() {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        let run = |t: &str| propose_with_clarification(t, "Asia/Kolkata", now).unwrap();
        let ambiguous = |o: &ScheduleParseOutcome| {
            matches!(
                o,
                ScheduleParseOutcome::Clarify {
                    reason: ClarificationReason::AmbiguousDate,
                    ..
                }
            )
        };
        for text in [
            "every Monday and wed 9 AM standup",
            "every mon and wed 9 AM",
            "every Monday and sat 9 AM",
            "every Monday, sun 9 AM",
            "2 din baad Monday 9 AM call",
            "25 December 2026 Monday 9 AM call",
        ] {
            assert!(ambiguous(&run(text)), "{text}");
        }
        let once_at = |t: &str| {
            let ScheduleParseOutcome::Parsed { proposal } = run(t) else {
                panic!("expected parse: {t}");
            };
            (proposal.title, proposal.next_run_at)
        };
        let at = |s: &str| {
            let dt: jiff::civil::DateTime = s.parse().unwrap();
            TimeZone::get("Asia/Kolkata")
                .unwrap()
                .to_ambiguous_zoned_datetime(dt)
                .earlier()
                .unwrap()
                .timestamp()
                .as_second()
        };
        assert_eq!(
            once_at("2 din baad 9 AM call Rohan"),
            ("call Rohan".into(), at("2026-12-10T09:00:00"))
        );
        assert_eq!(
            once_at("25 December 2026 Friday 9 AM call"),
            ("call".into(), at("2026-12-25T09:00:00"))
        );
        // No clock time: still a plain now + N days offset.
        assert_eq!(
            once_at("Remind me in 3 days to submit the form").1,
            now + 3 * 86400
        );
    }

    #[test]
    fn ambiguous_monthly_day_and_hindi_paune_one() {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        let monthly = propose_with_clarification(
            "har mahine tarikh subah 9 baje rent dena",
            "Asia/Kolkata",
            now,
        )
        .unwrap();
        assert!(matches!(
            monthly,
            ScheduleParseOutcome::Clarify {
                reason: ClarificationReason::AmbiguousDate,
                ..
            }
        ));

        let paune_one =
            propose_with_clarification("kal dopahar paune 1 baje call karna", "Asia/Kolkata", now)
                .unwrap();
        let ScheduleParseOutcome::Parsed { proposal } = paune_one else {
            panic!("expected parsed proposal");
        };
        assert_eq!(proposal.title, "call karna");
        assert_eq!(
            proposal.next_run_at,
            "2026-12-09T07:15:00Z"
                .parse::<Timestamp>()
                .unwrap()
                .as_second()
        );

        let subah_paune_12 = propose_with_clarification(
            "kal subah paune 12 baje lunch prep karna",
            "Asia/Kolkata",
            now,
        )
        .unwrap();
        let ScheduleParseOutcome::Parsed { proposal } = subah_paune_12 else {
            panic!("expected parsed proposal for subah paune 12");
        };
        assert_eq!(proposal.title, "lunch prep karna");
        assert_eq!(
            proposal.next_run_at,
            "2026-12-09T06:15:00Z" // 11:45 IST
                .parse::<Timestamp>()
                .unwrap()
                .as_second()
        );

        let raat_paune_12 =
            propose_with_clarification("kal raat paune 12 baje lights off", "Asia/Kolkata", now)
                .unwrap();
        let ScheduleParseOutcome::Parsed { proposal } = raat_paune_12 else {
            panic!("expected parsed proposal for raat paune 12");
        };
        assert_eq!(
            proposal.next_run_at,
            "2026-12-09T18:15:00Z" // 23:45 IST
                .parse::<Timestamp>()
                .unwrap()
                .as_second()
        );

        let raat_paune_1 =
            propose_with_clarification("kal raat paune 1 baje alarm check", "Asia/Kolkata", now)
                .unwrap();
        let ScheduleParseOutcome::Parsed { proposal } = raat_paune_1 else {
            panic!("expected parsed proposal for raat paune 1");
        };
        assert_eq!(
            proposal.next_run_at,
            "2026-12-08T19:15:00Z" // 00:45 IST on 2026-12-09
                .parse::<Timestamp>()
                .unwrap()
                .as_second()
        );

        assert!(matches!(
            propose_with_clarification("kal subah paune 1 baje test", "Asia/Kolkata", now).unwrap(),
            ScheduleParseOutcome::Clarify {
                reason: ClarificationReason::ConflictingDayPart,
                ..
            }
        ));
        assert!(matches!(
            propose_with_clarification("kal subah 12 baje test", "Asia/Kolkata", now).unwrap(),
            ScheduleParseOutcome::Clarify {
                reason: ClarificationReason::ConflictingDayPart,
                ..
            }
        ));
    }

    fn parsed_at(text: &str) -> (String, i64) {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        match propose_with_clarification(text, "Asia/Kolkata", now).unwrap() {
            ScheduleParseOutcome::Parsed { proposal } => {
                (proposal.title, proposal.next_run_at - now)
            }
            other => panic!("expected parsed for {text:?}, got {other:?}"),
        }
    }

    #[test]
    fn dedh_and_dhai_ghante_are_hour_offsets_not_clock_times() {
        assert_eq!(
            parsed_at("dedh ghante mein chai band karna"),
            ("chai band karna".to_string(), 5400)
        );
        assert_eq!(
            parsed_at("ढाई घंटे बाद दवाई लेना"),
            ("दवाई लेना".to_string(), 9000)
        );
        // The clock idioms are unchanged.
        assert_eq!(
            parsed_at("kal dopahar dedh baje bank jana"),
            ("bank jana".to_string(), 99_000)
        );
    }

    #[test]
    fn nukta_variants_of_thodi_der_are_vague_time() {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        for text in [
            "थोड़ी देर में दवाई लेना",
            "थो\u{0921}\u{093C}ी देर में दवाई लेना",
            "थो\u{095C}ी देर में दवाई लेना",
        ] {
            assert!(
                matches!(
                    propose_with_clarification(text, "Asia/Kolkata", now).unwrap(),
                    ScheduleParseOutcome::Clarify {
                        reason: ClarificationReason::VagueTime,
                        ..
                    }
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn stacked_polite_wrappers_are_not_part_of_the_title() {
        for text in [
            "Please set a reminder for 8:30 PM today to take medicine",
            "Kindly remind me today at 8:30 PM to take medicine",
            "Do remind me today at 8:30 PM to take medicine",
        ] {
            assert_eq!(parsed_at(text).0, "take medicine", "{text}");
        }
    }

    #[test]
    fn bare_full_weekday_names_anchor_a_one_off_reminder() {
        // 2026-12-08 is a Tuesday, 10:00 IST. Monday is 2026-12-14.
        let monday_9 = 5 * 86_400 + 23 * 3600;
        let (title, delta) = parsed_at("somvaar subah 9 baje meeting hai");
        assert_eq!(title, "meeting hai");
        assert_eq!(delta, monday_9);
        assert_eq!(
            parsed_at("Monday 9 AM standup"),
            ("standup".to_string(), delta)
        );
        // Short forms stay in the title instead of being guessed as a weekday.
        let (title, _) = parsed_at("kal 9 AM sat nav update karna");
        assert_eq!(title, "sat nav update karna");
    }

    #[test]
    fn leftover_temporal_tokens_clarify_instead_of_scheduling_the_wrong_day() {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        for text in [
            "on Monday 25 December 2026 9 AM call",
            "2 din baad mon 9 AM call",
            "every Monday/Wednesday 9 AM call",
            "every Monday / Wednesday 9 AM call",
            "1 hafte baad 9 AM call",
            "2 days later 9 AM call",
            "kal 9 AM 25 December call",
            "kal 9 AM sat/sun call",
        ] {
            assert!(
                matches!(
                    propose_with_clarification(text, "Asia/Kolkata", now).unwrap(),
                    ScheduleParseOutcome::Clarify {
                        reason: ClarificationReason::AmbiguousDate,
                        ..
                    }
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn ordinary_words_that_look_like_short_weekdays_stay_in_the_title() {
        assert_eq!(parsed_at("kal 9 AM sun salutations").0, "sun salutations");
        assert_eq!(parsed_at("kal 9 AM sat with team").0, "sat with team");
        assert_eq!(parsed_at("on Friday 25 December 2026 9 AM call").0, "call");
    }

    fn clarify_reason(text: &str) -> ClarificationReason {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        match propose_with_clarification(text, "Asia/Kolkata", now).unwrap() {
            ScheduleParseOutcome::Clarify { reason, .. } => reason,
            other => panic!("expected clarify for {text:?}, got {other:?}"),
        }
    }

    #[test]
    fn numbers_that_cannot_be_dates_or_times_stay_in_the_title() {
        for (text, title) in [
            ("tomorrow at 5 PM room 302 meeting", "room 302 meeting"),
            ("tomorrow at 5 PM pay 500 rs", "pay 500 rs"),
            ("tomorrow at 5 PM Rs 1500 rent", "Rs 1500 rent"),
            ("tomorrow at 5 PM claim 50% discount", "claim 50% discount"),
            ("tomorrow at 5 PM call 9876543210", "call 9876543210"),
            ("tomorrow at 5 PM prepare Q3 report", "prepare Q3 report"),
            ("tomorrow 6 PM buy 2 kg rice", "buy 2 kg rice"),
            ("tomorrow 6 PM buy 4k monitor v2 i5", "buy 4k monitor v2 i5"),
            ("kal 9 AM call 40", "call 40"),
            ("in 10 minutes call room 302", "call room 302"),
        ] {
            assert_eq!(parsed_at(text).0, title, "{text}");
        }
    }

    #[test]
    fn numbers_that_could_be_dates_or_times_still_clarify() {
        for (text, reason) in [
            ("kal 9 AM call 15", ClarificationReason::AmbiguousDate),
            ("kal 9 AM call 5 ko", ClarificationReason::AmbiguousDate),
            ("kal 9 AM meet on 12", ClarificationReason::AmbiguousDate),
            ("kal 9 AM call 5th", ClarificationReason::AmbiguousDate),
            ("kal 9 AM call 25dec", ClarificationReason::AmbiguousDate),
            ("kal 9 AM call 3 days", ClarificationReason::AmbiguousDate),
            (
                "kal 9 AM check 2026 plan",
                ClarificationReason::AmbiguousDate,
            ),
            ("kal 9 AM call 12/05", ClarificationReason::AmbiguousDate),
            ("kal 9 AM call at 930", ClarificationReason::AmbiguousTime),
            ("kal 9 AM call 10:30", ClarificationReason::AmbiguousTime),
            ("kal 9 AM call 10am", ClarificationReason::AmbiguousTime),
            ("kal 9 AM call 2 hours", ClarificationReason::AmbiguousTime),
            ("kal 9 AM call 5 baje", ClarificationReason::AmbiguousTime),
            (
                "kal 9 AM call 5 o'clock",
                ClarificationReason::AmbiguousTime,
            ),
        ] {
            assert_eq!(clarify_reason(text), reason, "{text}");
        }
    }

    #[test]
    fn glued_clock_date_offset_and_textese_tokens_clarify() {
        for text in [
            "kal 9 AM call 5p.m.",
            "kal 9 AM call 5a.m.",
            "kal 9 AM call 7a.m",
            "kal 9 AM call at 5p",
            "kal 9 AM call 5a",
            "kal 9 AM call 5bje",
            "kal 9 AM call 5baj",
            "kal 9 AM call 5bajkar",
            "kal 9 AM call 21h30",
            "kal 9 AM call 9h30",
            "kal 9 AM call 15ko",
            "kal 9 AM call 15को",
            "kal 9 AM call १५को",
            "kal 9 AM call 15tak",
            "kal 9 AM call 15se",
            "kal 9 AM call 15tareekh",
            "kal 9 AM call 5ghante",
            "kal 9 AM call 5hrs",
            "kal 9 AM call 2hr",
            "kal 9 AM call 30min",
            "kal 9 AM call 5d",
            "kal 9 AM call 3din",
            "kal 9 AM call 2weeks",
            "kal 9 AM call 2months",
            "kal 9 AM call 1yr",
            "tomorrow 9 AM call 2day",
            "tomorrow 9 AM call 2nite",
            "tomorrow 9 AM call 2mrw",
            "tomorrow 9 AM call 2morrow",
        ] {
            assert!(
                matches!(
                    clarify_reason(text),
                    ClarificationReason::AmbiguousDate | ClarificationReason::AmbiguousTime
                ),
                "{text}"
            );
        }
        for (text, title) in [
            ("kal 9 AM review Q3 plan", "review Q3 plan"),
            ("kal 9 AM buy 4k monitor", "buy 4k monitor"),
            ("kal 9 AM install v2 build", "install v2 build"),
            ("kal 9 AM covid19 report", "covid19 report"),
            ("kal 9 AM buy 3pcs", "buy 3pcs"),
        ] {
            assert_eq!(parsed_at(text).0, title, "{text}");
        }
    }

    #[test]
    fn four_digit_times_and_compact_dates_clarify_after_any_connector() {
        for text in [
            "kal 9 AM call 0930",
            "kal 9 AM call 0530",
            "kal 9 AM call 1730",
            "kal 9 AM meeting 1530",
            "kal 9 AM call by 1730",
            "kal 9 AM call before 1730",
            "kal 9 AM call till 1730",
            "kal 9 AM call se 1730",
            "kal 9 AM call 20261225",
            "kal 9 AM call 25122026",
            "kal 9 AM call 251226",
            "kal 9 AM call 2512",
            "kal 9 AM call 1225",
        ] {
            assert!(
                matches!(
                    clarify_reason(text),
                    ClarificationReason::AmbiguousDate | ClarificationReason::AmbiguousTime
                ),
                "{text}"
            );
        }
        assert_eq!(
            parsed_at("kal 9 AM invoice 4521 check").0,
            "invoice 4521 check"
        );
        assert_eq!(
            parsed_at("kal 9 AM room 1730 meeting").0,
            "room 1730 meeting"
        );
    }

    #[test]
    fn compound_and_trailing_ordinals_clarify() {
        for text in [
            "kal 9 AM call twenty fifth",
            "kal 9 AM call thirty first",
            "kal 9 AM call twenty first",
            "kal 9 AM call twenty second",
            "kal 9 AM pay bill tenth tak",
            "kal 9 AM rent tenth tak",
            "kal 9 AM pay rent fifth",
            "kal 9 AM pay bill third",
            "kal 9 AM call fifth",
            "kal 9 AM call tenth",
            "kal 9 AM pay bill third somvar",
        ] {
            assert_eq!(
                clarify_reason(text),
                ClarificationReason::AmbiguousDate,
                "{text}"
            );
        }
    }

    #[test]
    fn frequency_adjectives_that_conflict_with_the_recurrence_clarify() {
        for text in [
            "every monday 9 AM daily medicine",
            "har somvaar subah 9 baje rozana dawai lena",
            "every 2 days 9 AM daily medicine",
            "every monday 9 AM everyday medicine",
            "every monday 9 AM hourly reminder",
            "every month on 5 at 9 AM daily report",
        ] {
            assert_eq!(
                clarify_reason(text),
                ClarificationReason::AmbiguousDate,
                "{text}"
            );
        }
        assert_eq!(
            parsed_at_trigger("every day at 9 AM weekly update").0,
            "weekly update"
        );
        assert_eq!(
            parsed_at_trigger("every Monday at 9 AM daily wage report").0,
            "daily wage report"
        );
    }

    #[test]
    fn ordinals_are_content_unless_next_to_date_context() {
        for (text, title) in [
            (
                "tomorrow at 5 PM first aid kit check",
                "first aid kit check",
            ),
            ("tomorrow at 5 PM second hand car", "second hand car"),
            (
                "tomorrow at 5 PM meet on the first floor",
                "meet on the first floor",
            ),
            ("kal 9 AM teesri manzil pe jana", "teesri manzil pe jana"),
            ("kal 9 AM pehli baar doctor", "pehli baar doctor"),
            ("कल 9 AM पहली बार डॉक्टर", "पहली बार डॉक्टर"),
        ] {
            assert_eq!(parsed_at(text).0, title, "{text}");
        }
        for text in [
            "kal 9 AM call on the first",
            "kal 9 AM first of the month",
            "9 AM call first monday",
            "kal 9 AM pehli ko call",
            "kal 9 AM paanchvi ko call",
            "kal 9 AM mahine ki pehli call",
            "kal 9 AM twenty-fifth call",
            "kal 9 AM call dec first",
            "कल 9 AM पहली को कॉल",
            "कल 9 AM पांचवीं को कॉल",
        ] {
            assert_eq!(
                clarify_reason(text),
                ClarificationReason::AmbiguousDate,
                "{text}"
            );
        }
    }

    #[test]
    fn frequency_adjectives_are_content_only_with_a_parsed_recurrence() {
        assert_eq!(
            parsed_at_trigger("every Monday at 10 AM send weekly update").0,
            "send weekly update"
        );
        assert_eq!(
            parsed_at_trigger("monthly report every Monday at 10 AM").0,
            "monthly report"
        );
        assert_eq!(
            parsed_at_trigger("har roz subah 7 baje dainik jagran padhna").0,
            "dainik jagran padhna"
        );
        for text in [
            "weekly report at 5pm",
            "kal 9 AM quarterly review",
            "kal 9 AM dainik report",
            "kal 9 AM masik hisab",
            "kal 9 AM saptahik report",
            "कल 9 AM साप्ताहिक रिपोर्ट",
            "kal 9 AM fortnightly review",
            "kal 9 AM call fortnight",
            // No noun follows, so the adjective may be the reminder's own frequency.
            "every Monday at 9 AM send report monthly",
            "monthly report at 5pm",
        ] {
            assert_eq!(
                clarify_reason(text),
                ClarificationReason::AmbiguousDate,
                "{text}"
            );
        }
    }

    fn parsed_at_trigger(text: &str) -> (String, Trigger) {
        let now = "2026-12-08T04:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        match propose_with_clarification(text, "Asia/Kolkata", now).unwrap() {
            ScheduleParseOutcome::Parsed { proposal } => (proposal.title, proposal.trigger),
            other => panic!("expected parsed for {text:?}, got {other:?}"),
        }
    }

    #[test]
    fn day_part_words_are_content_only_when_they_match_the_resolved_hour() {
        for (text, title) in [
            ("morning walk tomorrow at 7 AM", "morning walk"),
            ("morning run tomorrow at 4 AM", "morning run"),
            ("afternoon nap tomorrow at 2 PM", "afternoon nap"),
            ("evening prayer tomorrow at 8 PM", "evening prayer"),
            ("night medicine tomorrow at 11 PM", "night medicine"),
            ("night owl tomorrow at 2 AM", "night owl"),
            ("subah ki walk kal subah 7 baje", "subah ki walk"),
            ("shaam ki chai kal shaam 6 baje", "shaam ki chai"),
            ("सुबह की सैर कल सुबह 7 बजे", "सुबह की सैर"),
        ] {
            assert_eq!(parsed_at(text).0, title, "{text}");
        }
        for text in [
            "night walk tomorrow at 7 AM",
            "morning walk tomorrow at 7 PM",
            "morning walk tomorrow at 12 PM",
            "evening class tomorrow at 5 AM",
            "afternoon nap tomorrow at 9 PM",
            "raat ki dawai kal subah 8 baje",
            "रात की दवाई कल सुबह 8 बजे",
            "tonight call tomorrow at 7 AM",
            // No clock hour to compare with.
            "in 10 minutes morning walk",
        ] {
            assert_eq!(
                clarify_reason(text),
                ClarificationReason::AmbiguousTime,
                "{text}"
            );
        }
    }

    #[test]
    fn second_clock_idioms_clarify() {
        for text in [
            "tomorrow 9 AM half past five",
            "tomorrow 9 AM quarter past five",
            "tomorrow 9 AM quarter to six",
            "kal subah 9 baje saade paanch",
            "kal 9 AM sava paanch",
            "kal 9 AM paune chaar",
            "kal 9 AM dedh baje call",
            "कल सुबह 9 बजे साढ़े पांच",
        ] {
            assert_eq!(
                clarify_reason(text),
                ClarificationReason::AmbiguousTime,
                "{text}"
            );
        }
        // "dedh ghante" in the title is a duration, not a clock idiom.
        assert_eq!(
            parsed_at("kal 9 AM dedh ghante ka meeting").0,
            "dedh ghante ka meeting"
        );
    }

    #[test]
    fn misspelled_relative_days_parse_or_clarify() {
        let (_, tmrw) = parsed_at("tmrw 9 AM call");
        for text in ["tmw 9 AM call", "tmrow 9 AM call", "tmro 9 AM call"] {
            assert_eq!(parsed_at(text), ("call".to_string(), tmrw), "{text}");
        }
        let (_, parso) = parsed_at("parso 9 AM call");
        assert_eq!(parsed_at("parsun 9 AM call"), ("call".to_string(), parso));
        for text in [
            "kaal 9 AM call mom",
            "kal 9 AM parsun call",
            "kal 9 AM tmw call",
        ] {
            assert_eq!(
                clarify_reason(text),
                ClarificationReason::AmbiguousDate,
                "{text}"
            );
        }
    }
}
