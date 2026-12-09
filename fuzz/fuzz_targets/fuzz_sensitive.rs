#![no_main]

use libfuzzer_sys::fuzz_target;
use wingman_core::sensitive::{
    detect, luhn_valid, notice_for_kinds, redact, redact_with_language, verhoeff_valid,
};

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

    assert_eq!(redact(&text).matches, matches);
    for lang in ["en", "hi", "hinglish", "unknown"] {
        let res = redact_with_language(&text, lang);
        assert_eq!(res.matches, matches);
        // Every detected span is replaced by its placeholder and nothing else changes.
        let mut expected = String::with_capacity(text.len());
        let mut cursor = 0usize;
        for m in &matches {
            expected.push_str(&text[cursor..m.start]);
            expected.push_str(m.kind.placeholder());
            cursor = m.end;
        }
        expected.push_str(&text[cursor..]);
        assert_eq!(res.redacted, expected);
        // Debug carries only derived counts. Exact shape, not substring absence:
        // a length such as 1131 can legitimately equal a redacted 4-digit PIN.
        assert_eq!(
            format!("{res:?}"),
            format!(
                "RedactionResult {{ redacted_len: {}, match_count: {}, kinds: {:?}, has_notice: {} }}",
                res.redacted.len(),
                res.matches.len(),
                res.kinds,
                res.notice.is_some()
            )
        );
        assert_eq!(res.notice, notice_for_kinds(&res.kinds, lang));
    }

    let _ = verhoeff_valid(&text);
    let _ = luhn_valid(&text);
});
