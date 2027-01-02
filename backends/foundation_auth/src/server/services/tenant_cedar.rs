//! Tenant Cedar policy generation, persistence, and evaluation over Structured Query Language (SQL).
//!
//! Each tenant stores one Cedar policy bundle in the `cedar_policies` table.
//! Report permissions for tenant applications live in a companion report namespace.

use core::fmt::Write as _;

use foundation_cedar::{load_from_store, CedarEngine, CedarError, CedarRequest, SqlPolicyStore};
use foundation_db::core::errors::StorageResult;
use foundation_db::core::storage_provider::{AsyncQueryStream, SqlDialect};
use foundation_db::{DataValue, QueryStore};
use futures_lite::StreamExt;
use tracing::{debug, instrument};

use crate::company_access::{AccountId, Role, TenantId, TenantPolicy, TenantStatus};

/// Sized adapter forwarding [`QueryStore`] calls to any unsized `QS: QueryStore + ?Sized`.
struct QueryStoreRef<'a, QS: QueryStore + ?Sized>(&'a QS);

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized> QueryStore for QueryStoreRef<'_, QS> {
    fn dialect(&self) -> SqlDialect {
        self.0.dialect()
    }

    async fn query(&self, sql: &str, params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        self.0.query(sql, params).await
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
        self.0.execute(sql, params).await
    }

    async fn execute_batch(&self, sql: &str) -> StorageResult<()> {
        self.0.execute_batch(sql).await
    }

    async fn execute_batch_statements(
        &self,
        statements: &[(String, Vec<DataValue>)],
    ) -> StorageResult<()> {
        self.0.execute_batch_statements(statements).await
    }

    fn batch_is_transactional(&self) -> bool {
        self.0.batch_is_transactional()
    }
}

/// Cedar schema that validates tenant role, invitation, member, and app access policies.
pub const TENANT_CEDAR_SCHEMA: &str = r#"
entity User;
entity Tenant;
entity Service;

action "tenant_owner" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "tenant_admin" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "tenant_member" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "invite_member" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "invite_admin" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "view_linked_methods" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "view_members" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "remove_member" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "manage_member_role" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "read_tenant_app" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "create_tenant_app" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "update_tenant_app" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "delete_tenant_app" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "edit_local_rules" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "manage_sign_in_methods" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "read_vault" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "manage_vault" appliesTo {
    principal: [User],
    resource: [Tenant]
};

action "access_tenant_app" appliesTo {
    principal: [User],
    resource: [Service]
};
"#;

/// Cedar schema that validates tenant report permissions.
pub const REPORT_CEDAR_SCHEMA: &str = r#"
entity User;
entity Report;

action "read_report" appliesTo {
    principal: [User],
    resource: [Report]
};
"#;

/// Cedar namespace prefix for tenant role and application policies.
#[must_use]
pub fn tenant_namespace(tenant: &TenantId) -> String {
    format!("tenant:{}", tenant.as_str())
}

/// Cedar namespace prefix for tenant report permissions.
#[must_use]
pub fn report_namespace(tenant: &TenantId) -> String {
    format!("tenant_reports:{}", tenant.as_str())
}

/// Cedar namespace prefix for local tenant access rules.
#[must_use]
pub fn local_rules_namespace(tenant: &TenantId) -> String {
    format!("tenant_local_rules:{}", tenant.as_str())
}

/// Escape a string for safe inclusion inside a Cedar string literal.
#[must_use]
pub fn escape_cedar_str(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

/// Active member entry used to build a tenant Cedar policy set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveMemberPolicy {
    /// Local tenant account identifier.
    pub account_id: String,
    /// Assigned tenant role.
    pub role: Role,
}

/// Render the Cedar policy text for one tenant from its status and active members.
#[must_use]
pub fn render_tenant_policies(
    tenant: &TenantId,
    status: TenantStatus,
    members: &[ActiveMemberPolicy],
) -> String {
    let tid = escape_cedar_str(tenant.as_str());
    let mut text = String::new();

    for member in members {
        let uid = escape_cedar_str(&member.account_id);
        match member.role {
            Role::TenantOwner => {
                let _ = writeln!(
                    text,
                    "permit(principal == User::\"{uid}\", action in [Action::\"tenant_owner\", Action::\"tenant_admin\", Action::\"tenant_member\", Action::\"invite_member\", Action::\"invite_admin\", Action::\"view_linked_methods\"], resource == Tenant::\"{tid}\");"
                );
            }
            Role::Administrator => {
                let _ = writeln!(
                    text,
                    "permit(principal == User::\"{uid}\", action in [Action::\"tenant_admin\", Action::\"tenant_member\", Action::\"invite_member\", Action::\"view_linked_methods\"], resource == Tenant::\"{tid}\");"
                );
            }
            Role::OrdinaryMember => {
                let _ = writeln!(
                    text,
                    "permit(principal == User::\"{uid}\", action == Action::\"tenant_member\", resource == Tenant::\"{tid}\");"
                );
            }
        }
        let _ = writeln!(
            text,
            "permit(principal == User::\"{uid}\", action == Action::\"access_tenant_app\", resource == Service::\"{tid}\");"
        );
    }

    if status == TenantStatus::Suspended {
        let _ = writeln!(
            text,
            "forbid(principal, action == Action::\"access_tenant_app\", resource == Service::\"{tid}\");"
        );
    }

    text
}

/// Render a single Cedar report permission policy line.
#[must_use]
pub fn render_report_policy_line(account_id: &str, report_name: &str) -> String {
    let uid = escape_cedar_str(account_id);
    let rid = escape_cedar_str(report_name);
    format!(
        "permit(principal == User::\"{uid}\", action == Action::\"read_report\", resource == Report::\"{rid}\");"
    )
}

/// Validate a rendered tenant policy set with [`CedarEngine`].
///
/// # Errors
///
/// Returns [`CedarError`] if the schema or policies fail to parse or validate.
pub fn validate_tenant_policies(policy_text: &str) -> Result<(), CedarError> {
    let _ = CedarEngine::from_str(TENANT_CEDAR_SCHEMA, policy_text)?;
    Ok(())
}

/// Validate a rendered report policy set with [`CedarEngine`].
///
/// # Errors
///
/// Returns [`CedarError`] if the schema or policies fail to parse or validate.
pub fn validate_report_policies(policy_text: &str) -> Result<(), CedarError> {
    let _ = CedarEngine::from_str(REPORT_CEDAR_SCHEMA, policy_text)?;
    Ok(())
}

/// Build an upsert SQL statement for the `cedar_policies` table.
#[must_use]
pub fn upsert_policy_statement(
    namespace: &str,
    policy_text: &str,
    schema_text: &str,
    entities_json: Option<String>,
    version: &str,
) -> (String, Vec<DataValue>) {
    let sql =
        "INSERT INTO cedar_policies (namespace, policy_text, schema_text, entities_json, version) \
               VALUES (?, ?, ?, ?, ?) \
               ON CONFLICT(namespace) DO UPDATE SET \
               policy_text = excluded.policy_text, \
               schema_text = excluded.schema_text, \
               entities_json = excluded.entities_json, \
               version = excluded.version"
            .to_string();
    let params = vec![
        DataValue::Text(namespace.to_string()),
        DataValue::Text(policy_text.to_string()),
        DataValue::Text(schema_text.to_string()),
        match entities_json {
            Some(json) => DataValue::Text(json),
            None => DataValue::Null,
        },
        DataValue::Text(version.to_string()),
    ];
    (sql, params)
}

/// Load active members of a tenant from SQL storage.
///
/// # Errors
///
/// Returns a storage error description if the query fails.
pub async fn load_active_members<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
) -> Result<Vec<ActiveMemberPolicy>, String> {
    let mut stream = store
        .query(
            "SELECT account_id, role FROM tenant_memberships \
             WHERE tenant_id = ? AND state = 'active' ORDER BY account_id ASC",
            &[DataValue::Text(tenant.as_str().to_string())],
        )
        .await
        .map_err(|e| e.to_string())?;

    let mut members = Vec::new();
    while let Some(row) = stream.next().await {
        let row = row.map_err(|e| e.to_string())?;
        let account_id: String = row.get_by_name("account_id").map_err(|e| e.to_string())?;
        let role_str: String = row.get_by_name("role").map_err(|e| e.to_string())?;
        let role = Role::from_db_str(&role_str)
            .ok_or_else(|| format!("unknown tenant role in storage: {role_str}"))?;
        members.push(ActiveMemberPolicy { account_id, role });
    }
    Ok(members)
}

/// Load the current status of a tenant from SQL storage.
///
/// # Errors
///
/// Returns a storage error description if the query fails.
pub async fn load_tenant_status<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
) -> Result<Option<TenantStatus>, String> {
    let mut stream = store
        .query(
            "SELECT status FROM tenants WHERE id = ?",
            &[DataValue::Text(tenant.as_str().to_string())],
        )
        .await
        .map_err(|e| e.to_string())?;

    match stream.next().await {
        Some(Ok(row)) => {
            let raw: String = row.get_by_name("status").map_err(|e| e.to_string())?;
            let status = TenantStatus::from_db_str(&raw)
                .ok_or_else(|| format!("unknown tenant status: {raw}"))?;
            Ok(Some(status))
        }
        Some(Err(e)) => Err(e.to_string()),
        None => Ok(None),
    }
}

/// Rebuild and store the Cedar policy bundle for a tenant from SQL state.
///
/// # Errors
///
/// Returns an error description if SQL queries, Cedar validation, or persistence fail.
#[instrument(skip(store), fields(tenant = %tenant.as_str()))]
pub async fn sync_tenant_policies<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    version: &str,
) -> Result<(), String> {
    let status = load_tenant_status(store, tenant)
        .await?
        .ok_or_else(|| format!("tenant '{}' not found", tenant.as_str()))?;
    let members = load_active_members(store, tenant).await?;
    let local_rules = load_tenant_local_rules(store, tenant).await?;
    let mut policy_text = render_tenant_policies(tenant, status, &members);
    if !local_rules.trim().is_empty() {
        policy_text.push('\n');
        policy_text.push_str(&local_rules);
        policy_text.push('\n');
    }
    validate_tenant_policies(&policy_text).map_err(|e| e.to_string())?;

    let ns = tenant_namespace(tenant);
    let (sql, params) =
        upsert_policy_statement(&ns, &policy_text, TENANT_CEDAR_SCHEMA, None, version);
    store
        .execute(&sql, &params)
        .await
        .map_err(|e| e.to_string())?;
    debug!(namespace = %ns, member_count = members.len(), "synchronized tenant Cedar policies");
    Ok(())
}

/// Load a [`CedarEngine`] for one namespace from [`SqlPolicyStore`].
///
/// Returns `Ok(None)` when the namespace has no policy row in SQL.
///
/// # Errors
///
/// Returns [`CedarError`] if the stored bundle fails to parse or validate.
pub async fn load_engine_for_namespace<QS: QueryStore + ?Sized>(
    store: &QS,
    namespace: &str,
) -> Result<Option<CedarEngine>, CedarError> {
    let exists = {
        let mut stream = store
            .query(
                "SELECT namespace FROM cedar_policies WHERE namespace = ?",
                &[DataValue::Text(namespace.to_string())],
            )
            .await
            .map_err(|e| CedarError::PolicyParse(format!("SQL query error: {e}")))?;

        match stream.next().await {
            Some(Ok(_)) => true,
            Some(Err(e)) => return Err(CedarError::PolicyParse(format!("SQL read error: {e}"))),
            None => false,
        }
    };

    if !exists {
        return Ok(None);
    }

    let store_ref = QueryStoreRef(store);
    let policy_store = SqlPolicyStore::new(&store_ref, namespace);
    let engine = load_from_store(&policy_store).await?;
    Ok(Some(engine))
}

/// Evaluate whether `account` may perform `action` on `Tenant::<tenant>`.
///
/// Fails closed (returns `Ok(false)`) when the tenant has no stored policy bundle.
///
/// # Errors
///
/// Returns an error description if loading or evaluating the Cedar policy fails.
#[instrument(skip(store), fields(tenant = %tenant.as_str(), account = %account.as_str(), action))]
pub async fn is_tenant_action_allowed<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    account: &AccountId,
    action: &str,
) -> Result<bool, String> {
    let ns = tenant_namespace(tenant);
    let Some(engine) = load_engine_for_namespace(store, &ns)
        .await
        .map_err(|e| e.to_string())?
    else {
        return Ok(false);
    };
    let request = CedarRequest::builder()
        .principal_str("User", account.as_str())
        .map_err(|e| e.to_string())?
        .action_str("Action", action)
        .map_err(|e| e.to_string())?
        .resource_str("Tenant", tenant.as_str())
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;
    Ok(engine.is_authorized(&request).is_allowed())
}

/// Evaluate whether `account` may access `Service::<service_id>` under `tenant`'s Cedar policies.
///
/// Fails closed (returns `Ok(false)`) when the tenant has no stored policy bundle.
///
/// # Errors
///
/// Returns an error description if loading or evaluating the Cedar policy fails.
#[instrument(skip(store), fields(tenant = %tenant.as_str(), account = %account.as_str(), service_id))]
pub async fn is_tenant_service_allowed<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    account: &AccountId,
    service_id: &str,
) -> Result<bool, String> {
    let ns = tenant_namespace(tenant);
    let Some(engine) = load_engine_for_namespace(store, &ns)
        .await
        .map_err(|e| e.to_string())?
    else {
        return Ok(false);
    };
    let request = CedarRequest::builder()
        .principal_str("User", account.as_str())
        .map_err(|e| e.to_string())?
        .action_str("Action", "access_tenant_app")
        .map_err(|e| e.to_string())?
        .resource_str("Service", service_id)
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;
    Ok(engine.is_authorized(&request).is_allowed())
}

/// Return all [`TenantPolicy`] levels granted to `account` in `tenant` by Cedar.
///
/// # Errors
///
/// Returns an error description if loading or evaluating Cedar policies fails.
pub async fn evaluate_tenant_policies<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    account: &AccountId,
) -> Result<Vec<TenantPolicy>, String> {
    let ns = tenant_namespace(tenant);
    let Some(engine) = load_engine_for_namespace(store, &ns)
        .await
        .map_err(|e| e.to_string())?
    else {
        return Ok(Vec::new());
    };

    let checks = [
        ("tenant_owner", TenantPolicy::Owner),
        ("tenant_admin", TenantPolicy::Administration),
        ("tenant_member", TenantPolicy::Membership),
    ];

    let mut granted = Vec::new();
    for (action, policy) in checks {
        let request = CedarRequest::builder()
            .principal_str("User", account.as_str())
            .map_err(|e| e.to_string())?
            .action_str("Action", action)
            .map_err(|e| e.to_string())?
            .resource_str("Tenant", tenant.as_str())
            .map_err(|e| e.to_string())?
            .build()
            .map_err(|e| e.to_string())?;
        if engine.is_authorized(&request).is_allowed() {
            granted.push(policy);
        }
    }
    Ok(granted)
}

/// Grant a report permission for `account` on `report_name` inside `tenant`'s report Cedar namespace.
///
/// # Errors
///
/// Returns an error description if reading, validating, or saving the policy bundle fails.
pub async fn grant_report_permission<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    account: &AccountId,
    report_name: &str,
    version: &str,
) -> Result<(), String> {
    let ns = report_namespace(tenant);
    let existing = load_existing_policy_text(store, &ns).await?;
    let line = render_report_policy_line(account.as_str(), report_name);
    let mut policy_text = existing;
    if !policy_text
        .lines()
        .any(|existing_line| existing_line == line)
    {
        if !policy_text.is_empty() && !policy_text.ends_with('\n') {
            policy_text.push('\n');
        }
        policy_text.push_str(&line);
        policy_text.push('\n');
    }
    validate_report_policies(&policy_text).map_err(|e| e.to_string())?;
    let (sql, params) =
        upsert_policy_statement(&ns, &policy_text, REPORT_CEDAR_SCHEMA, None, version);
    store
        .execute(&sql, &params)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Evaluate whether `account` has Cedar permission to read `report_name` in `tenant`.
///
/// Fails closed when no report policy bundle exists.
///
/// # Errors
///
/// Returns an error description if loading or evaluating Cedar fails.
pub async fn is_report_allowed<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    account: &AccountId,
    report_name: &str,
) -> Result<bool, String> {
    let ns = report_namespace(tenant);
    let Some(engine) = load_engine_for_namespace(store, &ns)
        .await
        .map_err(|e| e.to_string())?
    else {
        return Ok(false);
    };
    let request = CedarRequest::builder()
        .principal_str("User", account.as_str())
        .map_err(|e| e.to_string())?
        .action_str("Action", "read_report")
        .map_err(|e| e.to_string())?
        .resource_str("Report", report_name)
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;
    Ok(engine.is_authorized(&request).is_allowed())
}

async fn load_existing_policy_text<QS: QueryStore + ?Sized>(
    store: &QS,
    namespace: &str,
) -> Result<String, String> {
    let mut stream = store
        .query(
            "SELECT policy_text FROM cedar_policies WHERE namespace = ?",
            &[DataValue::Text(namespace.to_string())],
        )
        .await
        .map_err(|e| e.to_string())?;

    match stream.next().await {
        Some(Ok(row)) => row.get_by_name("policy_text").map_err(|e| e.to_string()),
        Some(Err(e)) => Err(e.to_string()),
        None => Ok(String::new()),
    }
}

/// Return `true` when `actor` matches the sole `SuperAdmin` record in primary SQL storage.
///
/// # Errors
///
/// Returns a storage error description if the query fails.
pub async fn is_super_admin<QS: QueryStore + ?Sized>(
    store: &QS,
    actor: &str,
) -> Result<bool, String> {
    let mut stream = store
        .query(
            "SELECT main_user_id FROM super_admin WHERE singleton = 1",
            &[],
        )
        .await
        .map_err(|e| e.to_string())?;

    match stream.next().await {
        Some(Ok(row)) => {
            let owner_id: String = row.get_by_name("main_user_id").map_err(|e| e.to_string())?;
            Ok(owner_id == actor)
        }
        Some(Err(e)) => Err(e.to_string()),
        None => Ok(false),
    }
}

/// Return `true` when `account` is the sole `TenantOwner` of `tenant`.
///
/// # Errors
///
/// Returns a storage error description if the query fails.
pub async fn is_tenant_owner<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    account: &AccountId,
) -> Result<bool, String> {
    let mut stream = store
        .query(
            "SELECT account_id FROM tenant_owner WHERE tenant_id = ?",
            &[DataValue::Text(tenant.as_str().to_string())],
        )
        .await
        .map_err(|e| e.to_string())?;

    match stream.next().await {
        Some(Ok(row)) => {
            let owner_id: String = row.get_by_name("account_id").map_err(|e| e.to_string())?;
            Ok(owner_id == account.as_str())
        }
        Some(Err(e)) => Err(e.to_string()),
        None => Ok(false),
    }
}

/// Load custom local Cedar access rules for `tenant`.
///
/// # Errors
///
/// Returns a storage error description if the query fails.
pub async fn load_tenant_local_rules<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
) -> Result<String, String> {
    let ns = local_rules_namespace(tenant);
    load_existing_policy_text(store, &ns).await
}

/// Validate and persist custom local Cedar access rules for `tenant`.
///
/// # Errors
///
/// Returns an error description if validation or persistence fails.
pub async fn save_tenant_local_rules<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    policy_text: &str,
    version: &str,
) -> Result<(), String> {
    validate_tenant_policies(policy_text).map_err(|e| e.to_string())?;
    let ns = local_rules_namespace(tenant);
    let (sql, params) =
        upsert_policy_statement(&ns, policy_text, TENANT_CEDAR_SCHEMA, None, version);
    store
        .execute(&sql, &params)
        .await
        .map_err(|e| e.to_string())?;
    sync_tenant_policies(store, tenant, version).await
}

/// Render the base Cedar permit policy for an in-scope `DelegatedAdmin` in `tenant`.
#[must_use]
pub fn render_delegated_admin_base_policy(tenant: &TenantId, actor: &AccountId) -> String {
    let uid = escape_cedar_str(actor.as_str());
    let tid = escape_cedar_str(tenant.as_str());
    format!(
        "permit(principal == User::\"{uid}\", action in [\
         Action::\"view_members\", \
         Action::\"invite_member\", \
         Action::\"invite_admin\", \
         Action::\"remove_member\", \
         Action::\"manage_member_role\", \
         Action::\"read_tenant_app\", \
         Action::\"create_tenant_app\", \
         Action::\"update_tenant_app\", \
         Action::\"delete_tenant_app\", \
         Action::\"manage_sign_in_methods\", \
         Action::\"view_linked_methods\"], \
         resource == Tenant::\"{tid}\");\n"
    )
}

/// Evaluate whether an in-scope `DelegatedAdmin` may perform `action` on `tenant`
/// under `tenant`'s local Cedar access rules.
///
/// Cedar forbid-overrides-permit semantics ensure any local tenant `forbid` rule
/// denies the `DelegatedAdmin` action.
///
/// # Errors
///
/// Returns an error description if loading or evaluating Cedar policies fails.
#[instrument(skip(store), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), action))]
pub async fn is_delegated_admin_action_allowed<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    actor: &AccountId,
    action: &str,
) -> Result<bool, String> {
    let mut policy_text = render_delegated_admin_base_policy(tenant, actor);
    let local_rules = load_tenant_local_rules(store, tenant).await?;
    if !local_rules.trim().is_empty() {
        policy_text.push_str(&local_rules);
        policy_text.push('\n');
    }
    let engine =
        CedarEngine::from_str(TENANT_CEDAR_SCHEMA, &policy_text).map_err(|e| e.to_string())?;
    let request = CedarRequest::builder()
        .principal_str("User", actor.as_str())
        .map_err(|e| e.to_string())?
        .action_str("Action", action)
        .map_err(|e| e.to_string())?
        .resource_str("Tenant", tenant.as_str())
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;
    Ok(engine.is_authorized(&request).is_allowed())
}
