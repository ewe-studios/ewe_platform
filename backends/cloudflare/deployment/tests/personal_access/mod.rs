use foundation_auth::server_credential::Secret;
use foundation_core::valtron::{block_on_future, initialize_pool};
use foundation_deployment_cloudflare::personal_policy::PersonalPolicyClient;
use foundation_deployment_cloudflare::GeneratedCloudflareApi;
use foundation_netio::HttpClientBuilder;
use serde_json::{json, Value};

use super::{envelope, mock_server};

#[test]
fn creates_exact_email_once_and_requires_the_saved_worker_destination() {
    let _pool = initialize_pool(4, None);
    let application = |target: &str| {
        envelope(
            &json!({
                "id": "app-id",
                "aud": "app-audience",
                "type": "self_hosted",
                "destinations": [{ "type": "worker", "worker_id": target }],
                "oauth_configuration": { "enabled": true },
                "policies": [{ "decision": "allow", "include": [{ "email": {"email": "edited@example.test"} }] }]
            })
            .to_string(),
        )
    };
    let (address, requests) = mock_server(vec![
        (200, application("worker-tag")),
        (200, application("worker-tag")),
        (200, application("worker-tag")),
        (200, application("other-worker-tag")),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "fixture-account",
        "personal-fixture",
        format!("http://{address}"),
        Secret::new("fixture-provider-secret"),
    );
    block_on_future(async move {
        let selected = api
            .create_personal_access("personal-fixture", "worker-tag", "initial@example.test")
            .await
            .expect("the initial Access app is verified");
        assert_eq!(selected.app_id, "app-id");
        assert_eq!(selected.audience, "app-audience");
        api.verify_personal_access(&selected)
            .await
            .expect("an edited provider policy remains valid");
        assert!(api.verify_personal_access(&selected).await.is_err());
    });

    let requests = requests.join().expect("mock API completed");
    assert_eq!(requests.len(), 4);
    assert!(requests[0].starts_with("POST /accounts/fixture-account/access/apps "));
    let body: Value = serde_json::from_str(requests[0].split_once("\r\n\r\n").unwrap().1)
        .expect("the request has a JSON body");
    assert_eq!(
        body["policies"],
        json!([{ "name": "Initial access", "decision": "allow", "include": [{ "email": { "email": "initial@example.test" } }] }])
    );
    assert_eq!(
        body["destinations"],
        json!([{ "type": "worker", "worker_id": "worker-tag" }])
    );
    assert_eq!(
        body["oauth_configuration"],
        json!({ "enabled": true, "dynamic_client_registration": { "enabled": true, "allow_any_on_loopback": true } })
    );
    assert!(requests[1..]
        .iter()
        .all(|request| request.starts_with("GET /accounts/fixture-account/access/apps/app-id ")));
}

#[test]
fn grant_preserves_restrictions_and_repeating_it_sends_no_update() {
    let _pool = initialize_pool(4, None);
    let app = envelope(
        &json!({
            "id":"app-id","aud":"aud","type":"self_hosted",
            "destinations":[{"type":"worker","worker_id":"tag"}],
            "oauth_configuration":{"enabled":true}
        })
        .to_string(),
    );
    let policy = json!({
        "id":"policy-id","name":"Initial access","decision":"allow","reusable":false,"precedence":1,
        "include":[{"email":{"email":"first@example.test"}}],
        "require":[{"group":{"id":"restricted-group"}}],"exclude":[{"email":{"email":"blocked@example.test"}}]
    });
    let mut after = policy.clone();
    after["include"]
        .as_array_mut()
        .unwrap()
        .push(json!({"email":{"email":"second@example.test"}}));
    let (address, requests) = mock_server(vec![
        (200, app.clone()),
        (200, envelope(&policy.to_string())),
        (200, envelope(&after.to_string())),
        (200, envelope(&after.to_string())),
        (200, app),
        (200, envelope(&after.to_string())),
    ]);
    let target = PersonalPolicyClient {
        http: HttpClientBuilder::new().build(),
        account: "account",
        application: "app-id",
        worker_tag: "tag",
        audience: "aud",
        policy: "policy-id",
        token: Box::leak(Box::new(Secret::new("fixture"))),
        base_url: Box::leak(format!("http://{address}").into_boxed_str()),
    };
    block_on_future(async move {
        for _ in 0..2 {
            target
                .ensure_email("second@example.test")
                .await
                .expect("verified grant");
        }
    });
    let calls = requests.join().unwrap();
    let puts: Vec<_> = calls
        .iter()
        .filter(|line| line.starts_with("PUT "))
        .collect();
    assert_eq!(puts.len(), 1);
    let body: Value = serde_json::from_str(puts[0].split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(body["include"], after["include"]);
    assert_eq!(body["exclude"], after["exclude"]);
    assert_eq!(body["require"], after["require"]);
}

#[test]
fn refuses_a_reusable_or_replaced_policy_before_it_can_grant_access() {
    let _pool = initialize_pool(4, None);
    let app = envelope(
        &json!({
            "id": "app", "aud": "audience", "type": "self_hosted",
            "destinations": [{"type": "worker", "worker_id": "tag"}],
            "oauth_configuration": {"enabled": true}
        })
        .to_string(),
    );
    let policy = |id: &str, reusable: bool| {
        envelope(
            &json!({
                "id": id, "name": "Initial access", "decision": "allow",
                "include": [], "reusable": reusable
            })
            .to_string(),
        )
    };
    let (address, calls) = mock_server(vec![
        (200, app.clone()),
        (200, policy("expected", true)),
        (200, app),
        (200, policy("replaced", false)),
    ]);
    let target = PersonalPolicyClient {
        http: HttpClientBuilder::new().build(),
        account: "account",
        application: "app",
        worker_tag: "tag",
        audience: "audience",
        policy: "expected",
        token: Box::leak(Box::new(Secret::new("fixture"))),
        base_url: Box::leak(format!("http://{address}").into_boxed_str()),
    };
    block_on_future(async move {
        for _ in 0..2 {
            assert!(target.ensure_email("second@example.test").await.is_err());
        }
    });
    assert!(calls
        .join()
        .unwrap()
        .iter()
        .all(|request| request.starts_with("GET ")));
}

fn worker_response(name: &str, id: &str) -> String {
    worker_state(name, id, false)
}

pub(super) fn worker_state(name: &str, id: &str, deployed: bool) -> String {
    envelope(
        &json!({
            "id": id, "name": name, "created_on": "2026-12-15T00:00:00Z",
            "updated_on": "2026-12-15T00:00:00Z", "deployed_on": deployed.then_some("2026-12-15T00:00:00Z"),
            "logpush": false, "observability": {}, "references": {}, "subdomain": {},
            "tags": [], "tail_consumers": []
        })
        .to_string(),
    )
}

#[test]
fn concurrent_personal_creators_cannot_adopt_the_winning_worker() {
    let _pool = initialize_pool(4, None);
    let (address, server) = mock_server(vec![
        (200, worker_response("dev", "winning-id")),
        (
            409,
            r#"{"success":false,"errors":[{"code":10040,"message":"conflict"}]}"#.into(),
        ),
    ]);
    let create = || {
        GeneratedCloudflareApi::new(
            HttpClientBuilder::new().build(),
            "account",
            "dev",
            format!("http://{address}"),
            Secret::new("test-token"),
        )
    };
    let (one, two) = (create(), create());
    let (left, right) = block_on_future(async move {
        let (one, two) =
            futures_lite::future::zip(one.reserve_personal_worker(), two.reserve_personal_worker())
                .await;
        (
            one.map(|claim| claim.id().to_owned()),
            two.map(|claim| claim.id().to_owned()),
        )
    });
    let (winner, loser) = if left.is_ok() {
        (left, right)
    } else {
        (right, left)
    };
    assert_eq!(winner.unwrap(), "winning-id");
    assert!(matches!(
        loser,
        Err(foundation_deployment_cloudflare::DeployError::Conflict { .. })
    ));
    let requests = server.join().unwrap();
    assert_eq!(requests.len(), 2);
    for request in requests {
        assert!(request.starts_with("POST /accounts/account/workers/workers "));
        let body: Value = serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap();
        assert_eq!(body, json!({"name": "dev"}));
    }
}

#[test]
fn reject_a_different_worker_before_staging() {
    let _pool = initialize_pool(4, None);
    let (address, server) = mock_server(vec![
        (200, worker_response("other", "expected-id")),
        (200, worker_response("dev", "other-id")),
        (200, worker_response("other", "expected-id")),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "dev",
        format!("http://{address}"),
        Secret::new("test-token"),
    );
    block_on_future(async move {
        assert!(api.reserve_personal_worker().await.is_err());
        assert!(api.personal_worker_deployed("expected-id").await.is_err());
        assert!(api.personal_worker_deployed("expected-id").await.is_err());
    });
    let requests = server.join().unwrap();
    assert!(requests[1..]
        .iter()
        .all(|request| request.starts_with("GET /accounts/account/workers/workers/expected-id ")));
}

#[test]
fn release_only_the_new_empty_worker_by_immutable_identifier() {
    let _pool = initialize_pool(4, None);
    let created = worker_response("dev", "new-id");
    let deployed = worker_state("dev", "new-id", true);
    let (address, server) = mock_server(vec![
        (200, created.clone()),
        (200, created.clone()),
        (200, envelope("null")),
        (200, created.clone()),
        (200, deployed),
        (200, created),
        (200, worker_response("dev", "foreign-id")),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "dev",
        format!("http://{address}"),
        Secret::new("test-token"),
    );
    block_on_future(async move {
        api.reserve_personal_worker()
            .await
            .unwrap()
            .release_if_empty()
            .await
            .unwrap();
        api.reserve_personal_worker()
            .await
            .unwrap()
            .release_if_empty()
            .await
            .unwrap();
        assert!(api
            .reserve_personal_worker()
            .await
            .unwrap()
            .release_if_empty()
            .await
            .is_err());
    });
    let requests = server.join().unwrap();
    assert!(requests[2].starts_with("DELETE /accounts/account/workers/workers/new-id "));
    assert_eq!(
        requests
            .iter()
            .filter(|request| request.starts_with("DELETE "))
            .count(),
        1
    );
}

#[test]
fn access_preflight_denial_keeps_status_and_code_without_provider_text() {
    let _pool = initialize_pool(4, None);
    let sensitive = "fixture-access-secret";
    let denial = format!(
        r#"{{"success":false,"errors":[{{"code":10000,"message":"{sensitive}"}}],"messages":[],"result":null}}"#
    );
    let (address, server) = mock_server(vec![
        (403, denial.clone()),
        (200, denial.clone()),
        (403, denial),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "fixture-account",
        "personal-fixture",
        format!("http://{address}"),
        Secret::new(sensitive),
    );
    let cases = block_on_future(async move {
        [
            (
                api.check_personal_access("personal-fixture")
                    .await
                    .expect_err("the Access read is denied"),
                403,
                "list Access applications",
            ),
            (
                api.check_personal_access("personal-fixture")
                    .await
                    .expect_err("a failed envelope cannot authorize the Access read"),
                200,
                "list Access applications",
            ),
            (
                api.create_personal_access("personal-fixture", "worker-tag", "owner@example.test")
                    .await
                    .expect_err("the Access write is denied"),
                403,
                "create the Access application",
            ),
        ]
    });
    for (error, status, operation) in cases {
        let text = error.to_string();
        assert!(text.contains(operation));
        assert!(text.contains("fixture-account"));
        assert!(text.contains("personal-fixture"));
        assert!(text.contains(&status.to_string()));
        assert!(text.contains("10000"));
        if status == 403 {
            assert!(text.contains("then retry"));
        }
        assert!(!format!("{error:?}").contains(sensitive));
    }
    let requests = server.join().expect("mock API completed");
    assert_eq!(requests.len(), 3);
    for request in &requests[..2] {
        assert!(request.starts_with("GET /accounts/fixture-account/access/apps?"));
    }
    assert!(requests[2].starts_with("POST /accounts/fixture-account/access/apps "));
}

#[test]
fn exact_access_name_preflight_detects_an_occupied_name() {
    let _pool = initialize_pool(4, None);
    let (address, server) = mock_server(vec![
        (200, envelope("[]")),
        (
            200,
            envelope(r#"[{"type":"self_hosted","name":"personal-fixture"}]"#),
        ),
        (
            200,
            envelope(
                r#"[{"type":"self_hosted","name":"personal-fixture","id":"app","aud":"aud","destinations":[{"type":"worker","worker_id":"other-worker"}],"oauth_configuration":{"enabled":true}}]"#,
            ),
        ),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "personal-fixture",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let (error, foreign) = block_on_future(async move {
        api.check_personal_access_name("personal-fixture")
            .await
            .expect("the name is free");
        let error = api
            .check_personal_access_name("personal-fixture")
            .await
            .expect_err("the name is occupied");
        let foreign = api
            .recover_personal_access("personal-fixture", "owned-worker")
            .await
            .expect_err("the exact application protects a different Worker");
        (error, foreign)
    });
    assert!(matches!(
        error,
        foundation_deployment_cloudflare::deploy::DeployError::Conflict { .. }
    ));
    assert!(foreign.to_string().contains("protects a different Worker"));
    let requests = server.join().expect("mock API completed");
    for request in requests {
        let line = request.lines().next().expect("request line");
        assert!(line.starts_with("GET /accounts/account/access/apps?"));
        assert!(line.contains("name=personal-fixture"));
        assert!(line.contains("exact=true"));
    }
}

#[test]
fn protected_reservation_requests_both_addresses_disabled() {
    let _pool = initialize_pool(4, None);
    let mut result: Value =
        serde_json::from_str(&worker_response("protected", "reserved-id")).unwrap();
    result["result"]["subdomain"] = json!({ "enabled": false, "previews_enabled": false });
    let (address, server) = mock_server(vec![(200, result.to_string())]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "protected",
        format!("http://{address}"),
        Secret::new("test-token"),
    );
    let id = block_on_future(async move {
        api.reserve_protected_personal_worker()
            .await
            .unwrap()
            .id()
            .to_owned()
    });
    assert_eq!(id, "reserved-id");
    let requests = server.join().unwrap();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].starts_with("POST /accounts/account/workers/workers "));
    let body: Value = serde_json::from_str(requests[0].split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(
        body,
        json!({
            "name": "protected",
            "subdomain": { "enabled": false, "previews_enabled": false }
        })
    );
}
