//! Integration tests for the local Miniflare Worker harness.

#![cfg(all(feature = "local-harness", not(target_family = "wasm")))]

use std::path::PathBuf;
use std::time::Duration;

use foundation_core::valtron::{block_on_future, initialize_pool};
use foundation_deployment_cloudflare::local_harness::{
    D1Binding, DurableObjectBinding, LocalHarnessConfig, LocalHarnessError, ServiceBinding,
    WorkerCluster, WorkerSpec,
};
use foundation_deployment_cloudflare::{
    Binding, DeploymentPlan, DoMigration, Route, WorkerDeployment,
};
use serde_json::{json, Value};
use tempfile::TempDir;

const API_WORKER_JS: &str = r"
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === '/health') {
      return Response.json({ ok: true, worker: 'api' });
    }
    if (url.pathname === '/echo' && request.method === 'POST') {
      const body = await request.json();
      return Response.json({
        body,
        customHeader: request.headers.get('x-custom-header'),
        cookie: request.headers.get('cookie'),
        appName: env.APP_NAME,
        secretLoaded: env.API_SECRET === 'top-secret-value',
      });
    }
    if (url.pathname === '/form' && request.method === 'POST') {
      const text = await request.text();
      return Response.json({
        contentType: request.headers.get('content-type'),
        body: text,
      });
    }
    if (url.pathname === '/item' && request.method === 'PUT') {
      const body = await request.json();
      return Response.json({ method: 'PUT', body });
    }
    if (url.pathname === '/item' && request.method === 'DELETE') {
      return Response.json({ deleted: true });
    }
    if (url.pathname === '/login') {
      const headers = new Headers({ 'content-type': 'application/json' });
      headers.append('set-cookie', 'session=abc123; Path=/; HttpOnly');
      headers.append('set-cookie', 'theme=dark; Path=/');
      return new Response(JSON.stringify({ loggedIn: true }), { status: 200, headers });
    }
    if (url.pathname === '/cookies') {
      return Response.json({ cookie: request.headers.get('cookie') });
    }
    if (url.pathname === '/logout') {
      const headers = new Headers({ 'content-type': 'application/json' });
      headers.append('set-cookie', 'session=; Max-Age=0; Path=/');
      return new Response(JSON.stringify({ loggedOut: true }), { status: 200, headers });
    }
    if (url.pathname === '/redirect') {
      return new Response(null, {
        status: 302,
        headers: { location: '/target' },
      });
    }
    if (url.pathname === '/target') {
      return Response.json({ arrived: true });
    }
    if (url.pathname === '/big-error') {
      return new Response('E'.repeat(128 * 1024), {
        status: 500,
        headers: { 'content-type': 'text/plain' },
      });
    }
    if (url.pathname === '/call-backend') {
      const res = await env.BACKEND.fetch('http://backend/info');
      const data = await res.json();
      return Response.json({ viaServiceBinding: true, backend: data });
    }
    if (url.pathname === '/db' && request.method === 'POST') {
      const payload = await request.json();
      await env.DB.prepare('CREATE TABLE IF NOT EXISTS notes (id TEXT PRIMARY KEY, value TEXT)').run();
      await env.DB.prepare('INSERT OR REPLACE INTO notes (id, value) VALUES (?, ?)')
        .bind(payload.id, payload.value)
        .run();
      return Response.json({ saved: true, id: payload.id });
    }
    if (url.pathname === '/db' && request.method === 'GET') {
      const id = url.searchParams.get('id') || 'one';
      const row = await env.DB.prepare('SELECT id, value FROM notes WHERE id = ?').bind(id).first();
      return Response.json({ row });
    }
    return Response.json({ error: 'not_found' }, { status: 404 });
  },
};
";

const BACKEND_WORKER_JS: &str = r"
export default {
  async fetch(request) {
    const url = new URL(request.url);
    if (url.pathname === '/health') {
      return Response.json({ ok: true, worker: 'backend' });
    }
    if (url.pathname === '/info') {
      return Response.json({ from: 'backend' });
    }
    return Response.json({ error: 'not_found' }, { status: 404 });
  },
};
";

fn write_script(dir: &TempDir, name: &str, source: &str) -> PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, source).expect("write test worker script");
    path
}

#[test]
fn config_defaults_and_builders_apply() {
    let default = LocalHarnessConfig::default();
    assert_eq!(default.startup_timeout, Duration::from_secs(60));
    assert_eq!(default.request_timeout, Duration::from_secs(30));
    assert_eq!(default.poll_interval, Duration::from_millis(100));
    assert_eq!(default.shutdown_timeout, Duration::from_secs(5));
    assert_eq!(default.max_body_bytes, 8 * 1024 * 1024);
    assert_eq!(default.max_error_body_bytes, 64 * 1024);
    assert_eq!(default.max_log_tail_bytes, 64 * 1024);
    assert_eq!(default.node_binary, PathBuf::from("node"));
    assert_eq!(default.host, "127.0.0.1");
    assert_eq!(default.max_redirects, 10);
    assert!(default.enable_health_check);
    assert!(default.persist_dir.is_none());

    let custom = LocalHarnessConfig::new()
        .startup_timeout(Duration::from_secs(15))
        .request_timeout(Duration::from_secs(10))
        .poll_interval(Duration::from_millis(50))
        .shutdown_timeout(Duration::from_secs(2))
        .max_body_bytes(4096)
        .max_error_body_bytes(512)
        .max_log_tail_bytes(2048)
        .node_binary("/usr/local/bin/node")
        .miniflare_search_dir("/opt/miniflare")
        .persist_dir("/tmp/cf-persist")
        .host("127.0.0.1")
        .max_redirects(3)
        .enable_health_check(false);

    assert_eq!(custom.startup_timeout, Duration::from_secs(15));
    assert_eq!(custom.request_timeout, Duration::from_secs(10));
    assert_eq!(custom.poll_interval, Duration::from_millis(50));
    assert_eq!(custom.shutdown_timeout, Duration::from_secs(2));
    assert_eq!(custom.max_body_bytes, 4096);
    assert_eq!(custom.max_error_body_bytes, 512);
    assert_eq!(custom.max_log_tail_bytes, 2048);
    assert_eq!(custom.node_binary, PathBuf::from("/usr/local/bin/node"));
    assert_eq!(
        custom.miniflare_search_dirs,
        vec![PathBuf::from("/opt/miniflare")]
    );
    assert_eq!(custom.persist_dir, Some(PathBuf::from("/tmp/cf-persist")));
    assert_eq!(custom.max_redirects, 3);
    assert!(!custom.enable_health_check);
}

#[test]
fn worker_spec_redacts_secrets_and_maps_deployment_plan() {
    let plan = DeploymentPlan {
        worker: WorkerDeployment {
            name: "auth-core".to_string(),
            main: PathBuf::from("workers/auth-core/build/index.js"),
            compatibility_date: "2026-05-12".to_string(),
            cpu_ms: None,
        },
        bindings: vec![
            Binding::D1 {
                name: "DB".to_string(),
                database_id: "auth-db".to_string(),
            },
            Binding::DurableObject {
                name: "AUTH_STATE".to_string(),
                class_name: "AuthStateDo".to_string(),
            },
            Binding::Service {
                name: "MAILER".to_string(),
                service: "mail-worker".to_string(),
            },
            Binding::PlainText {
                name: "ENV".to_string(),
                value: "local".to_string(),
            },
        ],
        migrations: vec![
            DoMigration {
                tag: "v1".to_string(),
                new_sqlite_classes: vec!["LegacyStateDo".to_string()],
                renamed_classes: Vec::new(),
            },
            DoMigration {
                tag: "v2".to_string(),
                new_sqlite_classes: Vec::new(),
                renamed_classes: vec![("LegacyStateDo".to_string(), "AuthStateDo".to_string())],
            },
        ],
        containers: Vec::new(),
        routes: vec![Route {
            pattern: "localhost:8787/*".to_string(),
            zone: None,
        }],
        secrets: Vec::new(),
    };

    let spec = WorkerSpec::from_deployment_plan(&plan).secret("SESSION_SECRET", "super-secret");
    assert_eq!(spec.name, "auth-core");
    assert_eq!(spec.compatibility_date, "2026-05-12");
    assert_eq!(spec.d1_databases, vec![D1Binding::new("DB", "auth-db")]);
    assert_eq!(
        spec.durable_objects,
        vec![DurableObjectBinding::sqlite("AUTH_STATE", "AuthStateDo")]
    );
    assert_eq!(
        spec.service_bindings,
        vec![ServiceBinding::new("MAILER", "mail-worker")]
    );
    assert_eq!(spec.env_vars.get("ENV").map(String::as_str), Some("local"));
    assert_eq!(spec.routes, vec!["localhost:8787/*".to_string()]);

    let debug_text = format!("{spec:?}");
    assert!(!debug_text.contains("super-secret"));
    assert!(debug_text.contains("<redacted>"));
}

#[test]
fn start_rejects_invalid_configurations() {
    let _pool = initialize_pool(13, Some(3));
    let dir = TempDir::new().expect("temp dir");
    let script = write_script(&dir, "worker.mjs", BACKEND_WORKER_JS);

    block_on_future(async move {
        let empty = WorkerCluster::start(LocalHarnessConfig::default(), Vec::new()).await;
        assert!(matches!(empty, Err(LocalHarnessError::InvalidConfig { .. })));

        let bad_timeout = WorkerCluster::start(
            LocalHarnessConfig::default().startup_timeout(Duration::ZERO),
            vec![WorkerSpec::new("a").script_path(&script)],
        )
        .await;
        assert!(matches!(
            bad_timeout,
            Err(LocalHarnessError::InvalidConfig { .. })
        ));

        let missing_target = WorkerCluster::start(
            LocalHarnessConfig::default(),
            vec![WorkerSpec::new("a")
                .script_path(&script)
                .service_binding(ServiceBinding::new("MISSING", "ghost"))],
        )
        .await;
        assert!(matches!(
            missing_target,
            Err(LocalHarnessError::InvalidConfig { .. })
        ));

        let duplicate_binding = WorkerCluster::start(
            LocalHarnessConfig::default(),
            vec![WorkerSpec::new("a")
                .script_path(&script)
                .env_var("DUP", "1")
                .secret("DUP", "2")],
        )
        .await;
        assert!(matches!(
            duplicate_binding,
            Err(LocalHarnessError::InvalidConfig { .. })
        ));

        let shared_port_no_routes = WorkerCluster::start(
            LocalHarnessConfig::default(),
            vec![
                WorkerSpec::new("a").script_path(&script).port(19_991),
                WorkerSpec::new("b").script_path(&script).port(19_991),
            ],
        )
        .await;
        assert!(matches!(
            shared_port_no_routes,
            Err(LocalHarnessError::InvalidConfig { .. })
        ));

        let no_source =
            WorkerCluster::start(LocalHarnessConfig::default(), vec![WorkerSpec::new("a")]).await;
        assert!(matches!(
            no_source,
            Err(LocalHarnessError::InvalidConfig { .. })
        ));
    });
}

#[test]
fn live_cluster_supports_http_cookies_redirects_service_bindings_and_d1_restart() {
    let _pool = initialize_pool(13, Some(3));
    let dir = TempDir::new().expect("temp dir");
    let api_script = write_script(&dir, "api.mjs", API_WORKER_JS);
    let backend_script = write_script(&dir, "backend.mjs", BACKEND_WORKER_JS);

    let config = LocalHarnessConfig::default()
        .startup_timeout(Duration::from_secs(45))
        .max_error_body_bytes(1024);

    let api = WorkerSpec::new("api")
        .script_path(&api_script)
        .d1_database(D1Binding::new("DB", "harness-test-db"))
        .service_binding(ServiceBinding::new("BACKEND", "backend"))
        .env_var("APP_NAME", "local-harness-test")
        .secret("API_SECRET", "top-secret-value");

    let backend = WorkerSpec::new("backend").script_path(&backend_script);

    block_on_future(async move {
        let mut cluster = WorkerCluster::start(config, vec![api, backend])
            .await
            .expect("start local Miniflare cluster");

        let original_api_url = cluster
            .worker_url("api")
            .expect("api worker url")
            .to_string();
        assert!(cluster.worker_url("backend").is_some());
        assert!(matches!(
            cluster.client("missing"),
            Err(LocalHarnessError::UnknownWorker { .. })
        ));

        let client = cluster.client("api").expect("api client");
        verify_http_and_cookies(&client).await;
        verify_redirects_errors_and_binding(&cluster, &client).await;
        verify_d1_restart(&mut cluster, &client, &original_api_url).await;

        cluster.shutdown();
        assert!(matches!(
            cluster.client("api"),
            Err(LocalHarnessError::ClusterStopped)
        ));
    });
}

async fn verify_http_and_cookies(
    client: &foundation_deployment_cloudflare::local_harness::WorkerHttpClient,
) {
    let health = client.get("/health").await.expect("GET /health");
    assert_eq!(health.status, 200);
    let health_json: Value = health.json().expect("health json");
    assert_eq!(health_json["ok"], true);
    assert_eq!(health_json["worker"], "api");

    let login = client.get("/login").await.expect("GET /login");
    assert_eq!(login.status, 200);
    assert_eq!(login.set_cookies().len(), 2);
    assert_eq!(client.cookie("session").as_deref(), Some("abc123"));
    assert_eq!(client.cookie("theme").as_deref(), Some("dark"));

    let echo = client
        .post_json_with_headers(
            "/echo",
            &json!({ "hello": "world" }),
            &[("x-custom-header", "rust-harness")],
        )
        .await
        .expect("POST /echo");
    assert_eq!(echo.status, 200);
    let echo_json: Value = echo.json().expect("echo json");
    assert_eq!(echo_json["body"]["hello"], "world");
    assert_eq!(echo_json["customHeader"], "rust-harness");
    assert_eq!(echo_json["appName"], "local-harness-test");
    assert_eq!(echo_json["secretLoaded"], true);
    let sent_cookie = echo_json["cookie"].as_str().expect("cookie echoed");
    assert!(sent_cookie.contains("session=abc123"));
    assert!(sent_cookie.contains("theme=dark"));

    let logout = client.get("/logout").await.expect("GET /logout");
    assert_eq!(logout.status, 200);
    assert_eq!(client.cookie("session"), None);
    assert_eq!(client.cookie("theme").as_deref(), Some("dark"));

    let form = client
        .post_form("/form", &[("greeting", "hello world"), ("utf8", "café")])
        .await
        .expect("POST /form");
    assert_eq!(form.status, 200);
    let form_json: Value = form.json().expect("form json");
    assert_eq!(form_json["contentType"], "application/x-www-form-urlencoded");
    assert_eq!(form_json["body"], "greeting=hello+world&utf8=caf%C3%A9");

    let put_res = client
        .put_json("/item", &json!({ "name": "widget" }))
        .await
        .expect("PUT /item");
    assert_eq!(put_res.status, 200);
    let put_json: Value = put_res.json().expect("put json");
    assert_eq!(put_json["method"], "PUT");
    assert_eq!(put_json["body"]["name"], "widget");

    let del_res = client.delete("/item").await.expect("DELETE /item");
    assert_eq!(del_res.status, 200);
    let del_json: Value = del_res.json().expect("delete json");
    assert_eq!(del_json["deleted"], true);
}

async fn verify_redirects_errors_and_binding(
    cluster: &WorkerCluster,
    client: &foundation_deployment_cloudflare::local_harness::WorkerHttpClient,
) {
    let no_redirect_client = cluster
        .client("api")
        .expect("no redirect client")
        .follow_redirects(false);
    let redirect = no_redirect_client
        .get("/redirect")
        .await
        .expect("GET /redirect without follow");
    assert_eq!(redirect.status, 302);
    assert_eq!(redirect.location(), Some("/target"));

    let followed = client
        .get("/redirect")
        .await
        .expect("GET /redirect with follow");
    assert_eq!(followed.status, 200);
    let followed_json: Value = followed.json().expect("followed json");
    assert_eq!(followed_json["arrived"], true);

    let big_err = client.get("/big-error").await.expect("GET /big-error");
    assert_eq!(big_err.status, 500);
    assert!(big_err.body_truncated);
    assert_eq!(big_err.body.len(), 1024);

    let via_binding = client
        .get("/call-backend")
        .await
        .expect("GET /call-backend");
    assert_eq!(via_binding.status, 200);
    let binding_json: Value = via_binding.json().expect("binding json");
    assert_eq!(binding_json["viaServiceBinding"], true);
    assert_eq!(binding_json["backend"]["from"], "backend");
}

async fn verify_d1_restart(
    cluster: &mut WorkerCluster,
    client: &foundation_deployment_cloudflare::local_harness::WorkerHttpClient,
    original_api_url: &str,
) {
    let save = client
        .post_json("/db", &json!({ "id": "persist-1", "value": "survived" }))
        .await
        .expect("POST /db");
    assert_eq!(save.status, 200);

    cluster.restart().await.expect("restart cluster");
    assert_eq!(
        cluster.worker_url("api"),
        Some(original_api_url),
        "restart must preserve worker ports"
    );

    let after_restart = cluster
        .client("api")
        .expect("client after restart")
        .get("/db?id=persist-1")
        .await
        .expect("GET /db after restart");
    assert_eq!(after_restart.status, 200);
    let after_json: Value = after_restart.json().expect("db json after restart");
    assert_eq!(after_json["row"]["value"], "survived");
}
