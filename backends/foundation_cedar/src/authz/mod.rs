//! Bounded, WebAssembly-safe Cedar authorizer implementing `foundation_infracore::authorization::Authorizer`.

use std::collections::HashMap;
use std::str::FromStr;

use cedar_policy::{
    Authorizer as PolicyAuthorizer, Context, Decision, Entities, EntityId, EntityTypeName,
    EntityUid, Policy, PolicyId, PolicySet, Request, Schema, ValidationMode, Validator,
};
use foundation_infracore::authorization::{
    is_valid_scope, validate_approval_decision, validate_request_identity_and_audience,
    AuthDecision, AuthRequest, Authorizer, AuthzFuture, PrincipalKind, DEFAULT_MAX_SCOPE_BYTES,
};

use crate::core::errors::CedarError;

/// Default maximum policy byte length (64 KiB, matching bounded config files).
pub const DEFAULT_MAX_POLICY_BYTES: usize = 65_536;

/// Default maximum Cedar policy AST nesting depth.
pub const DEFAULT_MAX_AST_DEPTH: usize = 32;

/// Configurable size and AST depth bounds enforced when loading Cedar policies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CedarPolicyLimits {
    /// Maximum UTF-8 byte length of the policy text. Must be greater than zero.
    pub max_policy_bytes: usize,
    /// Maximum AST expression depth of any policy in the policy set. Must be greater than zero.
    pub max_ast_depth: usize,
}

impl Default for CedarPolicyLimits {
    fn default() -> Self {
        Self {
            max_policy_bytes: DEFAULT_MAX_POLICY_BYTES,
            max_ast_depth: DEFAULT_MAX_AST_DEPTH,
        }
    }
}

impl CedarPolicyLimits {
    /// Override the maximum UTF-8 policy byte length.
    #[must_use]
    pub const fn with_max_policy_bytes(mut self, max_policy_bytes: usize) -> Self {
        self.max_policy_bytes = max_policy_bytes;
        self
    }

    /// Override the maximum parsed AST nesting depth.
    #[must_use]
    pub const fn with_max_ast_depth(mut self, max_ast_depth: usize) -> Self {
        self.max_ast_depth = max_ast_depth;
        self
    }

    fn validate(self) -> Result<(), CedarError> {
        if self.max_policy_bytes == 0 {
            return Err(CedarError::LimitExceeded(
                "max_policy_bytes must be greater than zero".to_string(),
            ));
        }
        if self.max_ast_depth == 0 {
            return Err(CedarError::LimitExceeded(
                "max_ast_depth must be greater than zero".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
enum ApprovalAnnotation {
    Valid {
        target_scope: String,
        reason: String,
        expiry: ApprovalExpiry,
    },
    Invalid {
        reason: String,
    },
}

#[derive(Clone, Copy, Debug)]
enum ApprovalExpiry {
    AtMs(u64),
    TtlMs(u64),
}

/// Cedar-backed [`Authorizer`] enforcing configured size and AST depth bounds,
/// symmetric audience rules, `forbid > RequireApproval > permit` precedence,
/// and fail-closed approval annotations on native and WebAssembly hosts.
pub struct CedarAuthorizer {
    policies: PolicySet,
    entities: Entities,
    authorizer: PolicyAuthorizer,
    limits: CedarPolicyLimits,
    approval_annotations: HashMap<PolicyId, ApprovalAnnotation>,
    max_scope_bytes: usize,
}

impl CedarAuthorizer {
    /// Build a bounded Cedar authorizer from policy text alone.
    ///
    /// # Errors
    /// Returns [`CedarError::LimitExceeded`] when `limits` are invalid or the
    /// policy exceeds `max_policy_bytes` or `max_ast_depth`, or
    /// [`CedarError::PolicyParse`] when the policy syntax is invalid.
    pub fn from_policy_str(
        policy_text: &str,
        limits: CedarPolicyLimits,
    ) -> Result<Self, CedarError> {
        limits.validate()?;
        check_policy_bytes(policy_text, limits.max_policy_bytes)?;
        let policies =
            PolicySet::from_str(policy_text).map_err(|e| CedarError::PolicyParse(e.to_string()))?;
        check_policy_set_ast_depth(&policies, limits.max_ast_depth)?;
        let approval_annotations = extract_approval_annotations(&policies);
        Ok(Self {
            policies,
            entities: Entities::empty(),
            authorizer: PolicyAuthorizer::new(),
            limits,
            approval_annotations,
            max_scope_bytes: DEFAULT_MAX_SCOPE_BYTES,
        })
    }

    /// Build a bounded Cedar authorizer from a Cedar schema and policy text.
    ///
    /// # Errors
    /// Returns [`CedarError::LimitExceeded`] when `limits` are invalid or the
    /// policy exceeds `max_policy_bytes` or `max_ast_depth`,
    /// [`CedarError::SchemaParse`] or [`CedarError::PolicyParse`] on syntax
    /// errors, or [`CedarError::Validation`] when the policy fails schema validation.
    pub fn from_schema_and_policy(
        schema_text: &str,
        policy_text: &str,
        limits: CedarPolicyLimits,
    ) -> Result<Self, CedarError> {
        limits.validate()?;
        check_policy_bytes(policy_text, limits.max_policy_bytes)?;
        let (schema, _warnings) = Schema::from_cedarschema_str(schema_text)
            .map_err(|e| CedarError::SchemaParse(e.to_string()))?;
        let policies =
            PolicySet::from_str(policy_text).map_err(|e| CedarError::PolicyParse(e.to_string()))?;
        check_policy_set_ast_depth(&policies, limits.max_ast_depth)?;

        let validator = Validator::new(schema);
        let result = validator.validate(&policies, ValidationMode::default());
        if !result.validation_passed() {
            let errors: Vec<String> = result
                .validation_errors()
                .map(std::string::ToString::to_string)
                .collect();
            return Err(CedarError::Validation(errors));
        }

        let approval_annotations = extract_approval_annotations(&policies);
        Ok(Self {
            policies,
            entities: Entities::empty(),
            authorizer: PolicyAuthorizer::new(),
            limits,
            approval_annotations,
            max_scope_bytes: DEFAULT_MAX_SCOPE_BYTES,
        })
    }

    /// Override the maximum scope byte length enforced during evaluation.
    #[must_use]
    pub const fn with_max_scope_bytes(mut self, max_scope_bytes: usize) -> Self {
        self.max_scope_bytes = max_scope_bytes;
        self
    }

    /// Return the configured policy size and AST depth limits.
    #[must_use]
    pub const fn limits(&self) -> CedarPolicyLimits {
        self.limits
    }

    /// Evaluate `request` synchronously.
    #[must_use]
    pub fn evaluate(&self, request: &AuthRequest) -> AuthDecision {
        let kind = match validate_request_identity_and_audience(request) {
            Ok(kind) => kind,
            Err(deny) => return deny,
        };
        if let Some(scope) = request.resource_scope.as_deref() {
            if !is_valid_scope(scope, self.max_scope_bytes) {
                return AuthDecision::Deny {
                    reason: "invalid resource scope".to_string(),
                };
            }
        }

        let cedar_req = match build_cedar_request(request, kind) {
            Ok(req) => req,
            Err(reason) => return AuthDecision::Deny { reason },
        };

        let response = self
            .authorizer
            .is_authorized(&cedar_req, &self.policies, &self.entities);

        if response.decision() != Decision::Allow {
            return AuthDecision::Deny {
                reason: "access denied by Cedar policy".to_string(),
            };
        }

        // Cedar guarantees no `forbid` matched when `Decision::Allow` is returned.
        // Check all matching `permit` policies: any `@require_approval` overrides plain `permit`.
        let mut selected_approval: Option<&ApprovalAnnotation> = None;
        for policy_id in response.diagnostics().reason() {
            if let Some(annotation) = self.approval_annotations.get(policy_id) {
                if matches!(annotation, ApprovalAnnotation::Invalid { .. }) {
                    selected_approval = Some(annotation);
                    break;
                }
                if selected_approval.is_none() {
                    selected_approval = Some(annotation);
                }
            }
        }

        if let Some(annotation) = selected_approval {
            return match annotation {
                ApprovalAnnotation::Invalid { reason } => AuthDecision::Deny {
                    reason: reason.clone(),
                },
                ApprovalAnnotation::Valid {
                    target_scope,
                    reason,
                    expiry,
                } => {
                    let expires_at_ms = match *expiry {
                        ApprovalExpiry::AtMs(ms) => ms,
                        ApprovalExpiry::TtlMs(ttl) => request.now_ms.saturating_add(ttl),
                    };
                    validate_approval_decision(
                        target_scope.clone(),
                        reason.clone(),
                        expires_at_ms,
                        request.now_ms,
                        self.max_scope_bytes,
                    )
                }
            };
        }

        AuthDecision::Allow
    }
}

impl Authorizer for CedarAuthorizer {
    fn authorize<'a>(&'a self, request: &'a AuthRequest) -> AuthzFuture<'a> {
        let decision = self.evaluate(request);
        Box::pin(async move { decision })
    }
}

fn check_policy_bytes(policy_text: &str, max_policy_bytes: usize) -> Result<(), CedarError> {
    if policy_text.len() > max_policy_bytes {
        return Err(CedarError::LimitExceeded(format!(
            "policy size {} bytes exceeds max_policy_bytes {}",
            policy_text.len(),
            max_policy_bytes
        )));
    }
    Ok(())
}

fn check_policy_set_ast_depth(
    policies: &PolicySet,
    max_ast_depth: usize,
) -> Result<(), CedarError> {
    for policy in policies.policies() {
        let depth = measure_policy_ast_depth(policy)?;
        if depth > max_ast_depth {
            return Err(CedarError::LimitExceeded(format!(
                "policy AST depth {depth} exceeds max_ast_depth {max_ast_depth}"
            )));
        }
    }
    Ok(())
}

fn measure_policy_ast_depth(policy: &Policy) -> Result<usize, CedarError> {
    let json = policy
        .to_json()
        .map_err(|e| CedarError::PolicyParse(e.to_string()))?;
    let mut max_depth = 1_usize;
    if let Some(conditions) = json.get("conditions").and_then(serde_json::Value::as_array) {
        for condition in conditions {
            if let Some(body) = condition.get("body") {
                let d = measure_expr_depth(body);
                if d > max_depth {
                    max_depth = d;
                }
            }
        }
    }
    Ok(max_depth)
}

fn measure_expr_depth(expr: &serde_json::Value) -> usize {
    let Some(obj) = expr.as_object() else {
        return 1;
    };
    // Leaf expression variants in Cedar JSON AST: Value, Var, Slot, Unknown.
    if obj.contains_key("Value")
        || obj.contains_key("Var")
        || obj.contains_key("Slot")
        || obj.contains_key("Unknown")
    {
        return 1;
    }

    let mut max_child = 0_usize;
    for value in obj.values() {
        let child_depth = measure_nested_expr_children(value);
        if child_depth > max_child {
            max_child = child_depth;
        }
    }
    1 + max_child
}

fn measure_nested_expr_children(value: &serde_json::Value) -> usize {
    match value {
        serde_json::Value::Object(map) => {
            if looks_like_cedar_expr(map) {
                return measure_expr_depth(value);
            }
            let mut max_child = 0_usize;
            for child in map.values() {
                let d = measure_nested_expr_children(child);
                if d > max_child {
                    max_child = d;
                }
            }
            max_child
        }
        serde_json::Value::Array(items) => {
            let mut max_child = 0_usize;
            for item in items {
                let d = measure_nested_expr_children(item);
                if d > max_child {
                    max_child = d;
                }
            }
            max_child
        }
        _ => 0,
    }
}

fn looks_like_cedar_expr(map: &serde_json::Map<String, serde_json::Value>) -> bool {
    const EXPR_KEYS: &[&str] = &[
        "Value",
        "Var",
        "Slot",
        "Unknown",
        "!",
        "neg",
        "==",
        "!=",
        "in",
        "<",
        "<=",
        ">",
        ">=",
        "&&",
        "||",
        "+",
        "-",
        "*",
        "contains",
        "containsAll",
        "containsAny",
        ".",
        "has",
        "like",
        "is",
        "if-then-else",
        "Set",
        "Record",
    ];
    map.len() == 1
        && map
            .keys()
            .next()
            .is_some_and(|k| EXPR_KEYS.contains(&k.as_str()))
}

fn extract_approval_annotations(policies: &PolicySet) -> HashMap<PolicyId, ApprovalAnnotation> {
    let mut map = HashMap::new();
    for policy in policies.policies() {
        let annotations: HashMap<&str, &str> = policy.annotations().collect();
        let has_approval_marker = annotations.contains_key("require_approval")
            || annotations.contains_key("approval_target_scope")
            || annotations.contains_key("approval_reason")
            || annotations.contains_key("approval_expires_at_ms")
            || annotations.contains_key("approval_ttl_ms");
        if !has_approval_marker {
            continue;
        }
        let parsed = parse_approval_annotation(&annotations);
        map.insert(policy.id().clone(), parsed);
    }
    map
}

#[derive(Default)]
struct RawApprovalFields {
    target_scope: Option<String>,
    reason: Option<String>,
    expires_at_ms: Option<String>,
    ttl_ms: Option<String>,
}

fn merge_require_approval_raw(
    raw: &str,
    fields: &mut RawApprovalFields,
) -> Result<(), ApprovalAnnotation> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "true" {
        return Ok(());
    }
    if let Ok(serde_json::Value::Object(obj)) = serde_json::from_str::<serde_json::Value>(trimmed) {
        if fields.target_scope.is_none() {
            fields.target_scope = obj
                .get("target_scope")
                .and_then(serde_json::Value::as_str)
                .map(ToString::to_string);
        }
        if fields.reason.is_none() {
            fields.reason = obj
                .get("reason")
                .and_then(serde_json::Value::as_str)
                .map(ToString::to_string);
        }
        if fields.expires_at_ms.is_none() {
            fields.expires_at_ms = obj
                .get("expires_at_ms")
                .and_then(serde_json::Value::as_u64)
                .map(|v| v.to_string());
        }
        if fields.ttl_ms.is_none() {
            fields.ttl_ms = obj
                .get("ttl_ms")
                .and_then(serde_json::Value::as_u64)
                .map(|v| v.to_string());
        }
        return Ok(());
    }
    for pair in trimmed.split(';') {
        let pair = pair.trim();
        if pair.is_empty() {
            continue;
        }
        let Some((k, v)) = pair.split_once('=') else {
            return Err(ApprovalAnnotation::Invalid {
                reason: "malformed @require_approval annotation".to_string(),
            });
        };
        match k.trim() {
            "target_scope" => fields.target_scope = Some(v.trim().to_string()),
            "reason" => fields.reason = Some(v.trim().to_string()),
            "expires_at_ms" => fields.expires_at_ms = Some(v.trim().to_string()),
            "ttl_ms" => fields.ttl_ms = Some(v.trim().to_string()),
            _ => {}
        }
    }
    Ok(())
}

fn parse_approval_annotation(annotations: &HashMap<&str, &str>) -> ApprovalAnnotation {
    let mut fields = RawApprovalFields {
        target_scope: annotations
            .get("approval_target_scope")
            .or_else(|| annotations.get("target_scope"))
            .map(|s| (*s).trim().to_string()),
        reason: annotations
            .get("approval_reason")
            .or_else(|| annotations.get("reason"))
            .map(|s| (*s).trim().to_string()),
        expires_at_ms: annotations
            .get("approval_expires_at_ms")
            .or_else(|| annotations.get("expires_at_ms"))
            .map(|s| (*s).trim().to_string()),
        ttl_ms: annotations
            .get("approval_ttl_ms")
            .or_else(|| annotations.get("ttl_ms"))
            .map(|s| (*s).trim().to_string()),
    };

    if let Some(raw) = annotations.get("require_approval") {
        if let Err(invalid) = merge_require_approval_raw(raw, &mut fields) {
            return invalid;
        }
    }

    let Some(scope) = fields.target_scope.filter(|s| !s.is_empty()) else {
        return ApprovalAnnotation::Invalid {
            reason: "approval annotation missing target_scope".to_string(),
        };
    };
    let Some(reason_text) = fields.reason.filter(|s| !s.trim().is_empty()) else {
        return ApprovalAnnotation::Invalid {
            reason: "approval annotation missing non-empty reason".to_string(),
        };
    };
    let expiry = if let Some(raw_exp) = fields.expires_at_ms.filter(|s| !s.is_empty()) {
        match raw_exp.parse::<u64>() {
            Ok(ms) if ms > 0 => ApprovalExpiry::AtMs(ms),
            _ => {
                return ApprovalAnnotation::Invalid {
                    reason: "approval annotation has invalid expires_at_ms".to_string(),
                };
            }
        }
    } else if let Some(raw_ttl) = fields.ttl_ms.filter(|s| !s.is_empty()) {
        match raw_ttl.parse::<u64>() {
            Ok(ms) if ms > 0 => ApprovalExpiry::TtlMs(ms),
            _ => {
                return ApprovalAnnotation::Invalid {
                    reason: "approval annotation has invalid ttl_ms".to_string(),
                };
            }
        }
    } else {
        return ApprovalAnnotation::Invalid {
            reason: "approval annotation missing expiry".to_string(),
        };
    };

    ApprovalAnnotation::Valid {
        target_scope: scope,
        reason: reason_text,
        expiry,
    }
}

fn build_cedar_request(request: &AuthRequest, kind: PrincipalKind) -> Result<Request, String> {
    let principal_type = match kind {
        PrincipalKind::Human => "Human",
        PrincipalKind::Agent => "Agent",
        PrincipalKind::Worker => "Worker",
    };
    let principal = EntityUid::from_type_name_and_id(
        EntityTypeName::from_str(principal_type).map_err(|e| e.to_string())?,
        EntityId::new(&request.subject),
    );
    let action = EntityUid::from_type_name_and_id(
        EntityTypeName::from_str("Action").map_err(|e| e.to_string())?,
        EntityId::new(&request.action_name),
    );
    let resource_id = request.resource_scope.as_deref().unwrap_or("unscoped");
    let resource = EntityUid::from_type_name_and_id(
        EntityTypeName::from_str("Scope").map_err(|e| e.to_string())?,
        EntityId::new(resource_id),
    );

    let ctx_json = serde_json::json!({
        "action_kind": request.action_kind.as_str(),
        "audience": request.audience.as_str(),
        "principal_kind": kind.as_str(),
        "subject": request.subject,
        "resource_scope": request.resource_scope.as_deref().unwrap_or(""),
    });
    let context = Context::from_json_value(ctx_json, None).map_err(|e| e.to_string())?;
    Request::new(principal, action, resource, context, None).map_err(|e| e.to_string())
}
