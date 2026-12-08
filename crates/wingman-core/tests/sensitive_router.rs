use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use wingman_core::router::{
    DEFAULT_OPENROUTER_DAILY_LIMIT, LimitReason, LocalFastPath, OnDeviceStatus,
    RedactedRemotePayload, RemoteRouteStatus, RemoteTransport, RouteError, RouteInput,
    RouteMessage, RouteOutcome, RoutePricing, RouteReason, Rung, SelectedRoute,
    classify_local_fast_path, dispatch_remote, route, route_with_context,
};
use wingman_core::sensitive::{
    SensitiveKind, detect, luhn_check_digit, luhn_valid, redact, redact_with_language,
    verhoeff_check_digit, verhoeff_valid,
};
use wingman_core::{
    CompanionInput, CoreError, Engine, Memory, MemoryInput, MemoryKind, Role, Settings,
};

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn gen_digit(&mut self) -> u8 {
        (self.next_u64() % 10) as u8
    }

    fn gen_digits(&mut self, len: usize) -> String {
        (0..len)
            .map(|_| char::from(b'0' + self.gen_digit()))
            .collect()
    }
}

fn to_devanagari(ascii_digits: &str) -> String {
    ascii_digits
        .chars()
        .map(|c| {
            if let Some(d) = c.to_digit(10) {
                char::from_u32(0x0966 + d).unwrap()
            } else {
                c
            }
        })
        .collect()
}

fn format_aadhaar(d12: &str, variant: usize) -> String {
    match variant % 5 {
        0 => d12.to_owned(),
        1 => format!("{} {} {}", &d12[0..4], &d12[4..8], &d12[8..12]),
        2 => format!("{}-{}-{}", &d12[0..4], &d12[4..8], &d12[8..12]),
        3 => format!("{}-{}", &d12[0..6], &d12[6..12]),
        _ => to_devanagari(&format!("{} {} {}", &d12[0..4], &d12[4..8], &d12[8..12])),
    }
}

fn format_card(digits: &str, variant: usize) -> String {
    match variant % 4 {
        0 => digits.to_owned(),
        1 => digits
            .as_bytes()
            .chunks(4)
            .map(|c| std::str::from_utf8(c).unwrap())
            .collect::<Vec<_>>()
            .join(" "),
        2 => digits
            .as_bytes()
            .chunks(4)
            .map(|c| std::str::from_utf8(c).unwrap())
            .collect::<Vec<_>>()
            .join("-"),
        _ => {
            let mid = digits.len() / 2;
            format!("{} {}", &digits[..mid], &digits[mid..])
        }
    }
}

#[derive(Default)]
struct MockRemoteRecorder {
    sent_bodies: Vec<String>,
}

impl RemoteTransport for MockRemoteRecorder {
    type Error = &'static str;

    fn send(&mut self, payload: &RedactedRemotePayload) -> Result<String, Self::Error> {
        let json = serde_json::to_string(payload).map_err(|_| "serialize failed")?;
        self.sent_bodies.push(json);
        Ok("ok".into())
    }
}

struct LoopbackHttpTransport {
    addr: std::net::SocketAddr,
}

impl RemoteTransport for LoopbackHttpTransport {
    type Error = std::io::Error;

    fn send(&mut self, payload: &RedactedRemotePayload) -> Result<String, Self::Error> {
        let body = serde_json::to_vec(payload).map_err(std::io::Error::other)?;
        let mut stream = std::net::TcpStream::connect(self.addr)?;
        let req = format!(
            "POST /api/v1/chat/completions HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(req.as_bytes())?;
        stream.write_all(&body)?;
        stream.flush()?;
        let mut resp = String::new();
        stream.read_to_string(&mut resp)?;
        Ok(resp)
    }
}

fn verified_free_remote() -> RemoteRouteStatus {
    RemoteRouteStatus {
        configured: true,
        allow_personal_data: true,
        pricing: RoutePricing::VerifiedZero,
        data_collection_denied: true,
        daily_requests_used: 0,
        daily_request_limit: DEFAULT_OPENROUTER_DAILY_LIMIT,
        limit_reached_from_provider: false,
    }
}

fn ready_device() -> OnDeviceStatus {
    OnDeviceStatus {
        installed: true,
        eligible: true,
    }
}

fn absent_device() -> OnDeviceStatus {
    OnDeviceStatus {
        installed: false,
        eligible: false,
    }
}

#[test]
fn property_aadhaar_verhoeff_valid_and_invalid_across_300_cases() {
    let mut rng = Rng(0xA4D4_AA41_2026_1208);

    for idx in 0..300 {
        let payload = rng.gen_digits(11);
        let check = verhoeff_check_digit(&payload).unwrap();
        let valid_12 = format!("{payload}{check}");
        assert!(verhoeff_valid(&valid_12));

        let formatted = format_aadhaar(&valid_12, idx);
        let text = format!("Mera aadhaar {formatted} verify karo");
        let res = redact(&text);
        assert_eq!(
            res.kinds,
            vec![SensitiveKind::Aadhaar],
            "expected Aadhaar match for case {idx}"
        );
        assert!(res.redacted.contains("[AADHAAR]"));
        assert!(!res.redacted.contains(&formatted));
        assert!(!res.redacted.contains(&valid_12));
        assert!(res.notice.is_some());

        // Single-digit mutation must fail Verhoeff and never be flagged as Aadhaar.
        let pos = idx % 12;
        let mut chars: Vec<u8> = valid_12.bytes().collect();
        chars[pos] = b'0' + (((chars[pos] - b'0') + 1 + (idx as u8 % 9)) % 10);
        let mutated = String::from_utf8(chars).unwrap();
        assert!(!verhoeff_valid(&mutated));
        let bad_formatted = format_aadhaar(&mutated, idx);
        let bad_matches = detect(&format!("Number {bad_formatted} check"));
        assert!(
            !bad_matches.iter().any(|m| m.kind == SensitiveKind::Aadhaar),
            "invalid Verhoeff {bad_formatted} must not match Aadhaar"
        );

        // Adjacent transposition (when digits differ) must also fail Verhoeff.
        let b = valid_12.as_bytes();
        if let Some(tpos) = (0..11).find(|&p| b[p] != b[p + 1]) {
            let mut transposed = b.to_vec();
            transposed.swap(tpos, tpos + 1);
            let t_str = String::from_utf8(transposed).unwrap();
            assert!(!verhoeff_valid(&t_str));
            assert!(
                detect(&format!("Ref {t_str}"))
                    .iter()
                    .all(|m| m.kind != SensitiveKind::Aadhaar)
            );
        }
    }
}

#[test]
fn property_card_luhn_valid_and_invalid_across_300_cases() {
    let mut rng = Rng(0xCA4D_1049_2026_1208);

    for idx in 0..300 {
        let len = 13 + (idx % 7); // 13..=19
        let mut payload = rng.gen_digits(len - 1);
        if payload.bytes().all(|b| b == b'0') {
            payload.replace_range(0..1, "4");
        }
        let check = luhn_check_digit(&payload).unwrap();
        let valid_card = format!("{payload}{check}");
        assert!(luhn_valid(&valid_card));

        let formatted = format_card(&valid_card, idx);
        let text = format!("Card {formatted} se payment mat karo");
        let res = redact(&text);
        assert!(
            res.kinds.contains(&SensitiveKind::Card),
            "expected Card match for length {len} case {idx}"
        );
        assert!(
            !res.kinds.contains(&SensitiveKind::Aadhaar),
            "Card must not also be sliced into Aadhaar"
        );
        assert!(res.redacted.contains("[CARD]"));
        assert!(!res.redacted.contains(&formatted));
        assert!(!res.redacted.contains(&valid_card));

        // Perturb the Luhn check digit -> must reject.
        let mut bad_bytes = valid_card.into_bytes();
        let last = bad_bytes.len() - 1;
        bad_bytes[last] = b'0' + (((bad_bytes[last] - b'0') + 1 + (idx as u8 % 9)) % 10);
        let invalid_card = String::from_utf8(bad_bytes).unwrap();
        assert!(!luhn_valid(&invalid_card));
        let bad_formatted = format_card(&invalid_card, idx);
        assert!(
            detect(&format!("Reference {bad_formatted}"))
                .iter()
                .all(|m| m.kind != SensitiveKind::Card && m.kind != SensitiveKind::Aadhaar),
            "invalid Luhn {bad_formatted} must not match Card or slice into Aadhaar"
        );
    }

    // All-zeros 16-digit string must not be flagged as a card.
    assert!(detect("0000 0000 0000 0000").is_empty());

    // Localized redaction notices never contain raw matched text.
    let card_num = "4532015112830366";
    let en = redact_with_language(&format!("Card {card_num}"), "en");
    let hi = redact_with_language(&format!("Card {card_num}"), "hi");
    let hinglish = redact_with_language(&format!("Card {card_num}"), "hinglish");
    assert!(en.notice.as_deref().unwrap().contains("card number"));
    assert!(hi.notice.as_deref().unwrap().contains("कार्ड नंबर"));
    assert!(hinglish.notice.as_deref().unwrap().contains("redact"));
    assert!(!hi.notice.unwrap().contains(card_num));
}

#[test]
fn pan_ifsc_bank_account_and_false_positive_defenses() {
    // Uppercase, lowercase, mixed-case PAN and IFSC.
    for text in [
        "My PAN is ABCDE1234F",
        "mera pan abcde1234f hai",
        "pan:AbCdE9876z.",
    ] {
        let res = redact(text);
        assert_eq!(res.kinds, vec![SensitiveKind::Pan]);
        assert!(res.redacted.contains("[PAN]"));
        assert!(!res.redacted.to_ascii_lowercase().contains("abcde"));
    }

    // Normal words / embedded tokens must not false-positive as PAN.
    for safe in [
        "Hello world from India 2026",
        "XABCDE1234F",
        "ABCDE1234FX",
        "ABCDE12345",
        "PAN card is mandatory for tax",
        "uuid 550e8400-e29b-41d4-a716-446655440000",
    ] {
        assert!(detect(safe).is_empty(), "false positive on `{safe}`");
    }

    // Bank account + IFSC pairs (EN, HI, Hinglish, lowercase IFSC).
    for (text, expected_acct, expected_ifsc) in [
        (
            "Account 918273645501 IFSC SBIN0001234",
            "918273645501",
            "SBIN0001234",
        ),
        (
            "ifsc: hdfc0000123, a/c no 12345678901",
            "12345678901",
            "hdfc0000123",
        ),
        (
            "Mera khata number 30981234567 hai aur ifsc utib0cch274",
            "30981234567",
            "utib0cch274",
        ),
        (
            "बैंक खाता 9876543210987 और IFSC ICIC0000456",
            "9876543210987",
            "ICIC0000456",
        ),
    ] {
        let res = redact(text);
        assert!(
            res.kinds.contains(&SensitiveKind::BankAccount),
            "missing bank account in `{text}`"
        );
        assert!(
            res.kinds.contains(&SensitiveKind::Ifsc),
            "missing IFSC in `{text}`"
        );
        assert!(res.redacted.contains("[BANK_ACCOUNT]"));
        assert!(res.redacted.contains("[IFSC]"));
        assert!(!res.redacted.contains(expected_acct));
        assert!(!res.redacted.contains(expected_ifsc));
    }

    // Ordinary phone number near IFSC or standalone must not trigger BankAccount.
    let phone_near_ifsc = redact("Phone: 9876543210, Branch IFSC: SBIN0001234");
    assert_eq!(phone_near_ifsc.kinds, vec![SensitiveKind::Ifsc]);
    assert!(phone_near_ifsc.redacted.contains("9876543210"));
    assert!(detect("Call me at 9876543210 tomorrow").is_empty());
}

#[test]
fn otp_and_upi_pin_en_hi_hinglish_and_pincode_guard() {
    let otp_cases = [
        ("Your OTP is 482910", "482910"),
        ("One time password: 556677", "556677"),
        ("Verification code 7391 for login", "7391"),
        ("482910 is your OTP", "482910"),
        ("OTP482910", "482910"),
        ("mera otp 849201 hai", "849201"),
        ("bhai otp 482 910 aaya", "482 910"),
        ("मेरा ओटीपी 918273 है", "918273"),
        ("ओटीपी ४८२९१० है", "४८२९१०"),
        ("सत्यापन कोड 123456 भेजें", "123456"),
    ];
    for (text, secret) in otp_cases {
        let res = redact(text);
        assert!(
            res.kinds.contains(&SensitiveKind::Otp),
            "expected OTP match in `{text}`"
        );
        assert!(res.redacted.contains("[OTP]"));
        assert!(!res.redacted.contains(secret));
    }

    let pin_cases = [
        ("My UPI PIN is 2580", "2580"),
        ("mpin: 123456", "123456"),
        ("tpin 9988", "9988"),
        ("pin1234", "1234"),
        ("mera upi pin 4321 hai", "4321"),
        ("यूपीआई पिन 2468 है", "2468"),
        ("मेरा पिन १२३४ है", "१२३४"),
        ("एमपिन 654321 मत बताना", "654321"),
    ];
    for (text, secret) in pin_cases {
        let res = redact(text);
        assert!(
            res.kinds.contains(&SensitiveKind::UpiPin),
            "expected UPI PIN match in `{text}`"
        );
        assert!(res.redacted.contains("[UPI_PIN]"));
        assert!(!res.redacted.contains(secret));
    }

    // Postal pin codes, currency amounts, sentence-separated years, and word substrings must not false-positive.
    for safe in [
        "My pincode is 560001",
        "Delivery pin code 110001",
        "मेरा पिन कोड 110001 है",
        "How does OTP security work?",
        "Spin the wheel 1234 times",
        "Never share your OTP. In 2026 we updated settings.",
    ] {
        assert!(detect(safe).is_empty(), "false positive on `{safe}`");
    }

    // Currency amount in the same sentence as UPI PIN must not be redacted as the PIN.
    let mixed = redact("Pay 1500 rupees using UPI PIN 4321");
    assert_eq!(mixed.kinds, vec![SensitiveKind::UpiPin]);
    assert!(mixed.redacted.contains("1500 rupees"));
    assert!(!mixed.redacted.contains("4321"));
}

#[test]
fn canary_zero_detected_spans_reach_mock_remote_http_transport() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        // Read headers
        let header_end;
        loop {
            let n = socket.read(&mut chunk).unwrap();
            assert!(n > 0);
            buf.extend_from_slice(&chunk[..n]);
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                header_end = pos + 4;
                break;
            }
        }
        let headers = String::from_utf8_lossy(&buf[..header_end]).into_owned();
        let content_len = headers
            .lines()
            .find_map(|line| {
                let (k, v) = line.split_once(':')?;
                k.eq_ignore_ascii_case("content-length")
                    .then(|| v.trim().parse::<usize>().unwrap())
            })
            .unwrap();
        while buf.len() < header_end + content_len {
            let n = socket.read(&mut chunk).unwrap();
            assert!(n > 0);
            buf.extend_from_slice(&chunk[..n]);
        }
        let raw_wire = String::from_utf8(buf).unwrap();
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
            .unwrap();
        raw_wire
    });

    // Generate valid Aadhaar and Card canaries deterministically.
    let aadhaar_payload = "23456789012";
    let aadhaar = format!(
        "{aadhaar_payload}{}",
        verhoeff_check_digit(aadhaar_payload).unwrap()
    );
    let aadhaar_spaced = format!("{} {} {}", &aadhaar[0..4], &aadhaar[4..8], &aadhaar[8..12]);
    let card_payload = "453201511283036";
    let card = format!("{card_payload}{}", luhn_check_digit(card_payload).unwrap());
    let card_dashed = format!(
        "{}-{}-{}-{}",
        &card[0..4],
        &card[4..8],
        &card[8..12],
        &card[12..16]
    );
    let pan_lower = "abcde1234f";
    let ifsc_lower = "sbin0001234";
    let bank_acct = "918273645501";
    let otp = "849201";
    let upi_pin = "2580";
    let sensitive_mem_canary = "CANARY_SECRET_MEMORY_DO_NOT_EGRESS_7741";

    let settings = Settings {
        remote_ai_enabled: true,
        free_only: true,
        prefer_on_device: false,
        keep_sensitive_local: false,
        language: "hinglish".into(),
        ..Settings::default()
    };
    let input = RouteInput {
        user_message: format!(
            "Check my Aadhaar {aadhaar_spaced}, card {card_dashed}, PAN {pan_lower}, account {bank_acct} IFSC {ifsc_lower}, otp {otp}, upi pin {upi_pin}"
        ),
        system_prompt: Some(format!("Prior note had PAN {pan_lower}")),
        conversation_messages: vec![RouteMessage {
            role: Role::User,
            content: format!("Earlier OTP was {otp}"),
        }],
        memories: vec![
            Memory {
                id: "m-safe".into(),
                kind: MemoryKind::Semantic,
                content: "Prefers concise Hinglish replies".into(),
                source: "user".into(),
                confidence: 1.0,
                confirmed: true,
                sensitive: false,
                pinned: false,
                created_at: 1,
                updated_at: 1,
                expires_at: None,
                archived: false,
                version: 1,
            },
            Memory {
                id: "m-sens".into(),
                kind: MemoryKind::Semantic,
                content: sensitive_mem_canary.into(),
                source: "user".into(),
                confidence: 1.0,
                confirmed: true,
                sensitive: true,
                pinned: false,
                created_at: 1,
                updated_at: 1,
                expires_at: None,
                archived: false,
                version: 1,
            },
        ],
        has_sensitive_memories: true,
        ..Default::default()
    };

    let outcome = route(&settings, &input, &absent_device(), &verified_free_remote()).unwrap();
    let RouteOutcome::Selected(ref sel) = outcome else {
        panic!("expected Rung2 selection");
    };
    assert_eq!(sel.rung, Rung::Rung2);
    assert!(sel.sensitive_detected);
    let notice = sel.notice.as_deref().unwrap();

    let mut transport = LoopbackHttpTransport { addr };
    let resp = dispatch_remote(&outcome, &mut transport).unwrap();
    assert!(resp.unwrap().contains("200 OK"));
    let captured_wire = server.join().unwrap();

    for canary in [
        aadhaar_spaced.as_str(),
        aadhaar.as_str(),
        card_dashed.as_str(),
        card.as_str(),
        pan_lower,
        ifsc_lower,
        bank_acct,
        otp,
        upi_pin,
        sensitive_mem_canary,
    ] {
        assert!(
            !captured_wire.contains(canary),
            "canary `{canary}` leaked to mock remote HTTP wire!"
        );
        assert!(
            !notice.contains(canary),
            "canary `{canary}` leaked into user notice!"
        );
    }

    for placeholder in [
        "[AADHAAR]",
        "[CARD]",
        "[PAN]",
        "[BANK_ACCOUNT]",
        "[IFSC]",
        "[OTP]",
        "[UPI_PIN]",
    ] {
        assert!(
            captured_wire.contains(placeholder),
            "expected placeholder {placeholder} in remote request"
        );
    }
    assert!(captured_wire.contains("Prefers concise Hinglish replies"));
}

#[test]
fn property_100_random_multi_secret_prompts_never_leak_over_mock_transport() {
    let mut rng = Rng(0x7011_2233_4455_6677);
    let settings = Settings {
        remote_ai_enabled: true,
        free_only: true,
        prefer_on_device: false,
        keep_sensitive_local: false,
        ..Settings::default()
    };
    let mut recorder = MockRemoteRecorder::default();

    for idx in 0..100 {
        let a_payload = rng.gen_digits(11);
        let aadhaar = format!("{a_payload}{}", verhoeff_check_digit(&a_payload).unwrap());
        let a_fmt = format_aadhaar(&aadhaar, idx);

        let mut c_payload = rng.gen_digits(15);
        if c_payload.bytes().all(|b| b == b'0') {
            c_payload.replace_range(0..1, "5");
        }
        let card = format!("{c_payload}{}", luhn_check_digit(&c_payload).unwrap());
        let c_fmt = format_card(&card, idx);

        let otp = format!("{:06}", (rng.next_u64() % 900_000) + 100_000);
        let upi_pin = format!("{:04}", (rng.next_u64() % 9_000) + 1_000);

        let input = RouteInput {
            user_message: format!(
                "Case {idx}: aadhaar {a_fmt}; card {c_fmt}; otp {otp}; upi pin {upi_pin}"
            ),
            ..Default::default()
        };
        let outcome = route(&settings, &input, &absent_device(), &verified_free_remote()).unwrap();
        let before = recorder.sent_bodies.len();
        dispatch_remote(&outcome, &mut recorder).unwrap();
        assert_eq!(recorder.sent_bodies.len(), before + 1);
        let sent = recorder.sent_bodies.last().unwrap();

        for secret in [&a_fmt, &aadhaar, &c_fmt, &card, &otp, &upi_pin] {
            assert!(
                !sent.contains(secret.as_str()),
                "secret `{secret}` leaked in iteration {idx}"
            );
        }
    }
}

#[test]
fn router_local_fast_path_en_hi_hinglish_never_calls_remote() {
    let cases = [
        (
            "remind me in 10 minutes to stretch",
            LocalFastPath::Reminder,
        ),
        (
            "kal subah 8 baje mummy ko call karna yaad dilana",
            LocalFastPath::Reminder,
        ),
        ("याद दिलाना शाम 6 बजे दवा लेना", LocalFastPath::Reminder),
        (
            "what do you remember about Bengaluru?",
            LocalFastPath::MemoryLookup,
        ),
        (
            "tumhe kya yaad hai mere office ke baare mein",
            LocalFastPath::MemoryLookup,
        ),
        ("तुम्हें क्या याद है?", LocalFastPath::MemoryLookup),
        ("what is today", LocalFastPath::TodaySummary),
        ("aaj kya hai?", LocalFastPath::TodaySummary),
        ("आज क्या है?", LocalFastPath::TodaySummary),
        ("show my brief", LocalFastPath::DailyBrief),
        ("mera brief dikhao", LocalFastPath::DailyBrief),
        ("मेरा ब्रीफ दिखाओ", LocalFastPath::DailyBrief),
        ("search passport renewal", LocalFastPath::Search),
        ("memory mein dhoondho passport", LocalFastPath::Search),
        ("मेमोरी में खोजो पासपोर्ट", LocalFastPath::Search),
    ];

    let settings = Settings {
        remote_ai_enabled: true,
        prefer_on_device: false,
        ..Settings::default()
    };
    let mut recorder = MockRemoteRecorder::default();

    for (prompt, expected) in cases {
        assert_eq!(
            classify_local_fast_path(prompt),
            Some(expected),
            "failed for `{prompt}`"
        );
        let input = RouteInput {
            user_message: prompt.into(),
            ..Default::default()
        };
        let outcome = route(&settings, &input, &ready_device(), &verified_free_remote()).unwrap();
        let RouteOutcome::Selected(sel) = &outcome else {
            panic!("expected Selected for `{prompt}`");
        };
        assert_eq!(sel.rung, Rung::Rung0);
        assert_eq!(sel.fast_path, Some(expected));
        assert!(sel.remote_payload.is_none());
        assert_eq!(dispatch_remote(&outcome, &mut recorder).unwrap(), None);
    }
    assert!(recorder.sent_bodies.is_empty());
}

#[test]
fn router_keep_sensitive_local_routes_to_rung1_or_refuses_cleanly() {
    let settings = Settings {
        keep_sensitive_local: true,
        remote_ai_enabled: true,
        prefer_on_device: false,
        ..Settings::default()
    };
    let input = RouteInput {
        user_message: "Explain my PAN ABCDE1234F status".into(),
        ..Default::default()
    };

    // With Rung 1 installed: must go to Rung 1 even when prefer_on_device is false!
    let outcome = route(&settings, &input, &ready_device(), &verified_free_remote()).unwrap();
    let RouteOutcome::Selected(sel) = &outcome else {
        panic!("expected Rung1 when keep_sensitive_local is true");
    };
    assert_eq!(sel.rung, Rung::Rung1);
    assert_eq!(sel.reason, RouteReason::SensitiveKeptLocal);
    assert!(sel.remote_payload.is_none());

    let mut recorder = MockRemoteRecorder::default();
    assert_eq!(dispatch_remote(&outcome, &mut recorder).unwrap(), None);
    assert!(recorder.sent_bodies.is_empty());

    // Without Rung 1 installed: must refuse with KeepLocalUnavailable and NEVER send remotely.
    let err = route(&settings, &input, &absent_device(), &verified_free_remote()).unwrap_err();
    assert_eq!(err, RouteError::KeepLocalUnavailable);
    let core_err: CoreError = err.into();
    assert!(matches!(core_err, CoreError::Denied(_)));

    // Sensitive-marked memory also triggers KeepLocalUnavailable when Rung 1 is absent.
    let mem_input = RouteInput {
        user_message: "Summarize my day".into(),
        has_sensitive_memories: true,
        ..Default::default()
    };
    assert_eq!(
        route(
            &settings,
            &mem_input,
            &absent_device(),
            &verified_free_remote()
        )
        .unwrap_err(),
        RouteError::KeepLocalUnavailable
    );
}

#[test]
fn router_respects_user_order_and_denies_silent_fallback_and_priced_or_unknown_routes() {
    let chat_input = RouteInput {
        user_message: "Help me draft a polite message to my landlord".into(),
        ..Default::default()
    };

    // Default: prefer_on_device = true chooses Rung 1 when installed.
    let default_settings = Settings {
        remote_ai_enabled: true,
        ..Settings::default()
    };
    let sel_r1 = route(
        &default_settings,
        &chat_input,
        &ready_device(),
        &verified_free_remote(),
    )
    .unwrap();
    assert!(matches!(
        sel_r1,
        RouteOutcome::Selected(SelectedRoute {
            rung: Rung::Rung1,
            reason: RouteReason::UserPreference,
            ..
        })
    ));

    // User chooses Rung 2 first: selects Rung 2.
    let rung2_first = Settings {
        prefer_on_device: false,
        remote_ai_enabled: true,
        ..Settings::default()
    };
    let sel_r2 = route(
        &rung2_first,
        &chat_input,
        &ready_device(),
        &verified_free_remote(),
    )
    .unwrap();
    assert!(matches!(
        sel_r2,
        RouteOutcome::Selected(SelectedRoute {
            rung: Rung::Rung2,
            reason: RouteReason::UserPreference,
            ..
        })
    ));

    // OpenRouter daily limit reached + auto_fallback_on_limit = false -> NO silent fallback!
    let mut exhausted = verified_free_remote();
    exhausted.daily_requests_used = 50;
    let limit_outcome = route(&rung2_first, &chat_input, &ready_device(), &exhausted).unwrap();
    assert_eq!(
        limit_outcome,
        RouteOutcome::LimitReached {
            reason: LimitReason::RemoteDailyLimit,
            offered_rungs: vec![Rung::Rung1, Rung::Rung0],
            message: "OpenRouter daily free limit reached. Choose the on-device model (rung 1) or offline core (rung 0).".into(),
            sensitive_detected: false,
            sensitive_kinds: vec![],
            notice: None,
        }
    );
    let mut recorder = MockRemoteRecorder::default();
    assert_eq!(
        dispatch_remote(&limit_outcome, &mut recorder).unwrap(),
        None
    );
    assert!(recorder.sent_bodies.is_empty());

    // When user opted into auto_fallback_on_limit, Rung 1 is chosen explicitly.
    let auto_fb = Settings {
        auto_fallback_on_limit: true,
        ..rung2_first.clone()
    };
    let fb_outcome = route(&auto_fb, &chat_input, &ready_device(), &exhausted).unwrap();
    assert!(matches!(
        fb_outcome,
        RouteOutcome::Selected(SelectedRoute {
            rung: Rung::Rung1,
            reason: RouteReason::ApprovedLimitFallback,
            ..
        })
    ));

    // Priced (NonZero) and Unknown-price routes must be denied (FreeOnlyViolation / CoreError::Denied).
    for bad_pricing in [RoutePricing::NonZero, RoutePricing::Unknown] {
        let mut bad_remote = verified_free_remote();
        bad_remote.pricing = bad_pricing;
        let err = route(&rung2_first, &chat_input, &ready_device(), &bad_remote).unwrap_err();
        assert!(matches!(err, RouteError::FreeOnlyViolation(_)));
        assert!(matches!(CoreError::from(err), CoreError::Denied(_)));
    }

    // free_only = false must also be denied.
    let paid_settings = Settings {
        free_only: false,
        ..rung2_first.clone()
    };
    let paid_err = route(
        &paid_settings,
        &chat_input,
        &ready_device(),
        &verified_free_remote(),
    )
    .unwrap_err();
    assert!(matches!(paid_err, RouteError::FreeOnlyViolation(_)));
    assert!(matches!(CoreError::from(paid_err), CoreError::Denied(_)));

    // Missing consent or data_collection_denied = false must be denied.
    let mut no_consent = verified_free_remote();
    no_consent.allow_personal_data = false;
    assert!(matches!(
        route(&rung2_first, &chat_input, &ready_device(), &no_consent),
        Err(RouteError::ConsentRequired(_))
    ));
    let mut collect_allowed = verified_free_remote();
    collect_allowed.data_collection_denied = false;
    assert!(matches!(
        route(&rung2_first, &chat_input, &ready_device(), &collect_allowed),
        Err(RouteError::ConsentRequired(_))
    ));

    // Background jobs cannot use Rung 2 unless granted, and obey background quota.
    let bg_input = RouteInput {
        user_message: "Prepare proactive check-in".into(),
        is_background: true,
        background_rung2_granted: false,
        background_quota_remaining: Some(1),
        ..Default::default()
    };
    assert_eq!(
        route(
            &rung2_first,
            &bg_input,
            &absent_device(),
            &verified_free_remote()
        )
        .unwrap_err(),
        RouteError::BackgroundRemoteDenied
    );
    let bg_quota_zero = RouteInput {
        background_quota_remaining: Some(0),
        ..bg_input
    };
    assert!(matches!(
        route(
            &rung2_first,
            &bg_quota_zero,
            &ready_device(),
            &verified_free_remote()
        )
        .unwrap(),
        RouteOutcome::LimitReached {
            reason: LimitReason::BackgroundQuota,
            ..
        }
    ));
}

#[test]
fn engine_settings_and_context_integration_redacts_and_persists_ladder_preferences() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("wingman.sqlite3");

    let mut engine = Engine::open(&db_path).unwrap();
    engine
        .save_companion(CompanionInput {
            name: "Saathi".into(),
            personality: "warm and concise".into(),
            instructions: "Help in Hinglish".into(),
            expected_version: None,
        })
        .unwrap();
    let settings = engine
        .save_settings(Settings {
            remote_ai_enabled: true,
            keep_sensitive_local: false,
            prefer_on_device: false,
            auto_fallback_on_limit: true,
            language: "hi".into(),
            ..Settings::default()
        })
        .unwrap();
    assert!(!settings.keep_sensitive_local);
    assert!(!settings.prefer_on_device);
    assert!(settings.auto_fallback_on_limit);

    let conv = engine.create_conversation("Main").unwrap();
    engine
        .save_memory(MemoryInput {
            id: None,
            expected_version: None,
            kind: MemoryKind::Semantic,
            content: "Project deadline is Friday".into(),
            source: "user".into(),
            confidence: 1.0,
            confirmed: true,
            sensitive: false,
            pinned: false,
            expires_at: None,
            archived: false,
        })
        .unwrap();
    engine
        .save_memory(MemoryInput {
            id: None,
            expected_version: None,
            kind: MemoryKind::Semantic,
            content: "Project secret CANARY_PRIVATE_NOTE_11".into(),
            source: "user".into(),
            confidence: 1.0,
            confirmed: true,
            sensitive: true,
            pinned: false,
            expires_at: None,
            archived: false,
        })
        .unwrap();
    drop(engine);

    let reopened = Engine::open(&db_path).unwrap();
    let loaded_settings = reopened.settings().unwrap();
    assert!(!loaded_settings.prefer_on_device);
    assert!(loaded_settings.auto_fallback_on_limit);

    let ctx = reopened
        .assemble_context(&conv.id, "Project", 8192)
        .unwrap();
    assert_eq!(ctx.memories.len(), 1);

    let outcome = route_with_context(
        &loaded_settings,
        &ctx,
        "Project update with PAN abcde1234f",
        &absent_device(),
        &verified_free_remote(),
    )
    .unwrap();
    let RouteOutcome::Selected(sel) = outcome else {
        panic!("expected Rung2 selection");
    };
    assert_eq!(sel.rung, Rung::Rung2);
    let payload = sel.remote_payload.unwrap();
    assert_eq!(payload.user_message(), "Project update with PAN [PAN]");
    assert!(!payload.user_message().contains("abcde1234f"));
    assert!(sel.notice.unwrap().contains("पैन"));
}

#[test]
fn adversarial_bypasses_danda_currency_phone_whitespace_dots_glued_and_debug_redaction() {
    // 1. Hindi danda / double-danda boundaries must not suppress PAN, IFSC, or cue matches,
    // and danda must terminate clauses cleanly.
    let pan_danda = redact("मेरा पैन ABCDE1234F।");
    assert_eq!(pan_danda.kinds, vec![SensitiveKind::Pan]);
    assert_eq!(pan_danda.redacted, "मेरा पैन [PAN]।");

    let ifsc_danda = redact("IFSC SBIN0001234॥");
    assert_eq!(ifsc_danda.kinds, vec![SensitiveKind::Ifsc]);
    assert_eq!(ifsc_danda.redacted, "IFSC [IFSC]॥");

    let otp_danda = redact("नमस्ते।ओटीपी 482910");
    assert_eq!(otp_danda.kinds, vec![SensitiveKind::Otp]);
    assert_eq!(otp_danda.redacted, "नमस्ते।ओटीपी [OTP]");

    assert!(detect("ओटीपी मत बताओ। 2026 में अपडेट आया").is_empty());

    // 2. Words ending in `rs` (`numbers`, `chars`, `letters`) must not suppress OTP/PIN.
    for (text, secret, kind) in [
        ("OTP numbers 482910", "482910", SensitiveKind::Otp),
        ("OTP chars 918273", "918273", SensitiveKind::Otp),
        ("UPI PIN letters 4321", "4321", SensitiveKind::UpiPin),
    ] {
        let res = redact(text);
        assert_eq!(res.kinds, vec![kind], "failed on `{text}`");
        assert!(!res.redacted.contains(secret));
    }
    let currency_and_pin = redact("Pay Rs. 1500 using UPI PIN 4321");
    assert_eq!(currency_and_pin.kinds, vec![SensitiveKind::UpiPin]);
    assert!(currency_and_pin.redacted.contains("Rs. 1500"));
    assert!(!currency_and_pin.redacted.contains("4321"));

    // 3. Generic phone/call words earlier in sentence must not hide explicit bank accounts.
    let call_acct = redact("Call me about bank account 91827364550 IFSC SBIN0001234");
    assert!(call_acct.kinds.contains(&SensitiveKind::BankAccount));
    assert!(call_acct.kinds.contains(&SensitiveKind::Ifsc));
    assert!(!call_acct.redacted.contains("91827364550"));

    let mobile_ac = redact("Mobile alert for a/c 91827364550");
    assert_eq!(mobile_ac.kinds, vec![SensitiveKind::BankAccount]);
    assert!(!mobile_ac.redacted.contains("91827364550"));

    // 4. Multi-whitespace, NBSP, spaced-hyphen, dot separators, and cue-glued digits.
    let valid_aadhaar_payload = "23456789012";
    let valid_aadhaar = format!(
        "{valid_aadhaar_payload}{}",
        verhoeff_check_digit(valid_aadhaar_payload).unwrap()
    );
    let valid_card_payload = "453201511283036";
    let valid_card = format!(
        "{valid_card_payload}{}",
        luhn_check_digit(valid_card_payload).unwrap()
    );

    let aadhaar_dbl_space = format!(
        "{}  {}  {}",
        &valid_aadhaar[0..4],
        &valid_aadhaar[4..8],
        &valid_aadhaar[8..12]
    );
    let aadhaar_nbsp = format!(
        "{}\u{00A0}{}\u{00A0}{}",
        &valid_aadhaar[0..4],
        &valid_aadhaar[4..8],
        &valid_aadhaar[8..12]
    );
    let aadhaar_glued = format!("aadhaar{valid_aadhaar}");
    for text in [aadhaar_dbl_space, aadhaar_nbsp, aadhaar_glued] {
        let res = redact(&text);
        assert_eq!(
            res.kinds,
            vec![SensitiveKind::Aadhaar],
            "failed on `{text}`"
        );
        assert!(res.redacted.contains("[AADHAAR]"));
        assert!(!res.redacted.contains(&valid_aadhaar));
    }

    let card_spaced_hyphen = format!(
        "{} - {} - {} - {}",
        &valid_card[0..4],
        &valid_card[4..8],
        &valid_card[8..12],
        &valid_card[12..16]
    );
    let card_dotted = format!(
        "{}.{}.{}.{}",
        &valid_card[0..4],
        &valid_card[4..8],
        &valid_card[8..12],
        &valid_card[12..16]
    );
    let card_glued = format!("card{valid_card}");
    for text in [card_spaced_hyphen, card_dotted, card_glued] {
        let res = redact(&text);
        assert_eq!(res.kinds, vec![SensitiveKind::Card], "failed on `{text}`");
        assert!(res.redacted.contains("[CARD]"));
        assert!(!res.redacted.contains(&valid_card));
    }

    let ac_glued = redact("a/c91827364550");
    assert_eq!(ac_glued.kinds, vec![SensitiveKind::BankAccount]);
    assert_eq!(ac_glued.redacted, "a/c[BANK_ACCOUNT]");

    let otp_before_cue = redact("482910OTP");
    assert_eq!(otp_before_cue.kinds, vec![SensitiveKind::Otp]);
    assert_eq!(otp_before_cue.redacted, "[OTP]OTP");

    // Non-cue glued tokens, decimals, and IPv4 addresses must not false-positive.
    assert!(detect(&format!("deadbeef{valid_aadhaar}")).is_empty());
    assert!(detect("192.168.100.100").is_empty());
    assert!(detect("1234567890.12").is_empty());

    // 5. Debug formatting of SelectedRoute / RouteOutcome must never leak raw `local_prompt`.
    let settings = Settings {
        keep_sensitive_local: true,
        prefer_on_device: true,
        ..Settings::default()
    };
    let secret_otp = "849201";
    let secret_pan = "ABCDE1234F";
    let input = RouteInput {
        user_message: format!("Keep PAN {secret_pan} and OTP {secret_otp} on device"),
        ..Default::default()
    };
    let outcome = route(&settings, &input, &ready_device(), &verified_free_remote()).unwrap();
    let dbg = format!("{outcome:?}");
    assert!(!dbg.contains(secret_pan));
    assert!(!dbg.contains(secret_otp));
    assert!(dbg.contains("[REDACTED]"));
}
