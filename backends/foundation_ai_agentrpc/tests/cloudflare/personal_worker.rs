use foundation_netio::shared::client::request_builder::PreparedRequestBuilder;
use foundation_netio::shared::http::{HttpClientError, SendSafeBody, SimpleHeader, SimpleResponse};

use super::{FixtureOwner, client_for, verify_owner_pair};

struct PersonalWorker {
    endpoint: String,
    email: String,
    access_token: String,
    reply: String,
}

impl PersonalWorker {
    fn load(owner: &str) -> Self {
        let key = |suffix: &str| format!("CF_PERSONAL_AGENT_{owner}_{suffix}");
        let value = |suffix: &str| {
            std::env::var(key(suffix)).expect("set the personal Worker fixture values")
        };
        let endpoint = value("URL").trim_end_matches('/').to_owned();
        assert!(
            endpoint.starts_with("https://"),
            "use a verified HTTPS endpoint"
        );
        Self {
            endpoint,
            email: value("EMAIL"),
            access_token: std::fs::read_to_string(value("TOKEN_FILE"))
                .expect("read the private Access credential file")
                .trim()
                .to_owned(),
            reply: value("EXPECTED_TEXT"),
        }
    }

    fn client(&self) -> FixtureOwner {
        let (client, ctx) =
            client_for(&self.endpoint, &self.access_token).expect("connect to the personal Worker");
        FixtureOwner { client, ctx }
    }
}

#[test]
#[ignore = "requires two approved identities and separately provisioned Access Workers"]
fn two_personal_workers_reject_cross_access_and_stream_distinct_replies() {
    let _pool = foundation_core::valtron::initialize_pool(4, None);
    let first = PersonalWorker::load("A");
    let second = PersonalWorker::load("B");
    assert!(
        first.endpoint != second.endpoint,
        "use two distinct Workers"
    );
    assert!(
        first.email != second.email,
        "use two distinct approved identities"
    );
    assert!(
        first.access_token != second.access_token,
        "use independent Access sessions"
    );
    assert_ne!(first.reply, second.reply);
    let model = std::env::var("CF_PERSONAL_AGENT_MODEL").expect("set the fixture model name");

    futures_lite::future::block_on(async {
        let http = foundation_netio::HttpClientBuilder::new()
            .max_redirects(0)
            .max_body_size(Some(16 * 1024))
            .build();
        let first_app = verify_identity(&http, &first).await;
        let second_app = verify_identity(&http, &second).await;
        assert!(
            first_app != second_app,
            "the Workers must have separate Access applications"
        );
        assert_denied(&http, &first, Some(&second.access_token)).await;
        assert_denied(&http, &second, Some(&first.access_token)).await;
        assert_denied(&http, &first, None).await;
        assert_denied(&http, &second, None).await;

        let owner = first.client();
        let name = format!(
            "personal-proof-{}-{}",
            std::process::id(),
            foundation_compact::time::unix_millis(owner.ctx.clock().wall_now()),
        );
        Box::pin(verify_owner_pair(
            owner,
            second.client(),
            name,
            model,
            Some([first.reply, second.reply]),
        ))
        .await;
    });
}

async fn verify_identity(http: &foundation_netio::DynNetClient, worker: &PersonalWorker) -> String {
    use futures::StreamExt as _;
    let url = format!("{}/ewe-sandbox/personal/v1/session", worker.endpoint);
    let response = http
        .send_async(
            authorized(
                PreparedRequestBuilder::get(&url).expect("valid session URL"),
                &worker.access_token,
            )
            .build(),
        )
        .await
        .expect("read the approved owner's session");
    assert_eq!(response.get_status().into_usize(), 200);
    let mut body = response.take_async_body();
    let mut bytes = Vec::new();
    while let Some(chunk) = body.next().await {
        bytes.extend(chunk.expect("read the session response"));
    }
    let result: serde_json::Value =
        serde_json::from_slice(&bytes).expect("read the session identity");
    assert!(
        result["host"]["owner"].as_str() == Some(worker.email.as_str()),
        "the session belongs to the expected owner"
    );
    assert!(
        result["signed_in_email"].as_str() == Some(worker.email.as_str()),
        "the asserted caller is the approved owner"
    );
    result["application"]
        .as_str()
        .expect("the verified application ID")
        .to_owned()
}

async fn assert_denied(
    http: &foundation_netio::DynNetClient,
    worker: &PersonalWorker,
    token: Option<&str>,
) {
    let url = format!(
        "{}/ewe.agent_rpc.v1.AgentService/GetCapabilities",
        worker.endpoint
    );
    let mut request = PreparedRequestBuilder::post(&url)
        .expect("valid agent route")
        .header(SimpleHeader::CONTENT_TYPE, "application/json")
        .body_text("{}");
    if let Some(token) = token {
        request = authorized(request, token);
    }
    let response = http.send_async(request.build()).await;
    assert!(
        denied(response),
        "Access must refuse the caller before agent dispatch"
    );
}

fn denied(response: Result<SimpleResponse<SendSafeBody>, HttpClientError>) -> bool {
    match response {
        Ok(response) => matches!(response.get_status().into_usize(), 401 | 403),
        Err(HttpClientError::TooManyRedirects) => true,
        Err(_) => false,
    }
}

fn authorized(request: PreparedRequestBuilder, token: &str) -> PreparedRequestBuilder {
    request.header(SimpleHeader::AUTHORIZATION, format!("Bearer {token}"))
}
