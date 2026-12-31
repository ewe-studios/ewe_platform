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

#[test]
fn bootstrap_requires_the_saved_version_to_keep_all_traffic() {
    let _pool = initialize_pool(4, None);
    let version = "12345678-9abc-def0-1234-56789abcdef0";
    let deployment = |id, versions| {
        json!({"id":id,"created_on":"2026-12-15T00:00:00Z","source":"upload",
               "strategy":"percentage","versions":versions})
    };
    let full = deployment(
        "deployment-id",
        json!([{"version_id":version,"percentage":100}]),
    );
    let split = deployment(
        "deployment-id",
        json!([
            {"version_id":version,"percentage":90},
            {"version_id":"other","percentage":10},
        ]),
    );
    let other = deployment(
        "other-deployment",
        json!([{"version_id":"other","percentage":100}]),
    );
    let listing = |deployments| envelope(&json!({"deployments":deployments}).to_string());
    let active = listing(vec![full.clone()]);
    let details = envelope(&full.to_string());
    for (case, reads) in [
        (
            "success",
            vec![
                (200, active.clone()),
                (200, details.clone()),
                (200, active.clone()),
                (
                    200,
                    envelope(r#"{"enabled":false,"previews_enabled":false}"#),
                ),
            ],
        ),
        (
            "stale",
            vec![(200, listing(vec![other.clone(), full.clone()]))],
        ),
        ("split", vec![(200, listing(vec![split.clone()]))]),
        (
            "ambiguous",
            vec![(200, listing(vec![full.clone(), full.clone()]))],
        ),
        (
            "changed detail",
            vec![(200, active.clone()), (200, envelope(&split.to_string()))],
        ),
        (
            "wrong detail",
            vec![(200, active.clone()), (200, envelope(&other.to_string()))],
        ),
        (
            "changed active",
            vec![
                (200, active.clone()),
                (200, details),
                (200, listing(vec![other])),
            ],
        ),
    ] {
        assert_bootstrap_resolution(case, reads);
    }
}

fn assert_bootstrap_resolution(case: &str, reads: Vec<(u16, String)>) {
    use foundation_deployment_cloudflare::deploy::DeployError;
    use foundation_deployment_cloudflare::DeploymentId;

    let succeeds = case == "success";
    let receipt = "123456789abcdef0123456789abcdef0";
    let mut responses = vec![(200, worker_state("personal-fixture", "worker-tag", true))];
    if succeeds {
        responses.extend([reads[0].clone(), (503, "{}".into())]);
        responses.push((200, worker_state("personal-fixture", "worker-tag", true)));
    }
    responses.extend(reads);
    let (address, server) = mock_server(responses);
    let result = block_on_future(async move {
        let api = GeneratedCloudflareApi::new(
            HttpClientBuilder::new().build(),
            "account",
            "personal-fixture",
            format!("http://{address}"),
            Secret::new("fixture-provider-secret"),
        )
        .with_personal_worker("worker-tag".into());
        let id = DeploymentId::new(receipt);
        if succeeds {
            assert!(api
                .close_personal_bootstrap("personal-fixture", &id)
                .await
                .is_err());
        }
        api.close_personal_bootstrap("personal-fixture", &id).await
    });
    if succeeds {
        result.expect("verify the same receipt after the provider recovers");
    } else {
        assert!(
            matches!(result, Err(DeployError::Conflict { .. })),
            "{case}: {result:?}"
        );
    }
    let requests = server.join().expect("mock API completed");
    assert!(requests[0].starts_with("GET /accounts/account/workers/workers/worker-tag "));
    assert!(requests
        .iter()
        .all(|request| request.starts_with("GET ") && !request.contains(receipt)));
    assert_eq!(
        requests
            .iter()
            .any(|request| request.contains("/subdomain ")),
        succeeds
    );
}

#[test]
fn bootstrap_promotion_and_address_use_the_verified_traffic_deployment() {
    use foundation_deployment_cloudflare::deploy::host::StagedWorker;
    use foundation_deployment_cloudflare::{DeploymentApi, DeploymentId};

    let _pool = initialize_pool(4, None);
    let deployment = json!({
        "id":"deployment-id","created_on":"2026-12-15T00:00:00Z",
        "source":"upload","strategy":"percentage","versions":[
            {"version_id":"12345678-9abc-def0-1234-56789abcdef0","percentage":100}
        ]
    });
    let mut detail = deployment.clone();
    detail["versions"][0]["extra"] = json!("detail metadata");
    let listing = envelope(&json!({"deployments":[deployment]}).to_string());
    let proof = [
        (200, listing.clone()),
        (200, envelope(&detail.to_string())),
        (200, listing),
    ];
    let responses = proof
        .clone()
        .into_iter()
        .chain(proof)
        .chain([(200, envelope(r#"{"subdomain":"example"}"#))])
        .collect();
    let (address, server) = mock_server(responses);
    block_on_future(async move {
        let api = GeneratedCloudflareApi::new(
            HttpClientBuilder::new().build(),
            "account",
            "personal-fixture",
            format!("http://{address}"),
            Secret::new("fixture-provider-secret"),
        )
        .defer_public_address();
        let upload =
            StagedWorker::FirstDeployment(DeploymentId::new("123456789abcdef0123456789abcdef0"));
        let selected = api
            .promote_tracked("personal-fixture", &upload, None)
            .await
            .expect("read the deployment that already receives traffic");
        assert_eq!(selected.as_str(), "deployment-id");
        assert_eq!(
            api.address_tracked("personal-fixture", &upload, &selected, None, None)
                .await
                .expect("read the address without publishing it"),
            "https://personal-fixture.example.workers.dev"
        );
    });
    let requests = server.join().expect("mock API completed");
    assert!(requests[1].contains("/deployments/deployment-id "));
    assert!(requests[4].contains("/deployments/deployment-id "));
    assert!(requests.iter().all(|request| request.starts_with("GET ")));
}

#[test]
fn container_read_failure_can_retry_but_a_lost_write_cannot() {
    use std::sync::Arc;

    use foundation_context::Ctx;
    use foundation_deployment_cloudflare::deploy::{
        DeployError, DeployFuture, DeploymentPending, DeploymentProgress, DeploymentRecorder,
        DeploymentResume,
    };
    use foundation_deployment_cloudflare::{DeploymentApi, DeploymentPlan};

    struct Recorder;
    impl DeploymentRecorder for Recorder {
        fn save<'a>(
            &'a self,
            _: &'a DeploymentProgress,
        ) -> DeployFuture<'a, Result<(), DeployError>> {
            Box::pin(async { Ok(()) })
        }
    }

    let _pool = initialize_pool(4, None);
    let (address, server) = mock_server(vec![
        (503, "{}".into()),
        (
            200,
            json!({
                "success":true,"errors":[],"messages":[],
                "result":[{"id":"namespace","script":"ewe-sandbox","class":"SandboxDo"}],
                "result_info":{"page":1,"per_page":20,"count":1,"total_count":1}
            })
            .to_string(),
        ),
        (200, envelope("[]")),
        (503, "{}".into()),
    ]);
    block_on_future(async move {
        let ctx = Ctx::host();
        ctx.store(DeploymentResume::new(
            DeploymentProgress::default(),
            Arc::new(Recorder),
        ));
        let progress = ctx.get::<DeploymentResume>().unwrap();
        let api = GeneratedCloudflareApi::new(
            HttpClientBuilder::new().build(),
            "account",
            "ewe-sandbox",
            format!("http://{address}"),
            Secret::new("fixture-provider-secret"),
        );
        let plan = DeploymentPlan::sandbox_worker();
        let container = &plan.containers[0];
        let apply =
            || api.apply_container_tracked(&ctx, &progress, "ewe-sandbox", container, "image");
        assert!(apply().await.is_err());
        assert!(progress.snapshot().pending.is_none());
        assert!(apply().await.is_err());
        assert_eq!(
            progress.snapshot().pending,
            Some(DeploymentPending::ContainerWrite(container.name.clone()))
        );
        assert!(matches!(
            apply().await,
            Err(DeployError::PendingMutation {
                step: DeploymentPending::ContainerWrite(_)
            })
        ));
    });
    let requests = server.join().expect("mock API completed");
    assert_eq!(
        requests
            .iter()
            .filter(|request| request.starts_with("POST "))
            .count(),
        1
    );
}

#[test]
fn recovery_requires_matching_active_deployment_and_application_absence() {
    use foundation_deployment_cloudflare::{DeploymentApi, DeploymentId, DeploymentPlan};

    let _pool = initialize_pool(4, None);
    let name = &DeploymentPlan::sandbox_worker().containers[0].name;
    let deployment = json!({
        "id":"deployment-id","created_on":"2026-12-15T00:00:00Z",
        "source":"upload","strategy":"percentage","versions":[]
    });
    let listing = envelope(&json!({"deployments":[deployment.clone()]}).to_string());
    let namespaces = json!({
        "success":true,"errors":[],"messages":[],
        "result":[{"id":"namespace-1","script":"ewe-sandbox","class":"SandboxDo"}],
        "result_info":{"page":1,"per_page":20,"count":1,"total_count":1}
    })
    .to_string();
    for (expected, present) in [
        ("deployment-id", false),
        ("deployment-id", true),
        ("different-deployment", false),
    ] {
        let mut responses = vec![(200, namespaces.clone()), (200, listing.clone())];
        if expected == "deployment-id" {
            responses.extend([
                (200, envelope(&deployment.to_string())),
                (200, listing.clone()),
                (
                    200,
                    if present {
                        super::list_with_application(name, "image")
                    } else {
                        envelope("[]")
                    },
                ),
            ]);
        }
        let (address, server) = mock_server(responses);
        let result = block_on_future(async move {
            GeneratedCloudflareApi::new(
                HttpClientBuilder::new().build(),
                "account",
                "ewe-sandbox",
                format!("http://{address}"),
                Secret::new("fixture-provider-secret"),
            )
            .verify_container_prewrite_recovery(
                "ewe-sandbox",
                &DeploymentId::new(expected),
                &DeploymentPlan::sandbox_worker().containers[0],
            )
            .await
        });
        if expected == "deployment-id" && !present {
            let (id, namespace) = result.expect("verify the deployment and absent application");
            assert_eq!(id.as_str(), expected);
            assert_eq!(namespace, "namespace-1");
        } else {
            assert!(result.is_err());
        }
        assert!(server
            .join()
            .unwrap()
            .iter()
            .all(|request| request.starts_with("GET ")));
    }
}

#[test]
fn ensure_worker_access_creates_reconciles_and_rejects_invalid_inputs() {
    let _pool = initialize_pool(4, None);
    let app_json = |id: &str, target: &str| {
        json!({
            "id": id,
            "aud": "workload-aud",
            "type": "self_hosted",
            "destinations": [{ "type": "worker", "worker_id": target }],
            "oauth_configuration": { "enabled": true },
            "policies": []
        })
    };
    let created = envelope(&app_json("wl-app-1", "wl-tag-1").to_string());
    let listed_existing = envelope(&json!([app_json("wl-app-1", "wl-tag-1")]).to_string());
    let listed_foreign = envelope(&json!([app_json("wl-app-2", "other-tag")]).to_string());
    let (address, server) = mock_server(vec![
        // Create path: list empty -> POST create -> GET verify
        (200, envelope("[]")),
        (200, created.clone()),
        (200, created.clone()),
        // Reconcile path: list existing -> PUT update -> GET verify
        (200, listed_existing),
        (200, created.clone()),
        (200, created),
        // Foreign worker rejection: list foreign -> error before any PUT
        (200, listed_foreign),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "fixture-account",
        "ewe-wl-fixture",
        format!("http://{address}"),
        Secret::new("fixture-provider-secret"),
    );
    block_on_future(async move {
        // Invalid inputs fail before any network request.
        assert!(api
            .ensure_worker_access("ewe-wl-fixture", "wl-tag-1", &[])
            .await
            .is_err());
        assert!(api
            .ensure_worker_access("ewe-wl-fixture", "wl-tag-1", &["bad-email".into()])
            .await
            .is_err());
        assert!(api
            .ensure_worker_access("ewe-wl-fixture", "wl-tag-1", &["*@example.com".into()])
            .await
            .is_err());

        let first = api
            .ensure_worker_access(
                "ewe-wl-fixture",
                "wl-tag-1",
                &[
                    "  Bob@Example.COM ".into(),
                    "alice@example.com".into(),
                    "bob@example.com".into(),
                ],
            )
            .await
            .expect("create multi-email workload Access application");
        assert_eq!(first.app_id, "wl-app-1");
        assert_eq!(first.worker_tag, "wl-tag-1");

        let updated = api
            .ensure_worker_access("ewe-wl-fixture", "wl-tag-1", &["owner@example.com".into()])
            .await
            .expect("reconcile existing workload Access application");
        assert_eq!(updated.app_id, "wl-app-1");

        let foreign = api
            .ensure_worker_access("ewe-wl-fixture", "wl-tag-1", &["owner@example.com".into()])
            .await
            .expect_err("reject existing app targeting a different Worker");
        assert!(foreign.to_string().contains("Access"));
    });

    let requests = server.join().expect("mock API completed");
    assert_eq!(requests.len(), 7);
    assert!(requests[0].starts_with("GET /accounts/fixture-account/access/apps?"));
    assert!(requests[1].starts_with("POST /accounts/fixture-account/access/apps "));
    let create_body: Value =
        serde_json::from_str(requests[1].split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(
        create_body["policies"][0]["include"],
        json!([
            { "email": { "email": "alice@example.com" } },
            { "email": { "email": "bob@example.com" } },
        ])
    );
    assert_eq!(
        create_body["destinations"],
        json!([{ "type": "worker", "worker_id": "wl-tag-1" }])
    );
    assert!(requests[2].starts_with("GET /accounts/fixture-account/access/apps/wl-app-1 "));
    assert!(requests[3].starts_with("GET /accounts/fixture-account/access/apps?"));
    assert!(requests[4].starts_with("PUT /accounts/fixture-account/access/apps/wl-app-1 "));
    let update_body: Value =
        serde_json::from_str(requests[4].split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(
        update_body["policies"][0]["include"],
        json!([{ "email": { "email": "owner@example.com" } }])
    );
    assert!(requests[5].starts_with("GET /accounts/fixture-account/access/apps/wl-app-1 "));
    assert!(requests[6].starts_with("GET /accounts/fixture-account/access/apps?"));
}

#[test]
fn delete_worker_access_applications_removes_matching_and_rejects_foreign() {
    let _pool = initialize_pool(4, None);
    let app_json = |id: &str, target: &str| {
        json!({
            "id": id,
            "aud": "workload-aud",
            "type": "self_hosted",
            "destinations": [{ "type": "worker", "worker_id": target }],
            "oauth_configuration": { "enabled": true }
        })
    };
    let scripts = envelope(&json!([{ "id": "ewe-wl-fixture", "tag": "wl-tag-1" }]).to_string());
    let (address, server) = mock_server(vec![
        // Empty list: zero deletes.
        (200, envelope("[]")),
        // Matching script + app: list -> list scripts -> DELETE (200)
        (
            200,
            envelope(&json!([app_json("wl-app-1", "wl-tag-1")]).to_string()),
        ),
        (200, scripts.clone()),
        (200, envelope(r#"{"id":"wl-app-1"}"#)),
        // Orphan app when script is already gone: list -> list scripts (empty) -> DELETE (404 idempotent)
        (
            200,
            envelope(&json!([app_json("wl-app-1", "wl-tag-1")]).to_string()),
        ),
        (200, envelope("[]")),
        (
            404,
            r#"{"success":false,"errors":[{"code":11021,"message":"not found"}]}"#.into(),
        ),
        // Foreign Worker tag: list -> list scripts -> conflict before DELETE
        (
            200,
            envelope(&json!([app_json("wl-app-2", "other-tag")]).to_string()),
        ),
        (200, scripts),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "fixture-account",
        "ewe-wl-fixture",
        format!("http://{address}"),
        Secret::new("fixture-provider-secret"),
    );
    block_on_future(async move {
        api.delete_worker_access_applications("ewe-wl-fixture")
            .await
            .expect("empty Access list succeeds");
        api.delete_worker_access_applications("ewe-wl-fixture")
            .await
            .expect("matching Access application is deleted");
        api.delete_worker_access_applications("ewe-wl-fixture")
            .await
            .expect("404 delete is idempotent");
        let foreign = api
            .delete_worker_access_applications("ewe-wl-fixture")
            .await
            .expect_err("refuse to delete an Access application for a different Worker");
        assert!(foreign.to_string().contains("different Worker"));
    });

    let requests = server.join().expect("mock API completed");
    assert_eq!(requests.len(), 9);
    assert!(requests[3].starts_with("DELETE /accounts/fixture-account/access/apps/wl-app-1 "));
    assert!(requests[6].starts_with("DELETE /accounts/fixture-account/access/apps/wl-app-1 "));
    assert_eq!(
        requests
            .iter()
            .filter(|request| request.starts_with("DELETE "))
            .count(),
        2
    );
}
