use foundation_auth::server_credential::Secret;
use foundation_core::valtron::{block_on_future, initialize_pool};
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
