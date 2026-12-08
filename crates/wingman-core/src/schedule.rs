use crate::{CoreError, Result, text_valid};
use jiff::{Timestamp, civil::Time, tz::TimeZone};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trigger {
    Once { at: i64 },
    Daily { hour: u8, minute: u8 },
}

impl Trigger {
    pub fn next_after(&self, after: i64, timezone: &str) -> Result<Option<i64>> {
        let zone = TimeZone::get(timezone)
            .map_err(|_| CoreError::Invalid("Use a valid IANA time zone".into()))?;
        match *self {
            Self::Once { at } => Ok((at > after).then_some(at)),
            Self::Daily { hour, minute } => {
                if hour > 23 || minute > 59 {
                    return Err(CoreError::Invalid("Invalid daily time".into()));
                }
                let time = Time::new(hour as i8, minute as i8, 0, 0)
                    .map_err(|_| CoreError::Invalid("Invalid daily time".into()))?;
                let local = Timestamp::from_second(after)
                    .map_err(|_| CoreError::Invalid("Invalid timestamp".into()))?
                    .to_zoned_datetime(zone.clone());
                let mut date = local.date();
                // DST: one occurrence per local day. Choose the first instant in a fold; skip a nonexistent wall time.
                for day in 0..=3 {
                    if day > 0 {
                        date = date.tomorrow().map_err(|_| CoreError::Limit)?;
                    }
                    let wall_time = date.to_datetime(time);
                    let candidate = zone
                        .to_ambiguous_zoned_datetime(wall_time)
                        .earlier()
                        .map_err(|_| CoreError::Limit)?;
                    // Jiff resolves gaps to a nearby instant; round-trip equality distinguishes
                    // those from real wall times without depending on platform time-zone files.
                    if candidate.datetime() == wall_time
                        && candidate.timestamp().as_second() > after
                    {
                        return Ok(Some(candidate.timestamp().as_second()));
                    }
                }
                Err(CoreError::Invalid("No valid next occurrence".into()))
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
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

/// Deliberately bounded grammar. Unsupported research/action requests never become reminders silently.
pub fn propose(text: &str, timezone: &str, now: i64) -> Result<TaskProposal> {
    text_valid(text, 4096, "Task instruction")?;
    TimeZone::get(timezone).map_err(|_| CoreError::Invalid("Use a valid IANA time zone".into()))?;
    let normalized = text.trim();
    let lower = normalized.to_ascii_lowercase();
    let (trigger, title) = if let Some(rest) = lower.strip_prefix("remind me in ") {
        let mut parts = rest.splitn(3, ' ');
        let amount: i64 = parts.next().unwrap_or("").parse().map_err(|_| {
            CoreError::Invalid(
                "Use an amount, for example: remind me in 10 minutes to stretch".into(),
            )
        })?;
        let unit = parts.next().unwrap_or("");
        let tail = parts.next().unwrap_or("");
        let factor = match unit {
            "minute" | "minutes" => 60,
            "hour" | "hours" => 3600,
            "day" | "days" => 86400,
            _ => return Err(CoreError::Invalid("Use minutes, hours, or days".into())),
        };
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
        let title = tail
            .strip_prefix("to ")
            .ok_or_else(|| CoreError::Invalid("Include what to remember after 'to'".into()))?;
        let original_start = normalized.len().saturating_sub(title.len());
        let original = normalized
            .get(original_start..)
            .unwrap_or(title)
            .to_string();
        (
            Trigger::Once {
                at: now.checked_add(offset).ok_or(CoreError::Limit)?,
            },
            original,
        )
    } else if lower.starts_with("remind me every day at ")
        || lower.starts_with("remind me daily at ")
    {
        let prefix = if lower.starts_with("remind me every day at ") {
            "remind me every day at "
        } else {
            "remind me daily at "
        };
        let rest = &lower[prefix.len()..];
        let (time, title) = rest.split_once(" to ").ok_or_else(|| {
            CoreError::Invalid("Use: remind me every day at 6:00 AM to plan my day".into())
        })?;
        let (hour, minute) = parse_time(time)?;
        let start = normalized.len().saturating_sub(title.len());
        (
            Trigger::Daily { hour, minute },
            normalized.get(start..).unwrap_or(title).to_string(),
        )
    } else {
        return Err(CoreError::Invalid("Supported reminders: 'remind me in 10 minutes to …' or 'remind me every day at 6 AM to …'. Research and conditional workflows are not available yet.".into()));
    };
    text_valid(&title, 256, "Reminder title")?;
    let next_run_at = trigger
        .next_after(now, timezone)?
        .ok_or_else(|| CoreError::Invalid("The reminder must be in the future".into()))?;
    let interpretation = match &trigger {
        Trigger::Once { at } => format!(
            "One reminder at {} ({timezone}). Android may deliver late while idle.",
            Timestamp::from_second(*at)
                .map_err(|_| CoreError::Limit)?
                .to_zoned_datetime(TimeZone::get(timezone).map_err(|_| CoreError::Limit)?)
        ),
        Trigger::Daily { hour, minute } => format!(
            "Daily at {hour:02}:{minute:02} in {timezone}. In a DST fold use the first instant; skip a nonexistent wall time. Android timing is approximate."
        ),
    };
    Ok(TaskProposal {
        title,
        instructions: normalized.into(),
        timezone: timezone.into(),
        trigger,
        next_run_at,
        action: "reminder".into(),
        execution_authority: "device".into(),
        interpretation,
    })
}

fn parse_time(text: &str) -> Result<(u8, u8)> {
    let text = text.trim();
    let (clock, meridiem) = if let Some(v) = text.strip_suffix("am") {
        (v.trim(), Some(false))
    } else if let Some(v) = text.strip_suffix("pm") {
        (v.trim(), Some(true))
    } else {
        (text, None)
    };
    let mut parts = clock.split(':');
    let mut hour: u8 = parts
        .next()
        .unwrap_or("")
        .parse()
        .map_err(|_| CoreError::Invalid("Invalid hour".into()))?;
    let minute: u8 = parts
        .next()
        .unwrap_or("0")
        .parse()
        .map_err(|_| CoreError::Invalid("Invalid minute".into()))?;
    if parts.next().is_some() || minute > 59 {
        return Err(CoreError::Invalid("Invalid time".into()));
    }
    if let Some(pm) = meridiem {
        if !(1..=12).contains(&hour) {
            return Err(CoreError::Invalid("AM/PM hour must be 1 to 12".into()));
        }
        hour = hour % 12 + if pm { 12 } else { 0 };
    }
    if hour > 23 {
        return Err(CoreError::Invalid("Hour must be 0 to 23".into()));
    }
    Ok((hour, minute))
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
}
