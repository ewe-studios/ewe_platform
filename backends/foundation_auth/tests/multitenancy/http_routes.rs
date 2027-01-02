//! Integration tests for the multi-tenant HTTP/JSON routes on [`IdpHandlerCore`].

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_auth::server::handlers::{HandlerResponse, IdpError, IdpHandlerCore};
use foundation_auth::server::storage::HandlerStorage;
use foundation_auth::server::IdpConfig;
use foundation_core::valtron::valtron_test;
use foundation_db::MemoryStorage;
use foundation_http::{SimpleIncomingRequest, SimpleMethod};
use foundation_netio::http::Uri;
use foundation_netio::netcap::ConnectionContext;
use foundation_netio::shared::http::{Proto, SendSafeBody, SimpleHeader, SimpleUrl};

use super::protocol_drivers::new_migrated_store;
use super::stubs::EmailStub;

const ISSUER: &str = "https://auth.example.com";
const PASSWORD: &str = "ValidPass123!";
const SETUP_SECRET: &str = "deployer-bootstrap-secret-2026";

fn build_request(
    method: SimpleMethod,
    path: &str,
    body: Option<&serde_json::Value>,
    cookie: Option<&str>,
) -> SimpleIncomingRequest {
    let mut headers: BTreeMap<SimpleHeader, Vec<String>> = BTreeMap::new();
    if let Some(c) = cookie {
        headers.insert(SimpleHeader::COOKIE, vec![c.to_string()]);
    }
    let send_body = body.map(|json| {
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec!["application/json".to_string()],
        );
        SendSafeBody::Bytes(serde_json::to_vec(json).expect("serialize body"))
    });
    SimpleIncomingRequest {
        proto: Proto::HTTP11,
        request_uri: Uri::parse(path).expect("parse uri"),
        request_url: SimpleUrl::url_with_query(path),
        body: send_body,
        body_readiness: None,
        headers,
        method,
        extensions: None,
        connection: Arc::new(ConnectionContext::default()),
    }
}

fn extract_session_cookie(resp: &HandlerResponse) -> String {
    resp.headers
        .iter()
        .find(|(k, v)| k.eq_ignore_ascii_case("set-cookie") && v.starts_with("session_token="))
        .and_then(|(_, v)| v.split(';').next().map(str::to_string))
        .expect("session_token cookie in Set-Cookie header")
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn http_routes_cover_ownership_tenants_invitations_members_and_authorization() {
    let (store, ctx, _clock, _dir) = new_migrated_store(900).await;
    let email_stub = EmailStub::new();
    let config = Arc::new(
        IdpConfig::new(ISSUER.to_string(), &ctx)
            .expect("config")
            .with_dev_mode(true)
            .with_platform_setup_secret(SETUP_SECRET)
            .with_platform_owner_email("owner@platform.test"),
    );
    let storage = Arc::new(HandlerStorage::new(
        Arc::clone(&store),
        MemoryStorage::new(),
        ctx.clone(),
    ));
    let mut methods = BTreeMap::new();
    for method in foundation_auth::server::SignInMethod::ALL {
        methods.insert(method.as_str().to_string(), true);
    }
    foundation_auth::server::SignInPolicyService::new(Arc::clone(&store), ctx.clone())
        .update_instance_policy(
            "test-setup",
            &foundation_auth::server::UpdateSignInPolicyRequest {
                methods: Some(methods),
                registration_mode: Some(foundation_auth::server::RegistrationMode::Open),
                ..Default::default()
            },
        )
        .await
        .expect("enable sign-in methods for http route test");
    let core = IdpHandlerCore::new(Arc::clone(&config), Arc::clone(&storage), ctx.clone())
        .with_email_sender(email_stub.sender());

    // 1. Platform ownership starts open with zero tenants.
    let status = core
        .dispatch(
            &ctx,
            &build_request(SimpleMethod::GET, "/auth/v1/platform/ownership", None, None),
        )
        .await
        .expect("ownership status");
    assert_eq!(status.status, 200);
    assert_eq!(status.body["state"], "open");
    assert_eq!(status.body["tenant_count"], 0);

    // 2. Register and sign in as the configured owner and a regular member.
    let reg_owner = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/dev/register",
                Some(&serde_json::json!({
                    "email": "owner@platform.test",
                    "password": PASSWORD,
                    "preferred_username": "owner",
                })),
                None,
            ),
        )
        .await
        .expect("register owner");
    assert_eq!(reg_owner.status, 200);
    let owner_id = reg_owner.body["id"].as_str().expect("owner id").to_string();

    let login_owner = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/oidc/authorize",
                Some(&serde_json::json!({
                    "email": "owner@platform.test",
                    "password": PASSWORD,
                })),
                None,
            ),
        )
        .await
        .expect("login owner");
    let owner_cookie = extract_session_cookie(&login_owner);

    let reg_sam = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/dev/register",
                Some(&serde_json::json!({
                    "email": "sam@acme.test",
                    "password": PASSWORD,
                    "preferred_username": "sam",
                })),
                None,
            ),
        )
        .await
        .expect("register sam");
    let sam_id = reg_sam.body["id"].as_str().expect("sam id").to_string();
    let login_sam = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/oidc/authorize",
                Some(&serde_json::json!({
                    "email": "sam@acme.test",
                    "password": PASSWORD,
                })),
                None,
            ),
        )
        .await
        .expect("login sam");
    let sam_cookie = extract_session_cookie(&login_sam);

    // 3. Wrong secret fails closed with 403.
    let bad_start = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/start",
                Some(&serde_json::json!({ "secret": "wrong" })),
                Some(&owner_cookie),
            ),
        )
        .await;
    assert!(matches!(bad_start, Err(IdpError::Forbidden(_))));

    // 4. Correct secret sends mailbox proof; claim closes setup and establishes SuperAdmin.
    let started = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/start",
                Some(&serde_json::json!({ "secret": SETUP_SECRET })),
                Some(&owner_cookie),
            ),
        )
        .await
        .expect("start setup");
    assert_eq!(started.status, 200);
    let setup_token = email_stub
        .last_setup_token()
        .expect("setup verification token in email");

    let claimed = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/claim",
                Some(&serde_json::json!({ "token": setup_token })),
                Some(&owner_cookie),
            ),
        )
        .await
        .expect("claim ownership");
    assert_eq!(claimed.status, 200);
    assert_eq!(claimed.body["owner"], owner_id);

    // Second setup attempt fails with 409 Conflict.
    let second_start = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/start",
                Some(&serde_json::json!({ "secret": SETUP_SECRET })),
                Some(&owner_cookie),
            ),
        )
        .await;
    assert!(matches!(second_start, Err(IdpError::Conflict(_))));

    // 5. Non-admin cannot create tenants (403 Forbidden).
    let non_admin_create = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants",
                Some(&serde_json::json!({ "id": "acme", "subdomain": "acme", "name": "Acme" })),
                Some(&sam_cookie),
            ),
        )
        .await;
    assert!(matches!(non_admin_create, Err(IdpError::Forbidden(_))));

    // 6. SuperAdmin creates Acme, lists tenants, and appoints Sam as TenantOwner.
    let created = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants",
                Some(&serde_json::json!({ "id": "acme", "subdomain": "acme", "name": "Acme" })),
                Some(&owner_cookie),
            ),
        )
        .await
        .expect("create acme");
    assert_eq!(created.status, 200);
    assert_eq!(created.body["id"], "acme");

    let listed = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::GET,
                "/auth/v1/tenants",
                None,
                Some(&owner_cookie),
            ),
        )
        .await
        .expect("list tenants");
    assert_eq!(listed.status, 200);
    assert_eq!(listed.body["tenants"].as_array().map(Vec::len), Some(1));

    let appointed = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/owner",
                Some(&serde_json::json!({ "account_id": sam_id })),
                Some(&owner_cookie),
            ),
        )
        .await
        .expect("appoint owner");
    assert_eq!(appointed.status, 200);
    assert_eq!(appointed.body["operation"], "appointed");

    // 7. Sam invites Alex as OrdinaryMember via HTTP route.
    let invited = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/invitations",
                Some(&serde_json::json!({ "email": "alex@acme.test" })),
                Some(&sam_cookie),
            ),
        )
        .await
        .expect("invite alex");
    assert_eq!(invited.status, 200);
    let invitation_id = invited.body["id"]
        .as_str()
        .expect("invitation id")
        .to_string();
    let proof = email_stub
        .last_invitation_proof()
        .expect("invitation proof");

    // 8. Accept without proof fails (400 BadRequest); accept with proof + activate succeeds.
    let no_proof = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/invitations/accept",
                Some(&serde_json::json!({ "invitation_id": invitation_id })),
                None,
            ),
        )
        .await;
    assert!(matches!(no_proof, Err(IdpError::BadRequest(_))));

    let accepted = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/invitations/accept",
                Some(&serde_json::json!({ "invitation_id": invitation_id, "proof": proof })),
                None,
            ),
        )
        .await
        .expect("accept invitation");
    assert_eq!(accepted.status, 200);
    assert_eq!(accepted.body["account_state"], "inactive");
    let alex_account_id = accepted.body["account_id"]
        .as_str()
        .expect("account id")
        .to_string();

    let activated = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/invitations/activate",
                Some(&serde_json::json!({
                    "account_id": alex_account_id,
                    "password": PASSWORD,
                })),
                None,
            ),
        )
        .await
        .expect("activate invitation");
    assert_eq!(activated.status, 200);
    assert_eq!(activated.body["account_state"], "active");

    // 9. Sam views members and sees Alex's linked username_password method.
    let members = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::GET,
                "/auth/v1/tenants/acme/members",
                None,
                Some(&sam_cookie),
            ),
        )
        .await
        .expect("list members");
    assert_eq!(members.status, 200);
    let member_list = members.body["members"].as_array().expect("members array");
    let alex_entry = member_list
        .iter()
        .find(|m| m["account_id"] == alex_account_id)
        .expect("alex entry");
    assert_eq!(
        alex_entry["linked_methods"],
        serde_json::json!(["username_password"])
    );

    // 10. Sam is authorized before suspension and denied after SuperAdmin suspends Acme.
    let auth_before = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/authorize",
                Some(&serde_json::json!({ "service": "acme" })),
                Some(&sam_cookie),
            ),
        )
        .await
        .expect("authorize before suspend");
    assert_eq!(auth_before.body["decision"], "allowed");

    let suspended = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/suspend",
                Some(&serde_json::json!({})),
                Some(&owner_cookie),
            ),
        )
        .await
        .expect("suspend acme");
    assert_eq!(suspended.status, 200);
    assert_eq!(suspended.body["status"], "suspended");

    let auth_after = core
        .dispatch(
            &ctx,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/tenants/acme/authorize",
                Some(&serde_json::json!({ "service": "acme" })),
                Some(&sam_cookie),
            ),
        )
        .await
        .expect("authorize after suspend");
    assert_eq!(auth_after.body["decision"], "denied");
}

#[valtron_test(threads = 4, timeout = 60000)]
async fn ownership_routes_fail_closed_when_owner_email_is_missing_or_mismatched() {
    // 1. Missing platform_owner_email fails closed on start and claim.
    let (store_missing, ctx_missing, _clock_m, _dir_m) = new_migrated_store(900).await;
    let email_stub_m = EmailStub::new();
    let config_missing = Arc::new(
        IdpConfig::new(ISSUER.to_string(), &ctx_missing)
            .expect("config")
            .with_dev_mode(true)
            .with_platform_setup_secret(SETUP_SECRET),
    );
    let storage_missing = Arc::new(HandlerStorage::new(
        Arc::clone(&store_missing),
        MemoryStorage::new(),
        ctx_missing.clone(),
    ));
    let mut methods_m = BTreeMap::new();
    methods_m.insert("password".to_string(), true);
    foundation_auth::server::SignInPolicyService::new(
        Arc::clone(&store_missing),
        ctx_missing.clone(),
    )
    .update_instance_policy(
        "test-setup",
        &foundation_auth::server::UpdateSignInPolicyRequest {
            methods: Some(methods_m),
            registration_mode: Some(foundation_auth::server::RegistrationMode::Open),
            ..Default::default()
        },
    )
    .await
    .expect("enable password and open registration for test");
    let core_missing = IdpHandlerCore::new(config_missing, storage_missing, ctx_missing.clone())
        .with_email_sender(email_stub_m.sender());

    let reg_m = core_missing
        .dispatch(
            &ctx_missing,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/dev/register",
                Some(&serde_json::json!({
                    "email": "anybody@platform.test",
                    "password": PASSWORD,
                })),
                None,
            ),
        )
        .await
        .expect("register");
    assert_eq!(reg_m.status, 200);
    let login_m = core_missing
        .dispatch(
            &ctx_missing,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/oidc/authorize",
                Some(&serde_json::json!({
                    "email": "anybody@platform.test",
                    "password": PASSWORD,
                })),
                None,
            ),
        )
        .await
        .expect("login");
    let cookie_m = extract_session_cookie(&login_m);

    let start_missing = core_missing
        .dispatch(
            &ctx_missing,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/start",
                Some(&serde_json::json!({ "secret": SETUP_SECRET })),
                Some(&cookie_m),
            ),
        )
        .await;
    assert!(matches!(
        start_missing,
        Err(IdpError::Forbidden(ref msg)) if msg.contains("owner email is not configured")
    ));

    let claim_missing = core_missing
        .dispatch(
            &ctx_missing,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/claim",
                Some(&serde_json::json!({ "token": "any-token" })),
                Some(&cookie_m),
            ),
        )
        .await;
    assert!(matches!(
        claim_missing,
        Err(IdpError::Forbidden(ref msg)) if msg.contains("owner email is not configured")
    ));

    // 2. Configured owner email rejects mismatched signed-in user on both start and claim.
    let (store_cfg, ctx_cfg, _clock_c, _dir_c) = new_migrated_store(900).await;
    let email_stub_c = EmailStub::new();
    let config_cfg = Arc::new(
        IdpConfig::new(ISSUER.to_string(), &ctx_cfg)
            .expect("config")
            .with_dev_mode(true)
            .with_platform_setup_secret(SETUP_SECRET)
            .with_platform_owner_email("owner@platform.test"),
    );
    let storage_cfg = Arc::new(HandlerStorage::new(
        Arc::clone(&store_cfg),
        MemoryStorage::new(),
        ctx_cfg.clone(),
    ));
    let mut methods_c = BTreeMap::new();
    methods_c.insert("password".to_string(), true);
    foundation_auth::server::SignInPolicyService::new(Arc::clone(&store_cfg), ctx_cfg.clone())
        .update_instance_policy(
            "test-setup",
            &foundation_auth::server::UpdateSignInPolicyRequest {
                methods: Some(methods_c),
                registration_mode: Some(foundation_auth::server::RegistrationMode::Open),
                ..Default::default()
            },
        )
        .await
        .expect("enable password and open registration for test");
    let core_cfg = IdpHandlerCore::new(config_cfg, storage_cfg, ctx_cfg.clone())
        .with_email_sender(email_stub_c.sender());

    for email in ["owner@platform.test", "intruder@platform.test"] {
        let reg = core_cfg
            .dispatch(
                &ctx_cfg,
                &build_request(
                    SimpleMethod::POST,
                    "/auth/v1/dev/register",
                    Some(&serde_json::json!({
                        "email": email,
                        "password": PASSWORD,
                    })),
                    None,
                ),
            )
            .await
            .expect("register");
        assert_eq!(reg.status, 200);
    }
    let intruder_login = core_cfg
        .dispatch(
            &ctx_cfg,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/oidc/authorize",
                Some(&serde_json::json!({
                    "email": "intruder@platform.test",
                    "password": PASSWORD,
                })),
                None,
            ),
        )
        .await
        .expect("intruder login");
    let intruder_cookie = extract_session_cookie(&intruder_login);

    let intruder_start = core_cfg
        .dispatch(
            &ctx_cfg,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/start",
                Some(&serde_json::json!({ "secret": SETUP_SECRET })),
                Some(&intruder_cookie),
            ),
        )
        .await;
    assert!(matches!(
        intruder_start,
        Err(IdpError::Forbidden(ref msg)) if msg.contains("does not match configured owner email")
    ));

    let owner_login = core_cfg
        .dispatch(
            &ctx_cfg,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/oidc/authorize",
                Some(&serde_json::json!({
                    "email": "owner@platform.test",
                    "password": PASSWORD,
                })),
                None,
            ),
        )
        .await
        .expect("owner login");
    let owner_cookie = extract_session_cookie(&owner_login);

    let owner_start = core_cfg
        .dispatch(
            &ctx_cfg,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/start",
                Some(&serde_json::json!({ "secret": SETUP_SECRET })),
                Some(&owner_cookie),
            ),
        )
        .await
        .expect("owner start");
    assert_eq!(owner_start.status, 200);
    let token = email_stub_c.last_setup_token().expect("setup token");

    let intruder_claim = core_cfg
        .dispatch(
            &ctx_cfg,
            &build_request(
                SimpleMethod::POST,
                "/auth/v1/platform/ownership/claim",
                Some(&serde_json::json!({ "token": token })),
                Some(&intruder_cookie),
            ),
        )
        .await;
    assert!(matches!(
        intruder_claim,
        Err(IdpError::Forbidden(ref msg)) if msg.contains("does not match configured owner email")
    ));
}
