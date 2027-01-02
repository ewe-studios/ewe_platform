//! Persistence, validation, and discovery for instance and per-tenant sign-in policies.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore};
use futures_lite::StreamExt;
use tracing::{debug, info, instrument};

use crate::server::models::sign_in_policy::{
    DiscoverySignInMethod, InstanceSignInMethodStatus, InstanceSignInPolicy, RegistrationMode,
    SignInMethod, SignInMethodsDiscovery, SignInPolicyError, TenantBrandingSummary,
    TenantSignInMethodStatus, TenantSignInPolicy, UpdateSignInPolicyRequest,
};
use crate::shared::clock::now_millis;

/// Service managing instance-level and per-tenant sign-in methods and registration modes.
pub struct SignInPolicyService {
    store: Arc<dyn QueryStore>,
    ctx: Ctx,
}

impl SignInPolicyService {
    /// Create a new policy service over primary SQL storage and an injected context.
    #[must_use]
    pub fn new(store: Arc<dyn QueryStore>, ctx: Ctx) -> Self {
        Self { store, ctx }
    }

    /// Read the instance-level sign-in policy and provider configuration statuses.
    ///
    /// Missing rows fall back to `passkey = true`, all optional methods `false`,
    /// and `registration_mode = invite_only`.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError::Storage`] if SQL queries fail.
    #[instrument(skip(self))]
    pub async fn get_instance_policy(&self) -> Result<InstanceSignInPolicy, SignInPolicyError> {
        let (registration_mode, mut updated_by, mut updated_at) =
            load_instance_settings(self.store.as_ref()).await?;
        let stored_methods = load_instance_methods(self.store.as_ref()).await?;
        let configured_social = load_configured_social_methods(self.store.as_ref()).await?;

        let mut methods = Vec::with_capacity(SignInMethod::ALL.len());
        for method in SignInMethod::ALL {
            let (enabled, row_by, row_at) = if method.is_always_enabled() {
                (true, None, 0)
            } else if let Some((flag, by, at)) = stored_methods.get(&method) {
                (*flag, by.clone(), *at)
            } else {
                (method.default_enabled(), None, 0)
            };
            if row_at > updated_at {
                updated_at = row_at;
                updated_by = row_by;
            }
            let configured = !method.is_social() || configured_social.contains(&method);
            methods.push(InstanceSignInMethodStatus {
                method,
                enabled,
                always_enabled: method.is_always_enabled(),
                configured,
            });
        }

        Ok(InstanceSignInPolicy {
            registration_mode,
            methods,
            updated_by,
            updated_at,
        })
    }

    /// Update instance-level sign-in method toggles and registration mode.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError`] if a method is unknown, the request tries to
    /// disable `passkey`, or SQL persistence fails.
    #[instrument(skip(self, req), fields(actor_id))]
    pub async fn update_instance_policy(
        &self,
        actor_id: &str,
        req: &UpdateSignInPolicyRequest,
    ) -> Result<InstanceSignInPolicy, SignInPolicyError> {
        let parsed_methods = validate_method_updates(req.methods.as_ref())?;
        let now = now_millis(&self.ctx);
        let mut statements = Vec::new();

        if let Some(mode) = req.registration_mode {
            statements.push((
                "INSERT INTO instance_sign_in_settings (singleton, registration_mode, updated_by, updated_at) \
                 VALUES (1, ?, ?, ?) \
                 ON CONFLICT(singleton) DO UPDATE SET \
                 registration_mode = excluded.registration_mode, \
                 updated_by = excluded.updated_by, \
                 updated_at = excluded.updated_at"
                    .to_string(),
                vec![
                    DataValue::Text(mode.as_str().to_string()),
                    DataValue::Text(actor_id.to_string()),
                    DataValue::Integer(now),
                ],
            ));
        }

        for (method, enabled) in parsed_methods {
            let effective = i64::from(method.is_always_enabled() || enabled);
            statements.push((
                "INSERT INTO instance_sign_in_methods (method, enabled, updated_by, updated_at) \
                 VALUES (?, ?, ?, ?) \
                 ON CONFLICT(method) DO UPDATE SET \
                 enabled = excluded.enabled, \
                 updated_by = excluded.updated_by, \
                 updated_at = excluded.updated_at"
                    .to_string(),
                vec![
                    DataValue::Text(method.as_str().to_string()),
                    DataValue::Integer(effective),
                    DataValue::Text(actor_id.to_string()),
                    DataValue::Integer(now),
                ],
            ));
        }

        if !statements.is_empty() {
            self.store
                .execute_batch_statements(&statements)
                .await
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            info!(
                actor_id,
                count = statements.len(),
                "updated instance sign-in policy"
            );
        }

        self.get_instance_policy().await
    }

    /// Read the effective sign-in policy for one tenant.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError::TenantNotFound`] if the tenant does not exist,
    /// or [`SignInPolicyError::Storage`] on SQL failure.
    #[instrument(skip(self), fields(tenant_id))]
    pub async fn get_tenant_policy(
        &self,
        tenant_id: &str,
    ) -> Result<TenantSignInPolicy, SignInPolicyError> {
        let tenant = self
            .load_tenant_by_id(tenant_id)
            .await?
            .ok_or_else(|| SignInPolicyError::TenantNotFound(tenant_id.to_string()))?;
        self.build_tenant_policy(&tenant.id).await
    }

    /// Update per-tenant sign-in method toggles and registration mode.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError`] if the tenant is missing, a method is unknown,
    /// the request tries to disable `passkey`, the request tries to enable a method
    /// disabled at the instance level, the request sets `open` registration while
    /// the instance is `invite_only`, or SQL persistence fails.
    #[instrument(skip(self, req), fields(tenant_id, actor_id))]
    pub async fn update_tenant_policy(
        &self,
        tenant_id: &str,
        actor_id: &str,
        req: &UpdateSignInPolicyRequest,
    ) -> Result<TenantSignInPolicy, SignInPolicyError> {
        let tenant = self
            .load_tenant_by_id(tenant_id)
            .await?
            .ok_or_else(|| SignInPolicyError::TenantNotFound(tenant_id.to_string()))?;
        let instance = self.get_instance_policy().await?;
        let parsed_methods = validate_method_updates(req.methods.as_ref())?;

        if req.registration_mode == Some(RegistrationMode::Open)
            && instance.registration_mode == RegistrationMode::InviteOnly
        {
            return Err(SignInPolicyError::OpenRegistrationNotAllowed);
        }

        for &(method, enabled) in &parsed_methods {
            if enabled && !method.is_always_enabled() && !instance.is_enabled(method) {
                return Err(SignInPolicyError::MethodDisabledOnInstance(method));
            }
        }

        let now = now_millis(&self.ctx);
        let mut statements = Vec::new();

        if let Some(mode) = req.registration_mode {
            statements.push((
                "INSERT INTO tenant_sign_in_settings (tenant_id, registration_mode, updated_by, updated_at) \
                 VALUES (?, ?, ?, ?) \
                 ON CONFLICT(tenant_id) DO UPDATE SET \
                 registration_mode = excluded.registration_mode, \
                 updated_by = excluded.updated_by, \
                 updated_at = excluded.updated_at"
                    .to_string(),
                vec![
                    DataValue::Text(tenant.id.clone()),
                    DataValue::Text(mode.as_str().to_string()),
                    DataValue::Text(actor_id.to_string()),
                    DataValue::Integer(now),
                ],
            ));
        }

        for (method, enabled) in parsed_methods {
            let effective = i64::from(method.is_always_enabled() || enabled);
            statements.push((
                "INSERT INTO tenant_sign_in_methods (tenant_id, method, enabled, updated_by, updated_at) \
                 VALUES (?, ?, ?, ?, ?) \
                 ON CONFLICT(tenant_id, method) DO UPDATE SET \
                 enabled = excluded.enabled, \
                 updated_by = excluded.updated_by, \
                 updated_at = excluded.updated_at"
                    .to_string(),
                vec![
                    DataValue::Text(tenant.id.clone()),
                    DataValue::Text(method.as_str().to_string()),
                    DataValue::Integer(effective),
                    DataValue::Text(actor_id.to_string()),
                    DataValue::Integer(now),
                ],
            ));
        }

        if !statements.is_empty() {
            self.store
                .execute_batch_statements(&statements)
                .await
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            info!(
                tenant_id = %tenant.id,
                actor_id,
                count = statements.len(),
                "updated tenant sign-in policy"
            );
        }

        self.build_tenant_policy(&tenant.id).await
    }

    /// Check whether `method` is effectively enabled for the instance or target tenant.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError`] if the tenant is missing or SQL queries fail.
    pub async fn is_method_enabled(
        &self,
        tenant_id: Option<&str>,
        method: SignInMethod,
    ) -> Result<bool, SignInPolicyError> {
        if method.is_always_enabled() {
            return Ok(true);
        }
        let instance_enabled = load_single_instance_method(self.store.as_ref(), method).await?;
        if !instance_enabled {
            return Ok(false);
        }
        let Some(tid) = tenant_id else {
            return Ok(true);
        };
        let tenant_enabled = load_single_tenant_method(self.store.as_ref(), tid, method).await?;
        Ok(tenant_enabled)
    }

    /// Return the effective registration mode for the instance or target tenant.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError::Storage`] if SQL queries fail.
    pub async fn effective_registration_mode(
        &self,
        tenant_id: Option<&str>,
    ) -> Result<RegistrationMode, SignInPolicyError> {
        let (instance_mode, _, _) = load_instance_settings(self.store.as_ref()).await?;
        if instance_mode == RegistrationMode::InviteOnly {
            return Ok(RegistrationMode::InviteOnly);
        }
        let Some(tid) = tenant_id else {
            return Ok(RegistrationMode::Open);
        };
        let (tenant_mode, _, _) = load_tenant_settings(self.store.as_ref(), tid).await?;
        Ok(tenant_mode)
    }

    /// Resolve a tenant by immutable ID or subdomain slug.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError::Storage`] if the SQL query fails.
    pub async fn resolve_tenant_ref(
        &self,
        raw: &str,
    ) -> Result<Option<TenantBrandingSummary>, SignInPolicyError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        let mut stream = self
            .store
            .query(
                "SELECT id, subdomain, name FROM tenants WHERE id = ? OR subdomain = ? LIMIT 1",
                &[
                    DataValue::Text(trimmed.to_string()),
                    DataValue::Text(trimmed.to_ascii_lowercase()),
                ],
            )
            .await
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => Ok(Some(parse_tenant_summary(&row)?)),
            Some(Err(e)) => Err(SignInPolicyError::Storage(e.to_string())),
            None => Ok(None),
        }
    }

    /// Resolve the owning tenant for a registered tenant application client ID.
    ///
    /// Returns `Ok(Some(tenant))` when `client_id` belongs to `tenant_apps`.
    /// Returns `Ok(None)` when `client_id` exists only as an instance `oauth_clients` row.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError::ClientNotFound`] when `client_id` does not exist
    /// in either table, or [`SignInPolicyError::Storage`] on SQL failure.
    pub async fn resolve_tenant_by_client_id(
        &self,
        client_id: &str,
    ) -> Result<Option<TenantBrandingSummary>, SignInPolicyError> {
        let trimmed = client_id.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        let mut app_stream = self
            .store
            .query(
                "SELECT t.id, t.subdomain, t.name \
                 FROM tenant_apps a \
                 JOIN tenants t ON t.id = a.tenant_id \
                 WHERE a.id = ? LIMIT 1",
                &[DataValue::Text(trimmed.to_string())],
            )
            .await
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

        match app_stream.next().await {
            Some(Ok(row)) => return Ok(Some(parse_tenant_summary(&row)?)),
            Some(Err(e)) => return Err(SignInPolicyError::Storage(e.to_string())),
            None => {}
        }
        drop(app_stream);

        let mut oauth_stream = self
            .store
            .query(
                "SELECT id FROM oauth_clients WHERE id = ? LIMIT 1",
                &[DataValue::Text(trimmed.to_string())],
            )
            .await
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

        match oauth_stream.next().await {
            Some(Ok(_)) => Ok(None),
            Some(Err(e)) => Err(SignInPolicyError::Storage(e.to_string())),
            None => Err(SignInPolicyError::ClientNotFound(trimmed.to_string())),
        }
    }

    /// Resolve a tenant ID for a client ID if that client is registered in `tenant_apps`.
    ///
    /// Unlike [`Self::resolve_tenant_by_client_id`], returns `Ok(None)` for unknown
    /// client IDs so login validation handles unknown clients with its own error.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError::Storage`] on SQL failure.
    pub async fn find_tenant_id_for_client_app(
        &self,
        client_id: &str,
    ) -> Result<Option<String>, SignInPolicyError> {
        let mut stream = self
            .store
            .query(
                "SELECT tenant_id FROM tenant_apps WHERE id = ? LIMIT 1",
                &[DataValue::Text(client_id.trim().to_string())],
            )
            .await
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => row
                .get_by_name("tenant_id")
                .map(Some)
                .map_err(|e| SignInPolicyError::Storage(e.to_string())),
            Some(Err(e)) => Err(SignInPolicyError::Storage(e.to_string())),
            None => Ok(None),
        }
    }

    /// Build the public discovery response for `GET /api/auth/sign-in-methods`.
    ///
    /// # Errors
    ///
    /// Returns [`SignInPolicyError`] if the tenant or client ID does not exist,
    /// they disagree, or SQL queries fail.
    #[instrument(skip(self))]
    pub async fn discover(
        &self,
        tenant_param: Option<&str>,
        client_id_param: Option<&str>,
    ) -> Result<SignInMethodsDiscovery, SignInPolicyError> {
        let tenant_param = tenant_param.map(str::trim).filter(|s| !s.is_empty());
        let client_param = client_id_param.map(str::trim).filter(|s| !s.is_empty());

        let resolved_tenant = match (tenant_param, client_param) {
            (Some(t), Some(c)) => {
                let by_tenant = self
                    .resolve_tenant_ref(t)
                    .await?
                    .ok_or_else(|| SignInPolicyError::TenantNotFound(t.to_string()))?;
                let by_client = self.resolve_tenant_by_client_id(c).await?;
                if let Some(client_tenant) = by_client {
                    if client_tenant.id != by_tenant.id {
                        return Err(SignInPolicyError::TenantClientMismatch);
                    }
                }
                Some(by_tenant)
            }
            (Some(t), None) => {
                let by_tenant = self
                    .resolve_tenant_ref(t)
                    .await?
                    .ok_or_else(|| SignInPolicyError::TenantNotFound(t.to_string()))?;
                Some(by_tenant)
            }
            (None, Some(c)) => self.resolve_tenant_by_client_id(c).await?,
            (None, None) => None,
        };

        if let Some(tenant) = resolved_tenant {
            let policy = self.build_tenant_policy(&tenant.id).await?;
            let methods: Vec<DiscoverySignInMethod> = policy
                .methods
                .into_iter()
                .filter(|entry| entry.effective_enabled)
                .map(|entry| DiscoverySignInMethod {
                    method: entry.method,
                    enabled: true,
                    always_enabled: entry.always_enabled,
                    configured: entry.configured,
                })
                .collect();
            let enabled_methods = methods.iter().map(|m| m.method).collect();
            debug!(tenant_id = %tenant.id, "served tenant sign-in method discovery");
            return Ok(SignInMethodsDiscovery {
                scope: "tenant".to_string(),
                tenant: Some(tenant),
                registration_mode: policy.registration_mode,
                enabled_methods,
                methods,
            });
        }

        let policy = self.get_instance_policy().await?;
        let methods: Vec<DiscoverySignInMethod> = policy
            .methods
            .into_iter()
            .filter(|entry| entry.enabled)
            .map(|entry| DiscoverySignInMethod {
                method: entry.method,
                enabled: true,
                always_enabled: entry.always_enabled,
                configured: entry.configured,
            })
            .collect();
        let enabled_methods = methods.iter().map(|m| m.method).collect();
        debug!("served instance sign-in method discovery");
        Ok(SignInMethodsDiscovery {
            scope: "instance".to_string(),
            tenant: None,
            registration_mode: policy.registration_mode,
            enabled_methods,
            methods,
        })
    }

    async fn load_tenant_by_id(
        &self,
        tenant_id: &str,
    ) -> Result<Option<TenantBrandingSummary>, SignInPolicyError> {
        let mut stream = self
            .store
            .query(
                "SELECT id, subdomain, name FROM tenants WHERE id = ? LIMIT 1",
                &[DataValue::Text(tenant_id.to_string())],
            )
            .await
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => Ok(Some(parse_tenant_summary(&row)?)),
            Some(Err(e)) => Err(SignInPolicyError::Storage(e.to_string())),
            None => Ok(None),
        }
    }

    async fn build_tenant_policy(
        &self,
        tenant_id: &str,
    ) -> Result<TenantSignInPolicy, SignInPolicyError> {
        let instance = self.get_instance_policy().await?;
        let (tenant_mode, mut updated_by, mut updated_at) =
            load_tenant_settings(self.store.as_ref(), tenant_id).await?;
        let stored_methods = load_tenant_methods(self.store.as_ref(), tenant_id).await?;

        let mut methods = Vec::with_capacity(SignInMethod::ALL.len());
        for entry in instance.methods {
            let method = entry.method;
            let (tenant_enabled, row_by, row_at) = if method.is_always_enabled() {
                (true, None, 0)
            } else if let Some((flag, by, at)) = stored_methods.get(&method) {
                (*flag, by.clone(), *at)
            } else {
                (method.default_enabled(), None, 0)
            };
            if row_at > updated_at {
                updated_at = row_at;
                updated_by = row_by;
            }
            let effective_enabled =
                method.is_always_enabled() || (tenant_enabled && entry.enabled);
            methods.push(TenantSignInMethodStatus {
                method,
                tenant_enabled,
                instance_enabled: entry.enabled,
                effective_enabled,
                always_enabled: method.is_always_enabled(),
                configured: entry.configured,
            });
        }

        let effective_registration_mode =
            if instance.registration_mode == RegistrationMode::InviteOnly {
                RegistrationMode::InviteOnly
            } else {
                tenant_mode
            };

        Ok(TenantSignInPolicy {
            tenant_id: tenant_id.to_string(),
            registration_mode: effective_registration_mode,
            tenant_registration_mode: tenant_mode,
            instance_registration_mode: instance.registration_mode,
            methods,
            updated_by,
            updated_at,
        })
    }
}

fn validate_method_updates(
    raw: Option<&BTreeMap<String, bool>>,
) -> Result<Vec<(SignInMethod, bool)>, SignInPolicyError> {
    let Some(map) = raw else {
        return Ok(Vec::new());
    };
    let mut parsed = Vec::with_capacity(map.len());
    for (key, &enabled) in map {
        let method =
            SignInMethod::parse(key).ok_or_else(|| SignInPolicyError::UnknownMethod(key.clone()))?;
        if method.is_always_enabled() && !enabled {
            return Err(SignInPolicyError::PasskeyAlwaysEnabled);
        }
        parsed.push((method, enabled));
    }
    Ok(parsed)
}

fn parse_tenant_summary(
    row: &foundation_db::core::storage_provider::SqlRow,
) -> Result<TenantBrandingSummary, SignInPolicyError> {
    Ok(TenantBrandingSummary {
        id: row
            .get_by_name("id")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?,
        subdomain: row
            .get_by_name("subdomain")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?,
        name: row
            .get_by_name("name")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?,
    })
}

async fn load_instance_settings(
    store: &dyn QueryStore,
) -> Result<(RegistrationMode, Option<String>, i64), SignInPolicyError> {
    let mut stream = store
        .query(
            "SELECT registration_mode, updated_by, updated_at \
             FROM instance_sign_in_settings WHERE singleton = 1 LIMIT 1",
            &[],
        )
        .await
        .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

    match stream.next().await {
        Some(Ok(row)) => {
            let mode_str: String = row
                .get_by_name("registration_mode")
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            let mode = RegistrationMode::parse(&mode_str).ok_or_else(|| {
                SignInPolicyError::Storage(format!("invalid registration_mode: {mode_str}"))
            })?;
            let updated_by: Option<String> = row
                .get_by_name("updated_by")
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            let updated_at: i64 = row
                .get_by_name("updated_at")
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            Ok((mode, updated_by, updated_at))
        }
        Some(Err(e)) => Err(SignInPolicyError::Storage(e.to_string())),
        None => Ok((RegistrationMode::InviteOnly, None, 0)),
    }
}

async fn load_tenant_settings(
    store: &dyn QueryStore,
    tenant_id: &str,
) -> Result<(RegistrationMode, Option<String>, i64), SignInPolicyError> {
    let mut stream = store
        .query(
            "SELECT registration_mode, updated_by, updated_at \
             FROM tenant_sign_in_settings WHERE tenant_id = ? LIMIT 1",
            &[DataValue::Text(tenant_id.to_string())],
        )
        .await
        .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

    match stream.next().await {
        Some(Ok(row)) => {
            let mode_str: String = row
                .get_by_name("registration_mode")
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            let mode = RegistrationMode::parse(&mode_str).ok_or_else(|| {
                SignInPolicyError::Storage(format!("invalid registration_mode: {mode_str}"))
            })?;
            let updated_by: Option<String> = row
                .get_by_name("updated_by")
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            let updated_at: i64 = row
                .get_by_name("updated_at")
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            Ok((mode, updated_by, updated_at))
        }
        Some(Err(e)) => Err(SignInPolicyError::Storage(e.to_string())),
        None => Ok((RegistrationMode::InviteOnly, None, 0)),
    }
}

type MethodRowMap = BTreeMap<SignInMethod, (bool, Option<String>, i64)>;

async fn load_instance_methods(store: &dyn QueryStore) -> Result<MethodRowMap, SignInPolicyError> {
    let mut stream = store
        .query(
            "SELECT method, enabled, updated_by, updated_at FROM instance_sign_in_methods",
            &[],
        )
        .await
        .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

    let mut map = BTreeMap::new();
    while let Some(item) = stream.next().await {
        let row = item.map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let slug: String = row
            .get_by_name("method")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let Some(method) = SignInMethod::parse(&slug) else {
            return Err(SignInPolicyError::Storage(format!(
                "invalid method in instance_sign_in_methods: {slug}"
            )));
        };
        let enabled: i64 = row
            .get_by_name("enabled")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let updated_by: Option<String> = row
            .get_by_name("updated_by")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let updated_at: i64 = row
            .get_by_name("updated_at")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        map.insert(method, (enabled != 0, updated_by, updated_at));
    }
    Ok(map)
}

async fn load_tenant_methods(
    store: &dyn QueryStore,
    tenant_id: &str,
) -> Result<MethodRowMap, SignInPolicyError> {
    let mut stream = store
        .query(
            "SELECT method, enabled, updated_by, updated_at \
             FROM tenant_sign_in_methods WHERE tenant_id = ?",
            &[DataValue::Text(tenant_id.to_string())],
        )
        .await
        .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

    let mut map = BTreeMap::new();
    while let Some(item) = stream.next().await {
        let row = item.map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let slug: String = row
            .get_by_name("method")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let Some(method) = SignInMethod::parse(&slug) else {
            return Err(SignInPolicyError::Storage(format!(
                "invalid method in tenant_sign_in_methods: {slug}"
            )));
        };
        let enabled: i64 = row
            .get_by_name("enabled")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let updated_by: Option<String> = row
            .get_by_name("updated_by")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let updated_at: i64 = row
            .get_by_name("updated_at")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        map.insert(method, (enabled != 0, updated_by, updated_at));
    }
    Ok(map)
}

async fn load_single_instance_method(
    store: &dyn QueryStore,
    method: SignInMethod,
) -> Result<bool, SignInPolicyError> {
    let mut stream = store
        .query(
            "SELECT enabled FROM instance_sign_in_methods WHERE method = ? LIMIT 1",
            &[DataValue::Text(method.as_str().to_string())],
        )
        .await
        .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

    match stream.next().await {
        Some(Ok(row)) => {
            let enabled: i64 = row
                .get_by_name("enabled")
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            Ok(enabled != 0)
        }
        Some(Err(e)) => Err(SignInPolicyError::Storage(e.to_string())),
        None => Ok(method.default_enabled()),
    }
}

async fn load_single_tenant_method(
    store: &dyn QueryStore,
    tenant_id: &str,
    method: SignInMethod,
) -> Result<bool, SignInPolicyError> {
    let mut stream = store
        .query(
            "SELECT enabled FROM tenant_sign_in_methods WHERE tenant_id = ? AND method = ? LIMIT 1",
            &[
                DataValue::Text(tenant_id.to_string()),
                DataValue::Text(method.as_str().to_string()),
            ],
        )
        .await
        .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

    match stream.next().await {
        Some(Ok(row)) => {
            let enabled: i64 = row
                .get_by_name("enabled")
                .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
            Ok(enabled != 0)
        }
        Some(Err(e)) => Err(SignInPolicyError::Storage(e.to_string())),
        None => Ok(method.default_enabled()),
    }
}

async fn load_configured_social_methods(
    store: &dyn QueryStore,
) -> Result<BTreeSet<SignInMethod>, SignInPolicyError> {
    let mut stream = store
        .query(
            "SELECT id, client_id, is_active FROM upstream_providers",
            &[],
        )
        .await
        .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;

    let mut configured = BTreeSet::new();
    while let Some(item) = stream.next().await {
        let row = item.map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let id: String = row
            .get_by_name("id")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let client_id: String = row
            .get_by_name("client_id")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        let is_active: i64 = row
            .get_by_name("is_active")
            .map_err(|e| SignInPolicyError::Storage(e.to_string()))?;
        if is_active != 0 && !client_id.trim().is_empty() {
            if let Some(method) = SignInMethod::from_social_provider(&id) {
                configured.insert(method);
            }
        }
    }
    Ok(configured)
}
