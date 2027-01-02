//! The `IdP` route table: each (method, path) pair maps to one [`Route`].
//!
//! The table is a `static`, so it is built once. A path matches only as a
//! whole: there is no `ends_with` or `contains` guessing and no order to
//! get wrong. A pattern is a list of segments; `{id}` matches exactly one
//! segment. The OIDC routes (`/authorize`, `/token`, ...) live under a
//! configurable prefix (`IdpServer::register_routes(app, prefix)`), so their
//! patterns start with `*`, which matches any prefix (zero or more whole
//! segments). The `/auth/v1/...` routes are fixed and match only from the
//! root.

use foundation_http::SimpleMethod;

use super::policy::RouteAccessPolicy;

/// The handler a request goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Route {
    Discovery,
    Jwks,
    /// `GET */authorize`: the social login start when the query has
    /// `provider`, else the OIDC authorization endpoint.
    Authorize,
    Callback,
    Token,
    Userinfo,
    Introspect,
    DeviceAuthorize,
    Login,
    Mfa,
    TotpEnrollStart,
    TotpEnrollConfirm,
    Logout,
    Register,
    DevRegister,
    RequestPasswordReset,
    SetPassword,
    PowChallenge,
    PowSolve,
    TemplateConfig,
    PasswordPolicy,
    GetUser,
    UpdateUser,
    ChangePassword,
    ListSessions,
    RevokeUser,
    WebauthnRegisterStart,
    WebauthnRegisterFinish,
    WebauthnAuthStart,
    WebauthnAuthFinish,
    DeletePasskey,
    RenamePasskey,
    PasskeyLoginStart,
    PasskeyLoginFinish,
    TosLatest,
    TosAccept,
    MagicLinkRequest,
    MagicLinkVerify,
    EmailOtpRequest,
    EmailOtpVerify,
    SocialProviders,
    SocialAuthorize,
    SocialCallback,
    AdminListProviders,
    AdminCreateProvider,
    AdminGetProvider,
    AdminUpdateProvider,
    AdminDeleteProvider,
    AdminSetProviderSecret,
    PlatformOwnershipStatus,
    PlatformOwnershipStart,
    PlatformOwnershipClaim,
    TenantsList,
    TenantsCreate,
    TenantRename,
    TenantDelete,
    TenantSuspend,
    TenantReactivate,
    TenantOwner,
    TenantRoles,
    TenantInvitationsCreate,
    TenantInvitationsAccept,
    TenantInvitationsActivate,
    TenantMembersList,
    TenantAuthorize,
    TenantAppsList,
    TenantAppsCreate,
    TenantAppsRead,
    TenantAppsUpdate,
    TenantAppsDelete,
    TenantLocalRulesGet,
    TenantLocalRulesSet,
    AdminDelegatedAdminsList,
    AdminDelegatedAdminsGrant,
    AdminDelegatedAdminsGet,
    AdminDelegatedAdminsUpdate,
    AdminDelegatedAdminsRevoke,
    AdminSignInMethodsGet,
    AdminSignInMethodsPut,
    AdminListVaults,
    AdminVaultList,
    AdminVaultWrite,
    AdminVaultDeleteQuery,
    AdminVaultGetKey,
    AdminVaultPutKey,
    AdminVaultDeleteKey,
    AdminPutProviderConfig,
    AdminDeleteProviderConfig,
    TenantSignInMethodsGet,
    TenantSignInMethodsPut,
    TenantVaultList,
    TenantVaultWrite,
    TenantVaultDeleteQuery,
    TenantVaultGetKey,
    TenantVaultPutKey,
    TenantVaultDeleteKey,
    TenantPutProviderConfig,
    TenantDeleteProviderConfig,
    SignInMethodsDiscover,
}

impl Route {
    /// Return the default-deny access policy for this route.
    ///
    /// This match is exhaustive so every new route must declare its policy.
    #[allow(clippy::too_many_lines)]
    #[must_use]
    pub const fn policy(self) -> RouteAccessPolicy {
        match self {
            Self::Discovery
            | Self::Jwks
            | Self::Authorize
            | Self::Callback
            | Self::Login
            | Self::Mfa
            | Self::Register
            | Self::DevRegister
            | Self::RequestPasswordReset
            | Self::SetPassword
            | Self::PowChallenge
            | Self::PowSolve
            | Self::TemplateConfig
            | Self::PasswordPolicy
            | Self::WebauthnAuthStart
            | Self::WebauthnAuthFinish
            | Self::PasskeyLoginStart
            | Self::PasskeyLoginFinish
            | Self::TosLatest
            | Self::MagicLinkRequest
            | Self::MagicLinkVerify
            | Self::EmailOtpRequest
            | Self::EmailOtpVerify
            | Self::SocialProviders
            | Self::SocialAuthorize
            | Self::SocialCallback
            | Self::PlatformOwnershipStatus
            | Self::PlatformOwnershipStart
            | Self::PlatformOwnershipClaim
            | Self::TenantInvitationsAccept
            | Self::TenantInvitationsActivate
            | Self::SignInMethodsDiscover => RouteAccessPolicy::Public,
            Self::Token | Self::Introspect | Self::DeviceAuthorize => RouteAccessPolicy::ClientAuth,
            Self::Userinfo => RouteAccessPolicy::Authenticated {
                allow_bearer: true,
                required_scope: Some("openid"),
                require_self_or_admin: false,
            },
            Self::GetUser => RouteAccessPolicy::Authenticated {
                allow_bearer: true,
                required_scope: Some("profile"),
                require_self_or_admin: true,
            },
            Self::ListSessions => RouteAccessPolicy::Authenticated {
                allow_bearer: true,
                required_scope: None,
                require_self_or_admin: true,
            },
            Self::TosAccept | Self::TenantAuthorize => RouteAccessPolicy::Authenticated {
                allow_bearer: true,
                required_scope: None,
                require_self_or_admin: false,
            },
            Self::UpdateUser | Self::ChangePassword | Self::RevokeUser => {
                RouteAccessPolicy::Authenticated {
                    allow_bearer: false,
                    required_scope: None,
                    require_self_or_admin: true,
                }
            }
            Self::TotpEnrollStart
            | Self::TotpEnrollConfirm
            | Self::Logout
            | Self::WebauthnRegisterStart
            | Self::WebauthnRegisterFinish
            | Self::DeletePasskey
            | Self::RenamePasskey
            | Self::TenantInvitationsCreate
            | Self::TenantMembersList
            | Self::TenantAppsList
            | Self::TenantAppsCreate
            | Self::TenantAppsRead
            | Self::TenantAppsUpdate
            | Self::TenantAppsDelete
            | Self::TenantLocalRulesGet
            | Self::TenantLocalRulesSet
            | Self::TenantSignInMethodsGet
            | Self::TenantSignInMethodsPut
            | Self::TenantVaultList
            | Self::TenantVaultWrite
            | Self::TenantVaultDeleteQuery
            | Self::TenantVaultGetKey
            | Self::TenantVaultPutKey
            | Self::TenantVaultDeleteKey
            | Self::TenantPutProviderConfig
            | Self::TenantDeleteProviderConfig => RouteAccessPolicy::Authenticated {
                allow_bearer: false,
                required_scope: None,
                require_self_or_admin: false,
            },
            Self::AdminListProviders
            | Self::AdminCreateProvider
            | Self::AdminGetProvider
            | Self::AdminUpdateProvider
            | Self::AdminDeleteProvider
            | Self::AdminSetProviderSecret
            | Self::TenantsList
            | Self::TenantsCreate
            | Self::TenantRename
            | Self::TenantDelete
            | Self::TenantSuspend
            | Self::TenantReactivate
            | Self::TenantOwner
            | Self::TenantRoles
            | Self::AdminDelegatedAdminsList
            | Self::AdminDelegatedAdminsGrant
            | Self::AdminDelegatedAdminsGet
            | Self::AdminDelegatedAdminsUpdate
            | Self::AdminDelegatedAdminsRevoke
            | Self::AdminSignInMethodsGet
            | Self::AdminSignInMethodsPut
            | Self::AdminListVaults
            | Self::AdminVaultList
            | Self::AdminVaultWrite
            | Self::AdminVaultDeleteQuery
            | Self::AdminVaultGetKey
            | Self::AdminVaultPutKey
            | Self::AdminVaultDeleteKey
            | Self::AdminPutProviderConfig
            | Self::AdminDeleteProviderConfig => RouteAccessPolicy::Admin {
                allow_bearer: false,
            },
        }
    }

    /// Return `(action, resource_type)` for routes guarded by the audit door.
    #[must_use]
    pub const fn audit_metadata(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::UpdateUser => Some(("user.update", "user")),
            Self::ChangePassword => Some(("user.change_password", "user")),
            Self::RevokeUser => Some(("user.revoke", "user")),
            Self::DeletePasskey => Some(("passkey.delete", "passkey")),
            Self::RenamePasskey => Some(("passkey.rename", "passkey")),
            Self::TotpEnrollStart => Some(("mfa.totp_enroll_start", "mfa")),
            Self::TotpEnrollConfirm => Some(("mfa.totp_enroll_confirm", "mfa")),
            Self::WebauthnRegisterFinish => Some(("passkey.register_finish", "passkey")),
            Self::TosAccept => Some(("tos.accept", "tos")),
            Self::Logout => Some(("session.logout", "session")),
            Self::SetPassword => Some(("user.reset_password", "user")),
            Self::MagicLinkRequest => Some(("magic_link.request", "magic_link")),
            Self::MagicLinkVerify => Some(("magic_link.verify", "magic_link")),
            Self::EmailOtpRequest => Some(("email_otp.request", "email_otp")),
            Self::EmailOtpVerify => Some(("email_otp.verify", "email_otp")),
            Self::AdminCreateProvider => Some(("provider.create", "provider")),
            Self::AdminUpdateProvider => Some(("provider.update", "provider")),
            Self::AdminDeleteProvider => Some(("provider.delete", "provider")),
            Self::AdminSetProviderSecret => Some(("provider.set_secret", "provider")),
            Self::PlatformOwnershipStart => Some(("platform.ownership_start", "platform")),
            Self::PlatformOwnershipClaim => Some(("platform.ownership_claim", "platform")),
            Self::TenantsCreate => Some(("tenant.create", "tenant")),
            Self::TenantRename => Some(("tenant.rename", "tenant")),
            Self::TenantDelete => Some(("tenant.delete", "tenant")),
            Self::TenantSuspend => Some(("tenant.suspend", "tenant")),
            Self::TenantReactivate => Some(("tenant.reactivate", "tenant")),
            Self::TenantOwner => Some(("tenant.owner", "tenant")),
            Self::TenantRoles => Some(("tenant.roles", "tenant")),
            Self::TenantInvitationsCreate => Some(("tenant.invitation_create", "tenant")),
            Self::TenantInvitationsAccept => Some(("tenant.invitation_accept", "tenant")),
            Self::TenantInvitationsActivate => Some(("tenant.invitation_activate", "tenant")),
            Self::TenantAppsCreate => Some(("tenant.app_create", "tenant")),
            Self::TenantAppsUpdate => Some(("tenant.app_update", "tenant")),
            Self::TenantAppsDelete => Some(("tenant.app_delete", "tenant")),
            Self::TenantLocalRulesSet => Some(("tenant.local_rules_set", "tenant")),
            Self::AdminDelegatedAdminsGrant => Some(("delegated_admin.grant", "delegated_admin")),
            Self::AdminDelegatedAdminsUpdate => {
                Some(("delegated_admin.update_scope", "delegated_admin"))
            }
            Self::AdminDelegatedAdminsRevoke => Some(("delegated_admin.revoke", "delegated_admin")),
            Self::AdminSignInMethodsPut => Some(("security.sign_in_methods_update", "instance")),
            Self::TenantSignInMethodsPut => Some(("tenant.sign_in_methods_update", "tenant")),
            Self::AdminVaultWrite | Self::AdminVaultPutKey => {
                Some(("vault.secret_write", "platform_vault"))
            }
            Self::AdminVaultDeleteQuery | Self::AdminVaultDeleteKey => {
                Some(("vault.secret_delete", "platform_vault"))
            }
            Self::AdminPutProviderConfig => Some(("security.provider_upsert", "platform")),
            Self::AdminDeleteProviderConfig => Some(("security.provider_delete", "platform")),
            Self::TenantVaultWrite | Self::TenantVaultPutKey => {
                Some(("tenant.vault_secret_write", "tenant_vault"))
            }
            Self::TenantVaultDeleteQuery | Self::TenantVaultDeleteKey => {
                Some(("tenant.vault_secret_delete", "tenant_vault"))
            }
            Self::TenantPutProviderConfig => Some(("tenant.provider_upsert", "tenant")),
            Self::TenantDeleteProviderConfig => Some(("tenant.provider_delete", "tenant")),
            _ => None,
        }
    }
}

/// The methods the table knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Get,
    Post,
    Put,
    Delete,
}

impl Verb {
    fn of(method: &SimpleMethod) -> Option<Self> {
        match method {
            SimpleMethod::GET => Some(Self::Get),
            SimpleMethod::POST => Some(Self::Post),
            SimpleMethod::PUT => Some(Self::Put),
            SimpleMethod::DELETE => Some(Self::Delete),
            _ => None,
        }
    }
}

/// One row of the table.
pub struct RouteDef {
    pub verb: Verb,
    pub pattern: &'static str,
    pub route: Route,
}

const fn def(verb: Verb, pattern: &'static str, route: Route) -> RouteDef {
    RouteDef {
        verb,
        pattern,
        route,
    }
}

use Verb::{Delete, Get, Post, Put};

/// Every route the `IdP` serves. Keep it in step with
/// `IdpServer::register_routes`.
pub static ROUTES: &[RouteDef] = &[
    // Exact public social login routes MUST precede the wildcard `*/authorize`
    // and `*/callback` OIDC routes so `/auth/v1/social/{id}/authorize` and
    // `/auth/v1/social/{id}/callback` never match the wildcard entries.
    def(Get, "/auth/v1/social/providers", Route::SocialProviders),
    def(
        Get,
        "/auth/v1/social/{id}/authorize",
        Route::SocialAuthorize,
    ),
    def(Get, "/auth/v1/social/{id}/callback", Route::SocialCallback),
    // OIDC (under the configurable prefix)
    def(Get, "*/.well-known/openid-configuration", Route::Discovery),
    def(Get, "*/.well-known/jwks.json", Route::Jwks),
    def(Get, "*/authorize", Route::Authorize),
    def(Post, "*/token", Route::Token),
    def(Get, "*/userinfo", Route::Userinfo),
    def(Post, "*/introspect", Route::Introspect),
    def(Post, "*/device/authorize", Route::DeviceAuthorize),
    def(Get, "*/callback", Route::Callback),
    // Login, MFA, logout
    def(Post, "/auth/v1/oidc/authorize", Route::Login),
    def(Post, "/auth/v1/mfa", Route::Mfa),
    def(
        Post,
        "/auth/v1/mfa/totp/enroll/start",
        Route::TotpEnrollStart,
    ),
    def(
        Post,
        "/auth/v1/mfa/totp/enroll/confirm",
        Route::TotpEnrollConfirm,
    ),
    def(Post, "/auth/v1/oidc/logout", Route::Logout),
    // Registration and password reset
    def(Post, "/auth/v1/users/register", Route::Register),
    def(Post, "/auth/v1/dev/register", Route::DevRegister),
    def(
        Post,
        "/auth/v1/users/request_reset",
        Route::RequestPasswordReset,
    ),
    def(Put, "/auth/v1/users/{id}/reset", Route::SetPassword),
    // Proof of work
    def(Get, "/auth/v1/pow", Route::PowChallenge),
    def(Post, "/auth/v1/pow", Route::PowSolve),
    // Templates and config
    def(Get, "/auth/v1/templates/config", Route::TemplateConfig),
    def(
        Get,
        "/auth/v1/templates/password_policy",
        Route::PasswordPolicy,
    ),
    // Account management
    def(Get, "/auth/v1/users/{id}", Route::GetUser),
    def(Put, "/auth/v1/users/{id}", Route::UpdateUser),
    def(
        Post,
        "/auth/v1/users/{id}/change_password",
        Route::ChangePassword,
    ),
    def(Get, "/auth/v1/users/{id}/sessions", Route::ListSessions),
    def(Post, "/auth/v1/users/{id}/revoke", Route::RevokeUser),
    // WebAuthn and passkeys
    def(
        Post,
        "/auth/v1/webauthn/register/start",
        Route::WebauthnRegisterStart,
    ),
    def(
        Post,
        "/auth/v1/webauthn/register/finish",
        Route::WebauthnRegisterFinish,
    ),
    def(
        Post,
        "/auth/v1/webauthn/login/start",
        Route::WebauthnAuthStart,
    ),
    def(
        Post,
        "/auth/v1/webauthn/login/finish",
        Route::WebauthnAuthFinish,
    ),
    def(Delete, "/auth/v1/webauthn/{id}", Route::DeletePasskey),
    def(Put, "/auth/v1/webauthn/{id}", Route::RenamePasskey),
    def(
        Post,
        "/auth/v1/passkey/login/start",
        Route::PasskeyLoginStart,
    ),
    def(
        Post,
        "/auth/v1/passkey/login/finish",
        Route::PasskeyLoginFinish,
    ),
    // Terms of Service
    def(Get, "/auth/v1/tos/latest", Route::TosLatest),
    def(Post, "/auth/v1/tos/accept", Route::TosAccept),
    // Passwordless email login (magic links and email OTPs)
    def(Post, "/auth/v1/magic-link/request", Route::MagicLinkRequest),
    def(Get, "/auth/v1/magic-link/verify", Route::MagicLinkVerify),
    def(Post, "/auth/v1/magic-link/verify", Route::MagicLinkVerify),
    def(Post, "/auth/v1/email-otp/request", Route::EmailOtpRequest),
    def(Post, "/auth/v1/email-otp/verify", Route::EmailOtpVerify),
    // Upstream provider administration
    def(Get, "/auth/v1/admin/providers", Route::AdminListProviders),
    def(Post, "/auth/v1/admin/providers", Route::AdminCreateProvider),
    def(
        Get,
        "/auth/v1/admin/providers/{id}",
        Route::AdminGetProvider,
    ),
    def(
        Put,
        "/auth/v1/admin/providers/{id}",
        Route::AdminUpdateProvider,
    ),
    def(
        Delete,
        "/auth/v1/admin/providers/{id}",
        Route::AdminDeleteProvider,
    ),
    def(
        Put,
        "/auth/v1/admin/providers/{id}/secret",
        Route::AdminSetProviderSecret,
    ),
    // Platform ownership first-time setup
    def(
        Get,
        "/auth/v1/platform/ownership",
        Route::PlatformOwnershipStatus,
    ),
    def(
        Post,
        "/auth/v1/platform/ownership/start",
        Route::PlatformOwnershipStart,
    ),
    def(
        Post,
        "/auth/v1/platform/ownership/claim",
        Route::PlatformOwnershipClaim,
    ),
    // Multi-tenant management, invitations, members, and authorization
    def(Get, "/auth/v1/tenants", Route::TenantsList),
    def(Post, "/auth/v1/tenants", Route::TenantsCreate),
    def(Put, "/auth/v1/tenants/{id}", Route::TenantRename),
    def(Delete, "/auth/v1/tenants/{id}", Route::TenantDelete),
    def(Post, "/auth/v1/tenants/{id}/suspend", Route::TenantSuspend),
    def(
        Post,
        "/auth/v1/tenants/{id}/reactivate",
        Route::TenantReactivate,
    ),
    def(Post, "/auth/v1/tenants/{id}/owner", Route::TenantOwner),
    def(Post, "/auth/v1/tenants/{id}/roles", Route::TenantRoles),
    def(
        Post,
        "/auth/v1/tenants/{id}/invitations",
        Route::TenantInvitationsCreate,
    ),
    def(
        Post,
        "/auth/v1/tenants/{id}/invitations/accept",
        Route::TenantInvitationsAccept,
    ),
    def(
        Post,
        "/auth/v1/tenants/{id}/invitations/activate",
        Route::TenantInvitationsActivate,
    ),
    def(
        Get,
        "/auth/v1/tenants/{id}/members",
        Route::TenantMembersList,
    ),
    def(
        Post,
        "/auth/v1/tenants/{id}/authorize",
        Route::TenantAuthorize,
    ),
    def(Get, "/auth/v1/tenants/{id}/apps", Route::TenantAppsList),
    def(Post, "/auth/v1/tenants/{id}/apps", Route::TenantAppsCreate),
    def(
        Get,
        "/auth/v1/tenants/{id}/apps/{id}",
        Route::TenantAppsRead,
    ),
    def(
        Put,
        "/auth/v1/tenants/{id}/apps/{id}",
        Route::TenantAppsUpdate,
    ),
    def(
        Delete,
        "/auth/v1/tenants/{id}/apps/{id}",
        Route::TenantAppsDelete,
    ),
    def(
        Get,
        "/auth/v1/tenants/{id}/local-rules",
        Route::TenantLocalRulesGet,
    ),
    def(
        Put,
        "/auth/v1/tenants/{id}/local-rules",
        Route::TenantLocalRulesSet,
    ),
    // Delegated multi-tenant administration (SuperAdmin only)
    def(
        Get,
        "/auth/v1/admin/delegated-admins",
        Route::AdminDelegatedAdminsList,
    ),
    def(
        Post,
        "/auth/v1/admin/delegated-admins",
        Route::AdminDelegatedAdminsGrant,
    ),
    def(
        Get,
        "/auth/v1/admin/delegated-admins/{id}",
        Route::AdminDelegatedAdminsGet,
    ),
    def(
        Put,
        "/auth/v1/admin/delegated-admins/{id}",
        Route::AdminDelegatedAdminsUpdate,
    ),
    def(
        Delete,
        "/auth/v1/admin/delegated-admins/{id}",
        Route::AdminDelegatedAdminsRevoke,
    ),
    // Sign-in method and registration policy endpoints
    def(
        Get,
        "/api/auth/sign-in-methods",
        Route::SignInMethodsDiscover,
    ),
    def(
        Get,
        "/api/auth/admin/security/sign-in-methods",
        Route::AdminSignInMethodsGet,
    ),
    def(
        Put,
        "/api/auth/admin/security/sign-in-methods",
        Route::AdminSignInMethodsPut,
    ),
    def(
        Get,
        "/api/auth/tenants/{id}/sign-in-methods",
        Route::TenantSignInMethodsGet,
    ),
    def(
        Put,
        "/api/auth/tenants/{id}/sign-in-methods",
        Route::TenantSignInMethodsPut,
    ),
    // SuperAdmin all-vaults and platform/target vault endpoints
    def(Get, "/api/auth/admin/vaults", Route::AdminListVaults),
    def(Get, "/api/auth/admin/vault", Route::AdminVaultList),
    def(Post, "/api/auth/admin/vault", Route::AdminVaultWrite),
    def(Put, "/api/auth/admin/vault", Route::AdminVaultWrite),
    def(
        Delete,
        "/api/auth/admin/vault",
        Route::AdminVaultDeleteQuery,
    ),
    def(Get, "/api/auth/admin/vault/{id}", Route::AdminVaultGetKey),
    def(Put, "/api/auth/admin/vault/{id}", Route::AdminVaultPutKey),
    def(
        Delete,
        "/api/auth/admin/vault/{id}",
        Route::AdminVaultDeleteKey,
    ),
    def(
        Put,
        "/api/auth/admin/security/providers/{id}",
        Route::AdminPutProviderConfig,
    ),
    def(
        Delete,
        "/api/auth/admin/security/providers/{id}",
        Route::AdminDeleteProviderConfig,
    ),
    // Per-tenant write-only vault and social provider endpoints
    def(
        Get,
        "/api/auth/tenants/{id}/vault",
        Route::TenantVaultList,
    ),
    def(
        Post,
        "/api/auth/tenants/{id}/vault",
        Route::TenantVaultWrite,
    ),
    def(
        Put,
        "/api/auth/tenants/{id}/vault",
        Route::TenantVaultWrite,
    ),
    def(
        Delete,
        "/api/auth/tenants/{id}/vault",
        Route::TenantVaultDeleteQuery,
    ),
    def(
        Get,
        "/api/auth/tenants/{id}/vault/{id}",
        Route::TenantVaultGetKey,
    ),
    def(
        Put,
        "/api/auth/tenants/{id}/vault/{id}",
        Route::TenantVaultPutKey,
    ),
    def(
        Delete,
        "/api/auth/tenants/{id}/vault/{id}",
        Route::TenantVaultDeleteKey,
    ),
    def(
        Put,
        "/api/auth/tenants/{id}/providers/{id}",
        Route::TenantPutProviderConfig,
    ),
    def(
        Delete,
        "/api/auth/tenants/{id}/providers/{id}",
        Route::TenantDeleteProviderConfig,
    ),
];

/// True if `path` matches `pattern` as a whole (see the module docs).
fn matches(pattern: &str, path: &str) -> bool {
    let path_segments: Vec<&str> = path.split('/').collect();
    if let Some(rest) = pattern.strip_prefix('*') {
        // `rest` starts with `/`: its segments (after that empty first one)
        // must be the tail of the path. What comes before them is the prefix:
        // the root, then whole non-empty segments.
        let tail: Vec<&str> = rest.split('/').skip(1).collect();
        let Some(split) = path_segments.len().checked_sub(tail.len()) else {
            return false;
        };
        let prefix = &path_segments[..split];
        let prefix_ok = prefix.first() == Some(&"") && prefix.iter().skip(1).all(|s| !s.is_empty());
        prefix_ok && segments_match(&tail, &path_segments[split..])
    } else {
        let pattern_segments: Vec<&str> = pattern.split('/').collect();
        segments_match(&pattern_segments, &path_segments)
    }
}

fn segments_match(pattern: &[&str], path: &[&str]) -> bool {
    pattern.len() == path.len()
        && pattern
            .iter()
            .zip(path)
            .all(|(p, s)| if *p == "{id}" { !s.is_empty() } else { p == s })
}

/// The route for a request, or `None` when no route has this method and path.
/// `path` is the path without the query string.
#[must_use]
pub fn route_for(method: &SimpleMethod, path: &str) -> Option<Route> {
    let verb = Verb::of(method)?;
    ROUTES
        .iter()
        .find(|def| def.verb == verb && matches(def.pattern, path))
        .map(|def| def.route)
}
