// Tests build the effect sources on purpose (spec 84, section 6, item 2).
#![allow(clippy::disallowed_methods)]

//! `serve_with_acceptor` must set every accepted connection non-blocking
//! (issue #1455).
//!
//! WHY: the accept loop sets the *listener* non-blocking. The blanket
//! `Acceptor` impl for `TcpListener` returns the accepted `TcpStream` as the
//! kernel created it. Linux `accept(2)` does not inherit `O_NONBLOCK`, so the
//! accepted socket is blocking. The protocol detector then peeks that socket on
//! a valtron worker; with no request yet the blocking peek parks the worker
//! inside `read(2)`. A few idle keep-alive connections hold every task worker,
//! and a later request never starts.
//!
//! WHAT: open more idle keep-alive connections than the pool has task workers,
//! then send one request on a fresh connection. The request must answer.
//!
//! HOW: the test acceptor forces every accepted socket back to blocking, so
//! the regression shows on macOS as well as Linux. The pool has two task
//! workers; the test opens 100 idle connections so the oracle matches the
//! issue.

#![cfg(all(unix, not(target_family = "wasm"), feature = "multi"))]

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_core::valtron::initialize_pool;
use foundation_http::native::writer::send_text;
use foundation_http::ShutdownSignal;
use foundation_netio::native::connection::Acceptor;
use foundation_netio::netcap::{Connection, RawStream};
use foundation_netio::shared::http::{SimpleIncomingRequest, SimpleMethod};
use serial_test::serial;

use foundation_http::{
    native::serve::{Serve, ServeFactory},
    native::server::{HttpServer, ServerConfig},
    shared::{app::HttpApp, context::Ctx, serve::ConnectionResult},
};

/// The idle keep-alive connections from the issue.
const IDLE_CONNECTIONS: usize = 100;

/// An acceptor that returns every accepted socket in blocking mode, as Linux
/// `accept(2)` does. The listener itself is non-blocking.
struct BlockingAcceptor(TcpListener);

impl Acceptor for BlockingAcceptor {
    fn accept_connection(&self) -> io::Result<(Connection, SocketAddr)> {
        let (stream, addr) = self.0.accept()?;
        // Linux does not inherit the listener's non-blocking flag. Force the
        // same state here so this test fails on every host before the fix.
        stream.set_nonblocking(false)?;
        Ok((Connection::Tcp(stream), addr))
    }

    fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        self.0.set_nonblocking(nonblocking)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.0.local_addr()
    }
}

/// Immediately answers `200 OK` and keeps the connection alive.
struct EchoHandler;

impl ServeFactory for EchoHandler {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

impl Serve for EchoHandler {
    fn serve(
        &self,
        _ctx: Ctx,
        _req: SimpleIncomingRequest,
        conn: SharedByteBufferStream<RawStream>,
    ) -> ConnectionResult {
        send_text(conn, 200, "ok", &foundation_core::valtron::Ctx::host())
    }
}

/// Read whatever the server sends next (one read; the small response fits).
fn read_available(stream: &mut TcpStream, timeout: Duration) -> String {
    stream.set_read_timeout(Some(timeout)).ok();
    let mut buf = vec![0u8; 8192];
    match stream.read(&mut buf) {
        Ok(n) => String::from_utf8_lossy(&buf[..n]).into_owned(),
        Err(_) => String::new(),
    }
}

#[test]
#[serial(acceptor_nonblocking)]
fn idle_keep_alive_connections_do_not_hold_a_pool_worker() {
    // Two task workers: two blocking peeks are enough to hold the pool.
    let _pool = initialize_pool(1455, Some(3));

    let mut app = HttpApp::new_serve();
    app.route::<EchoHandler>(SimpleMethod::GET, "/echo");
    let shutdown = Arc::new(ShutdownSignal::new());

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("local_addr");
    let acceptor = BlockingAcceptor(listener);
    let server = HttpServer::with_config(
        app,
        &format!("127.0.0.1:{}", addr.port()),
        ServerConfig::defaults(),
    );
    let stop = shutdown.clone();
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        // The generic acceptor path from the issue, with blocking connections.
        server.serve_with_acceptor(&acceptor, &stop);
        let _ = done_tx.send(());
    });

    // Open the idle keep-alive connections and keep them alive. They send no
    // request, so each protocol detector peeks a socket with no data.
    let mut idle = Vec::with_capacity(IDLE_CONNECTIONS);
    for _ in 0..IDLE_CONNECTIONS {
        idle.push(TcpStream::connect(addr).expect("idle connect"));
    }
    // Give the pool time to hand every accepted connection to a worker.
    std::thread::sleep(Duration::from_millis(500));

    let mut client = TcpStream::connect(addr).expect("client connect");
    client
        .write_all(b"GET /echo HTTP/1.1\r\nHost: t\r\nConnection: close\r\n\r\n")
        .expect("write request");
    let response = read_available(&mut client, Duration::from_secs(2));
    assert!(
        response.contains("HTTP/1.1 200"),
        "an idle keep-alive connection must park, not hold a worker; got: {response:?}"
    );

    drop(idle);
    shutdown.turn_on();
    let _ = done_rx.recv_timeout(Duration::from_secs(5));
}
