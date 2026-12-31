//! Contract tests for `CedarAuthorizer` and `CedarPolicyLimits`.

use foundation_cedar::{CedarAuthorizer, CedarError, CedarPolicyLimits};
use foundation_infracore::authorization::{
    ActionKind, Audience, AuthDecision, AuthRequest, Authorizer, PrincipalKind,
};
use futures_util::future::FutureExt;

fn block_ready<F: std::future::Future>(fut: F) -> F::Output {
    fut.now_or_never()
        .expect("CedarAuthorizer future must resolve immediately")
}

fn make_request(
    principal_kind: PrincipalKind,
    subject: &str,
    action_name: &str,
    audience: Audience,
    resource_scope: Option<&str>,
) -> AuthRequest {
    AuthRequest {
        principal_kind: Some(principal_kind),
        subject: subject.to_string(),
        action_name: action_name.to_string(),
        action_kind: ActionKind::Write,
        audience,
        resource_scope: resource_scope.map(ToString::to_string),
        now_ms: 1_000,
        approval_id: None,
    }
}

#[test]
fn forbid_overrides_require_approval_and_permit() {
    let policy = r#"
permit(principal, action == Action::"pay.charge", resource);

@require_approval("target_scope=pay;reason=needs review;expires_at_ms=5000")
permit(principal, action == Action::"pay.charge", resource);

forbid(principal, action == Action::"pay.charge", resource);
"#;
    let auth = CedarAuthorizer::from_policy_str(policy, CedarPolicyLimits::default())
        .expect("valid policy loads");
    let req = make_request(
        PrincipalKind::Agent,
        "agent-1",
        "pay.charge",
        Audience::Any,
        Some("pay"),
    );
    assert!(matches!(
        block_ready(auth.authorize(&req)),
        AuthDecision::Deny { ref reason } if !reason.is_empty()
    ));
}

#[test]
fn require_approval_overrides_permit_when_no_forbid_matches() {
    let policy = r#"
permit(principal, action == Action::"pay.charge", resource);

@require_approval("target_scope=pay;reason=human approval needed;expires_at_ms=5000")
permit(principal, action == Action::"pay.charge", resource);
"#;
    let auth = CedarAuthorizer::from_policy_str(policy, CedarPolicyLimits::default())
        .expect("valid policy loads");
    let req = make_request(
        PrincipalKind::Agent,
        "agent-1",
        "pay.charge",
        Audience::Any,
        Some("pay.charge"),
    );
    assert_eq!(
        block_ready(auth.authorize(&req)),
        AuthDecision::RequireApproval {
            target_scope: "pay".to_string(),
            reason: "human approval needed".to_string(),
            expires_at_ms: 5_000,
        }
    );
}

#[test]
fn human_audience_denies_agent_and_worker_even_when_policy_permits_or_requires_approval() {
    let policy = r#"
@require_approval("target_scope=pay;reason=review;expires_at_ms=5000")
permit(principal, action == Action::"pay.charge", resource);
"#;
    let auth = CedarAuthorizer::from_policy_str(policy, CedarPolicyLimits::default())
        .expect("valid policy loads");

    for kind in [PrincipalKind::Agent, PrincipalKind::Worker] {
        let req = make_request(kind, "caller-1", "pay.charge", Audience::Human, Some("pay"));
        assert!(matches!(
            block_ready(auth.authorize(&req)),
            AuthDecision::Deny { ref reason } if !reason.is_empty()
        ));
    }
}

#[test]
fn incomplete_approval_annotation_fails_closed_with_deny() {
    let cases = [
        // Missing target_scope
        r#"@require_approval("reason=review;expires_at_ms=5000") permit(principal, action, resource);"#,
        // Missing reason
        r#"@require_approval("target_scope=pay;expires_at_ms=5000") permit(principal, action, resource);"#,
        // Missing expiry
        r#"@require_approval("target_scope=pay;reason=review") permit(principal, action, resource);"#,
        // Invalid target_scope
        r#"@require_approval("target_scope=Bad..Scope;reason=review;expires_at_ms=5000") permit(principal, action, resource);"#,
        // Past expiry
        r#"@require_approval("target_scope=pay;reason=review;expires_at_ms=500") permit(principal, action, resource);"#,
    ];

    for policy in cases {
        let auth = CedarAuthorizer::from_policy_str(policy, CedarPolicyLimits::default())
            .expect("syntactically valid Cedar policy loads");
        let req = make_request(
            PrincipalKind::Human,
            "alice",
            "pay.charge",
            Audience::Human,
            Some("pay"),
        );
        assert!(
            matches!(
                block_ready(auth.authorize(&req)),
                AuthDecision::Deny { ref reason } if !reason.is_empty()
            ),
            "expected fail-closed Deny for policy: {policy}"
        );
    }
}

#[test]
fn exact_size_and_depth_boundaries_pass_and_exceeding_bounds_fails() {
    // Nested `!` expressions around `true`: `!(!(true))` has AST depth 3.
    let policy = "permit(principal, action, resource) when { !(!(true)) };";
    let exact_limits = CedarPolicyLimits::default()
        .with_max_policy_bytes(policy.len())
        .with_max_ast_depth(3);

    let auth = CedarAuthorizer::from_policy_str(policy, exact_limits)
        .expect("policy at exact byte and AST depth limits must load");
    let req = make_request(
        PrincipalKind::Human,
        "alice",
        "jobs.run",
        Audience::Human,
        None,
    );
    assert_eq!(block_ready(auth.authorize(&req)), AuthDecision::Allow);

    // Exceeding byte bound by 1 byte fails.
    let too_small_bytes = exact_limits.with_max_policy_bytes(policy.len() - 1);
    assert!(matches!(
        CedarAuthorizer::from_policy_str(policy, too_small_bytes),
        Err(CedarError::LimitExceeded(_))
    ));

    // Exceeding AST depth bound by 1 fails.
    let too_shallow_depth = exact_limits.with_max_ast_depth(2);
    assert!(matches!(
        CedarAuthorizer::from_policy_str(policy, too_shallow_depth),
        Err(CedarError::LimitExceeded(_))
    ));

    // Zero limits are rejected.
    assert!(matches!(
        CedarAuthorizer::from_policy_str(
            policy,
            CedarPolicyLimits::default().with_max_policy_bytes(0)
        ),
        Err(CedarError::LimitExceeded(_))
    ));
    assert!(matches!(
        CedarAuthorizer::from_policy_str(
            policy,
            CedarPolicyLimits::default().with_max_ast_depth(0)
        ),
        Err(CedarError::LimitExceeded(_))
    ));
}

#[test]
fn malformed_policy_within_bounds_is_rejected() {
    let malformed = "permit(principal, action, resource";
    assert!(matches!(
        CedarAuthorizer::from_policy_str(malformed, CedarPolicyLimits::default()),
        Err(CedarError::PolicyParse(_))
    ));
}
