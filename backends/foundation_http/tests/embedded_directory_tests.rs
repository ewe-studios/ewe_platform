// Tests build the effect sources on purpose (spec 84, section 6, item 2).
#![allow(clippy::disallowed_methods)]

use std::sync::Arc;

use foundation_http::shared::app::HttpApp;
use foundation_http::shared::context::Ctx;
use foundation_http::shared::handlers::EmbeddedDirectoryHandler;
use foundation_http::shared::serve::{ConnectionResult, ServeWriter};
use foundation_http::shared::serve_web::WebServe;
use foundation_http::shared::web_conn::{WebConn, WebConnectionResult};
use foundation_http::SimpleMethod;
use foundation_netio::shared::http::SimpleIncomingRequest;
use foundation_nostd::embeddable::{
    DataCompression, DirectoryData, EmbeddableDirectory, EmbeddedDirectory, FileInfo,
    HasCompression, StaticDirectoryData,
};

struct TestMedia;

impl HasCompression for TestMedia {
    fn compression(&self) -> DataCompression {
        DataCompression::NONE
    }
}

impl DirectoryData for TestMedia {
    const FILES_DATA: &'static [StaticDirectoryData] = &[
        (0, "", "", &[], None),
        (1, "icon.svg", "media/icon.svg", b"<svg>ok</svg>", None),
        (
            2,
            "sub/photo.png",
            "media/sub/photo.png",
            b"\x89PNG\r\n\x1a\nDATA",
            None,
        ),
        (
            3,
            "sub/app.mjs",
            "media/sub/app.mjs",
            b"export const x = 1;",
            None,
        ),
        (
            4,
            "blob.unknownext",
            "media/blob.unknownext",
            b"\x01\x02\x03",
            None,
        ),
    ];
}

impl EmbeddableDirectory for TestMedia {
    const FILES_METADATA: &'static [FileInfo] = &[
        FileInfo::create(Some(0), "", "media", "", "", "", "", "", None, None, true),
        FileInfo::create(
            Some(1),
            "",
            "icon.svg",
            "icon.svg",
            "media/icon.svg",
            "",
            "h1",
            "\"h1\"",
            Some("image/svg+xml"),
            None,
            false,
        ),
        FileInfo::create(
            Some(2),
            "",
            "photo.png",
            "sub/photo.png",
            "media/sub/photo.png",
            "",
            "h2",
            "\"h2\"",
            Some("image/png"),
            None,
            false,
        ),
        FileInfo::create(
            Some(3),
            "",
            "app.mjs",
            "sub/app.mjs",
            "media/sub/app.mjs",
            "",
            "h3",
            "\"h3\"",
            None,
            None,
            false,
        ),
        FileInfo::create(
            Some(4),
            "",
            "blob.unknownext",
            "blob.unknownext",
            "media/blob.unknownext",
            "",
            "h4",
            "\"h4\"",
            None,
            None,
            false,
        ),
    ];
}

const TEST_DIR: EmbeddedDirectory = EmbeddedDirectory::from_embedded::<TestMedia>();

fn build_request(method: SimpleMethod, url: &str) -> SimpleIncomingRequest {
    if url.contains('\\') {
        let mut req = SimpleIncomingRequest::builder()
            .with_method(method)
            .with_parsed_url("/")
            .build()
            .expect("build base test request");
        req.request_url = foundation_netio::shared::http::SimpleUrl::url_only(url.to_owned());
        return req;
    }
    SimpleIncomingRequest::builder()
        .with_method(method)
        .with_parsed_url(url)
        .build()
        .expect("build test request")
}

#[test]
fn serve_writer_serves_assets_headers_head_misses_and_rejects_traversal() {
    let handler = EmbeddedDirectoryHandler::from_embedded::<TestMedia>("/explorer-media/")
        .with_header("Cache-Control", "public, max-age=3600");
    let ctx = Ctx::host();

    // 200 OK with SVG MIME type and Cache-Control
    let mut out = Vec::new();
    let res = handler.serve_writer(
        &ctx,
        build_request(SimpleMethod::GET, "/explorer-media/icon.svg"),
        &mut out,
    );
    assert!(matches!(res, ConnectionResult::Keep));
    let wire = String::from_utf8_lossy(&out);
    assert!(wire.starts_with("HTTP/1.1 200"), "{wire}");
    assert!(
        wire.to_ascii_lowercase()
            .contains("content-type: image/svg+xml"),
        "{wire}"
    );
    assert!(
        wire.to_ascii_lowercase()
            .contains("cache-control: public, max-age=3600"),
        "{wire}"
    );
    assert!(wire.ends_with("<svg>ok</svg>"), "{wire}");

    // .mjs uses foundation_netio mime table and strips query string
    let mut out = Vec::new();
    let _ = handler.serve_writer(
        &ctx,
        build_request(SimpleMethod::GET, "/explorer-media/sub/app.mjs?v=2"),
        &mut out,
    );
    let wire = String::from_utf8_lossy(&out);
    assert!(wire.starts_with("HTTP/1.1 200"), "{wire}");
    assert!(
        wire.to_ascii_lowercase()
            .contains("content-type: text/javascript"),
        "{wire}"
    );

    // Unknown extension falls back to application/octet-stream
    let mut out = Vec::new();
    let _ = handler.serve_writer(
        &ctx,
        build_request(SimpleMethod::GET, "/explorer-media/blob.unknownext"),
        &mut out,
    );
    let wire = String::from_utf8_lossy(&out);
    assert!(wire.starts_with("HTTP/1.1 200"), "{wire}");
    assert!(
        wire.to_ascii_lowercase()
            .contains("content-type: application/octet-stream"),
        "{wire}"
    );

    // HEAD returns Content-Length without body
    let mut out = Vec::new();
    let _ = handler.serve_writer(
        &ctx,
        build_request(SimpleMethod::HEAD, "/explorer-media/icon.svg"),
        &mut out,
    );
    let wire = String::from_utf8_lossy(&out);
    assert!(wire.starts_with("HTTP/1.1 200"), "{wire}");
    assert!(
        wire.to_ascii_lowercase().contains("content-length: 13"),
        "{wire}"
    );
    assert!(wire.ends_with("\r\n\r\n"), "{wire}");

    // Misses -> 404
    for missing in [
        "/explorer-media/missing.png",
        "/explorer-media/",
        "/explorer-media",
        "/explorer-media-other/icon.svg",
    ] {
        let mut out = Vec::new();
        let _ = handler.serve_writer(&ctx, build_request(SimpleMethod::GET, missing), &mut out);
        let wire = String::from_utf8_lossy(&out);
        assert!(wire.starts_with("HTTP/1.1 404"), "{missing}: {wire}");
    }

    // Path traversal -> 403
    for bad in [
        "/explorer-media/../secret.txt",
        "/explorer-media/sub/../../secret.txt",
        "/explorer-media/sub\\photo.png",
    ] {
        let mut out = Vec::new();
        let _ = handler.serve_writer(&ctx, build_request(SimpleMethod::GET, bad), &mut out);
        let wire = String::from_utf8_lossy(&out);
        assert!(wire.starts_with("HTTP/1.1 403"), "{bad}: {wire}");
    }
}

#[test]
fn web_serve_and_scoped_directory_work_together() {
    let handler = EmbeddedDirectoryHandler::new(TEST_DIR.scoped("sub"), "/assets/")
        .with_header("X-Scope", "sub");

    let mut app = HttpApp::<Arc<dyn WebServe>>::new_web();
    app.router
        .at("/assets/*", foundation_http::get(handler.clone()))
        .expect("register web route");
    assert!(app
        .router
        .dispatch(&SimpleMethod::GET, "/assets/photo.png")
        .is_some());

    let ctx = Ctx::host();
    let mut conn = WebConn::new();
    let res = futures_lite_block(handler.serve_web(
        ctx.clone(),
        build_request(SimpleMethod::GET, "/assets/photo.png"),
        &mut conn,
    ));
    assert!(matches!(res, WebConnectionResult::Ok));
    assert_eq!(conn.status, 200);
    assert!(conn
        .headers
        .iter()
        .any(|(k, v)| k == "content-type" && v == "image/png"));
    assert!(conn
        .headers
        .iter()
        .any(|(k, v)| k == "x-scope" || (k == "X-Scope" && v == "sub")));
    assert_eq!(
        conn.body.as_deref(),
        Some(b"\x89PNG\r\n\x1a\nDATA".as_slice())
    );

    // Sibling file outside `sub` scope returns 404.
    let mut conn = WebConn::new();
    let _ = futures_lite_block(handler.serve_web(
        ctx.clone(),
        build_request(SimpleMethod::GET, "/assets/icon.svg"),
        &mut conn,
    ));
    assert_eq!(conn.status, 404);

    // Traversal returns 403.
    let mut conn = WebConn::new();
    let _ = futures_lite_block(handler.serve_web(
        ctx,
        build_request(SimpleMethod::GET, "/assets/../icon.svg"),
        &mut conn,
    ));
    assert_eq!(conn.status, 403);
}

#[cfg(all(feature = "wasm-test", feature = "wasm-bindgen-http"))]
#[test]
fn cf_serve_resolves_full_url_and_serves_embedded_assets() {
    use foundation_http::wasm::cf_conn::{CfConn, CfConnectionResult};
    use foundation_http::wasm::serve_cf::CfServe;

    let handler = EmbeddedDirectoryHandler::new(TEST_DIR, "/explorer-media");
    let mut app = HttpApp::<Arc<dyn CfServe>>::new_cf();
    app.router
        .at("/explorer-media/*", foundation_http::get(handler.clone()))
        .expect("register cf route");
    assert!(app
        .router
        .dispatch(&SimpleMethod::GET, "/explorer-media/icon.svg")
        .is_some());

    let ctx = Ctx::host();
    let mut conn = CfConn::new();
    let req = build_request(
        SimpleMethod::GET,
        "https://worker.example.com/explorer-media/icon.svg?v=1",
    );
    let res = futures_lite_block(handler.serve_cf(ctx, req, &mut conn));
    assert!(matches!(res, CfConnectionResult::Ok));
    assert_eq!(conn.status, 200);
    assert_eq!(conn.body.as_deref(), Some(b"<svg>ok</svg>".as_slice()));
}

#[cfg(all(feature = "multi", unix))]
mod native_loopback_tests {
    use super::*;
    use foundation_core::valtron::initialize_pool;
    use foundation_http::native::serve::Serve;
    use foundation_http::native::server::{HttpServer, KeepAliveConfig, ServerConfig};
    use foundation_http::{get, ShutdownSignal};
    use serial_test::serial;
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::time::Duration;

    fn send_http(addr: std::net::SocketAddr, method: &str, path: &str) -> (String, Vec<u8>) {
        let mut stream = TcpStream::connect(addr).expect("connect");
        stream
            .write_all(format!("{method} {path} HTTP/1.1\r\nHost: t\r\n\r\n").as_bytes())
            .expect("write");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("timeout");
        let mut acc = Vec::new();
        let mut buf = [0u8; 4096];
        let head_end = loop {
            if let Some(pos) = acc.windows(4).position(|w| w == b"\r\n\r\n") {
                break pos;
            }
            let n = stream.read(&mut buf).expect("read head");
            assert!(n > 0, "eof before head");
            acc.extend_from_slice(&buf[..n]);
        };
        let head = String::from_utf8_lossy(&acc[..head_end]).to_string();
        let mut body = acc[head_end + 4..].to_vec();
        let content_len = head
            .lines()
            .find_map(|l| {
                let (k, v) = l.split_once(':')?;
                k.eq_ignore_ascii_case("content-length")
                    .then(|| v.trim().parse::<usize>().expect("len"))
            })
            .unwrap_or(0);
        if method != "HEAD" {
            while body.len() < content_len {
                let n = stream.read(&mut buf).expect("read body");
                assert!(n > 0, "eof before body");
                body.extend_from_slice(&buf[..n]);
            }
        }
        (head, body)
    }

    #[test]
    #[foundation_macros::timeout(30_000)]
    #[serial(http_test)]
    fn native_server_serves_embedded_directory_over_tcp() {
        let _pool = initialize_pool(310, Some(2));
        let mut app = HttpApp::<Arc<dyn Serve>>::new_serve();
        app.router
            .at(
                "/explorer-media/*",
                get(EmbeddedDirectoryHandler::new(TEST_DIR, "/explorer-media/")
                    .with_header("Cache-Control", "public, max-age=60")),
            )
            .expect("register route");
        app.router
            .at(
                "/scoped/*",
                get(EmbeddedDirectoryHandler::new(
                    TEST_DIR.scoped("sub"),
                    "/scoped/",
                )),
            )
            .expect("register scoped route");

        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let shutdown = Arc::new(ShutdownSignal::new());
        let shutdown_thread = shutdown.clone();
        let server = HttpServer::with_config(
            app,
            &format!("127.0.0.1:{}", addr.port()),
            ServerConfig::defaults().with_keep_alive(
                KeepAliveConfig::defaults().with_idle_timeout(Duration::from_secs(5)),
            ),
        );
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            server.serve_with_listener(&listener, &shutdown_thread);
            let _ = done_tx.send(());
        });

        let (head, body) = send_http(addr, "GET", "/explorer-media/sub/photo.png?cache=1");
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        assert!(head
            .to_ascii_lowercase()
            .contains("content-type: image/png"));
        assert!(head
            .to_ascii_lowercase()
            .contains("cache-control: public, max-age=60"));
        assert_eq!(body, b"\x89PNG\r\n\x1a\nDATA");

        let (head, body) = send_http(addr, "GET", "/scoped/app.mjs");
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        assert!(head
            .to_ascii_lowercase()
            .contains("content-type: text/javascript"));
        assert_eq!(body, b"export const x = 1;");

        let (head, _) = send_http(addr, "GET", "/scoped/icon.svg");
        assert!(head.starts_with("HTTP/1.1 404"), "{head}");

        let (head, _) = send_http(addr, "GET", "/explorer-media/../secret.txt");
        assert!(head.starts_with("HTTP/1.1 403"), "{head}");

        let (head, _) = send_http(addr, "GET", "/explorer-media/nope.svg");
        assert!(head.starts_with("HTTP/1.1 404"), "{head}");

        shutdown.turn_on();
        let _ = done_rx.recv_timeout(Duration::from_secs(3));
    }
}

fn futures_lite_block<F: std::future::Future>(fut: F) -> F::Output {
    use std::pin::pin;
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    fn noop(_: *const ()) {}
    fn clone(p: *const ()) -> RawWaker {
        RawWaker::new(p, &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut fut = pin!(fut);
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("embedded directory handler future yielded Pending"),
    }
}
