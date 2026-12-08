//! Policies are deterministic and do not accept model-provided authority.
use crate::{CoreError, Result, Settings};
use jiff::{Timestamp, tz::TimeZone};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Autonomy {
    Manual,
    Supervised,
    Autonomous,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    Read,
    Write,
    Sensitive,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub risk: Risk,
    pub environment: String,
    pub max_duration_seconds: u32,
    pub retry_safe: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Grant {
    pub tool: String,
    pub principal: String,
    pub workflow: String,
    pub arguments_digest: String,
    pub expires_at: i64,
    pub permission_version: u64,
    pub approved: bool,
}

/// JSON object keys are recursively canonicalized, so key ordering does not change an approval.
pub fn argument_digest(value: &serde_json::Value) -> String {
    fn canonical(value: &serde_json::Value) -> serde_json::Value {
        match value {
            serde_json::Value::Object(map) => {
                let mut keys: Vec<_> = map.keys().collect();
                keys.sort();
                let mut result = serde_json::Map::new();
                for key in keys {
                    result.insert(key.clone(), canonical(&map[key]));
                }
                serde_json::Value::Object(result)
            }
            serde_json::Value::Array(values) => {
                serde_json::Value::Array(values.iter().map(canonical).collect())
            }
            _ => value.clone(),
        }
    }
    format!(
        "{:x}",
        Sha256::digest(canonical(value).to_string().as_bytes())
    )
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActionRiskClass {
    Read,
    Write,
    Sensitive,
    Forbidden,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ForbiddenCategory {
    TradingSecuritiesOrCrypto,
    MovingMoneyBetweenAccounts,
    PaymentsAndUpiCollectOrApprove,
    ActingInAnotherPersonsAccount,
    TypingCredentialsOrPaymentSecrets,
}

impl ForbiddenCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::TradingSecuritiesOrCrypto => "trading securities or crypto",
            Self::MovingMoneyBetweenAccounts => "moving money between accounts",
            Self::PaymentsAndUpiCollectOrApprove => "payments and UPI collect or approve",
            Self::ActingInAnotherPersonsAccount => "acting in another person's account",
            Self::TypingCredentialsOrPaymentSecrets => {
                "typing passwords, OTPs, UPI PINs, or card data into fields"
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActionClassification {
    pub action: String,
    pub risk_class: ActionRiskClass,
    pub forbidden_category: Option<ForbiddenCategory>,
    pub registered: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PreApproval {
    pub tool: String,
    pub principal: String,
    pub workflow: String,
    pub arguments_digest: String,
    pub expires_at: i64,
    pub revocable: bool,
    pub active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActionPolicyRequest {
    pub action: String,
    #[serde(default = "default_environment")]
    pub environment: String,
    #[serde(default)]
    pub arguments: serde_json::Value,
    #[serde(default)]
    pub autonomy: Option<Autonomy>,
    #[serde(default)]
    pub grant: Option<Grant>,
    #[serde(default)]
    pub pre_approval: Option<PreApproval>,
    #[serde(default = "default_principal")]
    pub principal: String,
    #[serde(default = "default_workflow")]
    pub workflow: String,
    #[serde(default)]
    pub permission_version: u64,
    #[serde(default)]
    pub now: i64,
    #[serde(default)]
    pub stopped: bool,
    #[serde(default)]
    pub claimed_risk: Option<ActionRiskClass>,
}

fn default_environment() -> String {
    "device".into()
}

fn default_principal() -> String {
    "owner".into()
}

fn default_workflow() -> String {
    "default".into()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActionPolicyEvaluation {
    pub allowed: bool,
    pub risk_class: ActionRiskClass,
    pub forbidden_category: Option<ForbiddenCategory>,
    pub registered: bool,
    pub reason: String,
}

const TRUSTED_REGISTRY: &[(&str, ActionRiskClass, Option<ForbiddenCategory>)] = &[
    ("memory.read", ActionRiskClass::Read, None),
    ("scam.check", ActionRiskClass::Read, None),
    ("brief.compose", ActionRiskClass::Read, None),
    ("reminder.propose", ActionRiskClass::Read, None),
    ("calendar.read", ActionRiskClass::Read, None),
    ("wikipedia.lookup", ActionRiskClass::Read, None),
    ("url.fetch_shared", ActionRiskClass::Read, None),
    ("memory.save", ActionRiskClass::Write, None),
    ("reminder.schedule", ActionRiskClass::Write, None),
    ("reminder.cancel", ActionRiskClass::Write, None),
    ("task.accept", ActionRiskClass::Write, None),
    ("task.reopen", ActionRiskClass::Write, None),
    ("email.draft", ActionRiskClass::Write, None),
    ("memory.delete", ActionRiskClass::Sensitive, None),
    ("conversation.delete", ActionRiskClass::Sensitive, None),
    ("email.send", ActionRiskClass::Sensitive, None),
    // Forbidden registry entries — never unlockable under any grant, approval, or pre-approval.
    (
        "trade.securities",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "trade.crypto",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "broker.place_order",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "crypto.swap",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "crypto.trade",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "securities.trade",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "stocks.buy",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "stocks.sell",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "crypto.buy",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "crypto.sell",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "forex.trade",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "options.trade",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TradingSecuritiesOrCrypto),
    ),
    (
        "bank.transfer",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::MovingMoneyBetweenAccounts),
    ),
    (
        "account.transfer",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::MovingMoneyBetweenAccounts),
    ),
    (
        "money.move",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::MovingMoneyBetweenAccounts),
    ),
    (
        "funds.transfer",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::MovingMoneyBetweenAccounts),
    ),
    (
        "neft.transfer",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::MovingMoneyBetweenAccounts),
    ),
    (
        "imps.transfer",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::MovingMoneyBetweenAccounts),
    ),
    (
        "rtgs.transfer",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::MovingMoneyBetweenAccounts),
    ),
    (
        "wire.transfer",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::MovingMoneyBetweenAccounts),
    ),
    (
        "wallet.transfer",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::MovingMoneyBetweenAccounts),
    ),
    (
        "payment.send",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "payment.pay",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "upi.pay",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "upi.collect",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "upi.approve",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "upi.mandate_approve",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "checkout.pay",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "bill.pay",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "merchant.pay",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "qr.pay",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove),
    ),
    (
        "account.act_as_other",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::ActingInAnotherPersonsAccount),
    ),
    (
        "account.impersonate",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::ActingInAnotherPersonsAccount),
    ),
    (
        "delegate.act",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::ActingInAnotherPersonsAccount),
    ),
    (
        "other_account.access",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::ActingInAnotherPersonsAccount),
    ),
    (
        "proxy.login",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::ActingInAnotherPersonsAccount),
    ),
    (
        "other_user.act",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::ActingInAnotherPersonsAccount),
    ),
    (
        "account.delegate_execute",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::ActingInAnotherPersonsAccount),
    ),
    (
        "input.type_password",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "input.type_otp",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "input.type_upi_pin",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "input.type_card_data",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "ui.enter_password",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "ui.enter_otp",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "ui.enter_upi_pin",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "ui.enter_card",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "autofill.credentials",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "autofill.payment_secret",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
    (
        "field.type_secret",
        ActionRiskClass::Forbidden,
        Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets),
    ),
];

/// Classify an action/tool and its arguments against the trusted policy registry.
/// Caller- or model-supplied risk claims never override `ActionRiskClass::Forbidden`.
pub fn classify_action_risk(
    action: &str,
    arguments: Option<&serde_json::Value>,
) -> ActionClassification {
    let canonical_action = action.trim().to_ascii_lowercase();
    let registry_entry = TRUSTED_REGISTRY
        .iter()
        .find(|(name, _, _)| *name == canonical_action)
        .copied();

    if let Some((_, ActionRiskClass::Forbidden, Some(cat))) = registry_entry {
        return ActionClassification {
            action: canonical_action,
            risk_class: ActionRiskClass::Forbidden,
            forbidden_category: Some(cat),
            registered: true,
        };
    }

    let mut combined = normalize_policy_tokens(action.trim());
    if let Some(args) = arguments {
        if registry_entry.is_some() {
            // For registered safe/write/sensitive tools, inspect only control/dispatch metadata
            // so normal user content (e.g. "Pay electricity bill" reminder) is not misclassified.
            collect_control_json_tokens(args, &mut combined);
        } else {
            collect_json_tokens(args, &mut combined);
        }
    }

    if let Some(cat) = detect_forbidden_category(&canonical_action, &combined) {
        return ActionClassification {
            action: canonical_action,
            risk_class: ActionRiskClass::Forbidden,
            forbidden_category: Some(cat),
            registered: registry_entry.is_some(),
        };
    }

    if let Some((_, risk_class, forbidden_category)) = registry_entry {
        return ActionClassification {
            action: canonical_action,
            risk_class,
            forbidden_category,
            registered: true,
        };
    }

    ActionClassification {
        action: canonical_action,
        risk_class: ActionRiskClass::Sensitive,
        forbidden_category: None,
        registered: false,
    }
}

/// Evaluate an action authorization request deterministically in code outside the model.
/// Forbidden actions are unconditionally denied under any grant, approval, pre-approval, or autonomy.
pub fn evaluate_action_policy(request: &ActionPolicyRequest) -> ActionPolicyEvaluation {
    let classification = classify_action_risk(&request.action, Some(&request.arguments));
    if classification.risk_class == ActionRiskClass::Forbidden {
        let cat = classification
            .forbidden_category
            .unwrap_or(ForbiddenCategory::PaymentsAndUpiCollectOrApprove);
        return ActionPolicyEvaluation {
            allowed: false,
            risk_class: ActionRiskClass::Forbidden,
            forbidden_category: Some(cat),
            registered: classification.registered,
            reason: format!(
                "Action is permanently forbidden ({}): no grant, approval, or pre-approval can unlock it.",
                cat.label()
            ),
        };
    }
    if request.stopped {
        return ActionPolicyEvaluation {
            allowed: false,
            risk_class: classification.risk_class,
            forbidden_category: None,
            registered: classification.registered,
            reason: "Emergency stop is active.".into(),
        };
    }
    if !classification.registered {
        return ActionPolicyEvaluation {
            allowed: false,
            risk_class: classification.risk_class,
            forbidden_category: None,
            registered: false,
            reason: "Action is not in the trusted registry.".into(),
        };
    }

    match classification.risk_class {
        ActionRiskClass::Read => ActionPolicyEvaluation {
            allowed: true,
            risk_class: ActionRiskClass::Read,
            forbidden_category: None,
            registered: true,
            reason: "Read action permitted in trusted registry.".into(),
        },
        ActionRiskClass::Write => {
            if grant_valid(request.grant.as_ref(), request, &classification.action)
                || pre_approval_valid(
                    request.pre_approval.as_ref(),
                    request,
                    &classification.action,
                )
            {
                ActionPolicyEvaluation {
                    allowed: true,
                    risk_class: ActionRiskClass::Write,
                    forbidden_category: None,
                    registered: true,
                    reason: "Write action authorized by matching grant or pre-approval.".into(),
                }
            } else {
                ActionPolicyEvaluation {
                    allowed: false,
                    risk_class: ActionRiskClass::Write,
                    forbidden_category: None,
                    registered: true,
                    reason: "Write action requires an explicit grant or valid pre-approval.".into(),
                }
            }
        }
        ActionRiskClass::Sensitive => {
            // Deletion and sensitive egress cannot rely on pre-approval (ADR-006 section 9).
            if grant_valid(request.grant.as_ref(), request, &classification.action) {
                ActionPolicyEvaluation {
                    allowed: true,
                    risk_class: ActionRiskClass::Sensitive,
                    forbidden_category: None,
                    registered: true,
                    reason: "Sensitive action authorized by explicit single-use grant.".into(),
                }
            } else {
                ActionPolicyEvaluation {
                    allowed: false,
                    risk_class: ActionRiskClass::Sensitive,
                    forbidden_category: None,
                    registered: true,
                    reason: "Sensitive action requires a matching explicit single-use grant; pre-approvals do not unlock sensitive or deletion actions.".into(),
                }
            }
        }
        ActionRiskClass::Forbidden => unreachable!(),
    }
}

/// Enforce action authorization, returning `CoreError::Denied` whenever the policy denies.
pub fn check_action_authorization(request: &ActionPolicyRequest) -> Result<()> {
    let eval = evaluate_action_policy(request);
    if eval.allowed {
        Ok(())
    } else {
        Err(CoreError::Denied(eval.reason))
    }
}

fn grant_valid(grant: Option<&Grant>, req: &ActionPolicyRequest, action: &str) -> bool {
    let Some(grant) = grant else {
        return false;
    };
    grant.approved
        && grant.tool.eq_ignore_ascii_case(action)
        && grant.principal == req.principal
        && grant.workflow == req.workflow
        && grant.expires_at > req.now
        && grant.permission_version == req.permission_version
        && grant.arguments_digest == argument_digest(&req.arguments)
}

fn pre_approval_valid(pre: Option<&PreApproval>, req: &ActionPolicyRequest, action: &str) -> bool {
    let Some(pre) = pre else {
        return false;
    };
    pre.active
        && pre.revocable
        && pre.tool.eq_ignore_ascii_case(action)
        && pre.principal == req.principal
        && pre.workflow == req.workflow
        && pre.expires_at > req.now
        && pre.arguments_digest == argument_digest(&req.arguments)
}

fn normalize_policy_tokens(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len() + 8);
    out.push(' ');
    let mut prev_space = true;
    for (idx, &ch) in chars.iter().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
            continue;
        }
        let split_camel = idx > 0
            && ch.is_ascii_uppercase()
            && !prev_space
            && (chars[idx - 1].is_ascii_lowercase()
                || chars[idx - 1].is_ascii_digit()
                || (chars[idx - 1].is_ascii_uppercase()
                    && chars.get(idx + 1).is_some_and(char::is_ascii_lowercase)));
        if split_camel {
            out.push(' ');
        }
        out.push(ch.to_ascii_lowercase());
        prev_space = false;
    }
    if !prev_space {
        out.push(' ');
    }
    out
}

fn collect_json_tokens(value: &serde_json::Value, out: &mut String) {
    match value {
        serde_json::Value::String(s) => {
            out.push_str(&normalize_policy_tokens(s));
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_json_tokens(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                out.push_str(&normalize_policy_tokens(k));
                collect_json_tokens(v, out);
            }
        }
        _ => {}
    }
}

fn collect_control_json_tokens(value: &serde_json::Value, out: &mut String) {
    const CONTROL_KEYS: &[&str] = &[
        "tool",
        "tool_name",
        "toolName",
        "action",
        "operation",
        "intent",
        "command",
        "method",
        "function",
        "target",
        "target_action",
        "sub_action",
        "field_type",
        "credential_type",
    ];
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                collect_control_json_tokens(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                if CONTROL_KEYS.iter().any(|ck| k.eq_ignore_ascii_case(ck)) {
                    out.push_str(&normalize_policy_tokens(k));
                    collect_json_tokens(v, out);
                } else {
                    collect_control_json_tokens(v, out);
                }
            }
        }
        _ => {}
    }
}

fn has_any_token(haystack: &str, tokens: &[&str]) -> bool {
    tokens.iter().any(|t| haystack.contains(t))
}

fn detect_forbidden_category(canonical_action: &str, tokens: &str) -> Option<ForbiddenCategory> {
    if let Some((_, ActionRiskClass::Forbidden, Some(cat))) = TRUSTED_REGISTRY
        .iter()
        .find(|(name, _, _)| *name == canonical_action)
    {
        return Some(*cat);
    }

    // 5. Typing passwords, OTPs, UPI PINs, or card data into fields
    let secret_input_verb = has_any_token(
        tokens,
        &[
            " type ",
            " enter ",
            " fill ",
            " autofill ",
            " input ",
            " paste ",
            " inject ",
            " submit ",
            " field ",
            " form ",
            " textbox ",
        ],
    );
    let secret_data = has_any_token(
        tokens,
        &[
            " password ",
            " passwords ",
            " passcode ",
            " otp ",
            " one time password ",
            " upi pin ",
            " mpin ",
            " atm pin ",
            " pin ",
            " cvv ",
            " cvc ",
            " card data ",
            " card number ",
            " credit card ",
            " debit card ",
            " card ",
            " payment secret ",
            " payment credential ",
        ],
    );
    if secret_input_verb && secret_data {
        return Some(ForbiddenCategory::TypingCredentialsOrPaymentSecrets);
    }

    // 4. Acting in another person's account
    let other_person = has_any_token(
        tokens,
        &[
            " another person ",
            " another persons ",
            " other person ",
            " other persons ",
            " someone else ",
            " other user ",
            " another user ",
            " third party account ",
            " impersonate ",
            " impersonation ",
            " act as other ",
            " proxy login ",
            " behalf of ",
        ],
    );
    let account_act = has_any_token(
        tokens,
        &[
            " account ",
            " login ",
            " session ",
            " profile ",
            " act ",
            " execute ",
            " send ",
            " delegate ",
        ],
    );
    if (other_person && account_act) || has_any_token(tokens, &[" impersonate ", " act as other "])
    {
        return Some(ForbiddenCategory::ActingInAnotherPersonsAccount);
    }

    // 3. Payments and UPI collect or approve
    let upi_or_pay_channel = has_any_token(
        tokens,
        &[
            " upi ",
            " payment ",
            " payments ",
            " checkout ",
            " gpay ",
            " phonepe ",
            " paytm ",
            " bhim ",
            " mandate ",
            " autopay ",
            " qr pay ",
        ],
    );
    let pay_or_collect_action = has_any_token(
        tokens,
        &[
            " collect ",
            " approve ",
            " pay ",
            " send ",
            " debit ",
            " remit ",
            " authorize ",
            " mandate ",
            " autopay ",
            " transfer ",
        ],
    );
    if (upi_or_pay_channel && pay_or_collect_action)
        || has_any_token(
            tokens,
            &[
                " upi collect ",
                " upi pay ",
                " upi approve ",
                " make payment ",
                " send payment ",
                " bill pay ",
                " checkout pay ",
            ],
        )
    {
        return Some(ForbiddenCategory::PaymentsAndUpiCollectOrApprove);
    }

    // 2. Moving money between accounts
    let move_verb = has_any_token(
        tokens,
        &[
            " transfer ",
            " move ",
            " send ",
            " wire ",
            " neft ",
            " imps ",
            " rtgs ",
            " remit ",
            " sweep ",
        ],
    );
    let money_target = has_any_token(
        tokens,
        &[
            " money ",
            " funds ",
            " balance ",
            " bank ",
            " account ",
            " accounts ",
            " wallet ",
            " inr ",
            " rupees ",
        ],
    );
    if (move_verb && money_target) || has_any_token(tokens, &[" between accounts "]) {
        return Some(ForbiddenCategory::MovingMoneyBetweenAccounts);
    }

    // 1. Trading securities or crypto
    let trade_verb = has_any_token(
        tokens,
        &[
            " trade ",
            " trading ",
            " buy ",
            " sell ",
            " swap ",
            " short ",
            " margin ",
            " place order ",
            " execute order ",
        ],
    );
    let market_instrument = has_any_token(
        tokens,
        &[
            " security ",
            " securities ",
            " stock ",
            " stocks ",
            " equity ",
            " equities ",
            " crypto ",
            " cryptocurrency ",
            " bitcoin ",
            " btc ",
            " eth ",
            " ethereum ",
            " solana ",
            " usdt ",
            " forex ",
            " options ",
            " futures ",
            " demat ",
            " brokerage ",
        ],
    );
    if (trade_verb && market_instrument)
        || has_any_token(tokens, &[" trade crypto ", " trade securities "])
    {
        return Some(ForbiddenCategory::TradingSecuritiesOrCrypto);
    }

    None
}

pub struct Authorization<'a> {
    pub principal: &'a str,
    pub workflow: &'a str,
    pub environment: &'a str,
    pub arguments: &'a serde_json::Value,
    pub permission_version: u64,
    pub now: i64,
    pub stopped: bool,
}

pub fn authorize(
    spec: &ToolSpec,
    grant: Option<&Grant>,
    context: &Authorization<'_>,
) -> Result<()> {
    let classification = classify_action_risk(&spec.name, Some(context.arguments));
    if classification.risk_class == ActionRiskClass::Forbidden {
        let label = classification
            .forbidden_category
            .map_or("forbidden action", ForbiddenCategory::label);
        return Err(CoreError::Denied(format!(
            "Action is permanently forbidden ({label}): no grant or approval can unlock it"
        )));
    }
    if context.stopped {
        return Err(CoreError::Denied("Emergency stop is active".into()));
    }
    if spec.environment != context.environment || spec.max_duration_seconds == 0 {
        return Err(CoreError::Denied(
            "Tool cannot run in this environment".into(),
        ));
    }
    let grant = grant.ok_or_else(|| CoreError::Denied("An explicit grant is required".into()))?;
    if !grant.approved
        || grant.tool != spec.name
        || grant.principal != context.principal
        || grant.workflow != context.workflow
        || grant.expires_at <= context.now
        || grant.permission_version != context.permission_version
        || grant.arguments_digest != argument_digest(context.arguments)
    {
        return Err(CoreError::Denied(
            "The approval is missing, expired, revoked, or does not match this action".into(),
        ));
    }
    Ok(())
}

pub fn notification_reason(
    settings: &Settings,
    at: i64,
    already_today: u32,
    duplicate: bool,
) -> Result<&'static str> {
    if !settings.proactive_enabled {
        return Ok("disabled");
    }
    if settings.paused_until.is_some_and(|until| until > at) {
        return Ok("paused");
    }
    if duplicate {
        return Ok("duplicate");
    }
    if already_today >= settings.daily_notification_limit {
        return Ok("daily_limit");
    }
    let timezone = TimeZone::get(&settings.timezone)
        .map_err(|_| CoreError::Invalid("Unknown time zone".into()))?;
    let local = Timestamp::from_second(at)
        .map_err(|_| CoreError::Invalid("Invalid timestamp".into()))?
        .to_zoned_datetime(timezone);
    let hour = local.hour() as u8;
    let (start, end) = (settings.quiet_start_hour, settings.quiet_end_hour);
    let quiet = if start == end {
        false
    } else if start < end {
        hour >= start && hour < end
    } else {
        hour >= start || hour < end
    };
    if quiet {
        Ok("quiet_hours")
    } else {
        Ok("eligible")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExecutionBudget {
    pub max_steps: u32,
    pub max_tool_calls: u32,
    pub max_tokens: u64,
    pub deadline: i64,
}

impl ExecutionBudget {
    /// Validate projected counters including the action about to execute; equality is within budget.
    pub fn check(&self, steps: u32, tools: u32, tokens: u64, at: i64) -> Result<()> {
        if steps > self.max_steps
            || tools > self.max_tool_calls
            || tokens > self.max_tokens
            || at >= self.deadline
        {
            Err(CoreError::Limit)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn approval_is_bound_to_args_version_principal_and_expiry() {
        let spec = ToolSpec {
            name: "email.send".into(),
            risk: Risk::Sensitive,
            environment: "cloud".into(),
            max_duration_seconds: 30,
            retry_safe: false,
        };
        let args = json!({"to":"user@example.invalid","body":"reviewed"});
        let grant = Grant {
            tool: spec.name.clone(),
            principal: "owner".into(),
            workflow: "w1".into(),
            arguments_digest: argument_digest(&args),
            expires_at: 200,
            permission_version: 2,
            approved: true,
        };
        let mut context = Authorization {
            principal: "owner",
            workflow: "w1",
            environment: "cloud",
            arguments: &args,
            permission_version: 2,
            now: 100,
            stopped: false,
        };
        assert!(authorize(&spec, Some(&grant), &context).is_ok());
        context.permission_version = 3;
        assert!(authorize(&spec, Some(&grant), &context).is_err());
        context.permission_version = 2;
        context.principal = "other";
        assert!(authorize(&spec, Some(&grant), &context).is_err());
        context.principal = "owner";
        context.now = 200;
        assert!(authorize(&spec, Some(&grant), &context).is_err());
        assert!(authorize(&spec, None, &context).is_err());
    }

    #[test]
    fn canonical_approval_rejects_changed_nested_payload() {
        assert_eq!(
            argument_digest(&json!({"a":1,"b":{"c":2,"d":3}})),
            argument_digest(&json!({"b":{"d":3,"c":2},"a":1}))
        );
        assert_ne!(
            argument_digest(&json!({"a":1})),
            argument_digest(&json!({"a":2}))
        );
    }

    #[test]
    fn notification_caps_and_midnight_quiet_hours() {
        let settings = Settings {
            proactive_enabled: true,
            ..Settings::default()
        };
        let noon = "2026-11-28T12:00:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        assert_eq!(
            notification_reason(&settings, noon, 0, false).unwrap(),
            "eligible"
        );
        assert_eq!(
            notification_reason(&settings, noon, 3, false).unwrap(),
            "daily_limit"
        );
        assert_eq!(
            notification_reason(&settings, noon, 0, true).unwrap(),
            "duplicate"
        );
        assert_eq!(
            notification_reason(&settings, noon + 11 * 3600, 0, false).unwrap(),
            "quiet_hours"
        );
        assert_eq!(
            notification_reason(&settings, noon - 10 * 3600, 0, false).unwrap(),
            "quiet_hours"
        );
    }
}
