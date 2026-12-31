//! Unit and contract tests for `foundation_auth::authorization`.

use foundation_auth::{
    ActionKind, AllowAllAuthorizer, Audience, AuthDecision, AuthRequest, Authorizer,
    CapabilityRule, PrincipalKind, ScopeAuthorizer,
};
use futures_util::future::FutureExt;

fn block_ready<F: std::future::Future>(fut: F) -> F::Output {
    fut.now_or_never()
        .expect("in-memory authorizer future must resolve immediately")
}

fn req(
    principal_kind: Option<PrincipalKind>,
    subject: &str,
    action_name: &str,
    action_kind: ActionKind,
    audience: Audience,
    resource_scope: Option<&str>,
) -> AuthRequest {
    AuthRequest {
        principal_kind,
        subject: subject.to_string(),
        action_name: action_name.to_string(),
        action_kind,
        audience,
        resource_scope: resource_scope.map(ToString::to_string),
        now_ms: 1_000,
        approval_id: None,
    }
}

#[test]
fn audience_matrix_enforces_strict_symmetry() {
    assert!(Audience::Human.permits(PrincipalKind::Human));
    assert!(!Audience::Human.permits(PrincipalKind::Agent));
    assert!(!Audience::Human.permits(PrincipalKind::Worker));

    assert!(Audience::Agent.permits(PrincipalKind::Agent));
    assert!(!Audience::Agent.permits(PrincipalKind::Human));
    assert!(!Audience::Agent.permits(PrincipalKind::Worker));

    assert!(Audience::Worker.permits(PrincipalKind::Worker));
    assert!(!Audience::Worker.permits(PrincipalKind::Human));
    assert!(!Audience::Worker.permits(PrincipalKind::Agent));

    assert!(Audience::Any.permits(PrincipalKind::Human));
    assert!(Audience::Any.permits(PrincipalKind::Agent));
    assert!(Audience::Any.permits(PrincipalKind::Worker));
}

#[test]
fn audience_denies_ineligible_principals_even_when_allow_all_or_wildcard_rule_matches() {
    let allow_all = AllowAllAuthorizer;
    let scope_auth = ScopeAuthorizer::new(vec![CapabilityRule::new(
        "*",
        vec![ActionKind::Read, ActionKind::Write, ActionKind::Destructive],
        AuthDecision::Allow,
    )]);

    let cases = [
        (Audience::Human, PrincipalKind::Agent),
        (Audience::Human, PrincipalKind::Worker),
        (Audience::Agent, PrincipalKind::Human),
        (Audience::Agent, PrincipalKind::Worker),
        (Audience::Worker, PrincipalKind::Human),
        (Audience::Worker, PrincipalKind::Agent),
    ];

    for (audience, kind) in cases {
        let request = req(
            Some(kind),
            "caller-1",
            "pay.charge",
            ActionKind::Write,
            audience,
            None,
        );
        match block_ready(allow_all.authorize(&request)) {
            AuthDecision::Deny { reason } => assert_ne!(reason, ""),
            other => panic!(
                "expected Deny from AllowAllAuthorizer for ({audience:?}, {kind:?}), got {other:?}"
            ),
        }
        match block_ready(scope_auth.authorize(&request)) {
            AuthDecision::Deny { reason } => assert_ne!(reason, ""),
            other => panic!(
                "expected Deny from ScopeAuthorizer for ({audience:?}, {kind:?}), got {other:?}"
            ),
        }
    }
}

#[test]
fn missing_principal_or_empty_subject_fails_closed() {
    let allow_all = AllowAllAuthorizer;
    let scope_auth = ScopeAuthorizer::new(vec![CapabilityRule::new(
        "*",
        vec![ActionKind::Read],
        AuthDecision::Allow,
    )]);

    let no_principal = req(
        None,
        "alice",
        "pay.read",
        ActionKind::Read,
        Audience::Any,
        None,
    );
    assert!(matches!(
        block_ready(allow_all.authorize(&no_principal)),
        AuthDecision::Deny { ref reason } if !reason.is_empty()
    ));
    assert!(matches!(
        block_ready(scope_auth.authorize(&no_principal)),
        AuthDecision::Deny { ref reason } if !reason.is_empty()
    ));

    let empty_subject = req(
        Some(PrincipalKind::Human),
        "   ",
        "pay.read",
        ActionKind::Read,
        Audience::Any,
        None,
    );
    assert!(matches!(
        block_ready(allow_all.authorize(&empty_subject)),
        AuthDecision::Deny { ref reason } if !reason.is_empty()
    ));
    assert!(matches!(
        block_ready(scope_auth.authorize(&empty_subject)),
        AuthDecision::Deny { ref reason } if !reason.is_empty()
    ));
}

#[test]
fn scope_authorizer_fails_closed_when_no_rule_matches() {
    let auth = ScopeAuthorizer::new(vec![CapabilityRule::new(
        "pay.",
        vec![ActionKind::Write],
        AuthDecision::Allow,
    )]);

    let unmatched_action = req(
        Some(PrincipalKind::Human),
        "alice",
        "payload",
        ActionKind::Write,
        Audience::Any,
        None,
    );
    assert!(matches!(
        block_ready(auth.authorize(&unmatched_action)),
        AuthDecision::Deny { ref reason } if !reason.is_empty()
    ));

    let unmatched_kind = req(
        Some(PrincipalKind::Human),
        "alice",
        "pay.charge",
        ActionKind::Destructive,
        Audience::Any,
        None,
    );
    assert!(matches!(
        block_ready(auth.authorize(&unmatched_kind)),
        AuthDecision::Deny { ref reason } if !reason.is_empty()
    ));
}

#[test]
fn scope_authorizer_enforces_scope_prefix_boundaries_and_live_scope_validation() {
    let auth = ScopeAuthorizer::new(vec![CapabilityRule::new(
        "pay.charge",
        vec![ActionKind::Write],
        AuthDecision::Allow,
    )
    .with_scope_prefix("pay")])
    .with_max_scope_bytes(32);

    let exact = req(
        Some(PrincipalKind::Agent),
        "agent-1",
        "pay.charge",
        ActionKind::Write,
        Audience::Agent,
        Some("pay"),
    );
    assert_eq!(block_ready(auth.authorize(&exact)), AuthDecision::Allow);

    let child = req(
        Some(PrincipalKind::Agent),
        "agent-1",
        "pay.charge",
        ActionKind::Write,
        Audience::Agent,
        Some("pay.eu_west"),
    );
    assert_eq!(block_ready(auth.authorize(&child)), AuthDecision::Allow);

    let non_dotted_collision = req(
        Some(PrincipalKind::Agent),
        "agent-1",
        "pay.charge",
        ActionKind::Write,
        Audience::Agent,
        Some("payload"),
    );
    assert!(matches!(
        block_ready(auth.authorize(&non_dotted_collision)),
        AuthDecision::Deny { .. }
    ));

    let invalid_scope = req(
        Some(PrincipalKind::Agent),
        "agent-1",
        "pay.charge",
        ActionKind::Write,
        Audience::Agent,
        Some("pay..bad"),
    );
    assert!(matches!(
        block_ready(auth.authorize(&invalid_scope)),
        AuthDecision::Deny { .. }
    ));
}

#[test]
fn scope_authorizer_enforces_deny_over_require_approval_over_allow() {
    let approval_rule = CapabilityRule::new(
        "pay.charge",
        vec![ActionKind::Write],
        AuthDecision::RequireApproval {
            target_scope: "pay".to_string(),
            reason: "human signoff required".to_string(),
            expires_at_ms: 5_000,
        },
    );
    let allow_rule = CapabilityRule::new("pay.", vec![ActionKind::Write], AuthDecision::Allow);
    let deny_rule = CapabilityRule::new(
        "pay.charge",
        vec![ActionKind::Write],
        AuthDecision::Deny {
            reason: "explicitly forbidden".to_string(),
        },
    );

    let req_ok = req(
        Some(PrincipalKind::Agent),
        "agent-1",
        "pay.charge",
        ActionKind::Write,
        Audience::Any,
        Some("pay.charge"),
    );

    let approval_over_allow = ScopeAuthorizer::new(vec![allow_rule.clone(), approval_rule.clone()]);
    assert_eq!(
        block_ready(approval_over_allow.authorize(&req_ok)),
        AuthDecision::RequireApproval {
            target_scope: "pay".to_string(),
            reason: "human signoff required".to_string(),
            expires_at_ms: 5_000,
        }
    );

    let deny_over_all = ScopeAuthorizer::new(vec![allow_rule, approval_rule, deny_rule]);
    assert_eq!(
        block_ready(deny_over_all.authorize(&req_ok)),
        AuthDecision::Deny {
            reason: "explicitly forbidden".to_string(),
        }
    );
}
