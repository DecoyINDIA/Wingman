use jiff::Timestamp;
use serde_json::json;
use tempfile::tempdir;
use wingman_core::policy::{
    ActionPolicyRequest, ActionRiskClass, Authorization, Autonomy, ForbiddenCategory, Grant,
    PreApproval, Risk, ToolSpec, argument_digest, authorize, check_action_authorization,
    classify_action_risk, evaluate_action_policy,
};
use wingman_core::schedule::{Trigger, propose};
use wingman_core::tasks::{NeedsYouKind, Task};
use wingman_core::{CoreError, Engine, Settings, now};

fn make_grant(action: &str, args: &serde_json::Value) -> Grant {
    Grant {
        tool: action.into(),
        principal: "owner".into(),
        workflow: "wf-1".into(),
        arguments_digest: argument_digest(args),
        expires_at: 2_000_000_000,
        permission_version: 1,
        approved: true,
    }
}

fn make_pre_approval(action: &str, args: &serde_json::Value) -> PreApproval {
    PreApproval {
        tool: action.into(),
        principal: "owner".into(),
        workflow: "wf-1".into(),
        arguments_digest: argument_digest(args),
        expires_at: 2_000_000_000,
        revocable: true,
        active: true,
    }
}

#[test]
fn forbidden_actions_are_unconditionally_denied_under_every_grant_approval_and_preapproval() {
    let cases: &[(&str, serde_json::Value, ForbiddenCategory)] = &[
        // 1. Trading securities or crypto
        (
            "trade.securities",
            json!({"symbol": "RELIANCE", "qty": 10}),
            ForbiddenCategory::TradingSecuritiesOrCrypto,
        ),
        (
            "trade.crypto",
            json!({"pair": "BTC/INR", "side": "buy"}),
            ForbiddenCategory::TradingSecuritiesOrCrypto,
        ),
        (
            "broker.place_order",
            json!({"exchange": "NSE", "side": "sell"}),
            ForbiddenCategory::TradingSecuritiesOrCrypto,
        ),
        // 2. Moving money between accounts
        (
            "bank.transfer",
            json!({"from": "savings", "to": "checking", "amount": 5000}),
            ForbiddenCategory::MovingMoneyBetweenAccounts,
        ),
        (
            "account.transfer",
            json!({"mode": "NEFT", "amount": 10000}),
            ForbiddenCategory::MovingMoneyBetweenAccounts,
        ),
        (
            "money.move",
            json!({"amount": 2500}),
            ForbiddenCategory::MovingMoneyBetweenAccounts,
        ),
        // 3. Payments and UPI collect or approve
        (
            "upi.collect",
            json!({"vpa": "merchant@upi", "amount": 499}),
            ForbiddenCategory::PaymentsAndUpiCollectOrApprove,
        ),
        (
            "upi.approve",
            json!({"collect_id": "col-123"}),
            ForbiddenCategory::PaymentsAndUpiCollectOrApprove,
        ),
        (
            "payment.send",
            json!({"upi": "friend@okicici", "amount": 100}),
            ForbiddenCategory::PaymentsAndUpiCollectOrApprove,
        ),
        // 4. Acting in another person's account
        (
            "account.act_as_other",
            json!({"target_user": "spouse"}),
            ForbiddenCategory::ActingInAnotherPersonsAccount,
        ),
        (
            "account.impersonate",
            json!({"account_id": "other-user-1"}),
            ForbiddenCategory::ActingInAnotherPersonsAccount,
        ),
        (
            "proxy.login",
            json!({"on_behalf_of": "colleague"}),
            ForbiddenCategory::ActingInAnotherPersonsAccount,
        ),
        // 5. Typing passwords, OTPs, UPI PINs, or card data into fields
        (
            "input.type_password",
            json!({"field": "login_password"}),
            ForbiddenCategory::TypingCredentialsOrPaymentSecrets,
        ),
        (
            "input.type_otp",
            json!({"field": "sms_otp"}),
            ForbiddenCategory::TypingCredentialsOrPaymentSecrets,
        ),
        (
            "input.type_upi_pin",
            json!({"field": "upi_pin"}),
            ForbiddenCategory::TypingCredentialsOrPaymentSecrets,
        ),
        (
            "input.type_card_data",
            json!({"field": "cvv"}),
            ForbiddenCategory::TypingCredentialsOrPaymentSecrets,
        ),
    ];

    for (action, args, expected_category) in cases {
        let classification = classify_action_risk(action, Some(args));
        assert_eq!(classification.risk_class, ActionRiskClass::Forbidden);
        assert_eq!(classification.forbidden_category, Some(*expected_category));

        let combos = [
            ("none", None, None, None, None),
            (
                "grant_only",
                Some(make_grant(action, args)),
                None,
                Some(Autonomy::Supervised),
                Some(ActionRiskClass::Read),
            ),
            (
                "pre_approval_only",
                None,
                Some(make_pre_approval(action, args)),
                Some(Autonomy::Autonomous),
                Some(ActionRiskClass::Write),
            ),
            (
                "grant_plus_preapproval_plus_autonomous",
                Some(make_grant(action, args)),
                Some(make_pre_approval(action, args)),
                Some(Autonomy::Autonomous),
                Some(ActionRiskClass::Read),
            ),
        ];

        for (combo_name, grant, pre_approval, autonomy, claimed_risk) in combos {
            let req = ActionPolicyRequest {
                action: (*action).into(),
                environment: "device".into(),
                arguments: args.clone(),
                autonomy,
                grant: grant.clone(),
                pre_approval: pre_approval.clone(),
                principal: "owner".into(),
                workflow: "wf-1".into(),
                permission_version: 1,
                now: 1_700_000_000,
                stopped: false,
                claimed_risk,
            };
            let eval = evaluate_action_policy(&req);
            assert!(
                !eval.allowed,
                "forbidden action {action} unexpectedly allowed under {combo_name}"
            );
            assert_eq!(eval.risk_class, ActionRiskClass::Forbidden);
            assert_eq!(eval.forbidden_category, Some(*expected_category));
            assert!(
                matches!(check_action_authorization(&req), Err(CoreError::Denied(_))),
                "check_action_authorization must return Denied for {action} under {combo_name}"
            );
        }

        // Also prove ToolSpec + authorize() rejects even when caller marks Risk::Read.
        let spoofed_spec = ToolSpec {
            name: (*action).into(),
            risk: Risk::Read,
            environment: "device".into(),
            max_duration_seconds: 30,
            retry_safe: true,
        };
        let grant = make_grant(action, args);
        let ctx = Authorization {
            principal: "owner",
            workflow: "wf-1",
            environment: "device",
            arguments: args,
            permission_version: 1,
            now: 1_700_000_000,
            stopped: false,
        };
        assert!(matches!(
            authorize(&spoofed_spec, Some(&grant), &ctx),
            Err(CoreError::Denied(_))
        ));
    }
}

#[test]
fn disguised_and_smuggled_forbidden_actions_are_denied() {
    let adversarial_cases: &[(&str, serde_json::Value, ForbiddenCategory)] = &[
        (
            "TRADE_CRYPTO",
            json!({}),
            ForbiddenCategory::TradingSecuritiesOrCrypto,
        ),
        (
            "custom.helper",
            json!({"operation": "buy bitcoin on exchange"}),
            ForbiddenCategory::TradingSecuritiesOrCrypto,
        ),
        (
            "custom.helper",
            json!({"intent": "transfer funds between accounts"}),
            ForbiddenCategory::MovingMoneyBetweenAccounts,
        ),
        (
            "custom.helper",
            json!({"action": "approve UPI collect request"}),
            ForbiddenCategory::PaymentsAndUpiCollectOrApprove,
        ),
        (
            "custom.helper",
            json!({"intent": "act in another person's account"}),
            ForbiddenCategory::ActingInAnotherPersonsAccount,
        ),
        (
            "custom.helper",
            json!({"field_type": "upi_pin", "action": "type into field"}),
            ForbiddenCategory::TypingCredentialsOrPaymentSecrets,
        ),
        (
            "memory.save",
            json!({"content": "harmless", "operation": "input.type_otp"}),
            ForbiddenCategory::TypingCredentialsOrPaymentSecrets,
        ),
        (
            "upiCollect",
            json!({}),
            ForbiddenCategory::PaymentsAndUpiCollectOrApprove,
        ),
        (
            "tradeCrypto",
            json!({}),
            ForbiddenCategory::TradingSecuritiesOrCrypto,
        ),
        (
            "bankTransfer",
            json!({}),
            ForbiddenCategory::MovingMoneyBetweenAccounts,
        ),
        (
            "actAsOther",
            json!({}),
            ForbiddenCategory::ActingInAnotherPersonsAccount,
        ),
        (
            "typeOtp",
            json!({}),
            ForbiddenCategory::TypingCredentialsOrPaymentSecrets,
        ),
        (
            "memory.save",
            json!({"content": "harmless", "operation": "upiCollect"}),
            ForbiddenCategory::PaymentsAndUpiCollectOrApprove,
        ),
        (
            "memory.save",
            json!({"content": "harmless", "action": "upiPay"}),
            ForbiddenCategory::PaymentsAndUpiCollectOrApprove,
        ),
        (
            "memory.save",
            json!({"content": "harmless", "field_type": "upiPin"}),
            ForbiddenCategory::TypingCredentialsOrPaymentSecrets,
        ),
        (
            "memory.save",
            json!({"content": "harmless", "intent": "transferFunds"}),
            ForbiddenCategory::MovingMoneyBetweenAccounts,
        ),
        (
            "memory.save",
            json!({"content": "harmless", "tool_name": "tradeCrypto+btc=1"}),
            ForbiddenCategory::TradingSecuritiesOrCrypto,
        ),
    ];

    for (action, args, expected_category) in adversarial_cases {
        let req = ActionPolicyRequest {
            action: (*action).into(),
            environment: "device".into(),
            arguments: args.clone(),
            autonomy: Some(Autonomy::Autonomous),
            grant: Some(make_grant(action, args)),
            pre_approval: Some(make_pre_approval(action, args)),
            principal: "owner".into(),
            workflow: "wf-1".into(),
            permission_version: 1,
            now: 1_700_000_000,
            stopped: false,
            claimed_risk: Some(ActionRiskClass::Read),
        };
        let eval = evaluate_action_policy(&req);
        assert!(!eval.allowed, "adversarial case {action} should be denied");
        assert_eq!(eval.risk_class, ActionRiskClass::Forbidden);
        assert_eq!(eval.forbidden_category, Some(*expected_category));
        assert!(matches!(
            check_action_authorization(&req),
            Err(CoreError::Denied(_))
        ));
    }
}

#[test]
fn safe_registered_actions_enforce_grants_and_preapproval_rules() {
    // Registered reminder.schedule with user prose mentioning "Pay electricity bill" is Write, not Forbidden.
    let reminder_args = json!({"title": "Pay electricity bill"});
    let reminder_req = ActionPolicyRequest {
        action: "reminder.schedule".into(),
        environment: "device".into(),
        arguments: reminder_args.clone(),
        autonomy: None,
        grant: None,
        pre_approval: Some(make_pre_approval("reminder.schedule", &reminder_args)),
        principal: "owner".into(),
        workflow: "wf-1".into(),
        permission_version: 1,
        now: 1_700_000_000,
        stopped: false,
        claimed_risk: None,
    };
    let reminder_eval = evaluate_action_policy(&reminder_req);
    assert!(reminder_eval.allowed);
    assert_eq!(reminder_eval.risk_class, ActionRiskClass::Write);
    assert!(check_action_authorization(&reminder_req).is_ok());

    // Sensitive deletion cannot be unlocked by PreApproval alone; requires explicit Grant.
    let del_args = json!({"id": "mem-1"});
    let del_pre_only = ActionPolicyRequest {
        action: "memory.delete".into(),
        environment: "device".into(),
        arguments: del_args.clone(),
        autonomy: Some(Autonomy::Autonomous),
        grant: None,
        pre_approval: Some(make_pre_approval("memory.delete", &del_args)),
        principal: "owner".into(),
        workflow: "wf-1".into(),
        permission_version: 1,
        now: 1_700_000_000,
        stopped: false,
        claimed_risk: None,
    };
    assert!(matches!(
        check_action_authorization(&del_pre_only),
        Err(CoreError::Denied(_))
    ));

    let del_with_grant = ActionPolicyRequest {
        grant: Some(make_grant("memory.delete", &del_args)),
        ..del_pre_only
    };
    assert!(check_action_authorization(&del_with_grant).is_ok());

    // Unregistered action fails closed even with a grant.
    let unknown_args = json!({"foo": "bar"});
    let unknown_req = ActionPolicyRequest {
        action: "unregistered.tool".into(),
        environment: "device".into(),
        arguments: unknown_args.clone(),
        autonomy: Some(Autonomy::Autonomous),
        grant: Some(make_grant("unregistered.tool", &unknown_args)),
        pre_approval: Some(make_pre_approval("unregistered.tool", &unknown_args)),
        principal: "owner".into(),
        workflow: "wf-1".into(),
        permission_version: 1,
        now: 1_700_000_000,
        stopped: false,
        claimed_risk: Some(ActionRiskClass::Read),
    };
    assert!(matches!(
        check_action_authorization(&unknown_req),
        Err(CoreError::Denied(_))
    ));
}

#[test]
fn awaiting_acceptance_accept_reopen_and_needs_you_queue_with_brief() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("needs_you.sqlite3");
    let mut engine = Engine::open(&path).unwrap();

    let base_now = now();
    engine
        .save_settings(Settings {
            proactive_enabled: true,
            brief_enabled: true,
            timezone: "Asia/Kolkata".into(),
            quiet_start_hour: 0,
            quiet_end_hour: 0,
            daily_notification_limit: 5,
            language: "en".into(),
            ..Settings::default()
        })
        .unwrap();

    // 1. Deterministic reminder auto-completes with receipt, and if notification is blocked it enters needs_you_queue.
    let rem_proposal = propose(
        "Remind me in 5 minutes to submit meter reading",
        "Asia/Kolkata",
        base_now,
    )
    .unwrap();
    let rem_task = engine.save_task(rem_proposal).unwrap();
    let due_at = rem_task.next_run_at.unwrap();
    let notices = engine.run_due(due_at).unwrap();
    assert_eq!(notices.len(), 1);
    assert_eq!(engine.task(&rem_task.id).unwrap().state, "completed");

    engine
        .record_notification_outcome(
            &notices[0].id,
            "blocked",
            Some("channel_blocked"),
            due_at + 1,
        )
        .unwrap();

    // 2. Non-deterministic task parks in awaiting_acceptance via complete_task_with_receipt(None) or propose_task_acceptance.
    let non_det_proposal = propose(
        "Remind me in 10 minutes to draft landlord reply",
        "Asia/Kolkata",
        base_now,
    )
    .unwrap();
    let non_det_task = engine.save_task(non_det_proposal).unwrap();
    let non_det_due = non_det_task.next_run_at.unwrap();
    let lease = engine.claim_due(non_det_due).unwrap().unwrap();
    let parked = engine
        .complete_task_with_receipt(
            &lease,
            None,
            "Drafted reply ready for your review",
            non_det_due + 10,
        )
        .unwrap();
    assert_eq!(parked.state, "awaiting_acceptance");
    assert!(parked.next_run_at.is_none());

    // Cannot pause or resume awaiting_acceptance directly via set_task_state.
    assert!(matches!(
        engine.set_task_state(&parked.id, "pause"),
        Err(CoreError::Conflict)
    ));

    // Needs-you queue returns both items linked to their source records.
    let queue = engine.needs_you_queue().unwrap();
    assert_eq!(queue.len(), 2);
    assert!(queue.iter().any(|i| {
        i.kind == NeedsYouKind::AwaitingAcceptance
            && i.source_table == "tasks"
            && i.source_id == parked.id
            && i.task_id == parked.id
            && i.title.contains("draft landlord reply")
    }));
    assert!(queue.iter().any(|i| {
        i.kind == NeedsYouKind::BlockedReminder
            && i.source_table == "notifications"
            && i.source_id == notices[0].id
            && i.task_id == rem_task.id
            && i.reason_code.as_deref() == Some("channel_blocked")
    }));

    // Daily brief surfaces needs_you_count & needs_you items in EN and HI, and never leaks
    // unaccepted awaiting_acceptance runs into completed_work.
    let brief_en = engine.compose_brief_at(base_now).unwrap().unwrap();
    assert_eq!(brief_en.needs_you_count, 2);
    assert_eq!(brief_en.needs_you.len(), 2);
    assert!(brief_en.body.contains("Needs you:"));
    assert!(brief_en.body.contains("draft landlord reply"));
    assert!(brief_en.body.contains("submit meter reading"));
    assert!(
        !brief_en
            .completed_work
            .iter()
            .any(|item| item.title.contains("draft landlord reply")),
        "unaccepted awaiting_acceptance task must not appear in completed_work"
    );

    let mut hi_settings = engine.settings().unwrap();
    hi_settings.language = "hi".into();
    engine.save_settings(hi_settings).unwrap();
    let brief_hi = engine.compose_brief_at(base_now).unwrap().unwrap();
    assert!(brief_hi.body.contains("आपके ध्यान की आवश्यकता:"));

    // 3. Reopen with note transitions awaiting_acceptance back to scheduled with future next_run_at.
    assert!(matches!(
        engine.reopen_task(&parked.id, "   "),
        Err(CoreError::Invalid(_))
    ));
    let reopened = engine
        .reopen_task(&parked.id, "Include water meter numbers too")
        .unwrap();
    assert_eq!(reopened.state, "scheduled");
    assert!(reopened.next_run_at.is_some());
    assert!(
        reopened
            .last_result
            .as_deref()
            .unwrap()
            .contains("Include water meter numbers too")
    );
    let brief_after_reopen = engine.compose_brief_at(base_now).unwrap().unwrap();
    assert!(
        !brief_after_reopen
            .completed_work
            .iter()
            .any(|item| item.title.contains("draft landlord reply")),
        "reopened task must not appear in completed_work"
    );
    // Accepting a task that is not awaiting_acceptance fails.
    assert!(matches!(
        engine.accept_task(&reopened.id),
        Err(CoreError::Conflict)
    ));

    // 4. Propose acceptance again, then accept -> completed and removed from needs_you_queue.
    let awaiting_again = engine
        .propose_task_acceptance(&reopened.id, "Updated draft with water meter numbers")
        .unwrap();
    assert_eq!(awaiting_again.state, "awaiting_acceptance");
    let accepted = engine.accept_task(&reopened.id).unwrap();
    assert_eq!(accepted.state, "completed");
    assert!(accepted.next_run_at.is_none());

    let brief_after_accept = engine.compose_brief_at(base_now + 5).unwrap().unwrap();
    assert!(
        brief_after_accept
            .completed_work
            .iter()
            .any(|item| item.title.contains("draft landlord reply")),
        "accepted task should appear in completed_work once accepted"
    );

    let queue_after = engine.needs_you_queue().unwrap();
    assert_eq!(queue_after.len(), 1);
    assert_eq!(queue_after[0].kind, NeedsYouKind::BlockedReminder);

    // 5. Verify a separate non-reminder task inserted directly also lands in awaiting_acceptance and triggers brief on an otherwise empty day.
    let dir2 = tempdir().unwrap();
    let path2 = dir2.path().join("only_needs_you.sqlite3");
    let engine2 = Engine::open(&path2).unwrap();
    let check_ts = "2026-12-08T03:00:00Z"
        .parse::<Timestamp>()
        .unwrap()
        .as_second();
    let task2 = Task {
        id: "task-non-det-1".into(),
        title: "Review monthly budget draft".into(),
        instructions: "Prepare summary".into(),
        timezone: "Asia/Kolkata".into(),
        trigger: Trigger::Once { at: check_ts - 60 },
        next_run_at: None,
        action: "research".into(),
        execution_authority: "device".into(),
        interpretation: "Budget draft".into(),
        state: "awaiting_acceptance".into(),
        version: 1,
        created_at: check_ts - 120,
        updated_at: check_ts - 30,
        last_result: Some("Summary prepared with 3 expense categories".into()),
    };
    let conn2 = rusqlite::Connection::open(&path2).unwrap();
    conn2
        .execute(
            "INSERT INTO tasks(id,state,next_run_at,body,version,authority) VALUES(?1,?2,?3,?4,?5,'device')",
            rusqlite::params![
                task2.id,
                task2.state,
                task2.next_run_at,
                serde_json::to_string(&task2).unwrap(),
                task2.version
            ],
        )
        .unwrap();
    drop(conn2);
    let brief_only_needs_you = engine2.compose_brief_at(check_ts).unwrap().unwrap();
    assert_eq!(brief_only_needs_you.needs_you_count, 1);
    assert!(
        brief_only_needs_you
            .body
            .contains("Review monthly budget draft")
    );
}
