//! The generated container application create and update calls (#911), and the
//! generated Worker version upload through `GeneratedCloudflareApi`.

use std::io::Write;
use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;

use foundation_auth::server_credential::Secret;
use foundation_context::Ctx;
use foundation_core::valtron::{block_on_future, initialize_pool, SimulatedClock};
use foundation_deployment_cloudflare::{
    Binding, ContainerDeployment, ContainerImage, DeploymentApi, DeploymentId, DeploymentStatus,
    DoMigration, GeneratedCloudflareApi, Route, WorkerDeployment,
};
use foundation_netio::HttpClientBuilder;

mod http_fixture;
#[cfg(feature = "cloudflare_access")]
mod personal_access;
mod prepared_worker;

use http_fixture::read_request;

/// A server that answers `responses` in order and returns every request.
fn mock_server(
    responses: Vec<(u16, String)>,
) -> (SocketAddr, std::thread::JoinHandle<Vec<String>>) {
    mock_server_with(responses, |request| {
        String::from_utf8_lossy(&request).into_owned()
    })
}

fn mock_server_with<T: Send + 'static>(
    responses: Vec<(u16, String)>,
    convert: impl Fn(Vec<u8>) -> T + Send + 'static,
) -> (SocketAddr, std::thread::JoinHandle<Vec<T>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test socket");
    let address = listener.local_addr().expect("the test address");
    let handle = std::thread::spawn(move || {
        let mut requests = Vec::new();
        for (status, body) in responses {
            let (mut stream, _) = listener.accept().expect("the test connection");
            requests.push(convert(read_request(&mut stream)));
            let reason = if status == 200 { "OK" } else { "Not Found" };
            let response = format!(
                "HTTP/1.1 {status} {reason}\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream
                .write_all(response.as_bytes())
                .expect("the response writes");
        }
        requests
    });
    (address, handle)
}

/// The envelope of one successful Cloudflare call.
fn envelope(result: &str) -> String {
    format!(r#"{{"success":true,"errors":[],"messages":[],"result":{result}}}"#)
}

#[test]
fn namespace_list_reads_null_diagnostics_from_cloudflare() {
    let (address, server) = mock_server(vec![
        (
            403,
            r#"{"success":true,"errors":null,"messages":null}"#.to_owned(),
        ),
        (
            200,
            r#"{"success":false,"errors":null,"messages":null}"#.to_owned(),
        ),
        (
            200,
            r#"{
                "success": true,
                "errors": null,
                "messages": null,
                "result": [{
                    "id": "namespace-1",
                    "name": "ewe-sandbox-SandboxDo",
                    "script": "ewe-sandbox",
                    "class": "SandboxDo",
                    "use_sqlite": true
                }],
                "result_info": {"count": 1, "page": 1, "per_page": 100, "total_pages": 1}
            }"#
            .to_owned(),
        ),
        (200, list_with_application("ewe-sandbox", "tag-1")),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(17, Some(3));
    let application = container();
    block_on_future(async move {
        for status in [403, 200] {
            let rejection = api
                .verify_container_owner("ewe-sandbox", &application, "app-1")
                .await
                .expect_err("the failed namespace lookup");
            assert!(
                matches!(rejection, foundation_deployment_cloudflare::DeployError::Api {
                status: actual_status,
                ..
            } if actual_status == status)
            );
        }
        api.verify_container_owner("ewe-sandbox", &application, "app-1")
            .await
    })
    .expect("the application binds to the listed namespace");

    let requests = server.join().expect("the server thread");
    assert_eq!(requests.len(), 4);
    for request in &requests[..3] {
        assert!(
            request.starts_with("GET /accounts/account/workers/durable_objects/namespaces?page=1 ")
        );
    }
    assert!(
        requests[3].starts_with("GET /accounts/account/containers/applications?name=ewe-sandbox")
    );
}

#[test]
fn namespace_list_follows_reported_counts_across_pages() {
    let first = r#"{
        "success":true,"errors":null,"messages":null,
        "result":[{"id":"other-namespace","script":"other-worker","class":"SandboxDo"}],
        "result_info":{"page":1,"per_page":1,"count":1,"total_count":2}
    }"#;
    let second = r#"{
        "success":true,"errors":null,"messages":null,
        "result":[{"id":"namespace-1","script":"ewe-sandbox","class":"SandboxDo"}],
        "result_info":{"page":2,"per_page":1,"count":1,"total_count":2}
    }"#;
    let repeated = second.replace("namespace-1", "other-namespace");
    let (address, server) = mock_server(vec![
        (200, first.to_owned()),
        (200, second.to_owned()),
        (200, list_with_application("ewe-sandbox", "tag-1")),
        (200, first.to_owned()),
        (200, repeated),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(28, Some(3));
    block_on_future(async move {
        api.verify_container_owner("ewe-sandbox", &container(), "app-1")
            .await
            .expect("the application binds to the namespace on page two");
        let error = api
            .verify_container_owner("ewe-sandbox", &container(), "app-1")
            .await
            .expect_err("a repeated namespace identifier");
        assert!(
            matches!(error, foundation_deployment_cloudflare::DeployError::Conflict {
            message,
        } if message.contains("repeated a namespace identifier"))
        );
    });

    let requests = server.join().expect("the server thread");
    assert_eq!(requests.len(), 5);
    assert!(
        requests[0].starts_with("GET /accounts/account/workers/durable_objects/namespaces?page=1 ")
    );
    assert!(
        requests[1].starts_with("GET /accounts/account/workers/durable_objects/namespaces?page=2 ")
    );
}

#[test]
fn namespace_list_rejects_invalid_counts_and_stops_on_empty_lists() {
    use foundation_deployment_cloudflare::DeployError;

    let cases = [
        (
            r#"{"page":1,"per_page":20,"count":0,"total_count":0}"#,
            "namespace is missing",
        ),
        (
            r#"{"page":1,"per_page":20,"count":0}"#,
            "omitted namespace pagination",
        ),
        (
            r#"{"page":2,"per_page":20,"count":0,"total_count":0}"#,
            "inconsistent namespace pagination",
        ),
        (
            r#"{"page":1,"per_page":0,"count":0,"total_count":0}"#,
            "inconsistent namespace pagination",
        ),
        (
            r#"{"page":1,"per_page":20,"count":1,"total_count":0}"#,
            "inconsistent namespace pagination",
        ),
        (
            r#"{"page":1,"per_page":20,"count":0,"total_count":1.5}"#,
            "inconsistent namespace pagination",
        ),
        (
            r#"{"page":1,"per_page":20,"count":0,"total_count":1}"#,
            "inconsistent namespace pagination",
        ),
    ];
    let responses = cases.iter().map(|(info, _)| {
        (200, format!(r#"{{"success":true,"errors":null,"messages":null,"result":[],"result_info":{info}}}"#))
    }).collect();
    let (address, server) = mock_server(responses);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(29, Some(3));
    block_on_future(async move {
        for (_, expected) in cases {
            let error = api
                .verify_container_owner("ewe-sandbox", &container(), "app-1")
                .await
                .expect_err("the lookup must fail");
            assert!(
                matches!(error, DeployError::Conflict { message } if message.contains(expected))
            );
        }
    });
    let requests = server.join().expect("the server thread");
    assert_eq!(requests.len(), cases.len());
    for request in requests {
        assert!(
            request.starts_with("GET /accounts/account/workers/durable_objects/namespaces?page=1 ")
        );
    }
}

#[test]
fn namespace_list_preserves_diagnostic_arrays_and_rejects_invalid_shapes() {
    use foundation_deployment_cloudflare::generated::workers::{
        DurableObjectsNamespaceListNamespacesResponse, DurableObjectsNamespaceListObjectsResponse,
    };

    let failed = r#"{
        "success": false, "errors": [{"code": 7003, "message": "No route"}],
        "messages": [{"code": 1000, "message": "Details"}], "result": null
    }"#;
    let response: DurableObjectsNamespaceListNamespacesResponse =
        serde_json::from_str(failed).expect("diagnostic arrays");
    assert!(!response.success);
    assert_eq!(response.errors.expect("errors")[0]["code"], 7003);
    assert_eq!(response.messages.expect("messages")[0]["code"], 1000);

    for invalid in [
        r#"{"success":true,"errors":{},"messages":null,"result":[]}"#,
        r#"{"success":true,"errors":null,"messages":[1],"result":[]}"#,
        r#"{"errors":null,"messages":null,"result":[]}"#,
        r#"{"success":true,"errors":null,"messages":null,"result":{}}"#,
        r#"{"success":true,"errors":null,"messages":null,"result":[],"result_info":[]}"#,
    ] {
        assert!(
            serde_json::from_str::<DurableObjectsNamespaceListNamespacesResponse>(invalid).is_err()
        );
    }
    let null_diagnostics = r#"{"success":true,"errors":null,"messages":null,"result":[]}"#;
    assert!(
        serde_json::from_str::<DurableObjectsNamespaceListObjectsResponse>(null_diagnostics)
            .is_err()
    );
}

/// The full JSON of one container application.
fn application(name: &str, image: &str) -> String {
    format!(
        r#"{{"created_at":"2026-01-01T00:00:00Z","health":{{"errors":[],"instances":{{"active":0,"assigned":0,"healthy":0,"stopped":0,"failed":0,"starting":0,"scheduling":0}}}},"id":"app-1","configuration":{{"image":"{image}","instance_type":"lite"}},"durable_objects":{{"namespace_id":"namespace-1"}},"max_instances":10,"name":"{name}","updated_at":"2026-01-01T00:00:00Z","version":1}}"#
    )
}

/// The envelope of one application.
fn one_application(name: &str, image: &str) -> String {
    format!(
        r#"{{"success":true,"errors":[],"messages":[],"result":{}}}"#,
        application(name, image)
    )
}

/// An envelope whose result is an empty list.
fn no_applications() -> String {
    r#"{"success":true,"errors":[],"messages":[],"result":[]}"#.to_string()
}

/// An envelope whose result is one application.
fn list_with_application(name: &str, image: &str) -> String {
    format!(
        r#"{{"success":true,"errors":[],"messages":[],"result":[{}]}}"#,
        application(name, image)
    )
}

/// The container of the test plan.
fn container() -> ContainerDeployment {
    ContainerDeployment {
        class_name: "SandboxDo".to_string(),
        name: "ewe-sandbox".to_string(),
        image: ContainerImage::Dockerfile(PathBuf::from("Dockerfile")),
        max_instances: 10,
        instance_type: "lite".to_string(),
    }
}

/// A create call reaches the generated create function.
#[test]
fn ensure_container_creates_a_missing_application() {
    let (address, server) = mock_server(vec![
        (200, no_applications()),
        (200, one_application("ewe-sandbox", "tag-1")),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(17, Some(3));
    let application = container();
    block_on_future(async move {
        api.ensure_container("ewe-sandbox", &application, "tag-1")
            .await
    })
    .expect("the create");

    let requests = server.join().expect("the server thread");
    assert_eq!(requests.len(), 2);
    assert!(
        requests[0].starts_with("GET /accounts/account/containers/applications?name=ewe-sandbox"),
        "first request: {:?}",
        requests[0]
    );
    assert!(requests[0].contains("name=ewe-sandbox"));
    assert!(requests[1].starts_with("POST /accounts/account/containers/applications "));
    assert!(requests[1].contains(r#""name":"ewe-sandbox""#));
    assert!(requests[1].contains(r#""image":"tag-1""#));
    assert!(requests[1].contains(r#""instance_type":"lite""#));
    assert!(requests[1].contains(r#""max_instances":10"#));
    assert!(requests[1].contains(r#""class_name":"SandboxDo""#));
    assert!(requests[1].contains(r#""script_name":"ewe-sandbox""#));
    assert!(requests[1]
        .to_lowercase()
        .contains("authorization: bearer token"));
}

fn rollout(state: &str, image: &str) -> String {
    format!(
        r#"{{"id":"roll-1","status":"{state}","target_configuration":{{"image":"{image}","instance_type":"lite"}}}}"#
    )
}

fn update_image(responses: Vec<(u16, String)>) -> (bool, Vec<String>) {
    let (result, requests) = update_image_result(responses);
    (result.is_ok(), requests)
}

fn update_image_result(
    responses: Vec<(u16, String)>,
) -> (
    Result<(), foundation_deployment_cloudflare::DeployError>,
    Vec<String>,
) {
    let (address, server) = mock_server(responses);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    )
    .with_rollout_timing(std::time::Duration::ZERO, std::time::Duration::from_secs(1));
    let _pool = initialize_pool(18, Some(3));
    let result = block_on_future(async move {
        let ctx = Ctx::fixed(std::sync::Arc::new(SimulatedClock::new(
            std::time::Duration::ZERO,
        )));
        api.ensure_container_in(&ctx, "ewe-sandbox", &container(), "tag-2")
            .await
    });
    (result, server.join().expect("the server thread"))
}

#[test]
fn ensure_container_updates_an_existing_application() {
    let (ok, requests) = update_image(vec![
        (200, list_with_application("ewe-sandbox", "tag-1")),
        (200, envelope("[]")),
        (201, envelope(&rollout("pending", "tag-2"))),
        (200, envelope(&rollout("completed", "tag-2"))),
        (
            200,
            list_with_application("ewe-sandbox", "tag-2")
                .replace(r#""healthy":0"#, r#""healthy":1"#),
        ),
    ]);
    assert!(ok);
    assert!(
        requests[2].starts_with("POST /accounts/account/containers/applications/app-1/rollouts ")
    );
    assert!(requests[2].contains(r#""image":"tag-2""#));
    assert!(requests[3]
        .starts_with("GET /accounts/account/containers/applications/app-1/rollouts/roll-1 "));
}

#[test]
fn retry_joins_the_same_rollout_and_rejects_a_healthy_old_image() {
    let (ok, requests) = update_image(vec![
        (200, list_with_application("ewe-sandbox", "tag-1")),
        (
            200,
            envelope(&format!("[{}]", rollout("progressing", "tag-2"))),
        ),
        (200, envelope(&rollout("completed", "tag-2"))),
        (
            200,
            list_with_application("ewe-sandbox", "tag-1")
                .replace(r#""healthy":0"#, r#""healthy":1"#),
        ),
    ]);
    assert!(!ok);
    assert!(requests.iter().all(|r| r.starts_with("GET ")));
}

#[test]
fn a_conflicting_active_rollout_preserves_the_other_deployment() {
    let (ok, requests) = update_image(vec![
        (200, list_with_application("ewe-sandbox", "tag-1")),
        (
            200,
            envelope(&format!("[{}]", rollout("pending", "another"))),
        ),
    ]);
    assert!(!ok);
    assert!(requests.iter().all(|r| r.starts_with("GET ")));
}

#[test]
fn repeated_image_with_provider_resource_dimensions_needs_no_rollout() {
    let unchanged = list_with_application("ewe-sandbox", "tag-2").replace(
        r#""instance_type":"lite""#,
        r#""vcpu":0.0625,"memory_mib":256,"disk":{"size_mb":2000}"#,
    );
    let (ok, requests) = update_image(vec![(200, unchanged), (200, envelope("[]"))]);
    assert!(ok);
    assert!(requests.iter().all(|r| r.starts_with("GET ")));
}

/// A new application only permits create after a healthy placement exists.
#[test]
fn container_readiness_checks_the_named_application_health() {
    let pending = application("ewe-sandbox", "tag-1");
    let ready = pending.replace("\"healthy\":0", "\"healthy\":1");
    let responses = vec![
        (200, envelope(&format!("[{pending}]"))),
        (200, envelope(&format!("[{ready}]"))),
    ];
    let (address, server) = mock_server(responses);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(27, Some(3));
    block_on_future(async move {
        assert!(!api.container_ready("ewe-sandbox").await.expect("pending"));
        assert!(api.container_ready("ewe-sandbox").await.expect("ready"));
    });
    for request in server.join().expect("join the API test server") {
        assert!(request.contains("/containers/applications?name=ewe-sandbox"));
    }
}

/// The version upload uses the generated multipart call and returns its id.
#[test]
fn upload_version_carries_the_module() {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let directory = std::env::temp_dir().join(format!(
        "ewe-container-api-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&directory).expect("the test directory");
    let main = directory.join("index.js");
    std::fs::write(&main, b"export default {}").expect("the test module");
    let (address, server) = mock_server(vec![
        (200, envelope(r#"{"id":"v1","resources":{}}"#)),
        (200, envelope(r#"{"id":"v2","resources":{}}"#)),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let worker = WorkerDeployment {
        name: "ewe-sandbox".to_string(),
        main,
        compatibility_date: "2026-05-12".to_string(),
        cpu_ms: Some(60_000),
    };
    let bindings = vec![Binding::Ai {
        name: "AI".to_string(),
    }];
    let migrations = vec![DoMigration {
        tag: "v1".to_string(),
        new_sqlite_classes: vec!["SandboxDo".to_string()],
        renamed_classes: Vec::new(),
    }];
    let _pool = initialize_pool(19, Some(3));
    let (first, second) = block_on_future(async move {
        let ctx = Ctx::fixed(std::sync::Arc::new(SimulatedClock::new(
            std::time::Duration::ZERO,
        )));
        let api = api.with_upload_context(ctx);
        let first = api.upload_version(&worker, &bindings, &migrations).await?;
        let second = api.upload_version(&worker, &bindings, &migrations).await?;
        Ok::<_, foundation_deployment_cloudflare::deploy::DeployError>((first, second))
    })
    .expect("both uploads succeed");
    assert_eq!(first, "v1");
    assert_eq!(second, "v2");

    let requests = server.join().expect("the server thread");
    let opening = |request: &str| {
        request
            .split("\r\n\r\n")
            .nth(1)
            .and_then(|body| body.lines().next())
            .map(str::to_owned)
            .expect("the multipart opening delimiter")
    };
    assert_ne!(opening(&requests[0]), opening(&requests[1]));
    assert!(requests[1].contains("export default {}"));
    assert!(requests[0].starts_with("POST /accounts/account/workers/scripts/ewe-sandbox/versions "));
    assert!(requests[0].contains("name=\"metadata\""));
    assert!(requests[0].contains(r#""main_module":"index.js""#));
    assert!(requests[0].contains(r#""limits":{"cpu_ms":60000}"#));
    assert!(
        requests[0].contains(
            r#""migrations":{"new_tag":"v1","steps":[{"new_sqlite_classes":["SandboxDo"]}]}"#
        ),
        "the metadata carries the migrations: {:?}",
        requests[0]
    );
    assert!(requests[0].contains("name=\"index.js\"; filename=\"index.js\""));
    assert!(requests[0].contains("export default {}"));
}

/// One route create call carries the pattern and the script.
#[test]
fn set_route_creates_the_route() {
    let (address, server) = mock_server(vec![(
        200,
        envelope(r#"{"id":"route-1","pattern":"sandbox.example.com/*","script":"ewe-sandbox"}"#),
    )]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(20, Some(3));
    let route = Route {
        pattern: "sandbox.example.com/*".to_string(),
        zone: Some("zone-1".to_string()),
    };
    block_on_future(async move { api.set_route("ewe-sandbox", &route).await }).expect("the route");

    let requests = server.join().expect("the server thread");
    assert!(requests[0].starts_with("POST /zones/zone-1/workers/routes "));
    assert!(requests[0].contains(r#""pattern":"sandbox.example.com/*""#));
    assert!(requests[0].contains(r#""script":"ewe-sandbox""#));
}

#[test]
fn route_read_denial_occurs_before_any_route_write() {
    use foundation_deployment_cloudflare::deploy::DeployError;

    let (address, server) = mock_server(vec![
        (403, failed_envelope("[]")),
        (200, envelope("[]")),
        (
            200,
            envelope(
                r#"{"id":"route-1","pattern":"sandbox.example.com/*","script":"ewe-sandbox"}"#,
            ),
        ),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(20, Some(3));
    let route = Route {
        pattern: "sandbox.example.com/*".into(),
        zone: Some("zone-1".into()),
    };
    block_on_future(async move {
        let denial = api
            .set_route_tracked("ewe-sandbox", &route, None)
            .await
            .unwrap_err();
        assert!(matches!(denial, DeployError::MutationRejected { source }
            if matches!(*source, DeployError::Api { status: 403, .. })));
        assert_eq!(
            api.set_route_tracked("ewe-sandbox", &route, None)
                .await
                .unwrap(),
            "route-1"
        );
    });
    let requests = server.join().expect("the server thread");
    assert!(requests[0].starts_with("GET /zones/zone-1/workers/routes "));
    assert!(requests[1].starts_with("GET /zones/zone-1/workers/routes "));
    assert!(requests[2].starts_with("POST /zones/zone-1/workers/routes "));
}

/// The traffic switch posts the version at 100 percent, then reads the account
/// subdomain for the Worker address.
#[test]
fn promote_switches_traffic() {
    let (address, server) = mock_server(vec![
        (200, envelope(r#"{"id":"deployment-1"}"#)),
        (200, envelope(r#"{"subdomain":"example"}"#)),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(21, Some(3));
    let promotion = block_on_future(async move { api.promote("ewe-sandbox", "v1", None).await })
        .expect("the promote");
    assert_eq!(promotion.deployment_id.as_str(), "deployment-1");
    assert_eq!(
        promotion.worker_url,
        "https://ewe-sandbox.example.workers.dev"
    );

    let requests = server.join().expect("the server thread");
    assert!(
        requests[0].starts_with("POST /accounts/account/workers/scripts/ewe-sandbox/deployments ")
    );
    assert!(requests[0].contains(r#""strategy":"percentage""#));
    assert!(requests[0].contains(r#""version_id":"v1""#));
    assert!(requests[0].contains(r#""percentage":100"#));
    assert!(
        requests[1].starts_with("GET /accounts/account/workers/subdomain "),
        "the promote reads the account subdomain: {}",
        requests[1]
    );
}

/// A refused subdomain read falls back to the bare workers.dev address.
#[test]
fn promote_without_subdomain_falls_back() {
    let (address, server) = mock_server(vec![
        (200, envelope(r#"{"id":"deployment-1"}"#)),
        (404, "{}".to_string()),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(23, Some(3));
    let promotion = block_on_future(async move { api.promote("ewe-sandbox", "v1", None).await })
        .expect("the promote");
    assert_eq!(promotion.worker_url, "https://ewe-sandbox.workers.dev");

    let requests = server.join().expect("the server thread");
    assert_eq!(requests.len(), 2, "the deployment and the subdomain read");
    assert!(
        requests[1].starts_with("GET /accounts/account/workers/subdomain "),
        "the subdomain read happens before the fallback: {}",
        requests[1]
    );
}

/// A plan route is the Worker address, so the promote reads no subdomain.
#[test]
fn promote_uses_the_first_route() {
    let (address, server) = mock_server(vec![(200, envelope(r#"{"id":"deployment-1"}"#))]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(24, Some(3));
    let route = Route {
        pattern: "sandbox.example.com/*".to_string(),
        zone: Some("zone-1".to_string()),
    };
    let promotion =
        block_on_future(async move { api.promote("ewe-sandbox", "v1", Some(&route)).await })
            .expect("the promote");
    assert_eq!(promotion.worker_url, "https://sandbox.example.com");

    let requests = server.join().expect("the server thread");
    assert_eq!(requests.len(), 1, "a plan route skips the subdomain read");
    assert!(
        requests[0].starts_with("POST /accounts/account/workers/scripts/ewe-sandbox/deployments ")
    );
}

/// A status read finds the live deployment, and a missing one is a rollback.
#[test]
fn status_reads_the_deployment() {
    let (address, server) = mock_server(vec![
        (
            200,
            envelope(
                r#"{"id":"deployment-1","created_on":"2026-01-01T00:00:00Z","source":"api","strategy":"percentage","versions":[]}"#,
            ),
        ),
        (404, "{}".to_string()),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(22, Some(3));
    let id = DeploymentId::new("deployment-1");
    let live = block_on_future({
        let api = api.clone();
        let id = id.clone();
        async move { api.status(&id).await }
    })
    .expect("the status");
    assert_eq!(live, DeploymentStatus::Live);
    let gone = block_on_future(async move { api.status(&id).await }).expect("the missing status");
    assert_eq!(gone, DeploymentStatus::RolledBack);

    let requests = server.join().expect("the server thread");
    assert!(requests[0].starts_with(
        "GET /accounts/account/workers/scripts/ewe-sandbox/deployments/deployment-1 "
    ));
    assert!(requests[1].starts_with(
        "GET /accounts/account/workers/scripts/ewe-sandbox/deployments/deployment-1 "
    ));
}

/// A rollback deletes the deployment, and a second rollback is `Ok`.
#[test]
fn rollback_deletes_the_deployment() {
    let (address, server) = mock_server(vec![(200, envelope("null")), (404, "{}".to_string())]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(23, Some(3));
    let id = DeploymentId::new("deployment-1");
    block_on_future(async move {
        api.rollback(&id).await?;
        api.rollback(&id).await
    })
    .expect("both rollbacks succeed");

    let requests = server.join().expect("the server thread");
    assert!(requests[0].starts_with(
        "DELETE /accounts/account/workers/scripts/ewe-sandbox/deployments/deployment-1 "
    ));
    assert!(requests[1].starts_with(
        "DELETE /accounts/account/workers/scripts/ewe-sandbox/deployments/deployment-1 "
    ));
}

/// A first deployment includes both modules and the secret in the script upload.
#[test]
fn stage_first_worker_creates_namespaces_and_uploads_modules() {
    let directory =
        std::env::temp_dir().join(format!("ewe-sandbox-first-worker-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("create a module directory");
    let main = directory.join("index.js");
    std::fs::write(
        &main,
        b"import guest from './guest.wasm'; export default {}",
    )
    .expect("write the module");
    std::fs::write(directory.join("guest.wasm"), b"\0asm\x01\0\0\0").expect("write the import");

    let (address, server) = mock_server(vec![
        (200, envelope("[]")),
        (
            200,
            envelope(
                r#"{"id":"ewe-sandbox","deployment_id":"first-deployment","startup_time_ms":1}"#,
            ),
        ),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("api-secret-example"),
    );
    let mut plan = foundation_deployment_cloudflare::DeploymentPlan::sandbox_worker();
    plan.worker.main = main;
    let _pool = initialize_pool(24, Some(3));
    let staged = block_on_future(async move {
        let ctx = Ctx::fixed(std::sync::Arc::new(SimulatedClock::new(
            std::time::Duration::ZERO,
        )));
        assert!(matches!(
            api.stage_worker(&plan, &[]).await,
            Err(foundation_deployment_cloudflare::deploy::DeployError::HostNotConfigured { .. })
        ));
        api.with_upload_context(ctx)
            .stage_worker(
                &plan,
                &[(
                    "SANDBOX_TOKEN".to_string(),
                    Secret::new("guest-secret-example"),
                )],
            )
            .await
    })
    .expect("stage the Worker");
    assert!(matches!(
        staged,
        foundation_deployment_cloudflare::deploy::host::StagedWorker::FirstDeployment(_)
    ));
    let requests = server.join().expect("join the API test server");
    assert!(requests[1].starts_with("PUT /accounts/account/workers/scripts/ewe-sandbox "));
    assert!(requests[1].contains("boundary=ewe-"));
    assert!(requests[1].contains(r#""type":"secret_text""#));
    assert!(requests[1].contains("guest-secret-example"));
    assert!(requests[1].contains(r#""new_tag":"v2""#));
    assert!(requests[1].contains("application/wasm"));
    assert!(requests[1].contains(r#"name="guest.wasm"; filename="guest.wasm""#));
    std::fs::remove_dir_all(directory).expect("remove the module directory");
}

/// The account's rejection identifies the step and omits the returned body.
#[test]
fn account_auth_rejection_keeps_secrets_out_of_diagnostics() {
    let (address, server) = mock_server(vec![(401, "api-secret-example".to_string())]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("api-secret-example"),
    );
    let _pool = initialize_pool(25, Some(3));
    let error =
        block_on_future(async move { api.check_account().await }).expect_err("reject the token");
    assert!(error.to_string().contains("401"));
    assert!(error
        .to_string()
        .contains("read the account Worker subdomain"));
    assert!(!format!("{error:?}").contains("api-secret-example"));
    assert_eq!(server.join().expect("join the API test server").len(), 1);
}

#[test]
fn delete_only_the_configured_script_and_accept_its_absence() {
    let (address, server) = mock_server(vec![(200, envelope("null")), (404, "{}".into())]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "project-account",
        "owned-candidate-0123456789ab",
        format!("http://{address}"),
        Secret::new("fixture"),
    );
    let _pool = initialize_pool(643, Some(3));
    block_on_future(async move {
        api.delete_configured_script().await?;
        api.delete_configured_script().await
    })
    .expect("remove the configured candidate idempotently");

    let requests = server.join().expect("the server thread");
    assert_eq!(requests.len(), 2);
    for request in requests {
        assert!(request.starts_with(
            "DELETE /accounts/project-account/workers/scripts/owned-candidate-0123456789ab "
        ));
    }
}

#[test]
fn provider_denials_keep_codes_and_hide_response_details() {
    use foundation_deployment_cloudflare::generated::workers::CcImageRegistryCredentialsConfiguration;

    let _pool = initialize_pool(25, Some(3));
    let sensitive = "fixture-secret-in-provider-response";
    let denial =
        format!(r#"{{"success":false,"errors":[{{"code":10000,"message":"{sensitive}"}}]}}"#);
    let (address, server) = mock_server(vec![
        (403, denial.clone()),
        (403, denial.clone()),
        (401, denial),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new(sensitive),
    );
    let cases = block_on_future(async move {
        [
            (
                api.put_secret("ewe-sandbox", "version", "EXAMPLE", &Secret::new(sensitive))
                    .await
                    .expect_err("the Worker secret write is denied"),
                "write a Worker secret",
                "ewe-sandbox",
                403,
            ),
            (
                api.ensure_container("ewe-sandbox", &container(), "tag")
                    .await
                    .expect_err("the container list is denied before create"),
                "list container applications",
                "ewe-sandbox",
                403,
            ),
            (
                api.registry_credentials(
                    "registry.cloudflare.com",
                    CcImageRegistryCredentialsConfiguration::default(),
                )
                .await
                .expect_err("the registry credential request is denied"),
                "generate container registry credentials",
                "registry.cloudflare.com",
                401,
            ),
        ]
    });
    for (error, operation, resource, status) in cases {
        let text = error.to_string();
        assert!(text.contains(&status.to_string()));
        assert!(text.contains(operation));
        assert!(text.contains("account account, Worker ewe-sandbox"));
        assert!(text.contains(resource));
        assert!(text.contains("10000"));
        assert!(text.contains("then retry"));
        assert!(!format!("{error:?}").contains(sensitive));
    }
    let requests = server.join().expect("join the API test server");
    assert!(requests[0].starts_with("PUT /accounts/account/workers/scripts/ewe-sandbox/secrets "));
    assert!(requests[1].starts_with("GET /accounts/account/containers/applications?"));
    assert!(requests[2].starts_with(
        "POST /accounts/account/containers/registries/registry.cloudflare.com/credentials "
    ));
}

fn failed_envelope(result: &str) -> String {
    format!(
        r#"{{"success":false,"errors":[{{"code":10000,"message":"fake-sensitive-provider-field"}}],"messages":[],"result":{result}}}"#
    )
}

#[test]
fn confirmed_deployments_keep_their_ids_after_address_denial() {
    use foundation_deployment_cloudflare::deploy::host::StagedWorker;
    use foundation_deployment_cloudflare::deploy::DeployError;

    let (address, server) = mock_server(vec![
        (200, envelope(r#"{"id":"promoted-id"}"#)),
        (403, failed_envelope(r#"{"subdomain":"example"}"#)),
        (200, envelope(r#"{"subdomain":"example"}"#)),
        (
            200,
            failed_envelope(r#"{"enabled":true,"previews_enabled":false}"#),
        ),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(25, Some(3));
    let (promotion_error, first_error) = block_on_future(async move {
        let promotion_error = api
            .promote("ewe-sandbox", "v1", None)
            .await
            .expect_err("the provider denied the address read after promotion");
        let first_error = api
            .activate_worker(
                "ewe-sandbox",
                StagedWorker::FirstDeployment(DeploymentId::new("first-id")),
                None,
            )
            .await
            .expect_err("the address enable response reports a failure");
        (promotion_error, first_error)
    });
    for (error, expected, status) in [
        (promotion_error, "promoted-id", 403),
        (first_error, "first-id", 200),
    ] {
        let DeployError::PartialDeployment { deployment, source } = error else {
            panic!("the error must preserve the confirmed deployment");
        };
        assert_eq!(deployment.as_str(), expected);
        assert!(matches!(*source, DeployError::Api { status: value, .. } if value == status));
        assert!(source.to_string().contains("10000"));
        assert!(!format!("{source:?}").contains("fake-sensitive-provider-field"));
    }
    let requests = server.join().expect("join the API test server");
    assert!(
        requests[0].starts_with("POST /accounts/account/workers/scripts/ewe-sandbox/deployments ")
    );
    assert!(requests[1].starts_with("GET /accounts/account/workers/subdomain "));
    assert!(requests[2].starts_with("GET /accounts/account/workers/subdomain "));
    assert!(
        requests[3].starts_with("POST /accounts/account/workers/scripts/ewe-sandbox/subdomain ")
    );
}

#[test]
fn failed_envelopes_stop_promotion_and_report_cleanup_failure() {
    let (address, server) = mock_server(vec![
        (200, failed_envelope(r#"{"id":"unconfirmed"}"#)),
        (200, failed_envelope("null")),
        (200, failed_envelope("null")),
    ]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let _pool = initialize_pool(25, Some(3));
    let errors = block_on_future(async move {
        [
            api.promote("ewe-sandbox", "v1", None)
                .await
                .expect_err("promotion failed"),
            api.delete_configured_script()
                .await
                .expect_err("candidate cleanup failed"),
            api.rollback(&DeploymentId::new("owned"))
                .await
                .expect_err("rollback failed"),
        ]
    });
    for (error, operation) in errors.iter().zip([
        "promote the Worker version",
        "delete a Worker candidate",
        "delete the Worker deployment",
    ]) {
        assert!(error.to_string().contains(operation));
        assert!(error.to_string().contains("10000"));
        assert!(!format!("{error:?}").contains("fake-sensitive-provider-field"));
    }
    let requests = server.join().expect("join the API test server");
    assert!(
        requests[0].starts_with("POST /accounts/account/workers/scripts/ewe-sandbox/deployments ")
    );
    assert!(requests[1].starts_with("DELETE /accounts/account/workers/scripts/ewe-sandbox "));
    assert!(requests[2]
        .starts_with("DELETE /accounts/account/workers/scripts/ewe-sandbox/deployments/owned "));
}

#[test]
fn explicit_rollout_rejections_fail_even_when_a_result_is_present() {
    let active = rollout("progressing", "tag-2");
    let list = format!("[{active}]");
    let histories = [
        (
            vec![(200, failed_envelope(&list))],
            "read the container rollouts",
        ),
        (
            vec![(200, envelope("[]")), (201, failed_envelope(&active))],
            "start the container rollout",
        ),
        (
            vec![(200, envelope(&list)), (200, failed_envelope(&active))],
            "check the container rollout",
        ),
    ];
    for (history, operation) in histories {
        let expected_requests = history.len() + 1;
        let mut responses = vec![(200, list_with_application("ewe-sandbox", "tag-1"))];
        responses.extend(history);
        let (result, requests) = update_image_result(responses);
        let error = result.expect_err("failed envelope must prevent using its result");
        assert!(error.to_string().contains(operation), "{error}");
        assert!(error.to_string().contains("10000"));
        assert!(!format!("{error:?}").contains("fake-sensitive-provider-field"));
        assert_eq!(requests.len(), expected_requests);
    }
}

#[test]
fn rollout_tracking_accepts_result_only_list_and_detail_responses() {
    let list = format!(r#"{{"result":[{}]}}"#, rollout("progressing", "tag-2"));
    let detail = format!(r#"{{"result":{}}}"#, rollout("completed", "tag-2"));
    let (ok, requests) = update_image(vec![
        (200, list_with_application("ewe-sandbox", "tag-1")),
        (200, list),
        (200, detail),
        (
            200,
            list_with_application("ewe-sandbox", "tag-2")
                .replace(r#""healthy":0"#, r#""healthy":1"#),
        ),
    ]);
    assert!(ok);
    assert_eq!(requests.len(), 4);
    assert!(requests.iter().all(|request| request.starts_with("GET ")));
}

#[test]
fn worker_edit_and_response_use_the_published_shared_shape() {
    use foundation_deployment_cloudflare::generated::shared::CreateWorkerRequestShape;
    use foundation_deployment_cloudflare::generated::workers::{
        EditWorkerRequest, UpdateWorkerRequest, WorkersWorker,
    };

    let published = CreateWorkerRequestShape::default();
    let edit: EditWorkerRequest = published;
    let update: UpdateWorkerRequest = edit;
    let response: WorkersWorker = update;
    assert_eq!(response.id, "");
}

#[test]
fn create_worker_only_sends_address_controls_when_supplied() {
    use foundation_deployment_cloudflare::generated::workers::{
        CreateWorkerRequest, WorkersSandboxCreateSubdomain,
    };
    use serde_json::json;

    let mut request = CreateWorkerRequest {
        name: "fixture".into(),
        subdomain: None,
    };
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({ "name": "fixture" })
    );
    request.subdomain = Some(WorkersSandboxCreateSubdomain {
        enabled: Some(false),
        previews_enabled: Some(false),
    });
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
            "name": "fixture",
            "subdomain": { "enabled": false, "previews_enabled": false }
        })
    );
}

/// A 4xx response on the first script upload clears the pending Worker step.
#[test]
fn first_worker_upload_4xx_clears_pending_worker_in_resume() {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use foundation_deployment_cloudflare::deploy::{
        DeployError, DeployFuture, DeploymentPending, DeploymentProgress, DeploymentRecorder,
        DeploymentResume,
    };

    #[derive(Default)]
    struct Recorder {
        pending_history: Mutex<Vec<Option<DeploymentPending>>>,
    }

    impl DeploymentRecorder for Recorder {
        fn save<'a>(
            &'a self,
            progress: &'a DeploymentProgress,
        ) -> DeployFuture<'a, Result<(), DeployError>> {
            self.pending_history
                .lock()
                .expect("the recorder lock")
                .push(progress.pending.clone());
            Box::pin(async { Ok(()) })
        }
    }

    let directory = std::env::temp_dir().join(format!(
        "ewe-sandbox-first-upload-4xx-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).expect("create a module directory");
    let main = directory.join("index.js");
    std::fs::write(&main, b"export default {}").expect("write the module");

    let (address, server) =
        mock_server(vec![(200, envelope("[]")), (400, failed_envelope("null"))]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "ewe-sandbox",
        format!("http://{address}"),
        Secret::new("api-secret-example"),
    );
    let mut plan = foundation_deployment_cloudflare::DeploymentPlan::sandbox_worker();
    plan.worker.main = main;
    let recorder = Arc::new(Recorder::default());
    let ctx = Ctx::fixed(Arc::new(SimulatedClock::new(Duration::ZERO)));
    ctx.store(DeploymentResume::new(
        DeploymentProgress::default(),
        recorder.clone(),
    ));
    let _pool = initialize_pool(29, Some(3));
    let (error, pending_after) = block_on_future(async move {
        let resume = ctx.get::<DeploymentResume>().expect("the resume handle");
        let error = resume
            .run_step(DeploymentPending::Worker, async {
                api.stage_worker_in(&ctx, &plan, &[]).await
            })
            .await
            .expect_err("the provider rejected the initial Worker upload");
        let pending_after = resume.snapshot().pending;
        (error, pending_after)
    });
    std::fs::remove_dir_all(directory).expect("remove the module directory");

    assert!(matches!(
        error,
        DeployError::MutationRejected { source }
            if matches!(*source, DeployError::Api { status: 400, .. })
    ));
    assert!(pending_after.is_none());
    assert_eq!(
        *recorder.pending_history.lock().expect("the recorder lock"),
        vec![Some(DeploymentPending::Worker), None]
    );

    let requests = server.join().expect("join the API test server");
    assert_eq!(requests.len(), 2);
    assert!(requests[0].starts_with("GET /accounts/account/workers/scripts"));
    assert!(requests[1].starts_with("PUT /accounts/account/workers/scripts/ewe-sandbox "));
}

/// The version upload serializes `Binding::SendEmail` into Workers metadata JSON.
#[test]
fn upload_version_serializes_send_email_bindings() {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let directory = std::env::temp_dir().join(format!(
        "ewe-send-email-api-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&directory).expect("create the test directory");
    let main = directory.join("index.js");
    std::fs::write(&main, b"export default {}").expect("write the test module");
    let (address, server) = mock_server(vec![(200, envelope(r#"{"id":"v1","resources":{}}"#))]);
    let api = GeneratedCloudflareApi::new(
        HttpClientBuilder::new().build(),
        "account",
        "email-worker",
        format!("http://{address}"),
        Secret::new("token"),
    );
    let worker = WorkerDeployment {
        name: "email-worker".to_string(),
        main,
        compatibility_date: "2026-05-12".to_string(),
        cpu_ms: None,
    };
    let bindings = vec![
        Binding::SendEmail {
            name: "SEND_EMAIL".to_string(),
            destination_address: None,
            allowed_destination_addresses: Vec::new(),
        },
        Binding::SendEmail {
            name: "ALERT_EMAIL".to_string(),
            destination_address: Some("alerts@example.com".to_string()),
            allowed_destination_addresses: Vec::new(),
        },
        Binding::SendEmail {
            name: "TEAM_EMAIL".to_string(),
            destination_address: None,
            allowed_destination_addresses: vec![
                "alice@example.com".to_string(),
                "bob@example.com".to_string(),
            ],
        },
    ];
    let _pool = initialize_pool(30, Some(3));
    let version = block_on_future(async move {
        let ctx = Ctx::fixed(std::sync::Arc::new(SimulatedClock::new(
            std::time::Duration::ZERO,
        )));
        api.with_upload_context(ctx)
            .upload_version(&worker, &bindings, &[])
            .await
    })
    .expect("upload succeeds");
    std::fs::remove_dir_all(directory).expect("remove the test directory");
    assert_eq!(version, "v1");

    let requests = server.join().expect("join the API test server");
    let header = "name=\"metadata\"\r\nContent-Type: application/json\r\n\r\n";
    let start = requests[0].find(header).expect("find metadata part") + header.len();
    let end = requests[0][start..]
        .find("\r\n")
        .expect("find end of metadata JSON")
        + start;
    let metadata: serde_json::Value =
        serde_json::from_str(&requests[0][start..end]).expect("parse metadata JSON");
    assert_eq!(
        metadata["bindings"],
        serde_json::json!([
            {
                "type": "send_email",
                "name": "SEND_EMAIL"
            },
            {
                "type": "send_email",
                "name": "ALERT_EMAIL",
                "destination_address": "alerts@example.com"
            },
            {
                "type": "send_email",
                "name": "TEAM_EMAIL",
                "allowed_destination_addresses": ["alice@example.com", "bob@example.com"]
            }
        ])
    );
}
