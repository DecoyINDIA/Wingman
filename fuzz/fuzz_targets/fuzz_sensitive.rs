#![no_main]

use libfuzzer_sys::fuzz_target;
use wingman_core::sensitive::{detect, luhn_valid, redact, redact_with_language, verhoeff_valid};

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let matches = detect(&text);

    let mut prev_end = 0usize;
    for m in &matches {
        assert!(m.start < m.end);
        assert!(m.end <= text.len());
        assert!(m.start >= prev_end);
        assert!(text.is_char_boundary(m.start));
        assert!(text.is_char_boundary(m.end));
        prev_end = m.end;
    }

    let _ = redact(&text);
    for lang in ["en", "hi", "hinglish", "unknown"] {
        let res = redact_with_language(&text, lang);
        let debug = format!("{res:?}");
        for m in &matches {
            let raw = &text[m.start..m.end];
            if raw.len() >= 4 {
                assert!(!debug.contains(raw));
            }
        }
    }

    let _ = verhoeff_valid(&text);
    let _ = luhn_valid(&text);
});
