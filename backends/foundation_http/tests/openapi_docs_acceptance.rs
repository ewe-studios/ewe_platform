//! Executable acceptance specification for `foundation_http` OpenAPI interactive docs.

use std::sync::Arc;

use foundation_http::shared::app::HttpApp;
use foundation_http::shared::context::Ctx;
use foundation_http::shared::openapi_docs::{DocsUi, OpenApiConfig, OpenApiDocsHandler};
use foundation_http::shared::serve::{ConnectionResult, ServeWriter};
use foundation_http::shared::serve_web::WebServe;
use foundation_http::shared::web_conn::{WebConn, WebConnectionResult};
use foundation_http::{SimpleIncomingRequest, SimpleMethod};

fn make_request(method: SimpleMethod, path: &str) -> SimpleIncomingRequest {
    SimpleIncomingRequest::builder()
        .with_method(method)
        .with_parsed_url(path)
        .build()
        .expect("build request")
}

fn dispatch_writer(app: &HttpApp<Arc<dyn ServeWriter>>, path: &str) -> (u16, String) {
    let router = app.router();
    let Some(handler) = router
        .read()
        .expect("router read")
        .dispatch(&SimpleMethod::GET, path)
    else {
        return (404, "Not Found".to_string());
    };
    let req = make_request(SimpleMethod::GET, path);
    let mut buf = Vec::new();
    let res = handler.serve_writer(app.context(), req, &mut buf);
    assert!(
        matches!(res, ConnectionResult::Keep),
        "expected ConnectionResult::Keep"
    );
    let raw = String::from_utf8_lossy(&buf).into_owned();
    let status = raw
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(0);
    (status, raw)
}

fn dispatch_web(app: &HttpApp<Arc<dyn WebServe>>, path: &str) -> (u16, String, String) {
    let router = app.router();
    let Some(handler) = router
        .read()
        .expect("router read")
        .dispatch(&SimpleMethod::GET, path)
    else {
        return (404, "text/plain".to_string(), "Not Found".to_string());
    };
    let req = make_request(SimpleMethod::GET, path);
    let mut conn = WebConn::new();
    let res = smol::block_on(handler.serve_web(app.context().clone(), req, &mut conn));
    assert!(
        matches!(res, WebConnectionResult::Ok),
        "expected WebConnectionResult::Ok"
    );
    let content_type = conn
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
        .map_or_else(String::new, |(_, v)| v.clone());
    let body = String::from_utf8_lossy(&conn.body.unwrap_or_default()).into_owned();
    (conn.status, content_type, body)
}

const SAMPLE_SPEC: &str = r#"{"openapi":"3.1.0","info":{"title":"Acme API","version":"1.0.0"},"paths":{}}"#;

#[test]
fn writer_app_serves_openapi_json_and_scalar_ui() {
    let mut app = HttpApp::new_writer();
    let config = OpenApiConfig::new("Acme API", "1.0.0").with_ui(DocsUi::Scalar);
    app.enable_openapi(SAMPLE_SPEC, config)
        .expect("mount openapi");

    let (spec_status, spec_raw) = dispatch_writer(&app, "/openapi.json");
    assert_eq!(spec_status, 200);
    assert!(spec_raw.contains("application/json"));
    assert!(spec_raw.contains("\"openapi\":\"3.1.0\""));

    let (docs_status, docs_raw) = dispatch_writer(&app, "/docs");
    assert_eq!(docs_status, 200);
    assert!(docs_raw.contains("text/html"));
    assert!(docs_raw.contains("@scalar/api-reference"));
    assert!(docs_raw.contains("/openapi.json"));
}

#[test]
fn web_app_serves_swagger_ui_when_selected() {
    let mut app = HttpApp::new_web();
    let config = OpenApiConfig::new("Acme Web API", "2.0.0")
        .with_spec_path("/api/spec.json")
        .with_docs_path("/api/docs")
        .with_ui(DocsUi::Swagger);
    app.enable_openapi(SAMPLE_SPEC, config)
        .expect("mount openapi");

    let (spec_status, spec_ct, spec_body) = dispatch_web(&app, "/api/spec.json");
    assert_eq!(spec_status, 200);
    assert!(spec_ct.contains("application/json"));
    assert!(spec_body.contains("Acme API"));

    let (docs_status, docs_ct, docs_body) = dispatch_web(&app, "/api/docs");
    assert_eq!(docs_status, 200);
    assert!(docs_ct.contains("text/html"));
    assert!(docs_body.contains("SwaggerUIBundle"));
    assert!(docs_body.contains("/api/spec.json"));
}

#[test]
fn disabled_ui_returns_404_for_docs_while_spec_returns_200() {
    let mut app = HttpApp::new_web();
    let config = OpenApiConfig::new("Spec Only", "1.0.0").with_ui(DocsUi::None);
    app.enable_openapi(SAMPLE_SPEC, config)
        .expect("mount openapi");

    let (spec_status, _, _) = dispatch_web(&app, "/openapi.json");
    assert_eq!(spec_status, 200);

    let (docs_status, _, _) = dispatch_web(&app, "/docs");
    assert_eq!(docs_status, 404);
}

#[test]
fn access_guard_blocks_unauthorized_requests_with_403() {
    let mut app = HttpApp::new_web();
    let config = OpenApiConfig::new("Protected API", "1.0.0").with_allow(|_ctx: &Ctx, req| {
        req.request_url.url.contains("token=secret")
    });
    app.enable_openapi(SAMPLE_SPEC, config)
        .expect("mount openapi");

    let (denied_status, _, _) = dispatch_web(&app, "/openapi.json");
    assert_eq!(denied_status, 403);

    let (allowed_status, _, body) = dispatch_web(&app, "/openapi.json?token=secret");
    assert_eq!(allowed_status, 200);
    assert!(body.contains("3.1.0"));
}

#[test]
fn native_serve_app_mounts_openapi_docs_handler() {
    let mut app = HttpApp::new_serve();
    let config = OpenApiConfig::new("Native API", "1.0.0").with_ui(DocsUi::Scalar);
    app.enable_openapi(SAMPLE_SPEC, config)
        .expect("mount openapi on native HttpApp");

    let router = app.router();
    let guard = router.read().expect("router read");
    assert!(guard.dispatch(&SimpleMethod::GET, "/openapi.json").is_some());
    assert!(guard.dispatch(&SimpleMethod::GET, "/docs").is_some());

    let handler = OpenApiDocsHandler::new(SAMPLE_SPEC, OpenApiConfig::new("Native <API>", "1.0.0"));
    let html = handler.render_docs_html().expect("scalar html");
    assert!(html.contains("Native &lt;API&gt;"));
}
