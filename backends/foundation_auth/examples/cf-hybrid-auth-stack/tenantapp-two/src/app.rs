//! Pure-Rust HTTP route handling for TenantApp Two.

use foundation_auth::VerifiedClaims;
use foundation_context::Ctx;
use serde_json::{json, Value};
use url::Url;

use crate::config::AppConfig;
use crate::embed::{
    create_embed_tx, embed_config_json, sign_in_methods_unavailable_json, EmbedTxRequest,
    EmbedVerifyRequest,
};
use crate::local_authz::{
    AuthorizedMember, LocalAuthzError, LocalAuthzStore, PrincipalIdentity, UpsertMemberRequest,
    UpsertResourceRequest, UpsertRoleRequest, ALL_PERMISSIONS, APP_ADMIN_ROLE_ID,
};
use crate::local_vault::{
    LocalVaultError, LocalVaultStore, UpsertVaultSecretRequest, APP_VAULT_BINDING,
    APP_VAULT_DISPLAY_NAME,
};
use crate::oidc::{
    build_authorize_url_for, claim_email, claim_issuer_roles, create_login_transaction,
    now_seconds, verify_access_token_use, verify_callback_state, verify_jwt_with_jwks_json,
    verify_tenant_claim, verify_tx_cookie, PendingOidcTx, TokenExchangeResponse, OIDC_TX_COOKIE,
    SESSION_COOKIE,
};
use crate::templates::{render_admin_page, render_embed_page, render_popup_complete_page};

/// Minimal HTTP response representation shared by tests and the Worker entry point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponseData {
    /// HTTP status code.
    pub status: u16,
    /// Response headers as `(name, value)` pairs.
    pub headers: Vec<(String, String)>,
    /// Response body text.
    pub body: String,
}

impl HttpResponseData {
    /// Return the first header value matching `name` case-insensitively.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// Return all header values matching `name` case-insensitively.
    #[must_use]
    pub fn headers_named(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
            .collect()
    }

    /// Parse the response body as JSON.
    pub fn json(&self) -> Result<Value, serde_json::Error> {
        serde_json::from_str(&self.body)
    }
}

/// Build a JSON response with baseline security headers.
#[must_use]
pub fn json_response(body: &Value, status: u16) -> HttpResponseData {
    HttpResponseData {
        status,
        headers: vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
            (
                "Referrer-Policy".to_string(),
                "strict-origin-when-cross-origin".to_string(),
            ),
            ("Cache-Control".to_string(), "no-store".to_string()),
        ],
        body: serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string()),
    }
}

/// Build an HTML response with Content Security Policy (CSP) and security headers.
#[must_use]
pub fn html_response(config: &AppConfig, html: String, status: u16) -> HttpResponseData {
    HttpResponseData {
        status,
        headers: vec![
            (
                "Content-Type".to_string(),
                "text/html; charset=utf-8".to_string(),
            ),
            ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
            (
                "Referrer-Policy".to_string(),
                "strict-origin-when-cross-origin".to_string(),
            ),
            ("Content-Security-Policy".to_string(), config.html_csp()),
            ("Cache-Control".to_string(), "no-store".to_string()),
        ],
        body: html,
    }
}

/// Extract a named cookie value from a raw `Cookie` header.
#[must_use]
pub fn extract_cookie(cookie_header: Option<&str>, name: &str) -> Option<String> {
    let header = cookie_header?;
    for part in header.split(';') {
        if let Some((k, v)) = part.trim().split_once('=') {
            if k.trim() == name {
                let value = v.trim();
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }
    None
}

/// Extract a bearer token from an `Authorization` header.
#[must_use]
pub fn extract_bearer(auth_header: Option<&str>) -> Option<String> {
    let trimmed = auth_header?.trim();
    let token = trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))?
        .trim();
    (!token.is_empty()).then(|| token.to_string())
}

/// Extract the access token from `Authorization: Bearer` or the session cookie.
#[must_use]
pub fn extract_access_token(
    auth_header: Option<&str>,
    cookie_header: Option<&str>,
) -> Option<String> {
    extract_bearer(auth_header).or_else(|| extract_cookie(cookie_header, SESSION_COOKIE))
}

/// Handle `GET /health`.
#[must_use]
pub fn handle_health(config: &AppConfig) -> HttpResponseData {
    json_response(
        &json!({
            "status": "ok",
            "app": "tenantapp-two",
            "auth_mode": "embedded",
            "strategies": ["inline", "popup", "iframe"],
            "zero_platform_bindings": false,
            "isolated_app_vault": true,
            "app_vault_binding": APP_VAULT_BINDING,
            "app_vault_name": APP_VAULT_DISPLAY_NAME,
            "zero_shared_bindings_with_auth_core": true,
            "local_authz_persistence": "isolate_memory",
            "tenant_id": config.tenant_id,
            "issuer_url": config.issuer_url,
        }),
        200,
    )
}

/// Handle `GET /` and `GET /login` embedded sign-in or workspace HTML view.
#[must_use]
pub fn handle_embed_home(
    config: &AppConfig,
    store: &LocalAuthzStore,
    claims: Option<&VerifiedClaims>,
) -> HttpResponseData {
    let identity = claims.map(|c| (c.sub.clone(), claim_email(c)));
    let member = identity.as_ref().and_then(|(sub, email)| {
        store.resolve_member(&PrincipalIdentity {
            subject: sub.clone(),
            email: email.clone(),
        })
    });
    let identity_ref = identity
        .as_ref()
        .map(|(sub, email)| (sub.as_str(), email.as_deref()));
    html_response(
        config,
        render_embed_page(config, member.as_ref(), identity_ref),
        200,
    )
}

/// Handle `GET /admin`.
#[must_use]
pub fn handle_admin_page(config: &AppConfig) -> HttpResponseData {
    html_response(config, render_admin_page(config), 200)
}

/// Handle `GET /api/embed/config`.
#[must_use]
pub fn handle_embed_config(config: &AppConfig) -> HttpResponseData {
    json_response(&embed_config_json(config), 200)
}

/// Handle `POST /api/embed/tx` to mint a signed PKCE transaction without leaking `code_verifier`.
pub fn handle_embed_tx(
    config: &AppConfig,
    body_bytes: &[u8],
    ctx: &Ctx,
) -> HttpResponseData {
    if body_bytes.len() > config.max_body_bytes {
        return json_response(
            &json!({
                "error": "payload_too_large",
                "error_description": format!("Request body exceeds {} bytes", config.max_body_bytes),
            }),
            413,
        );
    }
    let req: EmbedTxRequest = if body_bytes.is_empty() {
        EmbedTxRequest::default()
    } else {
        match parse_json(body_bytes) {
            Ok(parsed) => parsed,
            Err(resp) => return resp,
        }
    };
    let (payload, signed_cookie) = match create_embed_tx(config, req.return_to.as_deref(), ctx) {
        Ok(pair) => pair,
        Err(err) => {
            return json_response(
                &json!({ "error": "server_error", "error_description": err }),
                500,
            );
        }
    };
    let secure = config.secure_cookie_attr();
    HttpResponseData {
        status: 200,
        headers: vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            (
                "Set-Cookie".to_string(),
                format!(
                    "{OIDC_TX_COOKIE}={signed_cookie}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}{secure}",
                    config.tx_ttl_secs
                ),
            ),
            ("Cache-Control".to_string(), "no-store".to_string()),
            ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
        ],
        body: serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string()),
    }
}

/// Handle `POST /api/embed/session/verify` by binding verified tokens to the tx cookie.
#[must_use]
pub fn handle_embed_session_verify(
    config: &AppConfig,
    store: &LocalAuthzStore,
    jwks_json: &str,
    cookie_header: Option<&str>,
    body_bytes: &[u8],
    now_secs: i64,
) -> HttpResponseData {
    if body_bytes.len() > config.max_body_bytes {
        return json_response(
            &json!({
                "error": "payload_too_large",
                "error_description": format!("Request body exceeds {} bytes", config.max_body_bytes),
            }),
            413,
        );
    }
    let Some(raw_cookie) = extract_cookie(cookie_header, OIDC_TX_COOKIE) else {
        return json_response(
            &json!({
                "error": "invalid_state",
                "error_description": "Missing OIDC transaction cookie; call POST /api/embed/tx first",
            }),
            400,
        );
    };
    let tx = match verify_tx_cookie(&raw_cookie, &config.state_secret, now_secs) {
        Ok(tx) => tx,
        Err(err) => {
            return json_response(
                &json!({ "error": "invalid_state", "error_description": err }),
                400,
            );
        }
    };
    let req: EmbedVerifyRequest = match parse_json(body_bytes) {
        Ok(parsed) => parsed,
        Err(resp) => return resp,
    };
    let tokens = TokenExchangeResponse {
        access_token: req.access_token,
        id_token: req.id_token,
        token_type: req.token_type,
        expires_in: req.expires_in,
        scope: req.scope,
    };
    finalize_callback(
        config,
        store,
        jwks_json,
        &tokens,
        &tx,
        Some("application/json"),
        now_secs,
    )
}

/// Handle `GET /api/embed/sign-in-methods` fallback when upstream API is unavailable.
#[must_use]
pub fn handle_sign_in_methods_unavailable(
    config: &AppConfig,
    upstream_status: Option<u16>,
) -> HttpResponseData {
    json_response(&sign_in_methods_unavailable_json(config, upstream_status), 501)
}

/// Handle `GET /login/redirect` fallback redirect to Auth Core.
pub fn handle_redirect_login(
    config: &AppConfig,
    req_url: &Url,
    ctx: &Ctx,
) -> Result<HttpResponseData, String> {
    let return_to = req_url
        .query_pairs()
        .find(|(k, _)| k == "return_to")
        .map(|(_, v)| v.into_owned());
    let (tx, signed_cookie) = create_login_transaction(config, return_to.as_deref(), ctx)?;
    let redirect_uri = config.callback_url();
    let authorize_url = build_authorize_url_for(config, &tx, &redirect_uri);
    let secure = config.secure_cookie_attr();
    Ok(HttpResponseData {
        status: 302,
        headers: vec![
            ("Location".to_string(), authorize_url),
            (
                "Set-Cookie".to_string(),
                format!(
                    "{OIDC_TX_COOKIE}={signed_cookie}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}{secure}",
                    config.tx_ttl_secs
                ),
            ),
            ("Cache-Control".to_string(), "no-store".to_string()),
            ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
        ],
        body: String::new(),
    })
}

/// Handle `POST /logout` by clearing the session cookie.
#[must_use]
pub fn handle_logout(config: &AppConfig) -> HttpResponseData {
    let secure = config.secure_cookie_attr();
    HttpResponseData {
        status: 302,
        headers: vec![
            ("Location".to_string(), "/".to_string()),
            (
                "Set-Cookie".to_string(),
                format!("{SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure}"),
            ),
            ("Cache-Control".to_string(), "no-store".to_string()),
            ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
        ],
        body: String::new(),
    }
}

/// Validate `/callback` or `/popup-callback` query parameters and transaction cookie.
pub fn prepare_callback(
    config: &AppConfig,
    req_url: &Url,
    cookie_header: Option<&str>,
    now_secs: i64,
) -> Result<(String, PendingOidcTx), HttpResponseData> {
    let code = req_url
        .query_pairs()
        .find(|(k, _)| k == "code")
        .map(|(_, v)| v.into_owned())
        .filter(|s| !s.is_empty());
    let state = req_url
        .query_pairs()
        .find(|(k, _)| k == "state")
        .map(|(_, v)| v.into_owned())
        .filter(|s| !s.is_empty());
    let (Some(code), Some(state)) = (code, state) else {
        return Err(json_response(
            &json!({ "error": "invalid_request", "error_description": "Missing code or state parameter" }),
            400,
        ));
    };
    let Some(raw_cookie) = extract_cookie(cookie_header, OIDC_TX_COOKIE) else {
        return Err(json_response(
            &json!({ "error": "invalid_state", "error_description": "Missing OIDC transaction cookie" }),
            400,
        ));
    };
    let tx = verify_tx_cookie(&raw_cookie, &config.state_secret, now_secs).map_err(|err| {
        json_response(
            &json!({ "error": "invalid_state", "error_description": err }),
            400,
        )
    })?;
    verify_callback_state(&tx, &state).map_err(|err| {
        json_response(
            &json!({ "error": "invalid_state", "error_description": err }),
            400,
        )
    })?;
    Ok((code, tx))
}

/// Verify issuer tokens and build either the JSON or redirect callback response.
#[must_use]
pub fn finalize_callback(
    config: &AppConfig,
    store: &LocalAuthzStore,
    jwks_json: &str,
    tokens: &TokenExchangeResponse,
    tx: &PendingOidcTx,
    accept_header: Option<&str>,
    now_secs: i64,
) -> HttpResponseData {
    let access_claims = match verify_token_pair(config, jwks_json, tokens, tx, now_secs) {
        Ok(claims) => claims,
        Err(resp) => return resp,
    };

    let email = claim_email(&access_claims);
    let issuer_roles = claim_issuer_roles(&access_claims);
    let local_member = store.resolve_member(&PrincipalIdentity {
        subject: access_claims.sub.clone(),
        email: email.clone(),
    });
    let local_roles = local_member
        .as_ref()
        .map(|m| m.roles.clone())
        .unwrap_or_default();
    let local_permissions = local_member
        .as_ref()
        .map(|m| m.permissions.clone())
        .unwrap_or_default();

    let (clear_tx, set_session) = session_cookies(config, tokens);

    if prefers_html(accept_header) {
        return HttpResponseData {
            status: 302,
            headers: vec![
                ("Location".to_string(), tx.return_to.clone()),
                ("Set-Cookie".to_string(), clear_tx),
                ("Set-Cookie".to_string(), set_session),
                ("Cache-Control".to_string(), "no-store".to_string()),
                ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
            ],
            body: String::new(),
        };
    }

    let body = json!({
        "authenticated": true,
        "tenant_id": config.tenant_id,
        "tenant_name": config.tenant_name,
        "sub": access_claims.sub,
        "email": email,
        "issuer_roles": issuer_roles,
        "local_roles": local_roles,
        "local_permissions": local_permissions,
        "token_type": tokens.token_type,
        "scope": tokens.scope,
        "access_token": tokens.access_token,
        "id_token": tokens.id_token,
    });
    HttpResponseData {
        status: 200,
        headers: vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Set-Cookie".to_string(), clear_tx),
            ("Set-Cookie".to_string(), set_session),
            ("Cache-Control".to_string(), "no-store".to_string()),
            ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
        ],
        body: body.to_string(),
    }
}

/// Verify issuer tokens and build the popup `postMessage` completion page.
#[must_use]
pub fn finalize_popup_callback(
    config: &AppConfig,
    jwks_json: &str,
    tokens: &TokenExchangeResponse,
    tx: &PendingOidcTx,
    now_secs: i64,
) -> HttpResponseData {
    match verify_token_pair(config, jwks_json, tokens, tx, now_secs) {
        Ok(_) => {
            let (clear_tx, set_session) = session_cookies(config, tokens);
            HttpResponseData {
                status: 200,
                headers: vec![
                    (
                        "Content-Type".to_string(),
                        "text/html; charset=utf-8".to_string(),
                    ),
                    ("Set-Cookie".to_string(), clear_tx),
                    ("Set-Cookie".to_string(), set_session),
                    ("Content-Security-Policy".to_string(), config.html_csp()),
                    ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
                    ("Cache-Control".to_string(), "no-store".to_string()),
                ],
                body: render_popup_complete_page(config, &tx.state, true, None),
            }
        }
        Err(resp) => {
            let msg = resp
                .json()
                .ok()
                .and_then(|v| v.get("error_description").and_then(Value::as_str).map(ToOwned::to_owned))
                .unwrap_or_else(|| "Embedded verification failed".to_string());
            html_response(
                config,
                render_popup_complete_page(config, &tx.state, false, Some(&msg)),
                resp.status,
            )
        }
    }
}

/// Authenticate a bearer or cookie token for API routes.
pub fn authenticate_api_token(
    config: &AppConfig,
    jwks_json: &str,
    token: Option<&str>,
    now_secs: i64,
) -> Result<VerifiedClaims, HttpResponseData> {
    let Some(token) = token.filter(|s| !s.is_empty()) else {
        return Err(json_response(
            &json!({ "error": "unauthorized", "error_description": "Missing bearer token or session cookie" }),
            401,
        ));
    };
    let claims = verify_jwt_with_jwks_json(config, jwks_json, token, now_secs).map_err(
        |(status, msg)| json_response(&json!({ "error": "invalid_token", "error_description": msg }), status),
    )?;
    verify_access_token_use(&claims).map_err(|(status, msg)| {
        json_response(&json!({ "error": "invalid_token", "error_description": msg }), status)
    })?;
    verify_tenant_claim(&claims, &config.tenant_id).map_err(|(status, msg)| {
        json_response(&json!({ "error": "access_denied", "error_description": msg }), status)
    })?;
    Ok(claims)
}

/// Require a valid local authorization grant holding `permission`.
pub fn require_local_permission(
    store: &LocalAuthzStore,
    claims: &VerifiedClaims,
    permission: &str,
) -> Result<AuthorizedMember, HttpResponseData> {
    let principal = PrincipalIdentity {
        subject: claims.sub.clone(),
        email: claim_email(claims),
    };
    let Some(member) = store.resolve_member(&principal) else {
        return Err(json_response(
            &json!({
                "error": "access_denied",
                "error_description": "Authenticated user has no active local role in this tenant app",
            }),
            403,
        ));
    };
    if !member.has_permission(permission) {
        return Err(json_response(
            &json!({
                "error": "access_denied",
                "error_description": format!("Missing required local permission '{permission}'"),
            }),
            403,
        ));
    }
    Ok(member)
}

/// Handle authenticated API routes using verified JWT claims and local RBAC state.
pub fn dispatch_api_route(
    config: &AppConfig,
    store: &mut LocalAuthzStore,
    method: &str,
    path: &str,
    body_bytes: &[u8],
    claims: &VerifiedClaims,
) -> HttpResponseData {
    if body_bytes.len() > config.max_body_bytes {
        return json_response(
            &json!({
                "error": "payload_too_large",
                "error_description": format!("Request body exceeds {} bytes", config.max_body_bytes),
            }),
            413,
        );
    }

    if method == "GET" && path == "/api/me" {
        let email = claim_email(claims);
        let issuer_roles = claim_issuer_roles(claims);
        let local_member = store.resolve_member(&PrincipalIdentity {
            subject: claims.sub.clone(),
            email: email.clone(),
        });
        return json_response(
            &json!({
                "tenant_id": config.tenant_id,
                "tenant_name": config.tenant_name,
                "subject": claims.sub,
                "email": email,
                "issuer_roles": issuer_roles,
                "local_member": local_member,
            }),
            200,
        );
    }

    if method == "GET" && path == "/api/tenant/data" {
        let member = match require_local_permission(store, claims, "workspace:read") {
            Ok(m) => m,
            Err(resp) => return resp,
        };
        let resources = store.list_resources_for(&member);
        return json_response(
            &json!({
                "tenant_id": config.tenant_id,
                "tenant_name": config.tenant_name,
                "subject": claims.sub,
                "email": claim_email(claims),
                "local_roles": member.roles,
                "local_permissions": member.permissions,
                "resources": resources,
                "workspace_records": ["embed-metrics-2026", "funnel-snapshot-q1"],
            }),
            200,
        );
    }

    if path == "/api/local-admin/roles" {
        return match method {
            "GET" => match require_local_permission(store, claims, "roles:read") {
                Ok(_) => json_response(
                    &json!({
                        "tenant_id": config.tenant_id,
                        "roles": store.list_roles(),
                        "available_permissions": ALL_PERMISSIONS,
                    }),
                    200,
                ),
                Err(resp) => resp,
            },
            "POST" => match require_local_permission(store, claims, "roles:write") {
                Ok(_) => match parse_json::<UpsertRoleRequest>(body_bytes) {
                    Ok(req) => match store.upsert_role(req) {
                        Ok(role) => json_response(&json!({ "role": role }), 200),
                        Err(err) => authz_error_response(err),
                    },
                    Err(resp) => resp,
                },
                Err(resp) => resp,
            },
            _ => method_not_allowed(),
        };
    }

    if let Some(role_id) = path.strip_prefix("/api/local-admin/roles/") {
        return match method {
            "DELETE" => match require_local_permission(store, claims, "roles:write") {
                Ok(_) => match store.delete_role(role_id) {
                    Ok(role) => json_response(&json!({ "deleted": role }), 200),
                    Err(err) => authz_error_response(err),
                },
                Err(resp) => resp,
            },
            _ => method_not_allowed(),
        };
    }

    if path == "/api/local-admin/members" {
        return match method {
            "GET" => match require_local_permission(store, claims, "members:read") {
                Ok(_) => json_response(
                    &json!({ "tenant_id": config.tenant_id, "members": store.list_members() }),
                    200,
                ),
                Err(resp) => resp,
            },
            "POST" => match require_local_permission(store, claims, "members:write") {
                Ok(_) => match parse_json::<UpsertMemberRequest>(body_bytes) {
                    Ok(req) => match store.upsert_member(req) {
                        Ok(member) => json_response(&json!({ "member": member }), 200),
                        Err(err) => authz_error_response(err),
                    },
                    Err(resp) => resp,
                },
                Err(resp) => resp,
            },
            _ => method_not_allowed(),
        };
    }

    if let Some(member_id) = path.strip_prefix("/api/local-admin/members/") {
        return match method {
            "DELETE" => match require_local_permission(store, claims, "members:write") {
                Ok(_) => match store.delete_member(member_id) {
                    Ok(member) => json_response(&json!({ "deleted": member }), 200),
                    Err(err) => authz_error_response(err),
                },
                Err(resp) => resp,
            },
            _ => method_not_allowed(),
        };
    }

    if path == "/api/local-admin/resources" {
        return match method {
            "GET" => match require_local_permission(store, claims, "resources:read") {
                Ok(member) => json_response(
                    &json!({
                        "tenant_id": config.tenant_id,
                        "resources": store.list_resources_for(&member),
                    }),
                    200,
                ),
                Err(resp) => resp,
            },
            "POST" => match require_local_permission(store, claims, "resources:write") {
                Ok(_) => match parse_json::<UpsertResourceRequest>(body_bytes) {
                    Ok(req) => match store.upsert_resource(req) {
                        Ok(resource) => json_response(&json!({ "resource": resource }), 200),
                        Err(err) => authz_error_response(err),
                    },
                    Err(resp) => resp,
                },
                Err(resp) => resp,
            },
            _ => method_not_allowed(),
        };
    }

    if let Some(resource_id) = path.strip_prefix("/api/local-admin/resources/") {
        return match method {
            "DELETE" => match require_local_permission(store, claims, "resources:write") {
                Ok(_) => match store.delete_resource(resource_id) {
                    Ok(resource) => json_response(&json!({ "deleted": resource }), 200),
                    Err(err) => authz_error_response(err),
                },
                Err(resp) => resp,
            },
            _ => method_not_allowed(),
        };
    }

    json_response(
        &json!({
            "error": "not_found",
            "error_description": format!("Unknown tenant app route: {path}"),
        }),
        404,
    )
}

/// Return true when `path` targets the isolated app vault API.
#[must_use]
pub fn is_vault_route(path: &str) -> bool {
    path == "/api/local-admin/vault" || path.starts_with("/api/local-admin/vault/")
}

/// Gate isolated app vault routes strictly to active local `app_admin` members.
pub fn authorize_vault_request(
    store: &LocalAuthzStore,
    claims: &VerifiedClaims,
    method: &str,
) -> Result<AuthorizedMember, HttpResponseData> {
    let required_permission = if method == "GET" {
        "vault:read"
    } else {
        "vault:write"
    };
    let member = require_local_permission(store, claims, required_permission)?;
    if !member.roles.iter().any(|role| role == APP_ADMIN_ROLE_ID) {
        return Err(json_response(
            &json!({
                "error": "access_denied",
                "error_description": "Local app_admin role is required for isolated app vault access",
            }),
            403,
        ));
    }
    Ok(member)
}

/// HTTP request details passed to [`dispatch_vault_route`].
#[derive(Debug, Clone, Copy)]
pub struct VaultRequest<'a> {
    /// HTTP method (`GET`, `POST`, or `DELETE`).
    pub method: &'a str,
    /// Request path (for example, `/api/local-admin/vault`).
    pub path: &'a str,
    /// Raw request body bytes.
    pub body_bytes: &'a [u8],
}

/// Handle write-only isolated app vault routes using an in-memory encrypted store.
pub fn dispatch_vault_route(
    config: &AppConfig,
    store: &LocalAuthzStore,
    vault: &mut LocalVaultStore,
    req: VaultRequest<'_>,
    claims: &VerifiedClaims,
    ctx: &Ctx,
) -> Option<HttpResponseData> {
    let method = req.method;
    let path = req.path;
    let body_bytes = req.body_bytes;
    if !is_vault_route(path) {
        return None;
    }
    if body_bytes.len() > config.max_body_bytes {
        return Some(json_response(
            &json!({
                "error": "payload_too_large",
                "error_description": format!("Request body exceeds {} bytes", config.max_body_bytes),
            }),
            413,
        ));
    }
    if let Err(resp) = authorize_vault_request(store, claims, method) {
        return Some(resp);
    }

    if path == "/api/local-admin/vault" {
        return Some(match method {
            "GET" => json_response(
                &json!({
                    "tenant_id": config.tenant_id,
                    "vault_name": APP_VAULT_DISPLAY_NAME,
                    "write_only": true,
                    "secrets": vault.list_metadata(),
                }),
                200,
            ),
            "POST" => match parse_json::<UpsertVaultSecretRequest>(body_bytes) {
                Ok(req) => match vault.upsert_secret(req, ctx) {
                    Ok(secret) => json_response(
                        &json!({
                            "vault_name": APP_VAULT_DISPLAY_NAME,
                            "write_only": true,
                            "secret": secret,
                        }),
                        200,
                    ),
                    Err(err) => vault_error_response(err),
                },
                Err(resp) => resp,
            },
            _ => method_not_allowed(),
        });
    }

    let key = path.strip_prefix("/api/local-admin/vault/")?;
    Some(match method {
        "DELETE" => match vault.delete_secret(key) {
            Ok(deleted) => json_response(
                &json!({
                    "vault_name": APP_VAULT_DISPLAY_NAME,
                    "deleted": deleted,
                }),
                200,
            ),
            Err(err) => vault_error_response(err),
        },
        _ => method_not_allowed(),
    })
}

/// Dispatch routes that do not require upstream network access.
pub fn dispatch_public_route(
    config: &AppConfig,
    method: &str,
    path: &str,
    req_url: &Url,
    body_bytes: &[u8],
    ctx: &Ctx,
) -> Option<HttpResponseData> {
    if method == "GET" && path == "/health" {
        return Some(handle_health(config));
    }
    if method == "GET" && path == "/admin" {
        return Some(handle_admin_page(config));
    }
    if method == "GET" && path == "/api/embed/config" {
        return Some(handle_embed_config(config));
    }
    if method == "POST" && path == "/api/embed/tx" {
        return Some(handle_embed_tx(config, body_bytes, ctx));
    }
    if method == "GET" && path == "/login/redirect" {
        let resp = match handle_redirect_login(config, req_url, ctx) {
            Ok(data) => data,
            Err(err) => {
                json_response(&json!({ "error": "server_error", "error_description": err }), 500)
            }
        };
        return Some(resp);
    }
    if method == "POST" && path == "/logout" {
        return Some(handle_logout(config));
    }
    None
}

/// Helper to read the current Unix timestamp in seconds from `ctx`.
#[must_use]
pub fn current_time_secs(ctx: &Ctx) -> i64 {
    now_seconds(ctx)
}

fn verify_token_pair(
    config: &AppConfig,
    jwks_json: &str,
    tokens: &TokenExchangeResponse,
    tx: &PendingOidcTx,
    now_secs: i64,
) -> Result<VerifiedClaims, HttpResponseData> {
    let id_claims = verify_jwt_with_jwks_json(config, jwks_json, &tokens.id_token, now_secs)
        .map_err(|(status, msg)| {
            json_response(
                &json!({ "error": "id_token_invalid", "error_description": msg }),
                status,
            )
        })?;
    if !id_claims.verify_nonce(&tx.nonce) {
        return Err(json_response(
            &json!({ "error": "invalid_nonce", "error_description": "OIDC nonce mismatch" }),
            401,
        ));
    }
    if let Err((status, msg)) = verify_tenant_claim(&id_claims, &config.tenant_id) {
        return Err(json_response(
            &json!({ "error": "tenant_mismatch", "error_description": msg }),
            status,
        ));
    }

    let access_claims =
        verify_jwt_with_jwks_json(config, jwks_json, &tokens.access_token, now_secs).map_err(
            |(status, msg)| {
                json_response(
                    &json!({ "error": "access_token_invalid", "error_description": msg }),
                    status,
                )
            },
        )?;
    if let Err((status, msg)) = verify_access_token_use(&access_claims) {
        return Err(json_response(
            &json!({ "error": "access_token_invalid", "error_description": msg }),
            status,
        ));
    }
    if let Err((status, msg)) = verify_tenant_claim(&access_claims, &config.tenant_id) {
        return Err(json_response(
            &json!({ "error": "tenant_mismatch", "error_description": msg }),
            status,
        ));
    }
    Ok(access_claims)
}

fn session_cookies(config: &AppConfig, tokens: &TokenExchangeResponse) -> (String, String) {
    let secure = config.secure_cookie_attr();
    let max_age = tokens.expires_in.max(config.min_session_max_age_secs);
    let clear_tx = format!("{OIDC_TX_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure}");
    let set_session = format!(
        "{SESSION_COOKIE}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}",
        tokens.access_token
    );
    (clear_tx, set_session)
}

fn prefers_html(accept_header: Option<&str>) -> bool {
    accept_header.is_some_and(|value| value.contains("text/html"))
}

fn parse_json<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, HttpResponseData> {
    serde_json::from_slice(bytes).map_err(|err| {
        json_response(
            &json!({ "error": "invalid_request", "error_description": format!("Invalid JSON body: {err}") }),
            400,
        )
    })
}

fn authz_error_response(err: LocalAuthzError) -> HttpResponseData {
    let (status, code) = err.status_and_code();
    json_response(
        &json!({ "error": code, "error_description": err.message() }),
        status,
    )
}

fn vault_error_response(err: LocalVaultError) -> HttpResponseData {
    let (status, code) = err.status_and_code();
    json_response(
        &json!({ "error": code, "error_description": err.message() }),
        status,
    )
}

fn method_not_allowed() -> HttpResponseData {
    json_response(
        &json!({ "error": "method_not_allowed", "error_description": "HTTP method not allowed" }),
        405,
    )
}
