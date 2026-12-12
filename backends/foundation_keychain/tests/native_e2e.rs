//! Native server end-to-end test (spec-57, F008 Stage 2).
//!
//! Boots the real `foundation_http` server over the keychain transport and drives
//! register → login (`connect/token`) → authenticated `sync` → folder create →
//! cipher create over actual TCP with the platform client (`HttpClientBuilder`), proving the whole native
//! stack (routing, auth middleware, JSON, single-poll async handler drive).

// The valtron stream chain (`execute(from_future(..))`) nests past the default
// trait-solver recursion limit (128); see `foundation_db/src/lib.rs`.
#![recursion_limit = "256"]

use std::sync::Arc;
use std::time::Duration;

use foundation_core::valtron::{
    collect_one, execute, from_future, valtron_test, BlockingFutureExt,
};
use foundation_db::core::storage_provider::QueryStore;
use foundation_db::{StorageBackend, StorageProvider};
use foundation_http::native::server::{HttpServer, KeepAliveConfig, ServerConfig};
use foundation_http::ShutdownSignal;
use foundation_keychain::core::store::apply_schema;
use foundation_keychain::server::native::KeychainServer;
use foundation_keychain::KeychainContext;
use foundation_netio::shared::client::body_reader::try_collect_bytes;
use foundation_netio::shared::http::{SendSafeBody, SimpleHeader};
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequestBuilder};
use tempfile::TempDir;

struct TestServer {
    addr: std::net::SocketAddr,
    shutdown: Arc<ShutdownSignal>,
    _dir: TempDir,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.shutdown.turn_on();
    }
}

fn drive<T, F>(future: F) -> T
where
    T: Send + 'static,
    F: std::future::Future<Output = T> + Send + 'static,
{
    collect_one(execute(from_future(future), None).expect("execute")).expect("result")
}

fn start_server() -> TestServer {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("kc.db");
    let provider = BlockingFutureExt::block({
        let url = db_path.to_str().unwrap().to_string();
        async move {
            StorageProvider::new(StorageBackend::Turso {
                url,
                ctx: foundation_context::Ctx::host().into(),
            })
            .await
        }
    })
    .expect("init turso");
    let db: Arc<dyn QueryStore> = Arc::new(provider);
    let d = Arc::clone(&db);
    drive(async move { apply_schema(d.as_ref()).await }).expect("apply schema");

    let app =
        KeychainServer::new(KeychainContext::new(db, test_ctx())).http_app();

    let shutdown = Arc::new(ShutdownSignal::new());
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let cfg = ServerConfig::defaults()
        .with_keep_alive(KeepAliveConfig::defaults().with_idle_timeout(Duration::from_secs(3)));
    let server = HttpServer::with_config(app, &format!("127.0.0.1:{}", addr.port()), cfg);
    let sc = shutdown.clone();
    std::thread::spawn(move || server.serve_with_listener(&listener, &sc));
    std::thread::sleep(Duration::from_millis(150));

    TestServer {
        addr,
        shutdown,
        _dir: dir,
    }
}

fn client() -> DynNetClient {
    HttpClientBuilder::new()
        .connect_timeout(Duration::from_secs(5))
        .read_timeout(Duration::from_secs(20))
        .write_timeout(Duration::from_secs(5))
        // Send the body with the headers rather than waiting for 100 Continue —
        // exercises the common client path (and the foundation_http server's
        // Expect-continue body read is a separate known gap).
        .expect_continue(false)
        .build()
}

fn read_body(body: SendSafeBody) -> String {
    match body {
        SendSafeBody::Text(s) => s,
        SendSafeBody::Bytes(b) => String::from_utf8_lossy(&b).to_string(),
        other => String::from_utf8_lossy(&try_collect_bytes(other).unwrap_or_default()).to_string(),
    }
}

#[valtron_test(threads = 8)]
fn register_login_sync_and_create_over_http() {
    let server = start_server();
    let c = client();
    let base = format!("http://127.0.0.1:{}", server.addr.port());

    // 1) Register.
    let reg = c
        .send(
            PreparedRequestBuilder::post(&format!("{base}/identity/accounts/register"))
                .unwrap()
                .header(SimpleHeader::CONTENT_TYPE, "application/json")
                .body_text(
                    r#"{"email":"e2e@example.com","name":"E2E","masterPasswordHash":"mph","key":"2.k|e","kdf":0,"kdfIterations":600000}"#
                        .to_string(),
                )
                .build(),
        )
        .unwrap();
    let (status, _, body) = reg.into_parts();
    assert_eq!(status.into_usize(), 200, "register: {}", read_body(body));

    // 2) Login via connect/token (form-urlencoded).
    let login = c
        .send(
            PreparedRequestBuilder::post(&format!("{base}/identity/connect/token"))
                .unwrap()
                .header(SimpleHeader::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body_text(
                    "grant_type=password&username=e2e@example.com&password=mph&deviceIdentifier=dev-1&deviceName=CLI&deviceType=8"
                        .to_string(),
                )
                .build(),
        )
        .unwrap();
    let (status, _, body) = login.into_parts();
    let login_body = read_body(body);
    assert_eq!(status.into_usize(), 200, "login: {login_body}");
    let login_json: serde_json::Value = serde_json::from_str(&login_body).expect("login json");
    let access_token = login_json["access_token"]
        .as_str()
        .expect("access_token")
        .to_string();
    assert_ne!(access_token, "");

    let bearer = format!("Bearer {access_token}");

    // 3) Authenticated sync — profile present, no folders yet.
    let sync1 = c
        .send(
            PreparedRequestBuilder::get(&format!("{base}/api/sync"))
                .unwrap()
                .header(SimpleHeader::AUTHORIZATION, bearer.clone())
                .build(),
        )
        .unwrap();
    let (status, _, body) = sync1.into_parts();
    let sync_body = read_body(body);
    assert_eq!(status.into_usize(), 200, "sync1: {sync_body}");
    let sync_json: serde_json::Value = serde_json::from_str(&sync_body).unwrap();
    assert_eq!(sync_json["profile"]["email"], "e2e@example.com");
    assert_eq!(sync_json["folders"].as_array().unwrap().len(), 0);

    // 4) Unauthenticated sync is rejected.
    let noauth = c
        .send(
            PreparedRequestBuilder::get(&format!("{base}/api/sync"))
                .unwrap()
                .build(),
        )
        .unwrap();
    assert_eq!(noauth.into_parts().0.into_usize(), 401);

    // 5) Create a folder.
    let mkfolder = c
        .send(
            PreparedRequestBuilder::post(&format!("{base}/api/folders"))
                .unwrap()
                .header(SimpleHeader::AUTHORIZATION, bearer.clone())
                .header(SimpleHeader::CONTENT_TYPE, "application/json")
                .body_text(r#"{"name":"2.Personal|enc"}"#.to_string())
                .build(),
        )
        .unwrap();
    let (status, _, body) = mkfolder.into_parts();
    assert_eq!(status.into_usize(), 200, "folder: {}", read_body(body));

    // 6) Create a cipher.
    let mkcipher = c
        .send(
            PreparedRequestBuilder::post(&format!("{base}/api/ciphers"))
                .unwrap()
                .header(SimpleHeader::AUTHORIZATION, bearer.clone())
                .header(SimpleHeader::CONTENT_TYPE, "application/json")
                .body_text(
                    r#"{"type":1,"name":"2.Login|enc","login":{"username":"2.u|e","password":"2.p|e"}}"#.to_string(),
                )
                .build(),
        )
        .unwrap();
    assert_eq!(mkcipher.into_parts().0.into_usize(), 200);

    // 7) Sync again — folder + cipher now present.
    let sync2 = c
        .send(
            PreparedRequestBuilder::get(&format!("{base}/api/sync"))
                .unwrap()
                .header(SimpleHeader::AUTHORIZATION, bearer)
                .build(),
        )
        .unwrap();
    let (_, _, body) = sync2.into_parts();
    let sync_json: serde_json::Value = serde_json::from_str(&read_body(body)).unwrap();
    assert_eq!(sync_json["folders"].as_array().unwrap().len(), 1);
    assert_eq!(sync_json["ciphers"].as_array().unwrap().len(), 1);
}

fn test_ctx() -> foundation_context::Ctx {
    let ctx = foundation_context::Ctx::host();
    ctx.store(foundation_core::env::simulated(&ctx, 1).expect("simulated env"));
    ctx
}
