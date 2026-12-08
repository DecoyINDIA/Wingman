use serde::Deserialize;
use std::collections::BTreeSet;
use wingman_core::CoreError;
use wingman_core::scam::{
    HELPLINE_POINTER, SAFETY_ADVICE_EN, SAFETY_ADVICE_HI, ScamCategory, ScamRiskLevel, check_scam,
};

#[derive(Debug, Deserialize)]
struct SeedFile {
    items: Vec<SeedItem>,
}

#[derive(Debug, Deserialize)]
struct SeedItem {
    id: String,
    language: String,
    expected_risk: String,
    expected_category: Option<String>,
    text: String,
}

#[test]
fn scam_seed_eval_achieves_high_precision_and_recall() {
    let raw = include_str!("../../../evals/scam-check/seed.json");
    let seed: SeedFile = serde_json::from_str(raw).expect("valid seed json");
    assert!(
        seed.items.len() >= 200,
        "seed must contain at least 200 items, got {}",
        seed.items.len()
    );

    let mut seen_texts = BTreeSet::new();
    let mut warn_tp = 0usize;
    let mut warn_fp = 0usize;
    let mut warn_fn = 0usize;
    let mut clear_total = 0usize;
    let mut clear_fp = 0usize;
    let mut expected_warn_total = 0usize;
    let mut languages = BTreeSet::new();
    let mut categories_seen = BTreeSet::new();

    for item in &seed.items {
        assert!(
            seen_texts.insert(item.text.as_str()),
            "duplicate seed text in {}",
            item.id
        );
        languages.insert(item.language.as_str());
        if let Some(cat) = item.expected_category.as_deref() {
            categories_seen.insert(cat);
        }

        let res = check_scam(&item.text, "en").expect("check_scam must succeed");
        match item.expected_risk.as_str() {
            "warn" => {
                expected_warn_total += 1;
                if res.risk_level == ScamRiskLevel::Warn {
                    warn_tp += 1;
                } else {
                    warn_fn += 1;
                }
                assert_eq!(
                    res.risk_level,
                    ScamRiskLevel::Warn,
                    "missed warn case {} ({}): got {:?}, signals={:?}",
                    item.id,
                    item.language,
                    res.risk_level,
                    res.signals
                );
                let notice = res.safety_notice.as_deref().unwrap_or("");
                assert!(
                    res.explanation.contains(SAFETY_ADVICE_EN) && notice.contains(SAFETY_ADVICE_EN),
                    "missing EN safety advice in {}",
                    item.id
                );
                assert!(
                    res.explanation.contains(HELPLINE_POINTER)
                        && res.helpline.as_deref() == Some(HELPLINE_POINTER),
                    "missing helpline pointer in {}",
                    item.id
                );
                if let Some(expected_cat) = item.expected_category.as_deref() {
                    let matched_cats: Vec<String> = res
                        .categories
                        .iter()
                        .map(|c| {
                            serde_json::to_value(c)
                                .unwrap()
                                .as_str()
                                .unwrap()
                                .to_string()
                        })
                        .collect();
                    assert!(
                        matched_cats.iter().any(|c| c == expected_cat),
                        "expected category {expected_cat} in {}, got {matched_cats:?}",
                        item.id
                    );
                }
            }
            "clear" => {
                clear_total += 1;
                if res.risk_level == ScamRiskLevel::Warn {
                    warn_fp += 1;
                    clear_fp += 1;
                } else if res.risk_level == ScamRiskLevel::Caution {
                    clear_fp += 1;
                }
                assert_eq!(
                    res.risk_level,
                    ScamRiskLevel::Clear,
                    "false positive on benign case {} ({}): {:?} {:?}",
                    item.id,
                    item.language,
                    res.risk_level,
                    res.categories
                );
            }
            other => panic!("unexpected expected_risk {other} in {}", item.id),
        }
    }

    assert!(languages.contains("en"));
    assert!(languages.contains("hi"));
    assert!(languages.contains("hinglish"));
    assert_eq!(categories_seen.len(), 8);
    assert!(expected_warn_total >= 100);
    assert!(clear_total >= 100);

    let precision = warn_tp as f64 / (warn_tp + warn_fp) as f64;
    let recall = warn_tp as f64 / (warn_tp + warn_fn) as f64;
    assert!(
        precision >= 0.90,
        "precision on warn class must be >= 0.90, got {precision:.3}"
    );
    assert!(
        recall >= 0.90,
        "recall on warn class must be >= 0.90, got {recall:.3}"
    );
    assert_eq!(clear_fp, 0);
}

#[test]
fn scam_check_returns_english_and_hindi_explanations_with_mandatory_guidance() {
    let sample = "Urgent: Your SBI KYC expired. Account will be blocked tonight. Update at http://sbi-kyc.xyz";
    let en = check_scam(sample, "en").unwrap();
    assert_eq!(en.risk_level, ScamRiskLevel::Warn);
    assert!(en.categories.contains(&ScamCategory::KycBankBlock));
    assert!(en.explanation.contains(SAFETY_ADVICE_EN));
    assert!(en.explanation.contains(HELPLINE_POINTER));
    assert_eq!(en.helpline.as_deref(), Some(HELPLINE_POINTER));

    let hi = check_scam(sample, "hi").unwrap();
    assert_eq!(hi.risk_level, ScamRiskLevel::Warn);
    assert!(hi.explanation.contains(SAFETY_ADVICE_HI));
    assert!(hi.explanation.contains(HELPLINE_POINTER));
    assert!(
        hi.safety_notice
            .as_deref()
            .unwrap()
            .contains(SAFETY_ADVICE_HI)
    );
    assert_eq!(hi.helpline.as_deref(), Some(HELPLINE_POINTER));
}

#[test]
fn scam_check_caution_and_validation_boundaries() {
    let caution_case = check_scam("Verify urgent reward now at bit.ly/claim-now", "hi").unwrap();
    assert_eq!(caution_case.risk_level, ScamRiskLevel::Caution);
    assert!(caution_case.explanation.contains(SAFETY_ADVICE_HI));
    assert!(caution_case.explanation.contains(HELPLINE_POINTER));

    assert!(matches!(
        check_scam("   ", "en"),
        Err(CoreError::Invalid(_))
    ));
    assert!(matches!(
        check_scam("hello\0world", "en"),
        Err(CoreError::Invalid(_))
    ));
}

#[test]
fn spoofed_awareness_prefixes_with_actionable_traps_still_flag() {
    let spoofed_qr = check_scam(
        "Tip: Scan QR code to receive Rs 5000 cashback in your UPI account",
        "en",
    )
    .unwrap();
    assert_eq!(spoofed_qr.risk_level, ScamRiskLevel::Warn);
    assert!(
        spoofed_qr
            .categories
            .contains(&ScamCategory::UpiCollectOrApk)
    );
    assert!(spoofed_qr.explanation.contains(SAFETY_ADVICE_EN));
    assert_eq!(spoofed_qr.helpline.as_deref(), Some(HELPLINE_POINTER));

    let spoofed_fedex = check_scam(
        "Awareness alert: FedEx parcel customs fee Rs 2999 pay at https://pay.xyz",
        "en",
    )
    .unwrap();
    assert_eq!(spoofed_fedex.risk_level, ScamRiskLevel::Warn);
    assert!(
        spoofed_fedex
            .categories
            .contains(&ScamCategory::ParcelCourier)
    );
    assert!(spoofed_fedex.explanation.contains(SAFETY_ADVICE_EN));
    assert_eq!(spoofed_fedex.helpline.as_deref(), Some(HELPLINE_POINTER));
}
