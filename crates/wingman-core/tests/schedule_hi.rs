use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use serde::Deserialize;
use wingman_core::{
    CoreError, Engine, Settings,
    schedule::{
        ClarificationReason, ScheduleParseOutcome, Trigger, propose, propose_with_clarification,
    },
};

#[derive(Debug, Deserialize)]
struct SeedFile {
    version: u32,
    cases: Vec<SeedCase>,
}

#[derive(Debug, Deserialize)]
struct SeedCase {
    id: String,
    language: String,
    category: String,
    utterance: String,
    timezone: String,
    now_iso: String,
    expected: ExpectedOutcome,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum ExpectedOutcome {
    Parsed {
        title: String,
        trigger: ExpectedTrigger,
    },
    Clarify {
        reason: ClarificationReason,
    },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum ExpectedTrigger {
    Once {
        #[serde(default)]
        offset_seconds: Option<i64>,
        #[serde(default)]
        local_datetime: Option<String>,
    },
    Daily {
        hour: u8,
        minute: u8,
    },
    Weekly {
        weekday: u8,
        hour: u8,
        minute: u8,
        #[serde(default)]
        end_date: Option<String>,
        #[serde(default)]
        remaining_runs: Option<u32>,
    },
    MonthlyOnDay {
        day: u8,
        hour: u8,
        minute: u8,
        #[serde(default)]
        end_date: Option<String>,
        #[serde(default)]
        remaining_runs: Option<u32>,
    },
    EveryNDays {
        interval_days: u32,
        hour: u8,
        minute: u8,
        #[serde(default)]
        first_local_datetime: Option<String>,
        #[serde(default)]
        end_date: Option<String>,
        #[serde(default)]
        remaining_runs: Option<u32>,
    },
}

fn resolve_local_dt(local_dt: &str, timezone: &str) -> i64 {
    let dt: DateTime = local_dt.parse().expect("valid civil datetime");
    let zone = TimeZone::get(timezone).expect("valid timezone");
    zone.to_ambiguous_zoned_datetime(dt)
        .earlier()
        .expect("valid zoned datetime")
        .timestamp()
        .as_second()
}

fn end_of_day_for(date_str: &str, timezone: &str) -> i64 {
    let dt: DateTime = format!("{date_str}T23:59:59").parse().unwrap();
    let zone = TimeZone::get(timezone).unwrap();
    zone.to_ambiguous_zoned_datetime(dt)
        .later()
        .unwrap()
        .timestamp()
        .as_second()
}

/// Runs one eval split and enforces the accuracy / clarification bars.
fn evaluate_split(raw: &str, label: &str, min_cases: usize, min_clarify: usize) {
    let seed: SeedFile = serde_json::from_str(raw).expect("valid eval json");
    assert_eq!(seed.version, 1);
    assert!(
        seed.cases.len() >= min_cases,
        "{label} must have at least {min_cases} utterances, got {}",
        seed.cases.len()
    );
    let mut ids = std::collections::HashSet::new();
    let mut utterances = std::collections::HashSet::new();
    for case in &seed.cases {
        assert!(ids.insert(case.id.as_str()), "duplicate id {}", case.id);
        assert!(
            utterances.insert(case.utterance.as_str()),
            "duplicate utterance {:?}",
            case.utterance
        );
    }

    let mut parsed_total = 0usize;
    let mut parsed_exact = 0usize;
    let mut clarify_total = 0usize;
    let mut clarify_exact = 0usize;
    let mut mismatches = Vec::new();

    for case in &seed.cases {
        let now = case
            .now_iso
            .parse::<Timestamp>()
            .expect("valid now_iso")
            .as_second();
        let outcome = propose_with_clarification(&case.utterance, &case.timezone, now);

        match &case.expected {
            ExpectedOutcome::Parsed { title, trigger } => {
                parsed_total += 1;
                match outcome {
                    Ok(ScheduleParseOutcome::Parsed { proposal }) => {
                        let mut ok = proposal.title == *title;
                        if !ok {
                            mismatches.push(format!(
                                "{}: title mismatch: expected {:?}, got {:?}",
                                case.id, title, proposal.title
                            ));
                        }
                        match (trigger, &proposal.trigger) {
                            (
                                ExpectedTrigger::Once {
                                    offset_seconds,
                                    local_datetime,
                                },
                                Trigger::Once { at },
                            ) => {
                                if let Some(off) = offset_seconds
                                    && *at - now != *off
                                {
                                    ok = false;
                                    mismatches.push(format!(
                                        "{}: offset mismatch: expected {}, got {}",
                                        case.id,
                                        off,
                                        *at - now
                                    ));
                                }
                                if let Some(ldt) = local_datetime {
                                    let expected_at = resolve_local_dt(ldt, &case.timezone);
                                    if *at != expected_at || proposal.next_run_at != expected_at {
                                        ok = false;
                                        mismatches.push(format!(
                                            "{}: local_datetime mismatch: expected {} ({}), got {}",
                                            case.id, ldt, expected_at, at
                                        ));
                                    }
                                }
                            }
                            (
                                ExpectedTrigger::Daily { hour, minute },
                                Trigger::Daily {
                                    hour: ah,
                                    minute: am,
                                },
                            ) => {
                                if hour != ah || minute != am {
                                    ok = false;
                                    mismatches.push(format!(
                                        "{}: daily time mismatch: expected {:02}:{:02}, got {:02}:{:02}",
                                        case.id, hour, minute, ah, am
                                    ));
                                }
                            }
                            (
                                ExpectedTrigger::Weekly {
                                    weekday,
                                    hour,
                                    minute,
                                    end_date,
                                    remaining_runs,
                                },
                                Trigger::Weekly {
                                    weekday: aw,
                                    hour: ah,
                                    minute: am,
                                    end_at,
                                    remaining_runs: ar,
                                },
                            ) => {
                                let exp_end = end_date
                                    .as_deref()
                                    .map(|d| end_of_day_for(d, &case.timezone));
                                if weekday != aw
                                    || hour != ah
                                    || minute != am
                                    || exp_end != *end_at
                                    || remaining_runs != ar
                                {
                                    ok = false;
                                    mismatches.push(format!(
                                        "{}: weekly mismatch: expected ({weekday}, {hour}:{minute}, {exp_end:?}, {remaining_runs:?}), got ({aw}, {ah}:{am}, {end_at:?}, {ar:?})",
                                        case.id
                                    ));
                                }
                            }
                            (
                                ExpectedTrigger::MonthlyOnDay {
                                    day,
                                    hour,
                                    minute,
                                    end_date,
                                    remaining_runs,
                                },
                                Trigger::MonthlyOnDay {
                                    day: ad,
                                    hour: ah,
                                    minute: am,
                                    end_at,
                                    remaining_runs: ar,
                                },
                            ) => {
                                let exp_end = end_date
                                    .as_deref()
                                    .map(|d| end_of_day_for(d, &case.timezone));
                                if day != ad
                                    || hour != ah
                                    || minute != am
                                    || exp_end != *end_at
                                    || remaining_runs != ar
                                {
                                    ok = false;
                                    mismatches.push(format!(
                                        "{}: monthly mismatch: expected ({day}, {hour}:{minute}, {exp_end:?}, {remaining_runs:?}), got ({ad}, {ah}:{am}, {end_at:?}, {ar:?})",
                                        case.id
                                    ));
                                }
                            }
                            (
                                ExpectedTrigger::EveryNDays {
                                    interval_days,
                                    hour,
                                    minute,
                                    first_local_datetime,
                                    end_date,
                                    remaining_runs,
                                },
                                Trigger::EveryNDays {
                                    interval_days: ai,
                                    hour: ah,
                                    minute: am,
                                    end_at,
                                    remaining_runs: ar,
                                    ..
                                },
                            ) => {
                                let exp_end = end_date
                                    .as_deref()
                                    .map(|d| end_of_day_for(d, &case.timezone));
                                if interval_days != ai
                                    || hour != ah
                                    || minute != am
                                    || exp_end != *end_at
                                    || remaining_runs != ar
                                {
                                    ok = false;
                                    mismatches.push(format!(
                                        "{}: every_n_days mismatch: expected ({interval_days}, {hour}:{minute}, {exp_end:?}, {remaining_runs:?}), got ({ai}, {ah}:{am}, {end_at:?}, {ar:?})",
                                        case.id
                                    ));
                                }
                                if let Some(ldt) = first_local_datetime {
                                    let exp_first = resolve_local_dt(ldt, &case.timezone);
                                    if proposal.next_run_at != exp_first {
                                        ok = false;
                                        mismatches.push(format!(
                                            "{}: first_local_datetime mismatch: expected {} ({}), got {}",
                                            case.id, ldt, exp_first, proposal.next_run_at
                                        ));
                                    }
                                }
                            }
                            (_, actual_trigger) => {
                                ok = false;
                                mismatches.push(format!(
                                    "{}: trigger kind mismatch (lang={}, cat={}): got {:?}",
                                    case.id, case.language, case.category, actual_trigger
                                ));
                            }
                        }
                        if ok {
                            parsed_exact += 1;
                            // Ensure backwards-compatible propose() agrees.
                            assert!(propose(&case.utterance, &case.timezone, now).is_ok());
                        }
                    }
                    other => {
                        mismatches.push(format!(
                            "{} ({}): expected Parsed, got {:?}",
                            case.id, case.utterance, other
                        ));
                    }
                }
            }
            ExpectedOutcome::Clarify { reason } => {
                clarify_total += 1;
                match outcome {
                    Ok(ScheduleParseOutcome::Clarify {
                        question,
                        reason: actual_reason,
                    }) => {
                        assert!(
                            !question.trim().is_empty() && question.contains('?'),
                            "{}: clarifying question must be non-empty and contain '?': {:?}",
                            case.id,
                            question
                        );
                        if actual_reason == *reason {
                            clarify_exact += 1;
                        } else {
                            mismatches.push(format!(
                                "{}: clarify reason mismatch: expected {:?}, got {:?}",
                                case.id, reason, actual_reason
                            ));
                        }
                        // Ambiguous inputs must never succeed silently in propose().
                        assert!(matches!(
                            propose(&case.utterance, &case.timezone, now),
                            Err(CoreError::Invalid(_))
                        ));
                    }
                    other => {
                        mismatches.push(format!(
                            "{} ({}): expected Clarify({:?}), got {:?}",
                            case.id, case.utterance, reason, other
                        ));
                    }
                }
            }
        }
    }

    assert!(
        clarify_total >= min_clarify,
        "{label}: ambiguous subset must have at least {min_clarify} cases, got {clarify_total}"
    );
    assert!(
        mismatches.is_empty(),
        "eval mismatches ({}):\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    let parsed_accuracy = (parsed_exact as f64) / (parsed_total as f64);
    assert!(
        parsed_accuracy >= 0.95,
        "parsed accuracy {:.2}% ({parsed_exact}/{parsed_total}) below 95%",
        parsed_accuracy * 100.0
    );
    assert_eq!(
        clarify_exact, clarify_total,
        "{label}: ambiguous set must be 100% clarifying questions ({clarify_exact}/{clarify_total})"
    );
    eprintln!(
        "{label}: parsed {parsed_exact}/{parsed_total}, clarify {clarify_exact}/{clarify_total}"
    );
}

#[test]
fn eval_schedule_hi_seed_meets_accuracy_and_clarification_bars() {
    evaluate_split(
        include_str!("../../../evals/schedule-hi/seed.json"),
        "seed",
        400,
        100,
    );
}

/// Provisional held-out split. It is Claude-authored, so it does NOT satisfy the
/// plan's requirement that the held-out set come from a different model family;
/// the file's metadata says so. Same bars apply.
#[test]
fn eval_schedule_hi_heldout_provisional_meets_accuracy_and_clarification_bars() {
    let raw = include_str!("../../../evals/schedule-hi/heldout.json");
    let meta: serde_json::Value = serde_json::from_str(raw).expect("valid heldout.json");
    assert_eq!(meta["split"], "heldout");
    assert_eq!(meta["authorship"], "claude-authored provisional");
    assert_eq!(meta["provisional"], true);
    evaluate_split(raw, "heldout", 60, 20);
}

/// Independent held-out split written by a different model family than the grammar
/// author (PRODUCTION_RELEASE_PLAN Phase 2, docs/launch/independent-review/HELDOUT_EVAL_KIT.md).
/// The owner supplies `heldout_independent.json`; until then this test only reports that the
/// requirement is not met. When present it must carry provenance and meet the same bars.
#[test]
fn eval_schedule_hi_independent_heldout_when_present() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evals/schedule-hi/heldout_independent.json");
    let Ok(raw) = std::fs::read_to_string(&path) else {
        eprintln!(
            "heldout_independent.json not provided: the different-model-family held-out requirement is NOT met"
        );
        return;
    };
    let meta: serde_json::Value =
        serde_json::from_str(&raw).expect("valid heldout_independent.json");
    assert_eq!(meta["split"], "heldout_independent");
    assert_eq!(meta["provisional"], false);
    let family = meta["authored_by_model_family"]
        .as_str()
        .expect("authored_by_model_family is required")
        .to_lowercase();
    assert!(
        !family.trim().is_empty() && !family.contains("claude") && !family.contains("anthropic"),
        "the independent split must come from a different model family than Claude"
    );
    for key in ["author", "authored_on", "seed_not_consulted"] {
        assert!(
            meta[key].as_str().is_some_and(|v| !v.trim().is_empty())
                || meta[key].as_bool() == Some(true),
            "provenance field {key} is required"
        );
    }
    assert_eq!(meta["seed_not_consulted"], true);
    evaluate_split(&raw, "heldout_independent", 60, 20);
}

#[test]
fn monthly_on_day_clamps_month_ends_including_leap_years() {
    let tz = "Asia/Kolkata";
    let trigger = Trigger::MonthlyOnDay {
        day: 31,
        hour: 9,
        minute: 0,
        end_at: None,
        remaining_runs: None,
    };

    // Non-leap year 2026: Jan 31 -> Feb 28 -> Mar 31 -> Apr 30 -> May 31 -> Jun 30
    let start_2026 = resolve_local_dt("2026-01-31T08:00:00", tz);
    let expected_2026 = [
        "2026-01-31T09:00:00",
        "2026-02-28T09:00:00",
        "2026-03-31T09:00:00",
        "2026-04-30T09:00:00",
        "2026-05-31T09:00:00",
        "2026-06-30T09:00:00",
    ];
    let mut cursor = start_2026;
    for exp in expected_2026 {
        let next = trigger.next_after(cursor, tz).unwrap().unwrap();
        assert_eq!(next, resolve_local_dt(exp, tz), "failed at {exp}");
        cursor = next;
    }

    // Leap year 2028: Jan 31 -> Feb 29 -> Mar 31
    let start_2028 = resolve_local_dt("2028-01-31T10:00:00", tz);
    let feb_29 = trigger.next_after(start_2028, tz).unwrap().unwrap();
    assert_eq!(feb_29, resolve_local_dt("2028-02-29T09:00:00", tz));
    let mar_31 = trigger.next_after(feb_29, tz).unwrap().unwrap();
    assert_eq!(mar_31, resolve_local_dt("2028-03-31T09:00:00", tz));
}

#[test]
fn engine_completes_recurring_tasks_after_count_or_end_date() {
    let mut engine = Engine::open(":memory:").unwrap();
    engine
        .save_settings(Settings {
            proactive_enabled: true,
            quiet_start_hour: 0,
            quiet_end_hour: 0,
            daily_notification_limit: 20,
            ..Settings::default()
        })
        .unwrap();

    // 1. Count-bounded recurrence ("3 baar")
    let now_ts = resolve_local_dt("2026-12-08T07:00:00", "Asia/Kolkata");
    let mut proposal = propose(
        "har 2 din subah 8 baje 3 baar dawai lena",
        "Asia/Kolkata",
        now_ts,
    )
    .unwrap();
    // Anchor proposal to simulated clock via Trigger directly for Engine::save_task (which checks `now()`).
    let real_now = wingman_core::now();
    let start_at = real_now + 60;
    let zone = TimeZone::get("UTC").unwrap();
    let start_dt = Timestamp::from_second(start_at)
        .unwrap()
        .to_zoned_datetime(zone);
    proposal.timezone = "UTC".into();
    proposal.trigger = Trigger::EveryNDays {
        interval_days: 2,
        anchor_at: start_at,
        hour: start_dt.hour() as u8,
        minute: start_dt.minute() as u8,
        end_at: None,
        remaining_runs: Some(3),
    };
    proposal.next_run_at = proposal
        .trigger
        .next_after(real_now, "UTC")
        .unwrap()
        .unwrap();
    let task = engine.save_task(proposal).unwrap();

    let mut current_due = task.next_run_at.unwrap();
    for run in 1..=3 {
        let lease = engine.claim_due(current_due).unwrap().unwrap();
        let candidate = engine.finish_reminder(&lease, current_due).unwrap();
        assert!(candidate.eligible);
        let updated = engine.task(&task.id).unwrap();
        if run < 3 {
            assert_eq!(updated.state, "scheduled");
            current_due = updated.next_run_at.unwrap();
        } else {
            assert_eq!(updated.state, "completed");
            assert_eq!(updated.next_run_at, None);
        }
    }

    // 2. End-date bounded weekly recurrence terminates cleanly past end_at
    let weekly_start = resolve_local_dt("2026-12-07T09:00:00", "Asia/Kolkata"); // Monday
    let weekly_end = end_of_day_for("2026-12-21", "Asia/Kolkata");
    let weekly = Trigger::Weekly {
        weekday: 1, // Monday
        hour: 9,
        minute: 0,
        end_at: Some(weekly_end),
        remaining_runs: None,
    };
    let occ1 = weekly
        .next_after(weekly_start - 60, "Asia/Kolkata")
        .unwrap()
        .unwrap();
    assert_eq!(
        occ1,
        resolve_local_dt("2026-12-07T09:00:00", "Asia/Kolkata")
    );
    let occ2 = weekly.next_after(occ1, "Asia/Kolkata").unwrap().unwrap();
    assert_eq!(
        occ2,
        resolve_local_dt("2026-12-14T09:00:00", "Asia/Kolkata")
    );
    let occ3 = weekly.next_after(occ2, "Asia/Kolkata").unwrap().unwrap();
    assert_eq!(
        occ3,
        resolve_local_dt("2026-12-21T09:00:00", "Asia/Kolkata")
    );
    assert_eq!(weekly.next_after(occ3, "Asia/Kolkata").unwrap(), None);
}

#[test]
fn serde_backwards_compatibility_for_once_and_daily() {
    let legacy_once = r#"{"kind":"once","at":1700000000}"#;
    let once: Trigger = serde_json::from_str(legacy_once).unwrap();
    assert_eq!(once, Trigger::Once { at: 1_700_000_000 });
    assert_eq!(serde_json::to_string(&once).unwrap(), legacy_once);

    let legacy_daily = r#"{"kind":"daily","hour":8,"minute":0}"#;
    let daily: Trigger = serde_json::from_str(legacy_daily).unwrap();
    assert_eq!(daily, Trigger::Daily { hour: 8, minute: 0 });
    assert_eq!(serde_json::to_string(&daily).unwrap(), legacy_daily);

    let weekly = Trigger::Weekly {
        weekday: 1,
        hour: 9,
        minute: 30,
        end_at: None,
        remaining_runs: Some(4),
    };
    let roundtrip: Trigger =
        serde_json::from_str(&serde_json::to_string(&weekly).unwrap()).unwrap();
    assert_eq!(roundtrip, weekly);
}

#[test]
fn recurrences_across_forty_iana_timezones_and_dst_transitions() {
    const ZONES: &[&str] = &[
        "UTC",
        "Asia/Kolkata",
        "Asia/Kathmandu",
        "Asia/Colombo",
        "Asia/Dhaka",
        "Asia/Dubai",
        "Asia/Singapore",
        "Asia/Tokyo",
        "Asia/Seoul",
        "Asia/Shanghai",
        "Asia/Bangkok",
        "Asia/Jakarta",
        "Asia/Tehran",
        "Asia/Jerusalem",
        "Asia/Riyadh",
        "Asia/Karachi",
        "Europe/London",
        "Europe/Dublin",
        "Europe/Paris",
        "Europe/Berlin",
        "Europe/Madrid",
        "Europe/Rome",
        "Europe/Athens",
        "Europe/Warsaw",
        "Europe/Istanbul",
        "Europe/Moscow",
        "America/New_York",
        "America/Chicago",
        "America/Denver",
        "America/Los_Angeles",
        "America/Toronto",
        "America/St_Johns",
        "America/Mexico_City",
        "America/Sao_Paulo",
        "America/Santiago",
        "America/Argentina/Buenos_Aires",
        "Australia/Sydney",
        "Australia/Adelaide",
        "Australia/Perth",
        "Australia/Lord_Howe",
        "Pacific/Auckland",
        "Pacific/Chatham",
        "Pacific/Honolulu",
        "Africa/Cairo",
        "Africa/Johannesburg",
        "Africa/Nairobi",
    ];
    assert!(ZONES.len() >= 40);

    let base = "2026-01-15T12:00:00Z"
        .parse::<Timestamp>()
        .unwrap()
        .as_second();

    for tz in ZONES {
        let zone = TimeZone::get(tz).expect("valid bundled IANA zone");

        // Daily
        let daily = Trigger::Daily {
            hour: 8,
            minute: 15,
        };
        let d1 = daily.next_after(base, tz).unwrap().unwrap();
        let d2 = daily.next_after(d1, tz).unwrap().unwrap();
        assert!(d1 > base && d2 > d1, "daily monotonic failed for {tz}");
        let z2 = Timestamp::from_second(d2)
            .unwrap()
            .to_zoned_datetime(zone.clone());
        assert_eq!(
            (z2.hour(), z2.minute()),
            (8, 15),
            "daily wall time failed for {tz}"
        );

        // Weekly (Wednesday = 3)
        let weekly = Trigger::Weekly {
            weekday: 3,
            hour: 18,
            minute: 45,
            end_at: None,
            remaining_runs: None,
        };
        let w1 = weekly.next_after(base, tz).unwrap().unwrap();
        let w2 = weekly.next_after(w1, tz).unwrap().unwrap();
        let zw1 = Timestamp::from_second(w1)
            .unwrap()
            .to_zoned_datetime(zone.clone());
        let zw2 = Timestamp::from_second(w2)
            .unwrap()
            .to_zoned_datetime(zone.clone());
        assert_eq!(zw1.weekday().to_monday_one_offset(), 3);
        assert_eq!(zw2.weekday().to_monday_one_offset(), 3);
        assert_eq!((zw2.hour(), zw2.minute()), (18, 45));

        // MonthlyOnDay (31st clamped)
        let monthly = Trigger::MonthlyOnDay {
            day: 31,
            hour: 10,
            minute: 30,
            end_at: None,
            remaining_runs: None,
        };
        let m1 = monthly.next_after(base, tz).unwrap().unwrap();
        let m2 = monthly.next_after(m1, tz).unwrap().unwrap();
        let zm1 = Timestamp::from_second(m1)
            .unwrap()
            .to_zoned_datetime(zone.clone());
        let zm2 = Timestamp::from_second(m2)
            .unwrap()
            .to_zoned_datetime(zone.clone());
        assert_eq!((zm1.month(), zm1.day()), (1, 31));
        assert_eq!((zm2.month(), zm2.day()), (2, 28));
        assert_eq!((zm2.hour(), zm2.minute()), (10, 30));

        // EveryNDays (28 days)
        let every28 = Trigger::EveryNDays {
            interval_days: 28,
            anchor_at: d1,
            hour: 8,
            minute: 15,
            end_at: None,
            remaining_runs: None,
        };
        let e1 = every28.next_after(base, tz).unwrap().unwrap();
        assert_eq!(e1, d1);
        let e2 = every28.next_after(e1, tz).unwrap().unwrap();
        let ze2 = Timestamp::from_second(e2).unwrap().to_zoned_datetime(zone);
        assert_eq!((ze2.hour(), ze2.minute()), (8, 15));
    }

    // DST gap & fold specifically for Weekly in America/New_York
    // 2026-03-08 is Sunday (DST spring forward at 02:00 -> 03:00). 02:30 does not exist!
    let pre_spring = "2026-03-08T05:00:00Z"
        .parse::<Timestamp>()
        .unwrap()
        .as_second();
    let sunday_weekly = Trigger::Weekly {
        weekday: 7,
        hour: 2,
        minute: 30,
        end_at: None,
        remaining_runs: None,
    };
    let next_valid_sunday = sunday_weekly
        .next_after(pre_spring, "America/New_York")
        .unwrap()
        .unwrap();
    assert_eq!(
        next_valid_sunday,
        "2026-03-15T06:30:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second()
    );
}
