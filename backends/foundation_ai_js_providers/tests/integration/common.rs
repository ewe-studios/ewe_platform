//! Shared local loopback HTTP server and resource reclamation helpers for V8 integration tests.

use std::future::poll_fn;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::Poll;
use std::thread::JoinHandle;

use foundation_ai_js_providers::{JsExecutionStream, ResourceSnapshot};

/// Parsed HTTP/1.1 request observed by the local loopback test server.
#[derive(Debug, Clone)]
pub struct IncomingRequest {
    pub path: String,
    pub headers: Vec<(String, String)>,
}

/// Minimal HTTP/1.1 response sent by the local loopback test server.
#[derive(Debug, Clone)]
pub struct TestHttpResponse {
    pub status_line: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl TestHttpResponse {
    #[must_use]
    pub fn ok_json(body: impl Into<String>) -> Self {
        Self {
            status_line: "200 OK".to_string(),
            headers: vec![("Content-Type".to_string(), "application/json".to_string())],
            body: body.into(),
        }
    }

    #[must_use]
    pub fn redirect_302(location: impl Into<String>) -> Self {
        Self {
            status_line: "302 Found".to_string(),
            headers: vec![("Location".to_string(), location.into())],
            body: String::new(),
        }
    }
}

/// Real local loopback TCP HTTP/1.1 server bound to `127.0.0.1:0`.
pub struct LoopbackHttpServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    hit_count: Arc<AtomicUsize>,
    handle: Option<JoinHandle<()>>,
}

impl LoopbackHttpServer {
    /// Spawns a local loopback server that handles requests until dropped.
    pub fn spawn(
        handler: impl Fn(IncomingRequest) -> TestHttpResponse + Send + Sync + 'static,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind 127.0.0.1:0");
        let addr = listener.local_addr().expect("local_addr");
        let stop = Arc::new(AtomicBool::new(false));
        let hit_count = Arc::new(AtomicUsize::new(0));
        let stop_flag = Arc::clone(&stop);
        let hits = Arc::clone(&hit_count);
        let handler = Arc::new(handler);

        let handle = std::thread::Builder::new()
            .name(format!("ewe-test-http-{}", addr.port()))
            .spawn(move || {
                while let Ok((stream, _peer)) = listener.accept() {
                    if stop_flag.load(Ordering::SeqCst) {
                        break;
                    }
                    let h = Arc::clone(&handler);
                    let c = Arc::clone(&hits);
                    std::thread::spawn(move || {
                        handle_connection(stream, &*h, &c);
                    });
                }
            })
            .expect("spawn loopback http server");

        Self {
            addr,
            stop,
            hit_count,
            handle: Some(handle),
        }
    }

    #[must_use]
    pub const fn port(&self) -> u16 {
        self.addr.port()
    }

    #[must_use]
    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.addr.port())
    }

    #[must_use]
    pub fn hits(&self) -> usize {
        self.hit_count.load(Ordering::SeqCst)
    }
}

impl Drop for LoopbackHttpServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Unblock blocking accept() cleanly with a single local connection.
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn handle_connection(
    mut stream: TcpStream,
    handler: &(dyn Fn(IncomingRequest) -> TestHttpResponse + Send + Sync),
    hits: &AtomicUsize,
) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    if buf.is_empty() {
        return;
    }

    hits.fetch_add(1, Ordering::SeqCst);
    let text = String::from_utf8_lossy(&buf);
    let head = text.split("\r\n\r\n").next().unwrap_or("");
    let mut lines = head.split("\r\n");
    let req_line = lines.next().unwrap_or("");
    let path = req_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .to_string();
    let mut headers = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }

    let resp = handler(IncomingRequest { path, headers });
    let mut raw = format!(
        "HTTP/1.1 {}\r\nContent-Length: {}\r\nConnection: close\r\n",
        resp.status_line,
        resp.body.len()
    );
    for (k, v) in resp.headers {
        raw.push_str(&k);
        raw.push_str(": ");
        raw.push_str(&v);
        raw.push_str("\r\n");
    }
    raw.push_str("\r\n");
    raw.push_str(&resp.body);
    let _ = stream.write_all(raw.as_bytes());
    let _ = stream.flush();
}

/// Awaits zero-leak V8 isolate reclamation without polling or sleeping.
pub async fn wait_for_reclaim(stream: &JsExecutionStream) -> ResourceSnapshot {
    poll_fn(|cx| {
        let snap = stream.resource_snapshot();
        if snap.isolate_reclaimed && snap.active_executions == 0 {
            Poll::Ready(snap)
        } else {
            stream.channel().register_consumer_waker(cx.waker().clone());
            let snap = stream.resource_snapshot();
            if snap.isolate_reclaimed && snap.active_executions == 0 {
                Poll::Ready(snap)
            } else {
                Poll::Pending
            }
        }
    })
    .await
}

/// Awaits reclamation of one specific execution when other executions may still be active.
pub async fn wait_for_isolate_reclaimed(stream: &JsExecutionStream) -> ResourceSnapshot {
    poll_fn(|cx| {
        let snap = stream.resource_snapshot();
        if snap.isolate_reclaimed {
            Poll::Ready(snap)
        } else {
            stream.channel().register_consumer_waker(cx.waker().clone());
            let snap = stream.resource_snapshot();
            if snap.isolate_reclaimed {
                Poll::Ready(snap)
            } else {
                Poll::Pending
            }
        }
    })
    .await
}
