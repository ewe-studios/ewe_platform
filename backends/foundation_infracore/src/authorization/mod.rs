//! Runtime-neutral authorization boundary for durable services.
//!
//! This module contains no native-only dependencies and compiles on
//! both native targets and `wasm32-unknown-unknown`.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Default maximum byte length for an authorization scope.
///
/// Matches the default scope limit used by durable promises and workers.
pub const DEFAULT_MAX_SCOPE_BYTES: usize = 256;

/// Caller principal category for an authorization request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrincipalKind {
    /// Interactive or operator human caller.
    Human,
    /// Autonomous or assisted software agent caller.
    Agent,
    /// Background task worker caller.
    Worker,
}

impl PrincipalKind {
    /// Return the lowercase wire name for this principal kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Agent => "agent",
            Self::Worker => "worker",
        }
    }
}

impl fmt::Display for PrincipalKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for PrincipalKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "human" => Ok(Self::Human),
            "agent" => Ok(Self::Agent),
            "worker" => Ok(Self::Worker),
            other => Err(format!("unknown principal kind: {other}")),
        }
    }
}

/// Authenticated caller identity carrying principal kind and subject.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AuthPrincipal {
    /// Principal category of the caller.
    pub kind: PrincipalKind,
    /// Unique non-empty subject identifier of the caller.
    pub subject: String,
}

impl AuthPrincipal {
    /// Build a caller principal with the given kind and subject.
    #[must_use]
    pub fn new(kind: PrincipalKind, subject: impl Into<String>) -> Self {
        Self {
            kind,
            subject: subject.into(),
        }
    }
}

/// Mutation class of a guarded action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    /// Side-effect-free read operation.
    Read,
    /// State-creating or state-updating operation.
    Write,
    /// State-deleting or irreversible operation.
    Destructive,
}

impl ActionKind {
    /// Return the lowercase wire name for this action kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Destructive => "destructive",
        }
    }
}

impl fmt::Display for ActionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Caller eligibility restriction checked before policy evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    /// Only `Human` principals are eligible.
    Human,
    /// Only `Agent` principals are eligible.
    Agent,
    /// Only `Worker` principals are eligible.
    Worker,
    /// `Human`, `Agent`, and `Worker` principals are all eligible.
    Any,
}

impl Audience {
    /// Return `true` when the given principal kind is eligible for this audience.
    #[must_use]
    pub const fn permits(self, kind: PrincipalKind) -> bool {
        match self {
            Self::Human => matches!(kind, PrincipalKind::Human),
            Self::Agent => matches!(kind, PrincipalKind::Agent),
            Self::Worker => matches!(kind, PrincipalKind::Worker),
            Self::Any => true,
        }
    }

    /// Return the lowercase wire name for this audience.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Agent => "agent",
            Self::Worker => "worker",
            Self::Any => "any",
        }
    }
}

impl fmt::Display for Audience {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Authorization evaluation input for one guarded request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthRequest {
    /// Caller principal kind; `None` always fails closed with `Deny`.
    pub principal_kind: Option<PrincipalKind>,
    /// Caller subject identity; empty or whitespace-only fails closed with `Deny`.
    pub subject: String,
    /// Guarded action name.
    pub action_name: String,
    /// Guarded action mutation class.
    pub action_kind: ActionKind,
    /// Allowed principal audience checked before policy rules.
    pub audience: Audience,
    /// Optional dot-delimited resource scope.
    pub resource_scope: Option<String>,
    /// Current wall-clock timestamp in Unix milliseconds.
    pub now_ms: u64,
    /// Optional approval identifier supplied on resubmission.
    pub approval_id: Option<String>,
}

/// Three-way decision returned by an [`Authorizer`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuthDecision {
    /// Permit the caller to execute the action.
    Allow,
    /// Reject the caller with an opaque non-empty reason.
    Deny {
        /// Human-readable reason for the denial.
        reason: String,
    },
    /// Block the mutation until a `Human` principal approves it.
    RequireApproval {
        /// Validated dot-delimited target scope for the approval request.
        target_scope: String,
        /// Non-empty reason explaining why approval is required.
        reason: String,
        /// Approval request expiry time in Unix milliseconds.
        expires_at_ms: u64,
    },
}

/// Capability rule evaluated by [`ScopeAuthorizer`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityRule {
    /// Exact action name, dot-delimited prefix ending in `.`, or `"*"`.
    pub action_pattern: String,
    /// Allowed action kinds for this rule.
    pub action_kinds: Vec<ActionKind>,
    /// Optional dot-delimited scope prefix required on the request.
    pub scope_prefix: Option<String>,
    /// Decision returned when this rule matches.
    pub decision: AuthDecision,
}

impl CapabilityRule {
    /// Build a capability rule with no scope prefix restriction.
    #[must_use]
    pub fn new(
        action_pattern: impl Into<String>,
        action_kinds: Vec<ActionKind>,
        decision: AuthDecision,
    ) -> Self {
        Self {
            action_pattern: action_pattern.into(),
            action_kinds,
            scope_prefix: None,
            decision,
        }
    }

    /// Restrict this rule to requests whose resource scope equals or is narrower than `prefix`.
    #[must_use]
    pub fn with_scope_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.scope_prefix = Some(prefix.into());
        self
    }

    /// Return `true` when this rule matches the given request.
    #[must_use]
    pub fn matches(&self, request: &AuthRequest) -> bool {
        if !self.action_kinds.contains(&request.action_kind) {
            return false;
        }
        if !action_pattern_matches(&self.action_pattern, &request.action_name) {
            return false;
        }
        match &self.scope_prefix {
            None => true,
            Some(prefix) => request
                .resource_scope
                .as_deref()
                .is_some_and(|scope| is_scope_equal_or_narrower(scope, prefix)),
        }
    }
}

/// Boxed future returned by [`Authorizer::authorize`].
pub type AuthzFuture<'a> = Pin<Box<dyn Future<Output = AuthDecision> + Send + 'a>>;

/// Asynchronous authorization boundary shared by promise and stream servers.
pub trait Authorizer: Send + Sync {
    /// Evaluate `request` and return `Allow`, `Deny`, or `RequireApproval`.
    fn authorize<'a>(&'a self, request: &'a AuthRequest) -> AuthzFuture<'a>;
}

/// Validate scope syntax and maximum length using the shared dot-delimited grammar.
///
/// A valid scope is non-empty, has length at most `max_bytes`, uses lowercase
/// ASCII letters, digits, hyphens, and underscores separated by single dots,
/// and has no leading, trailing, or consecutive dots.
#[must_use]
pub fn is_valid_scope(scope: &str, max_bytes: usize) -> bool {
    if scope.is_empty() || max_bytes == 0 || scope.len() > max_bytes {
        return false;
    }
    if scope.starts_with('.') || scope.ends_with('.') {
        return false;
    }
    for segment in scope.split('.') {
        if segment.is_empty() {
            return false;
        }
        if !segment
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        {
            return false;
        }
    }
    true
}

/// Return `true` when `candidate` equals `granted` or is a dotted child of `granted`.
#[must_use]
pub fn is_scope_equal_or_narrower(candidate: &str, granted: &str) -> bool {
    if candidate == granted {
        return true;
    }
    candidate
        .strip_prefix(granted)
        .is_some_and(|rest| rest.starts_with('.'))
}

/// Validate caller identity, action name, and audience eligibility before policy evaluation.
///
/// # Errors
/// Returns `Err(AuthDecision::Deny { .. })` when principal identity is missing,
/// subject or action name is empty, or audience excludes the caller principal kind.
pub fn validate_request_identity_and_audience(
    request: &AuthRequest,
) -> Result<PrincipalKind, AuthDecision> {
    let Some(kind) = request.principal_kind else {
        return Err(AuthDecision::Deny {
            reason: "missing principal identity".to_string(),
        });
    };
    if request.subject.trim().is_empty() {
        return Err(AuthDecision::Deny {
            reason: "empty subject identity".to_string(),
        });
    }
    if request.action_name.trim().is_empty() {
        return Err(AuthDecision::Deny {
            reason: "empty action name".to_string(),
        });
    }
    if !request.audience.permits(kind) {
        return Err(AuthDecision::Deny {
            reason: format!("audience {} denies {} principal", request.audience, kind),
        });
    }
    Ok(kind)
}

/// Validate a `RequireApproval` decision payload, failing closed with `Deny` if invalid.
#[must_use]
pub fn validate_approval_decision(
    target_scope: String,
    reason: String,
    expires_at_ms: u64,
    now_ms: u64,
    max_scope_bytes: usize,
) -> AuthDecision {
    if !is_valid_scope(&target_scope, max_scope_bytes) {
        return AuthDecision::Deny {
            reason: "invalid approval target scope".to_string(),
        };
    }
    if reason.trim().is_empty() {
        return AuthDecision::Deny {
            reason: "empty approval reason".to_string(),
        };
    }
    if expires_at_ms <= now_ms {
        return AuthDecision::Deny {
            reason: "approval expiry is not in the future".to_string(),
        };
    }
    AuthDecision::RequireApproval {
        target_scope,
        reason,
        expires_at_ms,
    }
}

/// Permissive authorizer that allows any eligible caller with a valid identity.
///
/// Still enforces non-empty subject, present principal kind, and audience rules.
#[derive(Clone, Copy, Debug, Default)]
pub struct AllowAllAuthorizer;

impl Authorizer for AllowAllAuthorizer {
    fn authorize<'a>(&'a self, request: &'a AuthRequest) -> AuthzFuture<'a> {
        let decision = match validate_request_identity_and_audience(request) {
            Ok(_) => AuthDecision::Allow,
            Err(deny) => deny,
        };
        Box::pin(async move { decision })
    }
}

/// Rule-based authorizer enforcing audience eligibility, live scope validation,
/// and fail-closed capability matching.
///
/// Precedence among matching rules is strictly `Deny > RequireApproval > Allow`.
#[derive(Clone, Debug)]
pub struct ScopeAuthorizer {
    rules: Vec<CapabilityRule>,
    max_scope_bytes: usize,
}

impl Default for ScopeAuthorizer {
    fn default() -> Self {
        Self {
            rules: Vec::new(),
            max_scope_bytes: DEFAULT_MAX_SCOPE_BYTES,
        }
    }
}

impl ScopeAuthorizer {
    /// Create a scope authorizer with the given capability rules.
    #[must_use]
    pub fn new(rules: Vec<CapabilityRule>) -> Self {
        Self {
            rules,
            max_scope_bytes: DEFAULT_MAX_SCOPE_BYTES,
        }
    }

    /// Append one capability rule to this authorizer.
    #[must_use]
    pub fn with_rule(mut self, rule: CapabilityRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Override the maximum scope byte length enforced during evaluation.
    #[must_use]
    pub const fn with_max_scope_bytes(mut self, max_scope_bytes: usize) -> Self {
        self.max_scope_bytes = max_scope_bytes;
        self
    }

    /// Return the configured maximum scope byte length.
    #[must_use]
    pub const fn max_scope_bytes(&self) -> usize {
        self.max_scope_bytes
    }

    /// Evaluate `request` synchronously.
    #[must_use]
    pub fn evaluate(&self, request: &AuthRequest) -> AuthDecision {
        if let Err(deny) = validate_request_identity_and_audience(request) {
            return deny;
        }
        if let Some(scope) = request.resource_scope.as_deref() {
            if !is_valid_scope(scope, self.max_scope_bytes) {
                return AuthDecision::Deny {
                    reason: "invalid resource scope".to_string(),
                };
            }
        }

        let mut matched_approval: Option<(String, String, u64)> = None;
        let mut matched_allow = false;

        for rule in &self.rules {
            if !rule.matches(request) {
                continue;
            }
            match &rule.decision {
                AuthDecision::Deny { reason } => {
                    let msg = if reason.trim().is_empty() {
                        "access denied by policy".to_string()
                    } else {
                        reason.clone()
                    };
                    return AuthDecision::Deny { reason: msg };
                }
                AuthDecision::RequireApproval {
                    target_scope,
                    reason,
                    expires_at_ms,
                } => {
                    if matched_approval.is_none() {
                        matched_approval =
                            Some((target_scope.clone(), reason.clone(), *expires_at_ms));
                    }
                }
                AuthDecision::Allow => {
                    matched_allow = true;
                }
            }
        }

        if let Some((target_scope, reason, expires_at_ms)) = matched_approval {
            return validate_approval_decision(
                target_scope,
                reason,
                expires_at_ms,
                request.now_ms,
                self.max_scope_bytes,
            );
        }
        if matched_allow {
            return AuthDecision::Allow;
        }

        AuthDecision::Deny {
            reason: "no matching authorization rule".to_string(),
        }
    }
}

impl Authorizer for ScopeAuthorizer {
    fn authorize<'a>(&'a self, request: &'a AuthRequest) -> AuthzFuture<'a> {
        let decision = self.evaluate(request);
        Box::pin(async move { decision })
    }
}

fn action_pattern_matches(pattern: &str, action_name: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if pattern.ends_with('.') {
        return action_name.starts_with(pattern);
    }
    action_name == pattern
}
