use foundation_sandbox::shared::managed_oauth::{AccessOAuthError, AccessResource};

#[test]
fn managed_access_discovery_binds_the_resource_and_issuer() {
    let resource = "https://alice.example/";
    let valid = br#"{"resource":"https://alice.example","authorization_servers":["https://ewe.cloudflareaccess.com"]}"#;
    let authority = AccessResource::verify(resource, valid).unwrap();
    assert_eq!(
        authority.authorization_metadata_url().as_str(),
        "https://ewe.cloudflareaccess.com/.well-known/oauth-authorization-server"
    );

    for rejected in [
        br#"{"resource":"https://bob.example","authorization_servers":["https://ewe.cloudflareaccess.com"]}"#.as_slice(),
        br#"{"resource":"https://alice.example","authorization_servers":["https://ewe.cloudflareaccess.com.example"]}"#,
        br#"{"resource":"https://alice.example","authorization_servers":["https://ewe.cloudflareaccess.com/private"]}"#,
    ] {
        assert_eq!(
            AccessResource::verify(resource, rejected),
            Err(AccessOAuthError::Metadata)
        );
    }
}

use std::sync::{Arc, Mutex};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_context::{Ctx, MonotonicClock};
use foundation_netio::shared::client::{
    body_reader::collect_bytes_async,
    http_client::{BoxedSseFutureStream, BoxedSseIterator, HttpClient},
    request::PreparedRequest,
    request_task::HttpExchangeClientTask,
};
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleResponse, Status,
};
use foundation_sandbox::shared::managed_oauth::{
    AccessBrowser, AccessClient, AuthorizationRequest,
};
use foundation_sandbox::shared::Secret;
use sha2::{Digest, Sha256};
use url::Url;

const ENDPOINT: &str = "https://alice.example/";
const RESOURCE_ID: &str = "https://alice.example";
const TEAM: &str = "https://ewe.cloudflareaccess.com";

#[derive(Default)]
struct Authority {
    owner_session: bool,
    challenge: Mutex<Option<String>>,
    writes: Mutex<Vec<String>>,
    challenge_responses: Mutex<std::collections::VecDeque<Status>>,
}

#[async_trait::async_trait]
impl HttpClient for Authority {
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        let url = request.url.to_string();
        let mut headers = SimpleHeaders::new();
        if url == ENDPOINT {
            assert_eq!(request.method.to_string(), "HEAD");
            if let Some(status) = self.challenge_responses.lock().unwrap().pop_front() {
                return Ok(SimpleResponse::new(
                    status,
                    headers,
                    SendSafeBody::Bytes(vec![]),
                ));
            }
            headers.insert(SimpleHeader::WWW_AUTHENTICATE, vec![
                r#"Bearer resource_metadata="https://alice.example/.well-known/cloudflare-access-protected-resource/""#.to_owned(),
            ]);
            return Ok(SimpleResponse::new(
                Status::Unauthorized,
                headers,
                SendSafeBody::Bytes(vec![]),
            ));
        }
        let (status, reply) = match url.as_str() {
            "https://alice.example/ewe-sandbox/personal/v1/session" => {
                let authorization = request.headers.get(&SimpleHeader::AUTHORIZATION).unwrap();
                assert!(authorization
                    .iter()
                    .any(|value| value == "Bearer oauth:first" || value == "Bearer oauth:second"));
                if self.owner_session {
                    (
                        Status::OK,
                        r#"{"host":{"version":2,"account":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","name":"personal","owner":"owner@example.test"},"signed_in_email":"owner@example.test","application":"stable-app","audience":"audience"}"#,
                    )
                } else {
                    (
                        Status::OK,
                        r#"{"host":{"version":2,"account":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","name":"personal","owner":"owner@example.test"},"signed_in_email":"member@example.test","application":"stable-app","audience":"audience"}"#,
                    )
                }
            }
            "https://alice.example/ewe-sandbox/personal/v1/grants" => {
                assert_eq!(request.method.to_string(), "POST");
                assert!(request
                    .headers
                    .get(&SimpleHeader::AUTHORIZATION)
                    .unwrap()
                    .contains(&"Bearer oauth:first".to_owned()));
                let grant: serde_json::Value =
                    serde_json::from_slice(&request_bytes(request).await?).unwrap();
                assert_eq!(grant, serde_json::json!({"email":"new@example.test"}));
                (Status::OK, r#"{"email":"new@example.test"}"#)
            }
            "https://alice.example/.well-known/cloudflare-access-protected-resource/" => (
                Status::OK,
                r#"{"resource":"https://alice.example","authorization_servers":["https://ewe.cloudflareaccess.com"]}"#,
            ),
            "https://ewe.cloudflareaccess.com/.well-known/oauth-authorization-server" => (
                Status::OK,
                r#"{"issuer":"ewe.cloudflareaccess.com","authorization_endpoint":"https://ewe.cloudflareaccess.com/authorize","token_endpoint":"https://ewe.cloudflareaccess.com/token","registration_endpoint":"https://ewe.cloudflareaccess.com/register","response_types_supported":["code"],"grant_types_supported":["authorization_code","refresh_token"],"token_endpoint_auth_methods_supported":["none"],"code_challenge_methods_supported":["S256"]}"#,
            ),
            "https://ewe.cloudflareaccess.com/register" => {
                let body = request_bytes(request).await?;
                let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(body["token_endpoint_auth_method"], "none");
                let redirect = Url::parse(body["redirect_uris"][0].as_str().unwrap()).unwrap();
                assert_eq!(redirect.path(), "/callback");
                assert!(matches!(
                    redirect.host_str(),
                    Some("client.example" | "127.0.0.1")
                ));
                (Status::OK, r#"{"client_id":"test-client"}"#)
            }
            "https://ewe.cloudflareaccess.com/token" => self.tokens(request).await?,
            _ => panic!("unexpected OAuth URL"),
        };
        Ok(SimpleResponse::new(
            status,
            headers,
            SendSafeBody::Bytes(reply.as_bytes().to_vec()),
        ))
    }

    async fn send_sse_async(
        &self,
        _: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn send(&self, _: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn send_sse(&self, _: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn open_exchange(&self, _: PreparedRequest) -> HttpExchangeClientTask {
        panic!("expected asynchronous OAuth requests")
    }
}

async fn request_bytes(request: PreparedRequest) -> Result<Vec<u8>, HttpClientError> {
    let mut request = request.into_simple_incoming_request()?;
    Ok(collect_bytes_async(request.take_async_body().unwrap())
        .await
        .unwrap())
}

impl Authority {
    async fn tokens(
        &self,
        request: PreparedRequest,
    ) -> Result<(Status, &'static str), HttpClientError> {
        let body = request_bytes(request).await?;
        let form: std::collections::BTreeMap<_, _> = url::form_urlencoded::parse(&body).collect();
        assert_eq!(form["client_id"], "test-client");
        let grant = form["grant_type"].as_ref();
        self.writes.lock().unwrap().push(grant.to_owned());
        // The mock refuses a token request that omits the exact resource.
        if form.get("resource").map(std::convert::AsRef::as_ref) != Some(RESOURCE_ID) {
            return Ok((
                Status::BadRequest,
                r#"{"error":"invalid_target","error_description":"No resource parameter found"}"#,
            ));
        }
        match grant {
            "authorization_code" => {
                assert_eq!(form["code"], "one-time");
                let actual =
                    URL_SAFE_NO_PAD.encode(Sha256::digest(form["code_verifier"].as_bytes()));
                assert_eq!(
                    self.challenge.lock().unwrap().as_deref(),
                    Some(actual.as_str())
                );
                Ok((
                    Status::OK,
                    r#"{"access_token":"oauth:first","token_type":"Bearer","refresh_token":"oauth:old-refresh","expires_in":900}"#,
                ))
            }
            "refresh_token" if form["refresh_token"] == "oauth:old-refresh" => Ok((
                Status::OK,
                r#"{"access_token":"oauth:second","token_type":"Bearer","refresh_token":"oauth:rotated","expires_in":900}"#,
            )),
            "refresh_token" if form["refresh_token"] == "oauth:rotated" => Ok((
                Status::OK,
                r#"{"access_token":"oauth:wrong","token_type":"Bearer","expires_in":900,"resource":"https://other.example/"}"#,
            )),
            _ => panic!("unexpected grant"),
        }
    }
}

struct Browser(Arc<Authority>);

#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
impl AccessBrowser for Browser {
    async fn open_and_wait(
        &self,
        _: &Ctx,
        request: &AuthorizationRequest,
    ) -> Result<Secret, AccessOAuthError> {
        let authorize = request.authorization_url();
        assert_eq!(authorize.origin().ascii_serialization(), TEAM);
        let fields: std::collections::BTreeMap<_, _> = authorize.query_pairs().collect();
        assert_eq!(fields["code_challenge_method"], "S256");
        assert_eq!(fields["resource"], RESOURCE_ID);
        *self.0.challenge.lock().unwrap() = Some(fields["code_challenge"].to_string());
        let mut redirect = request.redirect().clone();
        redirect.query_pairs_mut().append_pair("code", "one-time");
        let wrong_state = Secret::new(format!("{redirect}&state=incorrect"));
        assert!(matches!(
            request.callback().callback_code(&wrong_state),
            Err(AccessOAuthError::Callback)
        ));
        redirect
            .query_pairs_mut()
            .append_pair("state", &fields["state"]);
        let mut wrong_target = redirect.clone();
        wrong_target.set_path("/other");
        assert!(matches!(
            request
                .callback()
                .callback_code(&Secret::new(wrong_target.to_string())),
            Err(AccessOAuthError::Callback)
        ));
        let duplicate = Secret::new(format!("{redirect}&code=duplicate"));
        assert!(matches!(
            request.callback().callback_code(&duplicate),
            Err(AccessOAuthError::Callback)
        ));
        Ok(Secret::new(redirect.to_string()))
    }
}

#[test]
fn managed_access_uses_an_injected_browser_and_rotates_the_grant() {
    futures::executor::block_on(async {
        let authority = Arc::new(Authority::default());
        let client = AccessClient::new(authority.clone(), 16 * 1024);
        let ctx = Ctx::with_seed(Arc::new(MonotonicClock::new()), 17);
        let initial = client
            .authorize(
                &ctx,
                ENDPOINT,
                Url::parse("https://client.example/callback").unwrap(),
                &Browser(authority.clone()),
            )
            .await
            .unwrap();
        assert_eq!(initial.access().expose(), "oauth:first");
        assert!(!initial.expires(&ctx).unwrap());

        let renewed = client.refresh(&ctx, initial).await.unwrap();
        assert_eq!(renewed.access().expose(), "oauth:second");
        assert!(matches!(
            client.refresh(&ctx, renewed).await,
            Err(AccessOAuthError::Metadata)
        ));
        assert_eq!(
            *authority.writes.lock().unwrap(),
            ["authorization_code", "refresh_token", "refresh_token"]
        );
    });
}

#[cfg(all(not(target_family = "wasm"), feature = "native-lan"))]
#[test]
fn fresh_protected_provisioning_waits_for_verified_access_discovery() {
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::time::Duration;

    futures::executor::block_on(async {
        let ctx = Ctx::host();
        let redirect = Url::parse("https://client.example/callback").unwrap();
        let limits = SandboxLimits::default().with_start_retry_backoff(Duration::from_millis(1));
        let authority = Arc::new(Authority {
            challenge_responses: Mutex::new([Status::NotFound, Status::NotFound].into()),
            ..Authority::default()
        });
        let client =
            AccessClient::new(authority.clone(), 16 * 1024).with_protected_provisioning(&limits);
        let grant = client
            .authorize(
                &ctx,
                ENDPOINT,
                redirect.clone(),
                &Browser(authority.clone()),
            )
            .await
            .unwrap();
        assert_eq!(grant.access().expose(), "oauth:first");
        assert_eq!(*authority.writes.lock().unwrap(), ["authorization_code"]);

        for (status, provisioning) in [(Status::NotFound, false), (Status::Forbidden, true)] {
            let authority = Arc::new(Authority {
                challenge_responses: Mutex::new([status, Status::NotFound].into()),
                ..Authority::default()
            });
            let client = AccessClient::new(authority.clone(), 16 * 1024);
            let client = if provisioning {
                client.with_protected_provisioning(&limits)
            } else {
                client
            };
            assert!(matches!(
                client.begin(&ctx, ENDPOINT, redirect.clone()).await,
                Err(AccessOAuthError::MissingChallenge)
            ));
            assert_eq!(authority.challenge_responses.lock().unwrap().len(), 1);
            assert!(authority.writes.lock().unwrap().is_empty());
        }
    });
}

#[cfg(all(not(target_family = "wasm"), feature = "native-lan"))]
#[test]
fn fresh_protected_provisioning_stops_on_deadline_and_disables_zero_delay_retry() {
    use foundation_sandbox::shared::limits::SandboxLimits;
    use std::time::Duration;

    futures::executor::block_on(async {
        let ctx = Ctx::host();
        let redirect = Url::parse("https://client.example/callback").unwrap();
        for backoff in [Duration::from_secs(1), Duration::ZERO] {
            let limits = SandboxLimits::default()
                .with_boot_timeout(Duration::from_millis(200))
                .with_start_retry_backoff(backoff);
            let authority = Arc::new(Authority {
                challenge_responses: Mutex::new([Status::NotFound, Status::NotFound].into()),
                ..Authority::default()
            });
            let client = AccessClient::new(authority.clone(), 16 * 1024)
                .with_protected_provisioning(&limits);
            assert!(matches!(
                client
                    .authorize(
                        &ctx,
                        ENDPOINT,
                        redirect.clone(),
                        &Browser(authority.clone())
                    )
                    .await,
                Err(AccessOAuthError::MissingChallenge)
            ));
            assert_eq!(
                authority.challenge_responses.lock().unwrap().len(),
                1,
                "after the deadline or with zero backoff, the client must not send another request"
            );
            assert!(authority.challenge.lock().unwrap().is_none());
            assert!(authority.writes.lock().unwrap().is_empty());
        }
    });
}

#[cfg(all(not(target_family = "wasm"), feature = "native-lan"))]
#[test]
fn native_browser_ignores_the_wrong_loopback_request_then_receives_the_grant() {
    use foundation_sandbox::host_client::managed_oauth::BrowserLogin;
    use std::time::Duration;

    futures::executor::block_on(async {
        let authority = Arc::new(Authority::default());
        let client = AccessClient::new(authority.clone(), 16 * 1024);
        let login = BrowserLogin {
            request_limit: 4096,
            request_timeout: Duration::from_secs(2),
            login_timeout: Duration::from_secs(3),
        };
        let ctx = Ctx::host();
        let grant = login
            .start_with(&ctx, &client, ENDPOINT, |authorize| {
                let fields: std::collections::BTreeMap<_, _> = authorize.query_pairs().collect();
                let redirect = Url::parse(&fields["redirect_uri"]).unwrap();
                *authority.challenge.lock().unwrap() = Some(fields["code_challenge"].to_string());

                let wrong_host = callback_http(&redirect, "unexpected.example", &fields["state"]);
                assert!(wrong_host.starts_with("HTTP/1.1 400 "));
                let host = format!("127.0.0.1:{}", redirect.port().unwrap());
                let wrong_state = callback_http(&redirect, &host, "incorrect");
                assert!(wrong_state.starts_with("HTTP/1.1 400 "));
                let accepted = callback_http(&redirect, &host, &fields["state"]);
                assert!(accepted.starts_with("HTTP/1.1 200 "));
                Ok(())
            })
            .await
            .unwrap();
        assert_eq!(grant.access().expose(), "oauth:first");
        assert_eq!(*authority.writes.lock().unwrap(), ["authorization_code"]);
    });
}

#[cfg(all(not(target_family = "wasm"), feature = "native-lan"))]
fn callback_http(redirect: &Url, host: &str, state: &str) -> String {
    use std::io::{Read as _, Write as _};
    use std::net::{Ipv4Addr, TcpStream};
    use std::time::Duration;

    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, redirect.port().unwrap())).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    write!(
        stream,
        "GET /callback?code=one-time&state={state} HTTP/1.1\r\nHost: {host}\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[cfg(feature = "control")]
mod host_storage;
