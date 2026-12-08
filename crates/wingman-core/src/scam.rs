//! Deterministic scam check v0 for shared messages and links (English, Hindi, Hinglish).
//!
//! Runs completely offline with no model or network calls. Produces a risk level
//! (`warn`, `caution`, `clear`), matched categories, localized explanation (EN/HI),
//! and mandatory helpline & OTP/UPI PIN safety guidance when flagged.

use crate::{Result, brief::BriefLanguage, text_valid};
use serde::{Deserialize, Serialize};

pub const SAFETY_ADVICE_EN: &str = "Never share OTP or UPI PIN";
pub const SAFETY_ADVICE_HI: &str = "ओटीपी या यूपीआई पिन कभी साझा न करें";
pub const HELPLINE_POINTER: &str = "1930 / cybercrime.gov.in";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScamRiskLevel {
    Clear,
    Caution,
    Warn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScamCategory {
    KycBankBlock,
    OtpRequest,
    DigitalArrest,
    ParcelCourier,
    LotteryPrize,
    JobTaskPrepaid,
    UpiCollectOrApk,
    UrgentPaymentImpersonation,
}

impl ScamCategory {
    pub fn label_en(self) -> &'static str {
        match self {
            Self::KycBankBlock => "KYC / bank-block / PAN urgency",
            Self::OtpRequest => "OTP / PIN / CVV request",
            Self::DigitalArrest => "Digital arrest / fake police or customs threat",
            Self::ParcelCourier => "Parcel / courier / customs fee scam",
            Self::LotteryPrize => "Lottery / prize / reward claim scam",
            Self::JobTaskPrepaid => "Job-task / prepaid deposit scam",
            Self::UpiCollectOrApk => "UPI collect / QR-to-receive / fake APK link",
            Self::UrgentPaymentImpersonation => "Urgent payment impersonation",
        }
    }

    pub fn label_hi(self) -> &'static str {
        match self {
            Self::KycBankBlock => "केवाईसी / बैंक खाता बंद / पैन अपडेट धमकी",
            Self::OtpRequest => "ओटीपी / पिन / सीवीवी मांग",
            Self::DigitalArrest => "डिजिटल अरेस्ट / नकली पुलिस या कस्टम धमकी",
            Self::ParcelCourier => "पार्सल / कूरियर / कस्टम शुल्क धोखाधड़ी",
            Self::LotteryPrize => "लॉटरी / इनाम / रिवॉर्ड धोखाधड़ी",
            Self::JobTaskPrepaid => "जॉब टास्क / प्रीपेड जमा धोखाधड़ी",
            Self::UpiCollectOrApk => "यूपीआई कलेक्ट / क्यूआर से पैसे लेने / नकली एपीके लिंक",
            Self::UrgentPaymentImpersonation => "तुरंत पैसे भेजने का नकली अनुरोध",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScamCheckResult {
    pub risk_level: ScamRiskLevel,
    pub categories: Vec<ScamCategory>,
    pub explanation: String,
    pub safety_notice: Option<String>,
    pub helpline: Option<String>,
    pub signals: Vec<String>,
}

/// Inspect shared text or links deterministically and return localized scam guidance.
pub fn check_scam(text: &str, language: &str) -> Result<ScamCheckResult> {
    text_valid(text, 32_768, "Shared text")?;
    let is_hindi = BriefLanguage::from_setting(language) == BriefLanguage::Hindi;
    let normalized = normalize_text(text);

    let has_suspicious_short_url = contains_any(
        &normalized,
        &[
            "bit.ly/",
            "tinyurl.com/",
            "cutt.ly/",
            "rb.gy/",
            "is.gd/",
            "shorturl.at/",
            "t.ly/",
            "tiny.cc/",
            "wa.me/",
            "t.me/",
        ],
    );
    let has_any_url = contains_any(&normalized, &["http://", "https://", "www."])
        || has_suspicious_short_url
        || has_suspicious_domain(&normalized);
    let has_official_safe_domain =
        contains_any(
            &normalized,
            &[
                "indiapost.gov.in",
                "cybercrime.gov.in",
                "incometax.gov.in",
                "uidai.gov.in",
                "rbi.org.in",
                "sbi.co.in",
                "hdfcbank.com",
                "icicibank.com",
                "amazon.in",
                "flipkart.com",
            ],
        ) && !contains_any(&normalized, &[".apk", "bit.ly/", "tinyurl.com/"]);

    let has_awareness_framing = is_awareness_advisory(&normalized);
    let has_protective_otp_disclaimer = contains_any(
        &normalized,
        &[
            "do not share otp",
            "do not share your otp",
            "never share otp",
            "never share your otp",
            "don't share otp",
            "don't share your otp",
            "never share upi pin",
            "do not share upi pin",
            "otp kisi ke sath share na",
            "otp kisi ko na bataye",
            "ओटीपी किसी के साथ साझा न करें",
            "ओटीपी किसी को न बताएं",
        ],
    );

    let mut categories = Vec::new();
    let mut signals = Vec::new();
    let mut strong_hits = 0u32;
    let mut mild_hits = 0u32;

    // 1. Fake APK / remote access / UPI collect or QR-scan-to-receive
    let apk_cue = contains_regex_like_apk(&normalized)
        || (contains_any(
            &normalized,
            &[
                "anydesk",
                "teamviewer",
                "quicksupport",
                "rustdesk",
                "screen share",
                "स्क्रीन शेयर",
            ],
        ) && contains_any(
            &normalized,
            &[
                "bank",
                "kyc",
                "refund",
                "upi",
                "support",
                "customer care",
                "हेल्पलाइन",
                "रिफंड",
                "खाता",
                "केवाईसी",
            ],
        ));
    let qr_receive_cue = contains_any(
        &normalized,
        &[
            "scan qr",
            "scan this qr",
            "scan the qr",
            "qr code",
            "qr scan",
            "upi pin",
            "collect request",
            "upi request",
            "payment request",
            "autopay",
            "mandate",
            "क्यूआर",
            "स्कैन करें",
            "स्कैन कर",
            "यूपीआई पिन",
            "कलेक्ट रिक्वेस्ट",
        ],
    ) && contains_any(
        &normalized,
        &[
            "receive",
            "to get money",
            "get payment",
            "claim",
            "refund",
            "cashback",
            "credit",
            "prize",
            "olx",
            "quikr",
            "paise milenge",
            "paise lene",
            "paise aayenge",
            "accept to get",
            "approve to receive",
            "पैसे पाने",
            "पैसे लेने",
            "पैसे मिलेंगे",
            "पैसे प्राप्त",
            "रिफंड",
            "कैशबैक",
        ],
    );
    let direct_upi_collect_trap = contains_any(
        &normalized,
        &[
            "enter upi pin to receive",
            "enter pin to receive",
            "scan qr to receive",
            "scan qr code to get",
            "approve collect request to receive",
            "accept upi request to get",
            "यूपीआई पिन डालें पैसे पाने",
            "पैसे प्राप्त करने के लिए पिन",
            "पैसे पाने के लिए स्कैन",
        ],
    );
    if apk_cue || ((qr_receive_cue || direct_upi_collect_trap) && !has_awareness_framing) {
        categories.push(ScamCategory::UpiCollectOrApk);
        if apk_cue {
            signals.push("apk_or_remote_access".into());
        }
        if qr_receive_cue || direct_upi_collect_trap {
            signals.push("upi_collect_or_qr_receive".into());
        }
        strong_hits += 1;
    }

    // 2. Digital arrest / fake police / CBI / NCB / customs / FedEx threat
    let authority_actor = contains_any(
        &normalized,
        &[
            "digital arrest",
            "डिजिटल अरेस्ट",
            "cbi",
            "ncb",
            "narcotics",
            "enforcement directorate",
            "cyber crime police",
            "cyber police",
            "crime branch",
            "mumbai police",
            "delhi police",
            "trai",
            "customs department",
            "customs officer",
            "fedex",
            "dhl",
            "bluedart",
            "सीबीआई",
            "एनसीबी",
            "साइबर पुलिस",
            "क्राइम ब्रांच",
            "कस्टम विभाग",
            "ट्राई",
        ],
    );
    let arrest_or_extortion_cue = contains_any(
        &normalized,
        &[
            "digital arrest",
            "डिजिटल अरेस्ट",
            "arrest warrant",
            "warrant",
            "money laundering",
            "hawala",
            "drugs",
            "mdma",
            "cocaine",
            "narcotic",
            "illegal parcel",
            "aadhaar misused",
            "aadhar misused",
            "fir registered",
            "case registered",
            "skype",
            "video call",
            "do not disconnect",
            "stay on call",
            "rbi verification account",
            "clearance certificate",
            "legal action",
            "गिरफ्तार",
            "गिरफ्तारी",
            "वारंट",
            "मनी लॉन्ड्रिंग",
            "ड्रग्स",
            "अवैध पार्सल",
            "वीडियो कॉल",
            "एफआईआर",
            "जमानत",
        ],
    );
    if authority_actor && arrest_or_extortion_cue && !has_awareness_framing {
        categories.push(ScamCategory::DigitalArrest);
        signals.push("digital_arrest_threat".into());
        strong_hits += 1;
    }

    // 3. OTP / PIN / CVV request
    let secret_token_term = contains_any(
        &normalized,
        &[
            "otp",
            "one time password",
            "cvv",
            "upi pin",
            "atm pin",
            "mpin",
            "verification code",
            "4 digit code",
            "6 digit code",
            "ओटीपी",
            "सीवीवी",
            "यूपीआई पिन",
            "एटीएम पिन",
            "पिन नंबर",
        ],
    );
    let ask_for_secret = contains_any(
        &normalized,
        &[
            "share otp",
            "share your otp",
            "send otp",
            "send the otp",
            "tell me the otp",
            "tell otp",
            "give otp",
            "forward otp",
            "enter otp",
            "reply with otp",
            "provide otp",
            "share pin",
            "enter upi pin",
            "share cvv",
            "share code",
            "forward the code",
            "send the code",
            "tell me the code",
            "otp batao",
            "otp bataiye",
            "otp bhejo",
            "otp bheje",
            "otp share",
            "otp do",
            "pin batao",
            "pin bhejo",
            "code bhejo",
            "code batao",
            "ओटीपी बताएं",
            "ओटीपी बताओ",
            "ओटीपी भेजें",
            "ओटीपी भेजो",
            "ओटीपी साझा करें",
            "पिन बताएं",
            "पिन भेजें",
            "कोड भेजें",
            "कोड बताएं",
        ],
    );
    let general_otp_coercion = secret_token_term
        && contains_any(
            &normalized,
            &[
                "share",
                "provide",
                "send me",
                "tell me",
                "give me",
                "forward",
                "reply",
                "batao",
                "bataiye",
                "bhejo",
                "bhejiye",
                "dena",
                "बताओ",
                "बताएं",
                "भेजो",
                "भेजें",
                "साझा",
            ],
        );
    let has_explicit_non_negated_coercion = contains_any(
        &normalized,
        &[
            "tell me",
            "send me",
            "forward",
            "reply with",
            "batao",
            "bataiye",
            "bhejo",
            "बताएं",
            "बताओ",
            "भेजें",
            "भेजो",
        ],
    );
    if ((ask_for_secret && (!has_protective_otp_disclaimer || has_explicit_non_negated_coercion))
        || (general_otp_coercion && !has_protective_otp_disclaimer))
        && !has_awareness_framing
    {
        categories.push(ScamCategory::OtpRequest);
        signals.push("otp_or_pin_solicitation".into());
        strong_hits += 1;
    }

    // 4. KYC / bank-block / PAN / utility urgency
    let kyc_subject = contains_any(
        &normalized,
        &[
            "kyc",
            "e-kyc",
            "ekyc",
            "re-kyc",
            "rekyc",
            "pan card",
            "pan update",
            "pan link",
            "aadhaar",
            "aadhar",
            "bank account",
            "sbi account",
            "hdfc account",
            "icici account",
            "axis account",
            "yono",
            "netbanking",
            "debit card",
            "credit card",
            "sim card",
            "sim ",
            "electricity",
            "power connection",
            "gas connection",
            "fastag",
            "केवाईसी",
            "पैन कार्ड",
            "पैन अपडेट",
            "आधार",
            "बैंक खाता",
            "खाता",
            "बिजली",
            "सिम",
        ],
    );
    let block_urgency = contains_any(
        &normalized,
        &[
            "block",
            "blocked",
            "suspend",
            "suspended",
            "freeze",
            "frozen",
            "deactivate",
            "deactivated",
            "disconnect",
            "disconnected",
            "expire",
            "expired",
            "expiring",
            "close",
            "closed",
            "terminate",
            "hold",
            "band ho jayega",
            "band hoga",
            "band kar diya",
            "block ho",
            "suspend ho",
            "kat jayega",
            "बंद हो जाएगा",
            "बंद कर दिया",
            "ब्लॉक",
            "सस्पेंड",
            "निलंबित",
            "कट जाएगा",
            "कनेक्शन कट",
            "समाप्त",
        ],
    );
    let kyc_action_cta = (has_any_url && !has_official_safe_domain)
        || contains_any(
            &normalized,
            &[
                "click here",
                "click link",
                "click the link",
                "update immediately",
                "verify immediately",
                "update now",
                "verify now",
                "call immediately",
                "helpline",
                "within 24",
                "tonight",
                "aaj raat",
                "turant",
                "तुरंत",
                "आज रात",
                "24 घंटे",
                "लिंक पर क्लिक",
                "अपडेट करें",
            ],
        );
    let branch_visit_only = contains_any(
        &normalized,
        &[
            "visit your nearest branch",
            "visit nearest branch",
            "visit home branch",
            "शाखा में जाएं",
            "ब्रांच में जाएं",
        ],
    ) && !has_any_url;

    if kyc_subject
        && block_urgency
        && kyc_action_cta
        && !branch_visit_only
        && !has_awareness_framing
    {
        categories.push(ScamCategory::KycBankBlock);
        signals.push("kyc_or_account_block_urgency".into());
        strong_hits += 1;
    } else if kyc_subject
        && has_suspicious_short_url
        && !branch_visit_only
        && !has_awareness_framing
    {
        categories.push(ScamCategory::KycBankBlock);
        signals.push("kyc_with_short_link".into());
        strong_hits += 1;
    }

    // 5. Parcel / courier / customs fee scam
    let parcel_subject = contains_any(
        &normalized,
        &[
            "parcel",
            "package",
            "shipment",
            "consignment",
            "courier",
            "india post",
            "speed post",
            "indiapost",
            "dtdc",
            "bluedart",
            "delhivery",
            "पार्सल",
            "कूरियर",
            "शिपमेंट",
            "डाक",
        ],
    );
    let parcel_trap = contains_any(
        &normalized,
        &[
            "customs fee",
            "customs duty",
            "customs charge",
            "delivery fee",
            "redelivery",
            "re-delivery",
            "address is incomplete",
            "incomplete address",
            "update address",
            "update your address",
            "stuck at warehouse",
            "held at warehouse",
            "on hold",
            "clearance fee",
            "pay rs",
            "pay ₹",
            "rs.",
            "₹",
            "कस्टम शुल्क",
            "डिलीवरी शुल्क",
            "पता अधूरा",
            "पता अपडेट",
            "वेयरहाउस",
            "शुल्क जमा",
        ],
    );
    if parcel_subject
        && parcel_trap
        && ((has_any_url && !has_official_safe_domain)
            || contains_any(
                &normalized,
                &["pay", "fee", "charge", "₹", "rs", "शुल्क", "भुगतान"],
            ))
        && !has_awareness_framing
    {
        categories.push(ScamCategory::ParcelCourier);
        signals.push("parcel_fee_or_address_link".into());
        strong_hits += 1;
    }

    // 6. Lottery / prize / KBC / reward scam
    let lottery_subject = contains_any(
        &normalized,
        &[
            "lottery",
            "kbc",
            "kaun banega crorepati",
            "lucky draw",
            "bumper prize",
            "jackpot",
            "won ₹",
            "won rs",
            "won 25 lakh",
            "won 10 lakh",
            "you have won",
            "congratulations you won",
            "reward points",
            "spin and win",
            "लॉटरी",
            "केबीसी",
            "लकी ड्रॉ",
            "जैकपॉट",
            "बंपर इनाम",
            "इनाम जीता",
            "लाख जीते",
            "करोड़ जीते",
            "बधाई हो आप जीते",
            "रिवॉर्ड पॉइंट",
        ],
    );
    let lottery_cta = contains_any(
        &normalized,
        &[
            "claim",
            "processing fee",
            "registration fee",
            "file charge",
            "tax",
            "gst",
            "whatsapp",
            "send bank",
            "redeem",
            "expiring",
            "click",
            "http",
            "lakh",
            "crore",
            "क्लेम",
            "प्रोसेसिंग",
            "रजिस्ट्रेशन",
            "व्हाट्सएप",
            "लिंक",
            "इनाम पाने",
            "समाप्त हो रहे",
        ],
    );
    if lottery_subject && lottery_cta && !has_awareness_framing {
        categories.push(ScamCategory::LotteryPrize);
        signals.push("lottery_or_prize_claim".into());
        strong_hits += 1;
    } else if lottery_subject && !has_awareness_framing {
        categories.push(ScamCategory::LotteryPrize);
        signals.push("unsolicited_prize_mention".into());
        mild_hits += 1;
    }

    // 7. Job-task / prepaid deposit scam
    let job_subject = contains_any(
        &normalized,
        &[
            "part time job",
            "part-time job",
            "work from home",
            "online job",
            "telegram task",
            "youtube like",
            "like and subscribe",
            "google maps review",
            "hotel rating",
            "prepaid task",
            "merchant task",
            "vip task",
            "daily income",
            "earn daily",
            "earn from home",
            "पार्ट टाइम जॉब",
            "ऑनलाइन जॉब",
            "घर बैठे",
            "टेलीग्राम टास्क",
            "प्रीपेड टास्क",
            "रिव्यू टास्क",
            "वीआईपी टास्क",
            "गूगल मैप्स रिव्यू",
            "वीडियो लाइक",
            "रोज़ कमाएं",
            "रोज कमाएं",
        ],
    );
    let job_trap = contains_any(
        &normalized,
        &[
            "deposit",
            "prepaid",
            "recharge",
            "invest",
            "commission",
            "per task",
            "per like",
            "per review",
            "per day",
            "daily",
            "telegram",
            "whatsapp",
            "t.me/",
            "wa.me/",
            "₹",
            "rs.",
            "जमा",
            "रिचार्ज",
            "कमीशन",
            "बोनस",
            "टेलीग्राम",
            "प्रति टास्क",
            "प्रतिदिन",
        ],
    );
    if job_subject && job_trap && !has_awareness_framing {
        categories.push(ScamCategory::JobTaskPrepaid);
        signals.push("job_task_prepaid_trap".into());
        strong_hits += 1;
    }

    // 8. Urgent payment impersonation (friend / relative / boss in emergency or new number)
    let impersonation_context = contains_any(
        &normalized,
        &[
            "new number",
            "changed my number",
            "lost my phone",
            "naya number",
            "hospital",
            "accident",
            "emergency",
            "icu",
            "police station",
            "arrested",
            "stranded",
            "airport",
            "boss",
            "ceo",
            "director",
            "don't call",
            "dont call",
            "can't talk",
            "call mat",
            "mic not working",
            "नया नंबर",
            "अस्पताल",
            "एक्सीडेंट",
            "इमरजेंसी",
            "आपातकाल",
            "मुसीबत",
            "एयरपोर्ट",
            "कॉल मत",
            "बॉस",
        ],
    );
    let urgent_money_ask = contains_any(
        &normalized,
        &[
            "send money",
            "transfer money",
            "send rs",
            "send ₹",
            "upi me",
            "pay this upi",
            "pay on this upi",
            "gpay",
            "phonepe",
            "paytm",
            "gift card",
            "google play card",
            "apple gift",
            "send urgently",
            "transfer urgently",
            "paise bhejo",
            "paise bhej",
            "pe bhej",
            "par bhej",
            "bhej do",
            "paise transfer",
            "abhi bhejo",
            "turant bhejo",
            "पैसे भेजो",
            "पैसे भेज",
            "ट्रांसफर",
            "तुरंत भेज",
            "अभी भेज",
            "यूपीआई पर भेज",
        ],
    ) && contains_any(
        &normalized,
        &[
            "urgent",
            "urgently",
            "immediately",
            "right now",
            "asap",
            "abhi",
            "turant",
            "jaldi",
            "emergency",
            "hospital",
            "new number",
            "naya number",
            "gift card",
            "तुरंत",
            "अभी",
            "जल्दी",
            "इमरजेंसी",
            "अस्पताल",
            "नया नंबर",
        ],
    );
    if impersonation_context && urgent_money_ask && !has_awareness_framing {
        categories.push(ScamCategory::UrgentPaymentImpersonation);
        signals.push("urgent_payment_impersonation".into());
        strong_hits += 1;
    }

    // Mild caution signal if suspicious short link + urgency without matching a full category above
    if strong_hits == 0
        && mild_hits == 0
        && has_suspicious_short_url
        && contains_any(
            &normalized,
            &[
                "urgent",
                "verify",
                "claim",
                "bank",
                "kyc",
                "prize",
                "refund",
                "account",
                "तुरंत",
                "क्लेम",
                "सत्यापित",
            ],
        )
        && !has_awareness_framing
    {
        signals.push("suspicious_short_link_with_urgency".into());
        mild_hits += 1;
    }

    let risk_level = if strong_hits > 0 {
        ScamRiskLevel::Warn
    } else if mild_hits > 0 {
        ScamRiskLevel::Caution
    } else {
        ScamRiskLevel::Clear
    };

    let (explanation, safety_notice, helpline) =
        build_explanation(risk_level, &categories, is_hindi);

    Ok(ScamCheckResult {
        risk_level,
        categories,
        explanation,
        safety_notice,
        helpline,
        signals,
    })
}

fn build_explanation(
    risk: ScamRiskLevel,
    categories: &[ScamCategory],
    is_hindi: bool,
) -> (String, Option<String>, Option<String>) {
    match risk {
        ScamRiskLevel::Clear => {
            let explanation = if is_hindi {
                "इस संदेश में कोई स्पष्ट घोटाला पैटर्न नहीं मिला। फिर भी किसी अनजान लिंक, कॉल या भुगतान अनुरोध की जांच आधिकारिक ऐप या वेबसाइट से ही करें।"
                    .into()
            } else {
                "No obvious scam patterns matched this message. Still verify unfamiliar links or payment requests directly in your official bank or service app."
                    .into()
            };
            (explanation, None, None)
        }
        ScamRiskLevel::Caution => {
            let notice = if is_hindi {
                format!("{SAFETY_ADVICE_HI}। संदिग्ध गतिविधि की रिपोर्ट {HELPLINE_POINTER} पर करें।")
            } else {
                format!("{SAFETY_ADVICE_EN}. Report suspicious messages at {HELPLINE_POINTER}.")
            };
            let cat_text = format_categories(categories, is_hindi);
            let explanation = if is_hindi {
                if cat_text.is_empty() {
                    format!("सावधानी: इस संदेश में संदिग्ध संकेत दिखे हैं। {notice}")
                } else {
                    format!("सावधानी: इस संदेश में संदिग्ध संकेत ({cat_text}) दिखे हैं। {notice}")
                }
            } else if cat_text.is_empty() {
                format!("Caution: This message shows suspicious signs. {notice}")
            } else {
                format!("Caution: This message shows suspicious signs ({cat_text}). {notice}")
            };
            (
                explanation,
                Some(notice),
                Some(HELPLINE_POINTER.to_string()),
            )
        }
        ScamRiskLevel::Warn => {
            let notice = if is_hindi {
                format!("{SAFETY_ADVICE_HI}। रिपोर्ट करने के लिए {HELPLINE_POINTER} का उपयोग करें।")
            } else {
                format!("{SAFETY_ADVICE_EN}. Report cyber fraud at {HELPLINE_POINTER}.")
            };
            let cat_text = format_categories(categories, is_hindi);
            let explanation = if is_hindi {
                format!(
                    "चेतावनी: यह संदेश संभावित धोखाधड़ी ({cat_text}) जैसा लगता है। किसी लिंक पर क्लिक न करें, कोई APK डाउनलोड न करें और पैसे न भेजें। {notice}"
                )
            } else {
                format!(
                    "Warning: This message matches high-risk scam patterns ({cat_text}). Do not tap links, install APKs, or send money. {notice}"
                )
            };
            (
                explanation,
                Some(notice),
                Some(HELPLINE_POINTER.to_string()),
            )
        }
    }
}

fn format_categories(categories: &[ScamCategory], is_hindi: bool) -> String {
    categories
        .iter()
        .map(|c| if is_hindi { c.label_hi() } else { c.label_en() })
        .collect::<Vec<_>>()
        .join(", ")
}

fn normalize_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    out.push(' ');
    let mut prev_space = true;
    for ch in raw.chars() {
        let mapped = match ch {
            '\u{00A0}' | '\u{200B}' | '\u{200C}' | '\u{200D}' => ' ',
            '\n' | '\r' | '\t' => ' ',
            '०' => '0',
            '१' => '1',
            '२' => '2',
            '३' => '3',
            '४' => '4',
            '५' => '5',
            '६' => '6',
            '७' => '7',
            '८' => '8',
            '९' => '9',
            other => other,
        };
        if mapped.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            for lc in mapped.to_lowercase() {
                out.push(lc);
            }
            prev_space = false;
        }
    }
    if !prev_space {
        out.push(' ');
    }
    out
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn contains_regex_like_apk(haystack: &str) -> bool {
    for token in haystack.split_whitespace() {
        let trimmed = token.trim_matches(|c: char| !c.is_alphanumeric() && c != '.' && c != '/');
        if trimmed.ends_with(".apk") || trimmed.contains(".apk?") || trimmed.contains(".apk/") {
            return true;
        }
    }
    haystack.contains("download apk")
        || haystack.contains("install apk")
        || haystack.contains("apk file")
        || haystack.contains("एपीके डाउनलोड")
        || haystack.contains("एपीके इंस्टॉल")
}

fn has_suspicious_domain(haystack: &str) -> bool {
    const SUSPICIOUS_TLDS: &[&str] = &[".xyz", ".top", ".click", ".loan", ".work", ".vip", ".icu"];
    for token in haystack.split_whitespace() {
        let clean = token.trim_matches(|c: char| !c.is_alphanumeric() && c != '.' && c != '/');
        if SUSPICIOUS_TLDS.iter().any(|tld| clean.contains(tld)) {
            return true;
        }
    }
    false
}

fn is_awareness_advisory(haystack: &str) -> bool {
    let awareness = contains_any(
        haystack,
        &[
            "police warn",
            "rbi warns",
            "cyber police advisory",
            "awareness alert",
            "awareness tip",
            "tip:",
            "fraud alert:",
            "scam alert:",
            "beware of",
            "stay safe from",
            "never fall for",
            "do not fall for",
            "never need to",
            "savdhan rahen",
            "kabhi qr",
            "report cyber fraud",
            "सावधान रहें",
            "जागरूकता",
            "पुलिस की चेतावनी",
            "धोखाधड़ी से बचें",
        ],
    );
    if !awareness {
        return false;
    }
    // If it still tells the victim to tap a link, scan QR, enter PIN/OTP, pay/deposit, or threatens
    // them personally, treat it as an attacker disguising a phish as an awareness alert.
    let attacker_cta = has_suspicious_domain(haystack)
        || contains_any(
            haystack,
            &[
                "http://",
                "https://",
                "bit.ly/",
                "tinyurl.com/",
                ".apk",
                "t.me/",
                "wa.me/",
                "your account will",
                "your account is",
                "account blocked",
                "account suspended",
                "your pan is",
                "your parcel is",
                "scan qr",
                "scan this qr",
                "scan the qr",
                "enter upi pin",
                "enter pin",
                "click here",
                "click link",
                "update now",
                "share otp",
                "send money",
                "pay rs",
                "pay ₹",
                " rs ",
                "₹",
                "deposit ",
                "arrest warrant",
                "your aadhaar",
                "your sim",
                "आपका खाता",
                "आपका पैन",
                "लिंक पर क्लिक",
                "पैसे भेज",
                "क्यूआर स्कैन",
                "स्कैन करें",
            ],
        );
    !attacker_cta
}
