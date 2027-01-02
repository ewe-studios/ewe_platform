//! Independent local role-based access control (RBAC) for TenantApp One.
//!
//! Auth Core establishes identity only (`sub`, `email`, `tenant_id`).
//! Global Auth Core roles (such as `platform_super_admin` or `tenant_owner`)
//! never grant local permissions inside TenantApp One.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::config::{AppConfig, LocalAuthzLimits};

/// Reserved local administrator role that cannot be deleted.
pub const APP_ADMIN_ROLE_ID: &str = "app_admin";

/// Complete list of local product permissions supported by TenantApp One.
pub const ALL_PERMISSIONS: &[&str] = &[
    "roles:read",
    "roles:write",
    "members:read",
    "members:write",
    "resources:read",
    "resources:write",
    "workspace:read",
    "workspace:write",
    "billing:read",
    "vault:read",
    "vault:write",
];

/// Status of a local member record.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MemberStatus {
    /// Member may exercise assigned local role permissions.
    #[default]
    Active,
    /// Member is blocked from all local permissions, including bootstrap access.
    Disabled,
}

/// Source of a local member assignment.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MemberSource {
    /// Created or updated through the local Admin Panel API.
    #[default]
    LocalAdmin,
    /// Loaded from `LOCAL_AUTHZ_SEED_JSON`.
    SeedConfig,
    /// Matched from `LOCAL_ADMIN_EMAILS` or `LOCAL_ADMIN_SUBS`.
    BootstrapConfig,
    /// Assigned dynamically from explicit `LOCAL_DEFAULT_ROLE`.
    DefaultRole,
}

/// Local product role containing a set of local permission strings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalRole {
    /// Unique identifier for the role (for example, `app_admin`).
    pub id: String,
    /// Human-readable role label.
    pub name: String,
    /// Short description of the role scope.
    pub description: String,
    /// Granted local permission names from [`ALL_PERMISSIONS`].
    pub permissions: Vec<String>,
    /// True for built-in roles seeded by TenantApp One.
    #[serde(default)]
    pub built_in: bool,
}

/// Local member record binding a user identity to local roles.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalMember {
    /// Unique local member identifier.
    pub id: String,
    /// Optional Auth Core subject identifier (`sub`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Normalized lowercase email address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Assigned local role identifiers.
    pub roles: Vec<String>,
    /// Active or disabled state.
    #[serde(default)]
    pub status: MemberStatus,
    /// Origin of this record.
    #[serde(default)]
    pub source: MemberSource,
}

/// Local tenant product resource protected by a required local permission.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalResource {
    /// Unique resource identifier.
    pub id: String,
    /// Human-readable resource title.
    pub name: String,
    /// Resource category (for example, `document`, `ledger`, or `config`).
    pub kind: String,
    /// Local permission required to read this resource.
    pub required_permission: String,
    /// Data classification badge (for example, `internal` or `restricted`).
    pub classification: String,
}

/// Authenticated identity extracted from a verified Auth Core JWT.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrincipalIdentity {
    /// Auth Core `sub` claim.
    pub subject: String,
    /// Optional Auth Core `email` claim.
    pub email: Option<String>,
}

/// Effective local authorization context resolved for one request.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AuthorizedMember {
    /// Local member identifier when matched to a record, or derived identifier.
    pub member_id: String,
    /// Auth Core subject.
    pub subject: String,
    /// Optional email address.
    pub email: Option<String>,
    /// Effective local role identifiers.
    pub roles: Vec<String>,
    /// Effective deduplicated local permissions.
    pub permissions: Vec<String>,
    /// Origin of the effective local grant.
    pub source: MemberSource,
}

impl AuthorizedMember {
    /// Return true when the member holds `permission`.
    #[must_use]
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.iter().any(|item| item == permission)
    }
}

/// Optional JSON seed document accepted through `LOCAL_AUTHZ_SEED_JSON`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SeedDocument {
    /// Extra or replacement local roles.
    #[serde(default)]
    pub roles: Vec<LocalRole>,
    /// Initial local members.
    #[serde(default)]
    pub members: Vec<LocalMember>,
    /// Extra or replacement local resources.
    #[serde(default)]
    pub resources: Vec<LocalResource>,
}

/// Request payload for creating or updating a local role.
#[derive(Debug, Clone, Deserialize)]
pub struct UpsertRoleRequest {
    /// Stable role identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Optional description.
    #[serde(default)]
    pub description: String,
    /// Permission strings from [`ALL_PERMISSIONS`].
    pub permissions: Vec<String>,
}

/// Request payload for creating or updating a local member assignment.
#[derive(Debug, Clone, Deserialize)]
pub struct UpsertMemberRequest {
    /// Optional explicit local member identifier.
    #[serde(default)]
    pub id: Option<String>,
    /// Optional Auth Core subject (`sub`).
    #[serde(default)]
    pub subject: Option<String>,
    /// Optional email address.
    #[serde(default)]
    pub email: Option<String>,
    /// Non-empty list of local role identifiers.
    pub roles: Vec<String>,
    /// Optional member status (defaults to `active`).
    #[serde(default)]
    pub status: MemberStatus,
}

/// Request payload for creating or updating a local resource.
#[derive(Debug, Clone, Deserialize)]
pub struct UpsertResourceRequest {
    /// Stable resource identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Resource kind (for example, `document`).
    pub kind: String,
    /// Permission from [`ALL_PERMISSIONS`] required to read the resource.
    pub required_permission: String,
    /// Optional classification label (defaults to `internal`).
    #[serde(default = "default_classification")]
    pub classification: String,
}

fn default_classification() -> String {
    "internal".to_string()
}

/// Typed error returned by [`LocalAuthzStore`] operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalAuthzError {
    /// Invalid identifier, missing field, or unknown role/permission.
    InvalidInput(String),
    /// Requested entity does not exist.
    NotFound(String),
    /// Operation violates a safety invariant or capacity limit.
    Conflict(String),
}

impl LocalAuthzError {
    /// Map the error to an HTTP status code and machine-readable error code.
    #[must_use]
    pub fn status_and_code(&self) -> (u16, &'static str) {
        match self {
            Self::InvalidInput(_) => (400, "invalid_request"),
            Self::NotFound(_) => (404, "not_found"),
            Self::Conflict(_) => (409, "conflict"),
        }
    }

    /// Return the human-readable error message.
    #[must_use]
    pub fn message(&self) -> &str {
        match self {
            Self::InvalidInput(msg) | Self::NotFound(msg) | Self::Conflict(msg) => msg,
        }
    }
}

/// In-memory local RBAC policy store for TenantApp One.
///
/// This example Worker has zero platform bindings, so runtime changes stay in
/// isolate memory. Production deployments attach their own tenant database.
#[derive(Debug, Clone)]
pub struct LocalAuthzStore {
    tenant_id: String,
    limits: LocalAuthzLimits,
    bootstrap_admin_emails: BTreeSet<String>,
    bootstrap_admin_subs: BTreeSet<String>,
    default_role: Option<String>,
    roles: BTreeMap<String, LocalRole>,
    members: BTreeMap<String, LocalMember>,
    resources: BTreeMap<String, LocalResource>,
}

impl LocalAuthzStore {
    /// Construct a store seeded with TenantApp One built-in roles and resources.
    pub fn from_config(config: &AppConfig) -> Result<Self, LocalAuthzError> {
        let mut store = Self {
            tenant_id: config.tenant_id.clone(),
            limits: config.local_authz_limits.clone(),
            bootstrap_admin_emails: config
                .local_admin_emails
                .iter()
                .map(|email| normalize_email(email))
                .collect(),
            bootstrap_admin_subs: config
                .local_admin_subs
                .iter()
                .map(|sub| sub.trim().to_string())
                .filter(|sub| !sub.is_empty())
                .collect(),
            default_role: config.local_default_role.clone(),
            roles: BTreeMap::new(),
            members: BTreeMap::new(),
            resources: BTreeMap::new(),
        };

        store.seed_defaults();

        if let Some(seed_json) = config.local_authz_seed_json.as_deref() {
            let seed: SeedDocument = serde_json::from_str(seed_json)
                .map_err(|err| LocalAuthzError::InvalidInput(format!("invalid LOCAL_AUTHZ_SEED_JSON: {err}")))?;
            for role in seed.roles {
                store.upsert_role(UpsertRoleRequest {
                    id: role.id,
                    name: role.name,
                    description: role.description,
                    permissions: role.permissions,
                })?;
            }
            for member in seed.members {
                store.upsert_member_with_source(
                    UpsertMemberRequest {
                        id: Some(member.id),
                        subject: member.subject,
                        email: member.email,
                        roles: member.roles,
                        status: member.status,
                    },
                    MemberSource::SeedConfig,
                )?;
            }
            for resource in seed.resources {
                store.upsert_resource(UpsertResourceRequest {
                    id: resource.id,
                    name: resource.name,
                    kind: resource.kind,
                    required_permission: resource.required_permission,
                    classification: resource.classification,
                })?;
            }
        }

        if let Some(ref role_id) = store.default_role {
            if !store.roles.contains_key(role_id) {
                return Err(LocalAuthzError::InvalidInput(format!(
                    "LOCAL_DEFAULT_ROLE '{role_id}' does not exist"
                )));
            }
        }

        Ok(store)
    }

    fn seed_defaults(&mut self) {
        let built_in_roles = [
            LocalRole {
                id: APP_ADMIN_ROLE_ID.to_string(),
                name: "Application Admin".to_string(),
                description: "Manages local roles, members, and tenant product resources.".to_string(),
                permissions: ALL_PERMISSIONS.iter().map(|p| (*p).to_string()).collect(),
                built_in: true,
            },
            LocalRole {
                id: "editor".to_string(),
                name: "Workspace Editor".to_string(),
                description: "Reads and updates workspace documents and configuration.".to_string(),
                permissions: vec![
                    "resources:read".to_string(),
                    "resources:write".to_string(),
                    "workspace:read".to_string(),
                    "workspace:write".to_string(),
                ],
                built_in: true,
            },
            LocalRole {
                id: "viewer".to_string(),
                name: "Workspace Viewer".to_string(),
                description: "Reads shared workspace documents.".to_string(),
                permissions: vec!["resources:read".to_string(), "workspace:read".to_string()],
                built_in: true,
            },
            LocalRole {
                id: "billing_auditor".to_string(),
                name: "Billing Auditor".to_string(),
                description: "Reads restricted billing ledger resources.".to_string(),
                permissions: vec!["resources:read".to_string(), "billing:read".to_string()],
                built_in: true,
            },
        ];
        for role in built_in_roles {
            self.roles.insert(role.id.clone(), role);
        }

        let built_in_resources = [
            LocalResource {
                id: "res-roadmap".to_string(),
                name: "Product Roadmap".to_string(),
                kind: "document".to_string(),
                required_permission: "workspace:read".to_string(),
                classification: "internal".to_string(),
            },
            LocalResource {
                id: "res-invoices".to_string(),
                name: "Billing Invoices".to_string(),
                kind: "ledger".to_string(),
                required_permission: "billing:read".to_string(),
                classification: "restricted".to_string(),
            },
            LocalResource {
                id: "res-api-config".to_string(),
                name: "Webhook Integrations".to_string(),
                kind: "config".to_string(),
                required_permission: "resources:write".to_string(),
                classification: "confidential".to_string(),
            },
        ];
        for resource in built_in_resources {
            self.resources.insert(resource.id.clone(), resource);
        }
    }

    /// Return the tenant identifier owned by this store.
    #[must_use]
    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    /// Resolve local roles and permissions for an authenticated identity.
    ///
    /// Returns `None` when the identity has no local grant or is disabled.
    #[must_use]
    pub fn resolve_member(&self, principal: &PrincipalIdentity) -> Option<AuthorizedMember> {
        let normalized_email = principal.email.as_deref().map(normalize_email);

        if let Some(member) = self.find_explicit_member(&principal.subject, normalized_email.as_deref()) {
            if member.status == MemberStatus::Disabled {
                return None;
            }
            let permissions = self.expand_permissions(&member.roles);
            return Some(AuthorizedMember {
                member_id: member.id.clone(),
                subject: principal.subject.clone(),
                email: principal.email.clone().or_else(|| member.email.clone()),
                roles: member.roles.clone(),
                permissions,
                source: member.source,
            });
        }

        let is_bootstrap_sub = self.bootstrap_admin_subs.contains(&principal.subject);
        let is_bootstrap_email = normalized_email
            .as_deref()
            .is_some_and(|email| self.bootstrap_admin_emails.contains(email));
        if is_bootstrap_sub || is_bootstrap_email {
            let roles = vec![APP_ADMIN_ROLE_ID.to_string()];
            let permissions = self.expand_permissions(&roles);
            return Some(AuthorizedMember {
                member_id: format!("bootstrap:{}", principal.subject),
                subject: principal.subject.clone(),
                email: principal.email.clone(),
                roles,
                permissions,
                source: MemberSource::BootstrapConfig,
            });
        }

        if let Some(ref default_role) = self.default_role {
            let roles = vec![default_role.clone()];
            let permissions = self.expand_permissions(&roles);
            return Some(AuthorizedMember {
                member_id: format!("default:{}", principal.subject),
                subject: principal.subject.clone(),
                email: principal.email.clone(),
                roles,
                permissions,
                source: MemberSource::DefaultRole,
            });
        }

        None
    }

    /// List all local roles ordered by role identifier.
    #[must_use]
    pub fn list_roles(&self) -> Vec<LocalRole> {
        self.roles.values().cloned().collect()
    }

    /// Create or update a local role after validating identifiers and permissions.
    pub fn upsert_role(&mut self, req: UpsertRoleRequest) -> Result<LocalRole, LocalAuthzError> {
        let id = validate_identifier(&req.id, "role id")?;
        let name = req.name.trim().to_string();
        if name.is_empty() {
            return Err(LocalAuthzError::InvalidInput("role name is required".to_string()));
        }
        if !self.roles.contains_key(&id) && self.roles.len() >= self.limits.max_roles {
            return Err(LocalAuthzError::Conflict(format!(
                "local role limit reached ({})",
                self.limits.max_roles
            )));
        }
        let permissions = validate_permissions(&req.permissions)?;
        let built_in = self.roles.get(&id).is_some_and(|existing| existing.built_in);
        let role = LocalRole {
            id: id.clone(),
            name,
            description: req.description.trim().to_string(),
            permissions,
            built_in,
        };
        self.roles.insert(id, role.clone());
        Ok(role)
    }

    /// Delete a local role unless it is reserved or assigned to a member.
    pub fn delete_role(&mut self, role_id: &str) -> Result<LocalRole, LocalAuthzError> {
        if role_id == APP_ADMIN_ROLE_ID {
            return Err(LocalAuthzError::Conflict(
                "cannot delete reserved app_admin role".to_string(),
            ));
        }
        if self.default_role.as_deref() == Some(role_id) {
            return Err(LocalAuthzError::Conflict(
                "cannot delete role configured as LOCAL_DEFAULT_ROLE".to_string(),
            ));
        }
        if self.members.values().any(|m| m.roles.iter().any(|r| r == role_id)) {
            return Err(LocalAuthzError::Conflict(format!(
                "role '{role_id}' is still assigned to one or more members"
            )));
        }
        self.roles
            .remove(role_id)
            .ok_or_else(|| LocalAuthzError::NotFound(format!("role '{role_id}' not found")))
    }

    /// List explicit local members plus configured bootstrap admins not yet overridden.
    #[must_use]
    pub fn list_members(&self) -> Vec<LocalMember> {
        let mut out: Vec<LocalMember> = self.members.values().cloned().collect();
        for email in &self.bootstrap_admin_emails {
            let overridden = self
                .members
                .values()
                .any(|m| m.email.as_deref() == Some(email.as_str()));
            if !overridden {
                out.push(LocalMember {
                    id: format!("bootstrap-email-{email}"),
                    subject: None,
                    email: Some(email.clone()),
                    roles: vec![APP_ADMIN_ROLE_ID.to_string()],
                    status: MemberStatus::Active,
                    source: MemberSource::BootstrapConfig,
                });
            }
        }
        for sub in &self.bootstrap_admin_subs {
            let overridden = self
                .members
                .values()
                .any(|m| m.subject.as_deref() == Some(sub.as_str()));
            if !overridden {
                out.push(LocalMember {
                    id: format!("bootstrap-sub-{sub}"),
                    subject: Some(sub.clone()),
                    email: None,
                    roles: vec![APP_ADMIN_ROLE_ID.to_string()],
                    status: MemberStatus::Active,
                    source: MemberSource::BootstrapConfig,
                });
            }
        }
        out
    }

    /// Create or update a local member assignment via the Admin Panel API.
    pub fn upsert_member(
        &mut self,
        req: UpsertMemberRequest,
    ) -> Result<LocalMember, LocalAuthzError> {
        self.upsert_member_with_source(req, MemberSource::LocalAdmin)
    }

    fn upsert_member_with_source(
        &mut self,
        req: UpsertMemberRequest,
        source: MemberSource,
    ) -> Result<LocalMember, LocalAuthzError> {
        let subject = req
            .subject
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let email = req
            .email
            .map(|e| normalize_email(&e))
            .filter(|e| !e.is_empty());
        if subject.is_none() && email.is_none() {
            return Err(LocalAuthzError::InvalidInput(
                "member requires at least one of subject or email".to_string(),
            ));
        }
        let roles = self.validate_role_refs(&req.roles)?;
        let id = match req.id {
            Some(explicit) => validate_identifier(&explicit, "member id")?,
            None => derive_member_id(subject.as_deref(), email.as_deref())?,
        };
        if !self.members.contains_key(&id) && self.members.len() >= self.limits.max_members {
            return Err(LocalAuthzError::Conflict(format!(
                "local member limit reached ({})",
                self.limits.max_members
            )));
        }

        let member = LocalMember {
            id: id.clone(),
            subject,
            email,
            roles,
            status: req.status,
            source,
        };

        // Prevent disabling or demoting the last active local admin.
        let mut candidate = self.clone();
        candidate.members.insert(id.clone(), member.clone());
        if self.active_admin_count() > 0 && candidate.active_admin_count() == 0 {
            return Err(LocalAuthzError::Conflict(
                "cannot remove or disable the last active app_admin".to_string(),
            ));
        }

        self.members.insert(id, member.clone());
        Ok(member)
    }

    /// Delete a local member record unless it removes the last active admin.
    pub fn delete_member(&mut self, member_id: &str) -> Result<LocalMember, LocalAuthzError> {
        let Some(existing) = self.members.get(member_id).cloned() else {
            return Err(LocalAuthzError::NotFound(format!(
                "member '{member_id}' not found"
            )));
        };
        let mut candidate = self.clone();
        candidate.members.remove(member_id);
        if self.active_admin_count() > 0 && candidate.active_admin_count() == 0 {
            return Err(LocalAuthzError::Conflict(
                "cannot remove the last active app_admin".to_string(),
            ));
        }
        self.members.remove(member_id);
        Ok(existing)
    }

    /// List resources that the caller holds permission to read.
    #[must_use]
    pub fn list_resources_for(&self, member: &AuthorizedMember) -> Vec<LocalResource> {
        self.resources
            .values()
            .filter(|res| member.has_permission(&res.required_permission))
            .cloned()
            .collect()
    }

    /// Create or update a local resource definition.
    pub fn upsert_resource(
        &mut self,
        req: UpsertResourceRequest,
    ) -> Result<LocalResource, LocalAuthzError> {
        let id = validate_identifier(&req.id, "resource id")?;
        let name = req.name.trim().to_string();
        let kind = req.kind.trim().to_string();
        let classification = req.classification.trim().to_string();
        if name.is_empty() || kind.is_empty() || classification.is_empty() {
            return Err(LocalAuthzError::InvalidInput(
                "resource name, kind, and classification are required".to_string(),
            ));
        }
        if !ALL_PERMISSIONS.contains(&req.required_permission.as_str()) {
            return Err(LocalAuthzError::InvalidInput(format!(
                "unknown permission '{}'",
                req.required_permission
            )));
        }
        if !self.resources.contains_key(&id) && self.resources.len() >= self.limits.max_resources {
            return Err(LocalAuthzError::Conflict(format!(
                "local resource limit reached ({})",
                self.limits.max_resources
            )));
        }
        let resource = LocalResource {
            id: id.clone(),
            name,
            kind,
            required_permission: req.required_permission,
            classification,
        };
        self.resources.insert(id, resource.clone());
        Ok(resource)
    }

    /// Delete a local resource by identifier.
    pub fn delete_resource(&mut self, resource_id: &str) -> Result<LocalResource, LocalAuthzError> {
        self.resources.remove(resource_id).ok_or_else(|| {
            LocalAuthzError::NotFound(format!("resource '{resource_id}' not found"))
        })
    }

    fn find_explicit_member(&self, subject: &str, email: Option<&str>) -> Option<&LocalMember> {
        if let Some(member) = self
            .members
            .values()
            .find(|m| m.subject.as_deref() == Some(subject))
        {
            return Some(member);
        }
        let email = email?;
        self.members
            .values()
            .find(|m| m.email.as_deref() == Some(email))
    }

    fn expand_permissions(&self, role_ids: &[String]) -> Vec<String> {
        let mut perms = BTreeSet::new();
        for role_id in role_ids {
            if let Some(role) = self.roles.get(role_id) {
                for perm in &role.permissions {
                    perms.insert(perm.clone());
                }
            }
        }
        perms.into_iter().collect()
    }

    fn validate_role_refs(&self, roles: &[String]) -> Result<Vec<String>, LocalAuthzError> {
        if roles.is_empty() {
            return Err(LocalAuthzError::InvalidInput(
                "at least one local role is required".to_string(),
            ));
        }
        let mut unique = BTreeSet::new();
        for role_id in roles {
            let trimmed = role_id.trim();
            if !self.roles.contains_key(trimmed) {
                return Err(LocalAuthzError::InvalidInput(format!(
                    "unknown local role '{trimmed}'"
                )));
            }
            unique.insert(trimmed.to_string());
        }
        Ok(unique.into_iter().collect())
    }

    fn active_admin_count(&self) -> usize {
        self.list_members()
            .into_iter()
            .filter(|m| {
                m.status == MemberStatus::Active
                    && m.roles.iter().any(|r| r == APP_ADMIN_ROLE_ID)
            })
            .count()
    }
}

fn normalize_email(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

fn validate_identifier(raw: &str, label: &str) -> Result<String, LocalAuthzError> {
    let value = raw.trim();
    if value.is_empty() || value.len() > 64 {
        return Err(LocalAuthzError::InvalidInput(format!(
            "{label} must be 1 to 64 characters"
        )));
    }
    if !value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(LocalAuthzError::InvalidInput(format!(
            "{label} may only contain ASCII letters, digits, '-' and '_'"
        )));
    }
    Ok(value.to_string())
}

fn validate_permissions(raw: &[String]) -> Result<Vec<String>, LocalAuthzError> {
    if raw.is_empty() {
        return Err(LocalAuthzError::InvalidInput(
            "role requires at least one permission".to_string(),
        ));
    }
    let mut unique = BTreeSet::new();
    for item in raw {
        let perm = item.trim();
        if !ALL_PERMISSIONS.contains(&perm) {
            return Err(LocalAuthzError::InvalidInput(format!(
                "unknown permission '{perm}'"
            )));
        }
        unique.insert(perm.to_string());
    }
    Ok(unique.into_iter().collect())
}

fn derive_member_id(subject: Option<&str>, email: Option<&str>) -> Result<String, LocalAuthzError> {
    let source = subject.or(email).ok_or_else(|| {
        LocalAuthzError::InvalidInput("member requires subject or email".to_string())
    })?;
    let mut slug = String::with_capacity(source.len().min(60) + 4);
    slug.push_str("mbr-");
    for ch in source.chars() {
        if slug.len() >= 64 {
            break;
        }
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            slug.push(ch.to_ascii_lowercase());
        } else {
            slug.push('-');
        }
    }
    Ok(slug)
}
