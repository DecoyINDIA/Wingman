use serde_json::Value;
use wingman_core::schedule::{
    Trigger, day_key, local_day_bounds, propose, propose_daily_brief, propose_with_clarification,
};
use wingman_core::sensitive::{
    RedactionResult, SensitiveMatch, detect, luhn_valid, notice_for_kinds, redact,
    redact_with_language, verhoeff_valid,
};
use wingman_core::{CompanionInput, Engine, MemoryInput, Settings};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next_bytes(&mut self, max_len: usize) -> Vec<u8> {
        let len = (self.next_u64() as usize) % (max_len + 1);
        let mut out = Vec::with_capacity(len);
        while out.len() < len {
            out.extend_from_slice(&self.next_u64().to_le_bytes());
        }
        out.truncate(len);
        out
    }

    fn next_adversarial_text(&mut self, max_len: usize) -> String {
        const ALPHABET: &[&str] = &[
            "a",
            "0",
            "9",
            " ",
            "\n",
            "\r",
            "\t",
            "\0",
            "ः",
            "१",
            "५",
            "०",
            "कल",
            "परसों",
            "सुबह",
            "बजे",
            "साढ़े",
            "पौने",
            "सवा",
            "हर",
            "रोज़",
            "kal",
            "baje",
            "OTP",
            "UPI",
            "PIN",
            "IFSC",
            "SBIN0001234",
            "ABCDE1234F",
            "🪽",
            "\u{200d}",
            "{",
            "}",
            "\"",
            "\\",
            "-",
            ":",
        ];
        let count = (self.next_u64() as usize) % (max_len + 1);
        let mut s = String::new();
        for _ in 0..count {
            let idx = (self.next_u64() as usize) % ALPHABET.len();
            s.push_str(ALPHABET[idx]);
        }
        s
    }
}

#[test]
fn fuzz_smoke_schedule_grammar_survives_adversarial_and_seeded_corpus() {
    let curated = [
        "",
        "   ",
        "\0\0\0",
        "kal",
        "parso shaam",
        "saade 13 baje",
        "paune 0 baje",
        "sava 25 baje",
        "har mahine 99 tarikh ko",
        "har 0 din mein",
        "har 99999999999999999999 din mein",
        "every 0 days at 99:99",
        "every month on day 31 at 23:59",
        "कल सुबह ९९ बजे याद दिलाना",
        "हर सोमवार रात १२:३० बजे",
        &"kal subah 8 baje ".repeat(200),
    ];

    let timezones = [
        "Asia/Kolkata",
        "UTC",
        "Invalid/Zone",
        "",
        "\0",
        "Mars/Phobos",
    ];
    let timestamps = [
        0_i64,
        1_730_000_000,
        -1_730_000_000,
        i64::MIN / 2,
        i64::MAX / 2,
    ];

    for text in curated {
        for tz in timezones {
            for &ts in &timestamps {
                let _ = propose(text, tz, ts);
                let _ = propose_with_clarification(text, tz, ts);
                let _ = day_key(ts, tz);
                let _ = local_day_bounds(ts, tz);
            }
        }
    }

    let mut rng = SplitMix64(0x51a7_2026_u64);
    for _ in 0..500 {
        let text = rng.next_adversarial_text(24);
        let tz = timezones[(rng.next_u64() as usize) % timezones.len()];
        let ts = timestamps[(rng.next_u64() as usize) % timestamps.len()];
        let _ = propose(&text, tz, ts);
        let _ = propose_with_clarification(&text, tz, ts);
        let _ = propose_daily_brief(tz, (rng.next_u64() % 2000) as u16, ts);

        let raw = rng.next_bytes(128);
        let lossy = String::from_utf8_lossy(&raw);
        let _ = propose(&lossy, "Asia/Kolkata", 1_730_000_000);
        if let Ok(trigger) = serde_json::from_slice::<Trigger>(&raw) {
            let _ = trigger.next_after(ts, tz);
        }
    }

    // Invalid trigger bounds must return Err rather than panicking.
    let bad_triggers = [
        Trigger::Weekly {
            weekday: 0,
            hour: 8,
            minute: 0,
            end_at: None,
            remaining_runs: None,
        },
        Trigger::MonthlyOnDay {
            day: 32,
            hour: 8,
            minute: 0,
            end_at: None,
            remaining_runs: None,
        },
        Trigger::EveryNDays {
            interval_days: 0,
            anchor_at: 1_730_000_000,
            hour: 8,
            minute: 0,
            end_at: None,
            remaining_runs: None,
        },
        Trigger::Daily {
            hour: 25,
            minute: 99,
        },
    ];
    for t in bad_triggers {
        assert!(t.next_after(1_730_000_000, "Asia/Kolkata").is_err());
    }
}

/// The redaction oracle shared with `fuzz/fuzz_targets/fuzz_sensitive.rs`.
///
/// Checks exact outputs rather than "the raw digits do not appear anywhere": the same
/// digits may legitimately remain elsewhere in the text without a cue, or equal a length
/// printed by `Debug`. The 2026-12-09 soak (run 48209549086) crashed on exactly that
/// collision (`redacted_len: 1131` vs a redacted PIN `1131`); no raw span leaked.
fn assert_redaction_invariants(
    text: &str,
    lang: &str,
    matches: &[SensitiveMatch],
    res: &RedactionResult,
) {
    assert_eq!(res.matches, matches);
    let mut expected = String::with_capacity(text.len());
    let mut cursor = 0usize;
    for m in matches {
        expected.push_str(&text[cursor..m.start]);
        expected.push_str(m.kind.placeholder());
        cursor = m.end;
    }
    expected.push_str(&text[cursor..]);
    assert_eq!(
        res.redacted, expected,
        "every detected span and only those are replaced"
    );
    assert_eq!(
        format!("{res:?}"),
        format!(
            "RedactionResult {{ redacted_len: {}, match_count: {}, kinds: {:?}, has_notice: {} }}",
            res.redacted.len(),
            res.matches.len(),
            res.kinds,
            res.notice.is_some()
        ),
        "Debug carries only derived counts, never text"
    );
    assert_eq!(res.notice, notice_for_kinds(&res.kinds, lang));
}

#[test]
fn fuzz_regression_sensitive_debug_length_collision() {
    let data = include_bytes!("fixtures/fuzz/sensitive-debug-length-collision.bin");
    let text = String::from_utf8_lossy(data);
    let matches = detect(&text);
    assert!(!matches.is_empty());
    for lang in ["en", "hi", "hinglish", "unknown"] {
        let res = redact_with_language(&text, lang);
        assert_redaction_invariants(&text, lang, &matches, &res);
    }
    // A cue glued inside a word is deliberately not a cue (`tpinmpin1131`): the same
    // word-boundary rule keeps `spin2024` and `opinion1234` unredacted.
    assert!(detect("xtpinmpin1131 ").is_empty());
    assert!(!detect("mpin 1131").is_empty());
    assert!(!detect("mpin1131").is_empty());
}

#[test]
fn fuzz_smoke_sensitive_detector_enforces_bounds_and_redaction_invariants() {
    let curated = [
        "",
        "\0",
        "मेरा आधार 9999 9999 9999 और ओटीपी 123456 है",
        "PAN ABCDE1234F card 4111-1111-1111-1111 IFSC SBIN0001234 a/c 123456789012",
        "UPI PIN 4321 मत बताना OTP 987654",
        "Devanagari digits १२३४५६७८९०१२",
        "Wings 🪽 emoji boundary 4111111111111111 🪽",
        &"0".repeat(2048),
    ];

    let mut rng = SplitMix64(0x9e37_f00d_u64);
    let mut inputs: Vec<String> = curated.iter().map(|s| (*s).to_string()).collect();
    for _ in 0..500 {
        inputs.push(rng.next_adversarial_text(32));
        let raw = rng.next_bytes(160);
        inputs.push(String::from_utf8_lossy(&raw).into_owned());
    }

    for text in &inputs {
        let matches = detect(text);
        let mut prev_end = 0usize;
        for m in &matches {
            assert!(m.start < m.end);
            assert!(m.end <= text.len());
            assert!(m.start >= prev_end);
            assert!(text.is_char_boundary(m.start));
            assert!(text.is_char_boundary(m.end));
            prev_end = m.end;
        }

        let res_default = redact(text);
        assert_eq!(res_default.matches, matches);

        for lang in ["en", "hi", "hinglish", "other"] {
            let res = redact_with_language(text, lang);
            assert_redaction_invariants(text, lang, &matches, &res);
        }

        let _ = verhoeff_valid(text);
        let _ = luhn_valid(text);
    }
}

#[test]
fn fuzz_smoke_ffi_json_models_and_engine_validation() {
    let mut engine = Engine::open(":memory:").unwrap();
    let mut rng = SplitMix64(0xdead_beef_1234_u64);

    let malformed_json_cases: &[&[u8]] = &[
        b"",
        b"{",
        b"null",
        b"[]",
        b"{\"name\":\"\\u0000\"}",
        b"{\"brief_time_minutes\":99999}",
        b"{\"kind\":\"daily\",\"hour\":255,\"minute\":255}",
        b"{\"timezone\":\"Invalid/Zone\",\"brief_enabled\":true}",
        &[0xff, 0xfe, 0xfd, 0x00, b'{'],
    ];

    for &raw in malformed_json_cases {
        let _ = serde_json::from_slice::<Value>(raw);
        let _ = serde_json::from_slice::<CompanionInput>(raw);
        let _ = serde_json::from_slice::<MemoryInput>(raw);
        if let Ok(settings) = serde_json::from_slice::<Settings>(raw) {
            let _ = engine.save_settings(settings);
        }
        if let Ok(comp) = serde_json::from_slice::<CompanionInput>(raw) {
            let _ = engine.save_companion(comp);
        }
        if let Ok(mem) = serde_json::from_slice::<MemoryInput>(raw) {
            let _ = engine.save_memory(mem);
        }
    }

    for _ in 0..400 {
        let raw = rng.next_bytes(256);
        let _ = serde_json::from_slice::<Value>(&raw);
        let _ = serde_json::from_slice::<CompanionInput>(&raw);
        let _ = serde_json::from_slice::<MemoryInput>(&raw);
        let _ = serde_json::from_slice::<Settings>(&raw);
        let _ = serde_json::from_slice::<wingman_core::schedule::TaskProposal>(&raw);
    }
}

#[test]
fn fuzz_smoke_restore_preview_never_panics_on_arbitrary_or_mutated_exports() {
    use wingman_core::restore::RestoreOptions;

    let engine = Engine::open(":memory:").unwrap();
    let opts = [
        RestoreOptions {
            replace_profile: false,
        },
        RestoreOptions {
            replace_profile: true,
        },
    ];
    let valid = serde_json::to_vec(&engine.export().unwrap()).unwrap();
    // The fixture itself must be acceptable so the mutations below start from a real export.
    assert!(engine.restore_preview(&valid, &opts[0]).is_ok());

    let curated: [&[u8]; 9] = [
        b"",
        b"{",
        b"null",
        b"[]",
        b"{\"schema_version\":1}",
        b"{\"schema_version\":99999999999999999999}",
        b"{\"schema_version\":1,\"credentials_included\":false}",
        &[0xff, 0xfe, 0x00, b'{'],
        &[b'['; 4096],
    ];
    for raw in curated {
        for o in &opts {
            let _ = engine.restore_preview(raw, o);
        }
    }

    let mut rng = SplitMix64(0x7e57_0e55_u64);
    for _ in 0..400 {
        let mut doc = valid.clone();
        for _ in 0..(1 + rng.next_u64() % 6) {
            if doc.is_empty() {
                break;
            }
            let i = (rng.next_u64() as usize) % doc.len();
            match rng.next_u64() % 3 {
                0 => doc[i] = rng.next_u64() as u8,
                1 => {
                    doc.remove(i);
                }
                _ => doc.insert(i, rng.next_u64() as u8),
            }
        }
        let _ = engine.restore_preview(&doc, &opts[(rng.next_u64() % 2) as usize]);
        let raw = rng.next_bytes(256);
        let _ = engine.restore_preview(&raw, &opts[(rng.next_u64() % 2) as usize]);
    }
}
