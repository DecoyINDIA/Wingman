//! Deterministic sensitive-pattern detector and redactor for Indian IDs, payment data,
//! OTPs, and UPI PINs across English, Hindi, and Hinglish.
//!
//! Matched raw spans are never stored in match metadata, notices, logs, or errors.

use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::fmt;

pub const PLACEHOLDER_AADHAAR: &str = "[AADHAAR]";
pub const PLACEHOLDER_PAN: &str = "[PAN]";
pub const PLACEHOLDER_CARD: &str = "[CARD]";
pub const PLACEHOLDER_BANK_ACCOUNT: &str = "[BANK_ACCOUNT]";
pub const PLACEHOLDER_IFSC: &str = "[IFSC]";
pub const PLACEHOLDER_OTP: &str = "[OTP]";
pub const PLACEHOLDER_UPI_PIN: &str = "[UPI_PIN]";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensitiveKind {
    Aadhaar,
    Pan,
    Card,
    BankAccount,
    Ifsc,
    Otp,
    UpiPin,
}

impl SensitiveKind {
    pub fn placeholder(self) -> &'static str {
        match self {
            Self::Aadhaar => PLACEHOLDER_AADHAAR,
            Self::Pan => PLACEHOLDER_PAN,
            Self::Card => PLACEHOLDER_CARD,
            Self::BankAccount => PLACEHOLDER_BANK_ACCOUNT,
            Self::Ifsc => PLACEHOLDER_IFSC,
            Self::Otp => PLACEHOLDER_OTP,
            Self::UpiPin => PLACEHOLDER_UPI_PIN,
        }
    }

    fn label_en(self) -> &'static str {
        match self {
            Self::Aadhaar => "Aadhaar",
            Self::Pan => "PAN",
            Self::Card => "card number",
            Self::BankAccount => "bank account",
            Self::Ifsc => "IFSC",
            Self::Otp => "OTP",
            Self::UpiPin => "UPI PIN",
        }
    }

    fn label_hi(self) -> &'static str {
        match self {
            Self::Aadhaar => "आधार",
            Self::Pan => "पैन",
            Self::Card => "कार्ड नंबर",
            Self::BankAccount => "बैंक खाता",
            Self::Ifsc => "IFSC",
            Self::Otp => "ओटीपी",
            Self::UpiPin => "UPI पिन",
        }
    }

    fn label_hinglish(self) -> &'static str {
        match self {
            Self::Aadhaar => "Aadhaar",
            Self::Pan => "PAN",
            Self::Card => "card number",
            Self::BankAccount => "bank account",
            Self::Ifsc => "IFSC",
            Self::Otp => "OTP",
            Self::UpiPin => "UPI PIN",
        }
    }
}

/// Byte offsets of a detected span. Never holds the raw matched substring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SensitiveMatch {
    pub kind: SensitiveKind,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactionResult {
    pub redacted: String,
    pub matches: Vec<SensitiveMatch>,
    pub kinds: Vec<SensitiveKind>,
    pub notice: Option<String>,
}

impl fmt::Debug for RedactionResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RedactionResult")
            .field("redacted_len", &self.redacted.len())
            .field("match_count", &self.matches.len())
            .field("kinds", &self.kinds)
            .field("has_notice", &self.notice.is_some())
            .finish()
    }
}

/// Validates a string of 1+ ASCII or Devanagari digits using the exact Verhoeff checksum.
pub fn verhoeff_valid(digits: &str) -> bool {
    let Ok(parsed) = parse_digits(digits) else {
        return false;
    };
    !parsed.is_empty() && verhoeff_digits_valid(&parsed)
}

/// Computes the Verhoeff check digit for a non-empty string of payload digits.
pub fn verhoeff_check_digit(payload: &str) -> Option<u8> {
    let parsed = parse_digits(payload).ok()?;
    if parsed.is_empty() {
        return None;
    }
    let mut c = 0usize;
    for (i, &digit) in parsed.iter().rev().enumerate() {
        c = VERHOEFF_D[c][VERHOEFF_P[(i + 1) % 8][digit as usize] as usize] as usize;
    }
    Some(VERHOEFF_INV[c])
}

/// Validates a string of 1+ ASCII or Devanagari digits using the Luhn checksum.
pub fn luhn_valid(digits: &str) -> bool {
    let Ok(parsed) = parse_digits(digits) else {
        return false;
    };
    !parsed.is_empty() && luhn_digits_valid(&parsed)
}

/// Computes the Luhn check digit for a non-empty string of payload digits.
pub fn luhn_check_digit(payload: &str) -> Option<u8> {
    let parsed = parse_digits(payload).ok()?;
    if parsed.is_empty() {
        return None;
    }
    let mut sum = 0u32;
    for (i, &digit) in parsed.iter().rev().enumerate() {
        let mut val = digit as u32;
        if i % 2 == 0 {
            val *= 2;
            if val > 9 {
                val -= 9;
            }
        }
        sum += val;
    }
    Some(((10 - (sum % 10)) % 10) as u8)
}

/// Detects all sensitive spans deterministically and returns sorted, non-overlapping spans.
pub fn detect(text: &str) -> Vec<SensitiveMatch> {
    if text.is_empty() {
        return Vec::new();
    }

    let mut candidates: Vec<(SensitiveMatch, u8)> = Vec::new();
    let ifsc_spans = detect_ifsc(text);
    for span in &ifsc_spans {
        candidates.push((*span, 80));
    }
    for span in detect_pan(text) {
        candidates.push((span, 80));
    }

    let runs = extract_digit_runs(text);
    for run in &runs {
        let digit_count = run.digits.len();

        // Card numbers: 13-19 digits passing Luhn, not all zeros.
        // If explicitly labeled as a bank account (and not labeled as a card), prefer BankAccount.
        if (13..=19).contains(&digit_count)
            && run.digits.iter().any(|&d| d != 0)
            && luhn_digits_valid(&run.digits)
        {
            let kind = if has_explicit_bank_account_cue(text, run.start)
                && !has_explicit_card_cue(text, run.start)
            {
                SensitiveKind::BankAccount
            } else {
                SensitiveKind::Card
            };
            candidates.push((
                SensitiveMatch {
                    kind,
                    start: run.start,
                    end: run.end,
                },
                100,
            ));
            continue;
        }

        // Aadhaar: 12 digits passing exact Verhoeff checksum.
        // If explicitly labeled as a bank account (with IFSC/account cue and no Aadhaar cue),
        // prefer classifying as BankAccount so the placeholder matches user intent.
        if digit_count == 12 && verhoeff_digits_valid(&run.digits) {
            let bank_ctx = has_explicit_bank_account_cue(text, run.start)
                && !has_explicit_aadhaar_cue(text, run.start);
            if bank_ctx {
                candidates.push((
                    SensitiveMatch {
                        kind: SensitiveKind::BankAccount,
                        start: run.start,
                        end: run.end,
                    },
                    90,
                ));
            } else {
                candidates.push((
                    SensitiveMatch {
                        kind: SensitiveKind::Aadhaar,
                        start: run.start,
                        end: run.end,
                    },
                    90,
                ));
            }
            continue;
        }

        // Bank account: 9-18 digits paired with an IFSC or explicit bank account context.
        if (9..=18).contains(&digit_count) && is_bank_account_candidate(text, run, &ifsc_spans) {
            candidates.push((
                SensitiveMatch {
                    kind: SensitiveKind::BankAccount,
                    start: run.start,
                    end: run.end,
                },
                70,
            ));
        }
    }

    // OTP and UPI PIN phrasing (supports digits separated by space/hyphen or glued to cue).
    for span in detect_pin_and_otp(text, &runs) {
        let priority = match span.kind {
            SensitiveKind::UpiPin => 65,
            SensitiveKind::Otp => 60,
            _ => 50,
        };
        candidates.push((span, priority));
    }

    resolve_overlaps(candidates)
}

/// Redacts all detected sensitive spans using typed placeholders and builds a user notice.
pub fn redact(text: &str) -> RedactionResult {
    redact_with_language(text, "en")
}

/// Redacts all detected sensitive spans and formats the user-facing notice in `language` (`en`, `hi`, `hinglish`).
pub fn redact_with_language(text: &str, language: &str) -> RedactionResult {
    let matches = detect(text);
    if matches.is_empty() {
        return RedactionResult {
            redacted: text.to_owned(),
            matches,
            kinds: Vec::new(),
            notice: None,
        };
    }

    let mut redacted = String::with_capacity(text.len());
    let mut cursor = 0usize;
    let mut kind_set = BTreeSet::new();
    for m in &matches {
        redacted.push_str(&text[cursor..m.start]);
        redacted.push_str(m.kind.placeholder());
        cursor = m.end;
        kind_set.insert(m.kind);
    }
    redacted.push_str(&text[cursor..]);

    let kinds: Vec<SensitiveKind> = kind_set.into_iter().collect();
    let notice = notice_for_kinds(&kinds, language);
    RedactionResult {
        redacted,
        matches,
        kinds,
        notice,
    }
}

/// Builds a user-facing redaction notice without leaking any matched raw content.
pub fn notice_for_kinds(kinds: &[SensitiveKind], language: &str) -> Option<String> {
    if kinds.is_empty() {
        return None;
    }
    let lang = language.trim().to_ascii_lowercase();
    match lang.as_str() {
        "hi" | "hindi" | "hi-in" | "hi_in" => {
            let labels: Vec<&str> = kinds.iter().map(|k| k.label_hi()).collect();
            Some(format!(
                "संवेदनशील जानकारी ({}) को बाहर भेजने से पहले छिपा दिया गया है।",
                labels.join(", ")
            ))
        }
        "hinglish" | "hi-latn" | "hi_latn" => {
            let labels: Vec<&str> = kinds.iter().map(|k| k.label_hinglish()).collect();
            Some(format!(
                "Sensitive details ({}) ko remote request bhejne se pehle redact kar diya gaya hai.",
                labels.join(", ")
            ))
        }
        _ => {
            let labels: Vec<&str> = kinds.iter().map(|k| k.label_en()).collect();
            Some(format!(
                "Sensitive details ({}) were detected and redacted before sending remotely.",
                labels.join(", ")
            ))
        }
    }
}

const VERHOEFF_D: [[u8; 10]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
    [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
    [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
    [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
    [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
    [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
    [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
    [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];

const VERHOEFF_P: [[u8; 10]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
    [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
    [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
    [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
    [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
    [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
    [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];

const VERHOEFF_INV: [u8; 10] = [0, 4, 3, 2, 1, 5, 6, 7, 8, 9];

fn digit_value(ch: char) -> Option<u8> {
    if ch.is_ascii_digit() {
        Some((ch as u8) - b'0')
    } else if ('\u{0966}'..='\u{096F}').contains(&ch) {
        Some((ch as u32 - 0x0966) as u8)
    } else {
        None
    }
}

fn parse_digits(s: &str) -> Result<Vec<u8>, ()> {
    let mut out = Vec::with_capacity(s.len());
    for ch in s.chars() {
        out.push(digit_value(ch).ok_or(())?);
    }
    Ok(out)
}

fn verhoeff_digits_valid(digits: &[u8]) -> bool {
    let mut c = 0usize;
    for (i, &digit) in digits.iter().rev().enumerate() {
        c = VERHOEFF_D[c][VERHOEFF_P[i % 8][digit as usize] as usize] as usize;
    }
    c == 0
}

fn luhn_digits_valid(digits: &[u8]) -> bool {
    let mut sum = 0u32;
    for (i, &digit) in digits.iter().rev().enumerate() {
        let mut val = digit as u32;
        if i % 2 == 1 {
            val *= 2;
            if val > 9 {
                val -= 9;
            }
        }
        sum += val;
    }
    sum.is_multiple_of(10)
}

fn resolve_overlaps(mut candidates: Vec<(SensitiveMatch, u8)>) -> Vec<SensitiveMatch> {
    candidates.sort_by_key(|(m, prio)| (Reverse(*prio), m.start, Reverse(m.end - m.start)));
    let mut accepted: Vec<SensitiveMatch> = Vec::new();
    for (cand, _) in candidates {
        if accepted
            .iter()
            .any(|a| cand.start < a.end && a.start < cand.end)
        {
            continue;
        }
        accepted.push(cand);
    }
    accepted.sort_by_key(|m| (m.start, m.end));
    accepted
}

fn prev_char(text: &str, byte_idx: usize) -> Option<char> {
    text[..byte_idx].chars().next_back()
}

fn next_char(text: &str, byte_idx: usize) -> Option<char> {
    text[byte_idx..].chars().next()
}

fn is_devanagari_char(ch: char) -> bool {
    ('\u{0900}'..='\u{097F}').contains(&ch) && !matches!(ch, '\u{0964}' | '\u{0965}' | '\u{0970}')
}

fn is_word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || is_devanagari_char(ch)
}

fn detect_pan(text: &str) -> Vec<SensitiveMatch> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i + 10 <= bytes.len() {
        if !text.is_char_boundary(i) {
            i += 1;
            continue;
        }
        let slice = &bytes[i..i + 10];
        let valid_shape = slice[..5].iter().all(|b| b.is_ascii_alphabetic())
            && slice[5..9].iter().all(|b| b.is_ascii_digit())
            && slice[9].is_ascii_alphabetic();
        if valid_shape
            && !prev_char(text, i).is_some_and(is_word_char)
            && !next_char(text, i + 10).is_some_and(is_word_char)
        {
            out.push(SensitiveMatch {
                kind: SensitiveKind::Pan,
                start: i,
                end: i + 10,
            });
            i += 10;
            continue;
        }
        i += 1;
    }
    out
}

fn detect_ifsc(text: &str) -> Vec<SensitiveMatch> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i + 11 <= bytes.len() {
        if !text.is_char_boundary(i) {
            i += 1;
            continue;
        }
        let slice = &bytes[i..i + 11];
        let valid_shape = slice[..4].iter().all(|b| b.is_ascii_alphabetic())
            && slice[4] == b'0'
            && slice[5..11].iter().all(|b| b.is_ascii_alphanumeric());
        if valid_shape
            && !prev_char(text, i).is_some_and(is_word_char)
            && !next_char(text, i + 11).is_some_and(is_word_char)
        {
            out.push(SensitiveMatch {
                kind: SensitiveKind::Ifsc,
                start: i,
                end: i + 11,
            });
            i += 11;
            continue;
        }
        i += 1;
    }
    out
}

#[derive(Clone, Debug)]
struct DigitRun {
    start: usize,
    end: usize,
    digits: Vec<u8>,
}

fn is_horizontal_ws(ch: char) -> bool {
    ch.is_whitespace() && !matches!(ch, '\n' | '\r')
}

fn is_cue_before_digits(text: &str, start: usize) -> bool {
    let prefix = &text[..start];
    let lower = prefix.to_ascii_lowercase();
    for cue in [
        "aadhaar",
        "aadhar",
        "uidai",
        "mastercard",
        "rupay",
        "credit",
        "debit",
        "visa",
        "card",
        "account",
        "acct",
        "khata",
        "a/c",
        "ac",
        "passcode",
        "upipin",
        "mpin",
        "tpin",
        "otp",
        "pin",
    ] {
        if lower.ends_with(cue) {
            let cue_start = start - cue.len();
            if text.is_char_boundary(cue_start)
                && !prev_char(text, cue_start).is_some_and(is_word_char)
            {
                return true;
            }
        }
    }
    false
}

fn is_cue_after_digits(text: &str, end: usize) -> bool {
    let suffix = &text[end..];
    let lower = suffix.to_ascii_lowercase();
    for cue in [
        "upipin", "mpin", "tpin", "otp", "pin", "aadhaar", "aadhar", "card",
    ] {
        if lower.starts_with(cue) {
            let cue_end = end + cue.len();
            if text.is_char_boundary(cue_end) && !next_char(text, cue_end).is_some_and(is_word_char)
            {
                return true;
            }
        }
    }
    false
}

/// Extracts candidate numeric runs allowing horizontal whitespace, hyphens, or dot group
/// separators inside grouped numbers (e.g. `1234  5678  9012`, `4532 - 0151 - 1283 - 0366`,
/// `4532.0151.1283.0366`) while keeping separate ungrouped numbers and IPv4/decimal values apart.
fn extract_digit_runs(text: &str) -> Vec<DigitRun> {
    #[derive(Clone)]
    struct Group {
        start: usize,
        end: usize,
        digits: Vec<u8>,
    }

    let mut groups: Vec<Group> = Vec::new();
    let mut iter = text.char_indices().peekable();
    while let Some((idx, ch)) = iter.next() {
        let Some(first_digit) = digit_value(ch) else {
            continue;
        };
        let start = idx;
        let mut end = idx + ch.len_utf8();
        let mut digits = vec![first_digit];
        while let Some(&(n_idx, n_ch)) = iter.peek() {
            if let Some(d) = digit_value(n_ch) {
                digits.push(d);
                end = n_idx + n_ch.len_utf8();
                iter.next();
            } else {
                break;
            }
        }
        groups.push(Group { start, end, digits });
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum SepKind {
        Whitespace,
        Hyphen,
        Dot,
    }

    fn classify_gap(gap: &str) -> Option<SepKind> {
        if gap.is_empty() || gap.chars().count() > 3 {
            return None;
        }
        let mut has_hyphen = false;
        let mut has_dot = false;
        let mut has_ws = false;
        for ch in gap.chars() {
            if is_horizontal_ws(ch) {
                has_ws = true;
            } else if ch == '-' && !has_hyphen && !has_dot {
                has_hyphen = true;
            } else if ch == '.' && !has_dot && !has_hyphen && !has_ws {
                has_dot = true;
            } else {
                return None;
            }
        }
        if has_dot {
            Some(SepKind::Dot)
        } else if has_hyphen {
            Some(SepKind::Hyphen)
        } else if has_ws {
            Some(SepKind::Whitespace)
        } else {
            None
        }
    }

    let mut runs = Vec::new();
    let mut i = 0usize;
    while i < groups.len() {
        let mut j = i;
        let mut running_digits = groups[i].digits.len();
        let mut saw_dot = false;
        let mut saw_non_dot = false;
        while j + 1 < groups.len() {
            let cur = &groups[j];
            let nxt = &groups[j + 1];
            let gap = &text[cur.end..nxt.start];
            let Some(kind) = classify_gap(gap) else {
                break;
            };
            match kind {
                SepKind::Dot => {
                    if saw_non_dot {
                        break;
                    }
                    saw_dot = true;
                }
                SepKind::Whitespace | SepKind::Hyphen => {
                    if saw_dot {
                        break;
                    }
                    saw_non_dot = true;
                }
            }
            if kind == SepKind::Whitespace
                && (running_digits + nxt.digits.len() > 19
                    || (cur.digits.len() >= 10 && nxt.digits.len() >= 6))
            {
                break;
            }
            running_digits += nxt.digits.len();
            j += 1;
        }

        // Prevent decimal numbers like `1234567890.12` or IPv4 dotted quads from matching.
        if saw_dot {
            let group_count = j - i + 1;
            let is_ipv4_quad = group_count == 4
                && groups[i..=j].iter().all(|g| {
                    (1..=3).contains(&g.digits.len()) && {
                        let val = g.digits.iter().fold(0u16, |acc, &d| acc * 10 + d as u16);
                        val <= 255
                    }
                });
            if group_count < 3 || is_ipv4_quad {
                j = i;
            }
        }

        let start = groups[i].start;
        let end = groups[j].end;
        let left_ok = !prev_char(text, start).is_some_and(|c| c.is_ascii_alphanumeric())
            || is_cue_before_digits(text, start);
        let right_ok = !next_char(text, end).is_some_and(|c| c.is_ascii_alphanumeric())
            || is_cue_after_digits(text, end);
        if left_ok && right_ok {
            let mut combined = Vec::new();
            for g in &groups[i..=j] {
                combined.extend_from_slice(&g.digits);
            }
            runs.push(DigitRun {
                start,
                end,
                digits: combined,
            });
        }
        i = j + 1;
    }
    runs
}

fn clause_window_before(text: &str, pos: usize, max_bytes: usize) -> &str {
    let mut start = pos.saturating_sub(max_bytes);
    while start < pos && !text.is_char_boundary(start) {
        start += 1;
    }
    let slice = &text[start..pos];
    if let Some((rel, ch)) = slice
        .char_indices()
        .rfind(|&(_, c)| matches!(c, '.' | '!' | '?' | '\n' | '\r' | '।' | '॥'))
    {
        &slice[rel + ch.len_utf8()..]
    } else {
        slice
    }
}

fn clause_window_after(text: &str, pos: usize, max_bytes: usize) -> &str {
    let mut end = pos.saturating_add(max_bytes).min(text.len());
    while end > pos && !text.is_char_boundary(end) {
        end -= 1;
    }
    let slice = &text[pos..end];
    if let Some(rel) = slice.find(['.', '!', '?', '\n', '\r', '।', '॥']) {
        &slice[..rel]
    } else {
        slice
    }
}

fn contains_ascii_phrase_ci(haystack: &str, phrase: &str) -> bool {
    let h = haystack.as_bytes();
    let p = phrase.as_bytes();
    if p.is_empty() || h.len() < p.len() {
        return false;
    }
    for i in 0..=(h.len() - p.len()) {
        if !haystack.is_char_boundary(i) || !haystack.is_char_boundary(i + p.len()) {
            continue;
        }
        if h[i..i + p.len()].eq_ignore_ascii_case(p) {
            let left_ok = !prev_char(haystack, i).is_some_and(is_word_char);
            let right_ok = !next_char(haystack, i + p.len()).is_some_and(is_word_char);
            if left_ok && right_ok {
                return true;
            }
        }
    }
    false
}

fn contains_phrase(haystack: &str, phrase: &str) -> bool {
    if phrase.is_ascii() {
        contains_ascii_phrase_ci(haystack, phrase)
    } else {
        let mut search_from = 0usize;
        while let Some(rel) = haystack[search_from..].find(phrase) {
            let idx = search_from + rel;
            let end = idx + phrase.len();
            let left_ok = !prev_char(haystack, idx).is_some_and(is_word_char);
            let right_ok = !next_char(haystack, end).is_some_and(is_word_char);
            if left_ok && right_ok {
                return true;
            }
            search_from = idx + phrase.chars().next().map_or(1, char::len_utf8);
        }
        false
    }
}

fn has_explicit_aadhaar_cue(text: &str, start: usize) -> bool {
    let before = clause_window_before(text, start, 40);
    ["aadhaar", "aadhar", "uidai", "आधार"]
        .iter()
        .any(|cue| contains_phrase(before, cue))
}

fn has_explicit_card_cue(text: &str, start: usize) -> bool {
    let before = clause_window_before(text, start, 40);
    [
        "card",
        "visa",
        "mastercard",
        "rupay",
        "debit",
        "credit",
        "कार्ड",
    ]
    .iter()
    .any(|cue| contains_phrase(before, cue))
}

fn has_explicit_bank_account_cue(text: &str, start: usize) -> bool {
    let before = clause_window_before(text, start, 48);
    let has_ac_slash = before.to_ascii_lowercase().contains("a/c");
    has_ac_slash
        || [
            "bank account",
            "account number",
            "account no",
            "acct no",
            "acct",
            "acc no",
            "account",
            "ac no",
            "khata",
            "खाता",
            "बैंक खाता",
        ]
        .iter()
        .any(|cue| contains_phrase(before, cue))
}

fn has_phone_cue(text: &str, start: usize) -> bool {
    let before = clause_window_before(text, start, 32);
    [
        "phone",
        "mobile",
        "mob",
        "call",
        "whatsapp",
        "फ़ोन",
        "फोन",
        "मोबाइल",
    ]
    .iter()
    .any(|cue| contains_phrase(before, cue))
}

fn is_bank_account_candidate(text: &str, run: &DigitRun, ifsc_spans: &[SensitiveMatch]) -> bool {
    if has_explicit_aadhaar_cue(text, run.start) {
        return false;
    }
    if has_explicit_bank_account_cue(text, run.start) {
        let immediate_phone = has_phone_cue(text, run.start)
            && clause_window_before(text, run.start, 14)
                .trim_end()
                .to_ascii_lowercase()
                .split_whitespace()
                .last()
                .is_some_and(|w| {
                    matches!(
                        w.trim_end_matches(':'),
                        "phone" | "mobile" | "mob" | "call" | "whatsapp"
                    )
                });
        return !immediate_phone;
    }
    if has_phone_cue(text, run.start) {
        return false;
    }
    // Paired with an IFSC within 180 bytes in either direction.
    ifsc_spans.iter().any(|ifsc| {
        let dist = if ifsc.end <= run.start {
            run.start - ifsc.end
        } else {
            ifsc.start.saturating_sub(run.end)
        };
        dist <= 180
    })
}

fn find_phrase_positions(
    haystack: &str,
    phrase: &str,
    attached_digits_ok: bool,
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    if phrase.is_ascii() {
        let h = haystack.as_bytes();
        let p = phrase.as_bytes();
        if p.is_empty() || h.len() < p.len() {
            return out;
        }
        for i in 0..=(h.len() - p.len()) {
            if !haystack.is_char_boundary(i) || !haystack.is_char_boundary(i + p.len()) {
                continue;
            }
            if h[i..i + p.len()].eq_ignore_ascii_case(p) {
                let left_ch = prev_char(haystack, i);
                let left_ok = match left_ch {
                    Some(c) if attached_digits_ok && digit_value(c).is_some() => true,
                    Some(c) => !is_word_char(c),
                    None => true,
                };
                let right_ch = next_char(haystack, i + p.len());
                let right_ok = match right_ch {
                    Some(c) if attached_digits_ok && digit_value(c).is_some() => true,
                    Some(c) => !is_word_char(c),
                    None => true,
                };
                if left_ok && right_ok {
                    out.push((i, i + p.len()));
                }
            }
        }
    } else {
        let mut search_from = 0usize;
        while let Some(rel) = haystack[search_from..].find(phrase) {
            let idx = search_from + rel;
            let end = idx + phrase.len();
            let left_ch = prev_char(haystack, idx);
            let left_ok = match left_ch {
                Some(c) if attached_digits_ok && digit_value(c).is_some() => true,
                Some(c) => !is_word_char(c),
                None => true,
            };
            let right_ch = next_char(haystack, end);
            let right_ok = match right_ch {
                Some(c) if attached_digits_ok && digit_value(c).is_some() => true,
                Some(c) => !is_word_char(c),
                None => true,
            };
            if left_ok && right_ok {
                out.push((idx, end));
            }
            search_from = idx + phrase.chars().next().map_or(1, char::len_utf8);
        }
    }
    out
}

fn is_postal_pin_context(text: &str, cue_start: usize, cue_end: usize) -> bool {
    let before = clause_window_before(text, cue_start, 24);
    let after = clause_window_after(text, cue_end, 24);
    let after_trim = after.trim_start();
    if after_trim.to_ascii_lowercase().starts_with("code") || after_trim.starts_with("कोड") {
        return true;
    }
    ["postal", "zip", "area", "डाक"]
        .iter()
        .any(|w| contains_phrase(before, w))
}

fn is_currency_amount(text: &str, run: &DigitRun) -> bool {
    let mut start = run.start.saturating_sub(16);
    while start < run.start && !text.is_char_boundary(start) {
        start += 1;
    }
    let raw_before = &text[start..run.start];
    let before = if let Some((rel, ch)) = raw_before
        .char_indices()
        .rfind(|&(_, c)| matches!(c, '!' | '?' | '\n' | '\r' | '।' | '॥'))
    {
        &raw_before[rel + ch.len_utf8()..]
    } else {
        raw_before
    };
    let after = clause_window_after(text, run.end, 16);
    let before_trim = before.trim_end();
    let after_trim = after.trim_start();

    let before_currency = before_trim.ends_with('₹')
        || ["rs.", "rs", "inr"].iter().any(|tok| {
            let len = tok.len();
            if before_trim.len() < len {
                return false;
            }
            let split_at = before_trim.len() - len;
            before_trim.is_char_boundary(split_at)
                && before_trim[split_at..].eq_ignore_ascii_case(tok)
                && !prev_char(before_trim, split_at).is_some_and(is_word_char)
        });

    let after_currency = after_trim.starts_with('₹')
        || ["rupees", "rupee", "rs.", "rs", "inr", "रुपये", "रुपए"]
            .iter()
            .any(|tok| {
                let len = tok.len();
                if after_trim.len() < len {
                    return false;
                }
                after_trim.is_char_boundary(len)
                    && (if tok.is_ascii() {
                        after_trim[..len].eq_ignore_ascii_case(tok)
                    } else {
                        &after_trim[..len] == *tok
                    })
                    && !next_char(after_trim, len).is_some_and(is_word_char)
            });

    before_currency || after_currency
}

fn detect_pin_and_otp(text: &str, runs: &[DigitRun]) -> Vec<SensitiveMatch> {
    let otp_cues = [
        "one time password",
        "one-time password",
        "onetime password",
        "verification code",
        "security code",
        "passcode",
        "auth code",
        "login code",
        "2fa code",
        "otp",
        "ओटीपी",
        "वन टाइम पासवर्ड",
        "सत्यापन कोड",
        "पुष्टिकरण कोड",
    ];
    let upi_specific_cues = [
        "upi pin",
        "upi-pin",
        "upi_pin",
        "upipin",
        "mpin",
        "m-pin",
        "tpin",
        "t-pin",
        "atm pin",
        "debit pin",
        "card pin",
        "bank pin",
        "wallet pin",
        "यूपीआई पिन",
        "एमपिन",
        "टीपिन",
        "एटीएम पिन",
    ];
    let generic_pin_cues = ["pin", "पिन"];

    #[derive(Clone, Copy)]
    struct Cue {
        kind: SensitiveKind,
        start: usize,
        end: usize,
        specific: bool,
    }

    let mut cues = Vec::new();
    for phrase in otp_cues {
        for (start, end) in find_phrase_positions(text, phrase, true) {
            cues.push(Cue {
                kind: SensitiveKind::Otp,
                start,
                end,
                specific: true,
            });
        }
    }
    for phrase in upi_specific_cues {
        for (start, end) in find_phrase_positions(text, phrase, true) {
            cues.push(Cue {
                kind: SensitiveKind::UpiPin,
                start,
                end,
                specific: true,
            });
        }
    }
    for phrase in generic_pin_cues {
        for (start, end) in find_phrase_positions(text, phrase, true) {
            if is_postal_pin_context(text, start, end) {
                continue;
            }
            cues.push(Cue {
                kind: SensitiveKind::UpiPin,
                start,
                end,
                specific: false,
            });
        }
    }

    if cues.is_empty() {
        return Vec::new();
    }

    // Also include digit sequences glued right after an OTP/PIN cue (e.g. `OTP482910`, `pin1234`),
    // because `extract_digit_runs` filters out ASCII-alpha-adjacent runs.
    let mut candidate_spans: Vec<(usize, usize, usize)> = runs
        .iter()
        .filter(|r| (4..=8).contains(&r.digits.len()) && !is_currency_amount(text, r))
        .map(|r| (r.start, r.end, r.digits.len()))
        .collect();

    for cue in &cues {
        if let Some(first) = next_char(text, cue.end)
            && digit_value(first).is_some()
        {
            let mut end = cue.end;
            let mut count = 0usize;
            for ch in text[cue.end..].chars() {
                if digit_value(ch).is_some() {
                    count += 1;
                    end += ch.len_utf8();
                } else {
                    break;
                }
            }
            if (4..=8).contains(&count)
                && !next_char(text, end).is_some_and(|c| c.is_ascii_alphanumeric())
            {
                candidate_spans.push((cue.end, end, count));
            }
        }
    }

    let mut out = Vec::new();
    for (d_start, d_end, d_len) in candidate_spans {
        let mut best: Option<(SensitiveKind, usize, bool)> = None;
        for cue in &cues {
            if cue.kind == SensitiveKind::UpiPin && !(4..=6).contains(&d_len) {
                continue;
            }
            if cue.kind == SensitiveKind::Otp && !(4..=8).contains(&d_len) {
                continue;
            }
            // Same clause check (no sentence terminator or newline between cue and digits).
            let (lo, hi) = if cue.end <= d_start {
                (cue.end, d_start)
            } else if d_end <= cue.start {
                (d_end, cue.start)
            } else {
                continue;
            };
            let between = &text[lo..hi];
            if between.contains(['.', '!', '?', '\n', '\r', '।', '॥']) {
                continue;
            }
            let max_gap = if cue.end <= d_start { 48 } else { 32 };
            let dist = hi - lo;
            if dist > max_gap {
                continue;
            }
            let replace = match best {
                None => true,
                Some((_, best_dist, best_spec)) => {
                    (cue.specific && !best_spec) || (cue.specific == best_spec && dist < best_dist)
                }
            };
            if replace {
                best = Some((cue.kind, dist, cue.specific));
            }
        }
        if let Some((kind, _, _)) = best {
            out.push(SensitiveMatch {
                kind,
                start: d_start,
                end: d_end,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verhoeff_and_luhn_known_vectors() {
        assert_eq!(verhoeff_check_digit("236"), Some(3));
        assert!(verhoeff_valid("2363"));
        assert!(!verhoeff_valid("2364"));
        assert!(!verhoeff_valid(""));
        assert!(!verhoeff_valid("12a4"));

        assert_eq!(luhn_check_digit("7992739871"), Some(3));
        assert!(luhn_valid("79927398713"));
        assert!(!luhn_valid("79927398714"));
    }

    #[test]
    fn redaction_result_debug_does_not_leak_raw_or_redacted_body() {
        let secret = "ABCDE1234F";
        let res = redact(&format!("My PAN is {secret}"));
        let dbg = format!("{res:?}");
        assert!(!dbg.contains(secret));
        assert!(dbg.contains("Pan"));
    }
}
