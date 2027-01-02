//! The route table: each (method, path) goes to one handler, as a whole path.

use foundation_auth::server::handlers::routes::{route_for, Route, ROUTES};
use foundation_core::valtron::valtron_test;
use foundation_http::{SimpleHeader, SimpleMethod};

use crate::integration::tos_login_gate::{config, start};

/// Every route, with a concrete request that must reach it.
#[allow(clippy::too_many_lines)]
fn cases() -> Vec<(SimpleMethod, &'static str, Route)> {
    use SimpleMethod::{DELETE, GET, POST, PUT};
    vec![
        (GET, "/auth/v1/social/providers", Route::SocialProviders),
        (
            GET,
            "/auth/v1/social/google/authorize",
            Route::SocialAuthorize,
        ),
        (
            GET,
            "/auth/v1/social/google/callback",
            Route::SocialCallback,
        ),
        (
            GET,
            "/idp/.well-known/openid-configuration",
            Route::Discovery,
        ),
        (GET, "/.well-known/openid-configuration", Route::Discovery),
        (GET, "/idp/.well-known/jwks.json", Route::Jwks),
        (GET, "/idp/authorize", Route::Authorize),
        (POST, "/idp/token", Route::Token),
        (GET, "/idp/userinfo", Route::Userinfo),
        (POST, "/idp/introspect", Route::Introspect),
        (POST, "/idp/device/authorize", Route::DeviceAuthorize),
        (GET, "/idp/callback", Route::Callback),
        (POST, "/auth/v1/oidc/authorize", Route::Login),
        (POST, "/auth/v1/mfa", Route::Mfa),
        (
            POST,
            "/auth/v1/mfa/totp/enroll/start",
            Route::TotpEnrollStart,
        ),
        (
            POST,
            "/auth/v1/mfa/totp/enroll/confirm",
            Route::TotpEnrollConfirm,
        ),
        (POST, "/auth/v1/oidc/logout", Route::Logout),
        (POST, "/auth/v1/users/register", Route::Register),
        (POST, "/auth/v1/dev/register", Route::DevRegister),
        (
            POST,
            "/auth/v1/users/request_reset",
            Route::RequestPasswordReset,
        ),
        (PUT, "/auth/v1/users/u-1/reset", Route::SetPassword),
        (GET, "/auth/v1/pow", Route::PowChallenge),
        (POST, "/auth/v1/pow", Route::PowSolve),
        (GET, "/auth/v1/templates/config", Route::TemplateConfig),
        (
            GET,
            "/auth/v1/templates/password_policy",
            Route::PasswordPolicy,
        ),
        (GET, "/auth/v1/users/u-1", Route::GetUser),
        (PUT, "/auth/v1/users/u-1", Route::UpdateUser),
        (
            POST,
            "/auth/v1/users/u-1/change_password",
            Route::ChangePassword,
        ),
        (GET, "/auth/v1/users/u-1/sessions", Route::ListSessions),
        (POST, "/auth/v1/users/u-1/revoke", Route::RevokeUser),
        (
            POST,
            "/auth/v1/webauthn/register/start",
            Route::WebauthnRegisterStart,
        ),
        (
            POST,
            "/auth/v1/webauthn/register/finish",
            Route::WebauthnRegisterFinish,
        ),
        (
            POST,
            "/auth/v1/webauthn/login/start",
            Route::WebauthnAuthStart,
        ),
        (
            POST,
            "/auth/v1/webauthn/login/finish",
            Route::WebauthnAuthFinish,
        ),
        (DELETE, "/auth/v1/webauthn/p-1", Route::DeletePasskey),
        (PUT, "/auth/v1/webauthn/p-1", Route::RenamePasskey),
        (
            POST,
            "/auth/v1/passkey/login/start",
            Route::PasskeyLoginStart,
        ),
        (
            POST,
            "/auth/v1/passkey/login/finish",
            Route::PasskeyLoginFinish,
        ),
        (GET, "/auth/v1/tos/latest", Route::TosLatest),
        (POST, "/auth/v1/tos/accept", Route::TosAccept),
        (POST, "/auth/v1/magic-link/request", Route::MagicLinkRequest),
        (GET, "/auth/v1/magic-link/verify", Route::MagicLinkVerify),
        (POST, "/auth/v1/magic-link/verify", Route::MagicLinkVerify),
        (POST, "/auth/v1/email-otp/request", Route::EmailOtpRequest),
        (POST, "/auth/v1/email-otp/verify", Route::EmailOtpVerify),
        (GET, "/auth/v1/admin/providers", Route::AdminListProviders),
        (POST, "/auth/v1/admin/providers", Route::AdminCreateProvider),
        (
            GET,
            "/auth/v1/admin/providers/google",
            Route::AdminGetProvider,
        ),
        (
            PUT,
            "/auth/v1/admin/providers/google",
            Route::AdminUpdateProvider,
        ),
        (
            DELETE,
            "/auth/v1/admin/providers/google",
            Route::AdminDeleteProvider,
        ),
        (
            PUT,
            "/auth/v1/admin/providers/google/secret",
            Route::AdminSetProviderSecret,
        ),
        (
            GET,
            "/auth/v1/platform/ownership",
            Route::PlatformOwnershipStatus,
        ),
        (
            POST,
            "/auth/v1/platform/ownership/start",
            Route::PlatformOwnershipStart,
        ),
        (
            POST,
            "/auth/v1/platform/ownership/claim",
            Route::PlatformOwnershipClaim,
        ),
        (GET, "/auth/v1/tenants", Route::TenantsList),
        (POST, "/auth/v1/tenants", Route::TenantsCreate),
        (PUT, "/auth/v1/tenants/acme", Route::TenantRename),
        (DELETE, "/auth/v1/tenants/acme", Route::TenantDelete),
        (POST, "/auth/v1/tenants/acme/suspend", Route::TenantSuspend),
        (
            POST,
            "/auth/v1/tenants/acme/reactivate",
            Route::TenantReactivate,
        ),
        (POST, "/auth/v1/tenants/acme/owner", Route::TenantOwner),
        (POST, "/auth/v1/tenants/acme/roles", Route::TenantRoles),
        (
            POST,
            "/auth/v1/tenants/acme/invitations",
            Route::TenantInvitationsCreate,
        ),
        (
            POST,
            "/auth/v1/tenants/acme/invitations/accept",
            Route::TenantInvitationsAccept,
        ),
        (
            POST,
            "/auth/v1/tenants/acme/invitations/activate",
            Route::TenantInvitationsActivate,
        ),
        (
            GET,
            "/auth/v1/tenants/acme/members",
            Route::TenantMembersList,
        ),
        (
            POST,
            "/auth/v1/tenants/acme/authorize",
            Route::TenantAuthorize,
        ),
        (GET, "/auth/v1/tenants/acme/apps", Route::TenantAppsList),
        (POST, "/auth/v1/tenants/acme/apps", Route::TenantAppsCreate),
        (
            GET,
            "/auth/v1/tenants/acme/apps/app-1",
            Route::TenantAppsRead,
        ),
        (
            PUT,
            "/auth/v1/tenants/acme/apps/app-1",
            Route::TenantAppsUpdate,
        ),
        (
            DELETE,
            "/auth/v1/tenants/acme/apps/app-1",
            Route::TenantAppsDelete,
        ),
        (
            GET,
            "/auth/v1/tenants/acme/local-rules",
            Route::TenantLocalRulesGet,
        ),
        (
            PUT,
            "/auth/v1/tenants/acme/local-rules",
            Route::TenantLocalRulesSet,
        ),
        (
            GET,
            "/auth/v1/admin/delegated-admins",
            Route::AdminDelegatedAdminsList,
        ),
        (
            POST,
            "/auth/v1/admin/delegated-admins",
            Route::AdminDelegatedAdminsGrant,
        ),
        (
            GET,
            "/auth/v1/admin/delegated-admins/u-1",
            Route::AdminDelegatedAdminsGet,
        ),
        (
            PUT,
            "/auth/v1/admin/delegated-admins/u-1",
            Route::AdminDelegatedAdminsUpdate,
        ),
        (
            DELETE,
            "/auth/v1/admin/delegated-admins/u-1",
            Route::AdminDelegatedAdminsRevoke,
        ),
        (
            GET,
            "/api/auth/sign-in-methods",
            Route::SignInMethodsDiscover,
        ),
        (
            GET,
            "/api/auth/admin/security/sign-in-methods",
            Route::AdminSignInMethodsGet,
        ),
        (
            PUT,
            "/api/auth/admin/security/sign-in-methods",
            Route::AdminSignInMethodsPut,
        ),
        (
            GET,
            "/api/auth/tenants/acme/sign-in-methods",
            Route::TenantSignInMethodsGet,
        ),
        (
            PUT,
            "/api/auth/tenants/acme/sign-in-methods",
            Route::TenantSignInMethodsPut,
        ),
    ]
}

#[test]
fn every_route_reaches_its_handler() {
    for (method, path, expected) in cases() {
        assert_eq!(route_for(&method, path), Some(expected), "{method} {path}");
    }
    // Every row of the table is covered by a case above.
    for def in ROUTES {
        assert!(
            cases().iter().any(|(_, _, route)| *route == def.route),
            "no case for {:?}",
            def.route
        );
    }
}

#[test]
fn a_path_matches_as_a_whole_not_by_suffix_or_substring() {
    use SimpleMethod::{GET, POST, PUT};
    for (method, path) in [
        // a fixed path with something in front
        (GET, "/x/auth/v1/tos/latest"),
        (POST, "/evil/auth/v1/oidc/authorize"),
        // a fixed path with something after
        (GET, "/auth/v1/tos/latest/extra"),
        (POST, "/auth/v1/mfa/extra"),
        // `{id}` is one segment
        (GET, "/auth/v1/users/a/b"),
        (PUT, "/auth/v1/users/a/b/reset"),
        (GET, "/auth/v1/users/"),
        // the OIDC name is a whole segment
        (POST, "/idp/mytoken"),
        (GET, "/idp//userinfo"),
        // the right path with the wrong method
        (POST, "/auth/v1/tos/latest"),
        (GET, "/auth/v1/tos/accept"),
    ] {
        assert_eq!(route_for(&method, path), None, "{method} {path}");
    }
}

#[valtron_test(threads = 8, timeout = 60000)]
fn unknown_path_is_404_and_a_wrong_method_is_405() {
    let env = start(config());

    let unknown = env.get("/auth/v1/nothing/here", None);
    let wrong_method = env.post("/auth/v1/tos/latest", &serde_json::json!({}), None);
    let known = env.get("/auth/v1/tos/latest", None);

    assert_eq!(unknown.status, 404, "{}", unknown.body);
    assert_eq!(wrong_method.status, 405, "{}", wrong_method.body);
    let allow = wrong_method
        .headers
        .get(&SimpleHeader::ALLOW)
        .cloned()
        .unwrap_or_default();
    assert!(
        allow.iter().any(|value| value.contains("GET")),
        "the 405 must name GET, got {allow:?}"
    );
    assert_eq!(known.status, 200, "{}", known.body);
}
