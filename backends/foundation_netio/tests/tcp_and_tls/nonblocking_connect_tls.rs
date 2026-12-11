//! Non-blocking TCP connect and TLS handshake (feature 04) regression tests.
//!
//! WHY: opening an HTTP connection used to block a valtron worker for the whole
//! TCP connect (`TcpStream::connect_timeout`). A dead or slow host held a worker,
//! and with only two task workers on the pool that starved every other task. The
//! TLS handshake also ran in place. Feature 04 makes the connect and the rustls
//! handshake park on socket readiness, bounded by the connect deadline.
//!
//! WHAT: these tests pin the non-blocking behaviour and the error kinds.
//!
//! HOW: a `Ticker` task on the same pool is the canary — it can only tick while
//! at least one worker is free. Two blackhole connects saturate the two task
//! workers, so a blocking connect starves the ticker and a parking one does not.
//! A mocked DNS resolver keeps the tests off the real network.

use std::io::{Read, Write};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use foundation_context::Ctx;
use foundation_core::url::Uri;
use foundation_core::valtron::{self, valtron_test, Stream, TaskIterator, TaskStatus};
use foundation_netio::http::{ConnectionPool, HttpConnectionPool, HttpExchangeTask};
use foundation_netio::shared::client::request_task::{HttpExchange, HttpExchangePending};
use foundation_netio::shared::client::{ClientConfig, MockDnsResolver, PreparedRequest};
use foundation_netio::shared::http::{
    Extensions, HttpClientError, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod, Status,
};

/// A plain GET with no body.
fn get(url: &str) -> PreparedRequest {
    let uri = Uri::parse(url).expect("uri");
    // HTTP/1.1 requires at least one header; `Host` is mandatory on requests.
    let mut headers = SimpleHeaders::new();
    headers.insert(
        SimpleHeader::HOST,
        vec![uri.host_str().unwrap_or_else(|| "localhost".to_string())],
    );
    PreparedRequest {
        method: SimpleMethod::GET,
        url: uri,
        headers,
        body: SendSafeBody::None,
        extensions: Extensions::new(),
        body_readiness: None,
    }
}

/// A valtron task that ticks every 10 ms and counts how many times it ran.
///
/// It needs a task worker to run. If clients held every worker in a blocking
/// connect, it could not tick until their connects timed out.
struct Ticker {
    ticks: Arc<AtomicUsize>,
}

impl TaskIterator for Ticker {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<(), ()>> {
        self.ticks.fetch_add(1, Ordering::SeqCst);
        Some(TaskStatus::Delayed(Duration::from_millis(10)))
    }
}

/// Drain an exchange that must fail, and return the boxed error.
fn drain_error(
    stream: impl Iterator<Item = Stream<HttpExchange, HttpExchangePending>>,
) -> Arc<dyn std::error::Error + Send + Sync + 'static> {
    for item in stream {
        match item {
            Stream::Next(HttpExchange::Failed(err)) => return err,
            Stream::Next(HttpExchange::Head { .. }) => panic!("expected a failure, got a head"),
            Stream::Next(HttpExchange::BodyChunk(_)) => panic!("expected a failure, got a body"),
            _ => {}
        }
    }
    panic!("exchange ended without a failure");
}

/// Drain an exchange that must succeed, and return (status, body).
fn drain_ok(
    stream: impl Iterator<Item = Stream<HttpExchange, HttpExchangePending>>,
) -> (Status, Vec<u8>) {
    let mut status = None;
    let mut body = Vec::new();
    for item in stream {
        match item {
            Stream::Next(HttpExchange::Head { status: s, .. }) => status = Some(s),
            Stream::Next(HttpExchange::BodyChunk(b)) => body.extend_from_slice(&b),
            Stream::Next(HttpExchange::Failed(err)) => panic!("exchange failed: {err}"),
            _ => {}
        }
    }
    (status.expect("a response head"), body)
}

fn http_error<'a>(err: &'a (dyn std::error::Error + Send + Sync + 'static)) -> &'a HttpClientError {
    err.downcast_ref::<HttpClientError>()
        .expect("the boxed error is an HttpClientError")
}

fn expect_timeout(err: &Arc<dyn std::error::Error + Send + Sync + 'static>) {
    let kind = http_error(err.as_ref());
    assert!(
        matches!(kind, HttpClientError::ConnectionTimeout(_)),
        "expected ConnectionTimeout, got {kind:?}"
    );
}

fn expect_refused(err: &Arc<dyn std::error::Error + Send + Sync + 'static>) {
    let kind = http_error(err.as_ref());
    match kind {
        HttpClientError::IoError(io) => assert_eq!(
            io.kind(),
            std::io::ErrorKind::ConnectionRefused,
            "expected ConnectionRefused, got {io:?}"
        ),
        other => panic!("expected IoError(ConnectionRefused), got {other:?}"),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Non-blocking TCP connect
// ─────────────────────────────────────────────────────────────────────────────

/// A local TCP listener that never answers a new connect.
///
/// WHY: a test needs a dial that never completes, on any host network. An
/// address such as `10.255.255.1` depends on the network: a sandbox may refuse
/// it at once. A listener with a full accept queue does not depend on it.
///
/// HOW: the listener has a backlog of zero and nothing calls `accept`. Some
/// non-blocking connects fill the queue. On Linux the kernel then drops each
/// new SYN, so the next connect hangs and retries until its deadline. The
/// constructor proves this with a probe connect.
///
/// Some hosts (macOS) do not drop the SYN: the accept queue accepts more
/// connects, or the probe gets `ECONNRESET`. The helper then returns `None`,
/// and the test prints a skip line (#485). A wrong result cannot pass: the
/// probe must time out.
struct FullBacklogListener {
    addr: SocketAddr,
    _listener: socket2::Socket,
    _fillers: Vec<socket2::Socket>,
}

impl FullBacklogListener {
    /// A full listener, or `None` when this host cannot make a hanging dial.
    fn new() -> Option<Self> {
        // Linux fills at once with 8. macOS may accept far more.
        for fillers in [8_usize, 64, 256] {
            if let Some(listener) = Self::try_with(fillers) {
                return Some(listener);
            }
        }
        None
    }

    fn try_with(filler_count: usize) -> Option<Self> {
        let listener = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::STREAM, None)
            .expect("create the listener socket");
        let any: SocketAddr = "127.0.0.1:0".parse().expect("loopback addr");
        listener.bind(&any.into()).expect("bind");
        listener.listen(0).expect("listen");
        let addr = listener
            .local_addr()
            .expect("local addr")
            .as_socket()
            .expect("an inet address");

        // Fill the accept queue. The sockets stay open so the queue stays full.
        let mut fillers = Vec::new();
        for _ in 0..filler_count {
            let filler = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::STREAM, None)
                .expect("create a filler socket");
            filler.set_nonblocking(true).expect("non-blocking filler");
            // `EINPROGRESS` or an immediate success are both fine here.
            let _ = filler.connect(&addr.into());
            fillers.push(filler);
        }
        std::thread::sleep(Duration::from_millis(200));

        // Probe: the next connect must not complete.
        let probe = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::STREAM, None)
            .expect("create the probe socket");
        let probe_result = probe.connect_timeout(&addr.into(), Duration::from_millis(300));
        let hangs = matches!(
            probe_result.as_ref().err().map(std::io::Error::kind),
            Some(std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock)
        );
        if !hangs {
            return None;
        }

        Some(Self {
            addr,
            _listener: listener,
            _fillers: fillers,
        })
    }

    fn addr(&self) -> SocketAddr {
        self.addr
    }
}

/// Connect to a listener that never answers with a 2 s deadline, while a ticker on the
/// same pool needs a worker every 10 ms.
///
/// Two connects saturate the two task workers: a blocking connect on each leaves
/// no worker for the ticker. With readiness parking both connects free their
/// workers, so the ticker keeps ticking and each connect ends at the deadline.
/// The threshold is far below the ideal 200 ticks because 10 ms timers oversleep
/// on macOS runners. A held worker still gives near zero ticks, so the test keeps
/// its signal.
#[valtron_test(seed = 30_001, threads = 4, timeout = 60_000)]
fn connect_to_blackhole_does_not_hold_a_worker() {
    // A local listener whose accept queue is full never answers a new connect:
    // the kernel drops the SYN, so the dial hangs until the client's own
    // deadline. This does not depend on the host network (issue #485).
    let Some(blackhole_listener) = FullBacklogListener::new() else {
        eprintln!("skipped: this host cannot make a hanging dial (#485)");
        return;
    };
    let blackhole: SocketAddr = blackhole_listener.addr();
    let blackhole_url = format!("http://blackhole.test:{}/", blackhole.port());
    let resolver = MockDnsResolver::new().with_response("blackhole.test", vec![blackhole]);
    let pool = Arc::new(HttpConnectionPool::new(ConnectionPool::default(), resolver));
    let config = ClientConfig::default().with_connect_timeout(Duration::from_secs(2));

    let started = Instant::now();

    // Submit the two connects first so they take both workers, then the ticker.
    let conn_a = valtron::execute(
        HttpExchangeTask::new(get(&blackhole_url), 0, pool.clone(), config.clone()),
        None,
    )
    .expect("execute connect a");
    let conn_b = valtron::execute(
        HttpExchangeTask::new(get(&blackhole_url), 0, pool.clone(), config.clone()),
        None,
    )
    .expect("execute connect b");

    let ticks = Arc::new(AtomicUsize::new(0));
    let ticker = valtron::execute(
        Ticker {
            ticks: ticks.clone(),
        },
        None,
    )
    .expect("execute ticker");

    expect_timeout(&drain_error(conn_a));
    expect_timeout(&drain_error(conn_b));

    drop(ticker);
    let elapsed = started.elapsed();
    drop(blackhole_listener);

    let tick_count = ticks.load(Ordering::SeqCst);
    assert!(
        tick_count >= 50,
        "the ticker ran only {tick_count} times in {elapsed:?}: a connect held a worker"
    );
    assert!(
        (Duration::from_millis(1500)..Duration::from_millis(3000)).contains(&elapsed),
        "connect ended after {elapsed:?}; expected the 2 s deadline"
    );
}

/// A closed local port refuses at once; the error keeps `ConnectionRefused`.
#[valtron_test(seed = 30_002, threads = 4, timeout = 60_000)]
fn connect_refused_reports_refused() {
    // Bind, learn the port, drop: the port is closed (nothing listens), so a
    // connect gets an immediate `ECONNREFUSED`.
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.local_addr().expect("addr").port()
    };

    let resolver = MockDnsResolver::new().with_response(
        "refused.test",
        vec![SocketAddr::new(
            "127.0.0.1".parse().expect("loopback"),
            port,
        )],
    );
    let pool = Arc::new(HttpConnectionPool::new(ConnectionPool::default(), resolver));
    let config = ClientConfig::default();

    let stream = valtron::execute(
        HttpExchangeTask::new(
            get(&format!("http://refused.test:{port}/")),
            0,
            pool,
            config,
        ),
        None,
    )
    .expect("execute");

    expect_refused(&drain_error(stream));
}

// ─────────────────────────────────────────────────────────────────────────────
// Non-blocking TLS handshake
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "ssl-rustls")]
mod tls {
    use super::*;
    use foundation_netio::netcap::connection::Connection;
    use foundation_netio::netcap::ssl::SSLAcceptor;
    use foundation_testing::http::{test_tls_connector, TestHttpsServer};
    use zeroize::Zeroizing;

    fn fixture(name: &str) -> Vec<u8> {
        let path = format!(
            "{}/tests/tcp_and_tls/fixtures/{name}",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read(path).expect("read TLS fixture")
    }

    /// Serve one HTTP/1.1 GET over an already-negotiated TLS stream.
    fn serve_http(mut stream: impl Read + Write) {
        let mut buf = [0u8; 4096];
        let mut seen = Vec::new();
        while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = stream.read(&mut buf).expect("server read request head");
            assert!(n > 0, "client closed before sending its head");
            seen.extend_from_slice(&buf[..n]);
        }
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
            .expect("write reply");
        stream.flush().expect("flush reply");
    }

    /// A slow server stalls 500 ms before answering the `ClientHello`. The client
    /// must park (not hold a worker) and still finish the handshake.
    /// The threshold is far below the ideal tick count because 10 ms timers
    /// oversleep on macOS runners. A held worker still gives near zero ticks.
    #[valtron_test(seed = 30_003, threads = 4, timeout = 60_000)]
    fn tls_handshake_waits_on_slow_server() {
        let acceptor =
            SSLAcceptor::from_pem(fixture("cert.pem"), Zeroizing::new(fixture("key.pem")))
                .expect("acceptor");

        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        std::thread::spawn(move || {
            let (socket, _) = listener.accept().expect("accept");
            // Stall before answering the ClientHello so the client's handshake parks.
            std::thread::sleep(Duration::from_millis(500));
            let tls = acceptor
                .accept(Connection::Tcp(socket))
                .expect("tls accept");
            serve_http(tls);
        });

        // The client trusts the same self-signed fixture (foundation_testing's
        // embedded cert is byte-identical to tests/tcp_and_tls/fixtures/cert.pem).
        let resolver = MockDnsResolver::new().with_response(
            "localhost",
            vec![SocketAddr::new(
                "127.0.0.1".parse().expect("loopback"),
                addr.port(),
            )],
        );
        let pool = Arc::new(
            HttpConnectionPool::new(ConnectionPool::default(), resolver)
                .with_tls_connector(test_tls_connector()),
        );

        let started = Instant::now();
        let ticks = Arc::new(AtomicUsize::new(0));
        let ticker = valtron::execute(
            Ticker {
                ticks: ticks.clone(),
            },
            None,
        )
        .expect("ticker");

        let (status, body) = drain_ok(
            valtron::execute(
                HttpExchangeTask::new(
                    get(&format!("https://localhost:{}/slow", addr.port())),
                    0,
                    pool,
                    ClientConfig::default(),
                ),
                None,
            )
            .expect("execute"),
        );

        drop(ticker);
        let elapsed = started.elapsed();

        assert_eq!(status, Status::OK);
        assert_eq!(body, b"ok");
        assert!(
            elapsed >= Duration::from_millis(500),
            "handshake finished in {elapsed:?}; the server did not get to stall"
        );
        let tick_count = ticks.load(Ordering::SeqCst);
        assert!(
            tick_count >= 5,
            "the ticker ran only {tick_count} times during a 500 ms handshake"
        );
    }

    /// A self-signed server the client does not trust: the handshake fails with
    /// a TLS alert, surfaced as `TlsHandshakeFailed`.
    #[valtron_test(seed = 30_004, threads = 4, timeout = 60_000)]
    fn tls_handshake_bad_cert_reports_alert() {
        // `TestHttpsServer` presents a self-signed cert. The default connector
        // trusts only the webpki roots, so the client rejects it mid-handshake.
        let server = TestHttpsServer::start();
        let port = server.port();

        let resolver = MockDnsResolver::new().with_response(
            "localhost",
            vec![SocketAddr::new(
                "127.0.0.1".parse().expect("loopback"),
                port,
            )],
        );
        let pool = Arc::new(HttpConnectionPool::new(ConnectionPool::default(), resolver));

        let err = drain_error(
            valtron::execute(
                HttpExchangeTask::new(
                    get(&format!("https://localhost:{port}/")),
                    0,
                    pool,
                    ClientConfig::default(),
                ),
                None,
            )
            .expect("execute"),
        );

        let kind = http_error(err.as_ref());
        assert!(
            matches!(kind, HttpClientError::TlsHandshakeFailed(_)),
            "expected TlsHandshakeFailed, got {kind:?}"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Synchronous boundary and readiness
// ─────────────────────────────────────────────────────────────────────────────

/// These tests run without a valtron pool. They pin that a synchronous caller
/// still gets an established connection, and that the connect and handshake are
/// settled by readiness rather than by a blocking socket call that hands a
/// worker to the kernel.
#[cfg(unix)]
mod sync_boundary {
    use super::*;
    use foundation_netio::native::readiness::{IoInterest, SocketReadiness};
    use foundation_netio::netcap::connection::Connection;
    use std::io::ErrorKind;
    use std::net::{TcpListener, TcpStream};
    use std::os::unix::io::AsRawFd;
    use std::os::unix::net::UnixStream;

    /// The convenience constructor settles from `SO_ERROR` and restores
    /// blocking mode. No pool is initialised, so a `block_on_future` shortcut
    /// would panic here.
    #[test]
    fn convenience_connect_settles_without_a_pool() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().expect("accept");
            drop(socket);
        });

        let connection = Connection::with_timeout(addr, Duration::from_secs(5), &ctx())
            .expect("the non-blocking connect settles");
        assert!(
            !connection.is_nonblocking().expect("read blocking mode"),
            "the convenience constructor must return a blocking stream"
        );

        drop(connection);
        server.join().expect("server");
    }

    /// A refused connect reports `ConnectionRefused`, not a timeout.
    #[test]
    fn refused_connect_keeps_its_error_kind() {
        let port = {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            listener.local_addr().expect("addr").port()
        };
        let addr: SocketAddr = format!("127.0.0.1:{port}")
            .parse()
            .expect("loopback address");

        let err = Connection::with_timeout(addr, Duration::from_secs(5), &ctx())
            .expect_err("nothing listens on the port");
        let io = err.downcast::<std::io::Error>().expect("an io error");
        assert_eq!(io.kind(), ErrorKind::ConnectionRefused);
    }

    /// `wait_blocking` waits for the fd, returns `false` at the deadline, and
    /// returns `true` once the peer makes the fd readable.
    #[test]
    fn socket_readiness_waits_then_wakes() {
        let (reader, writer) = UnixStream::pair().expect("socket pair");
        let readiness = SocketReadiness::new(reader.as_raw_fd(), IoInterest::Readable);

        let started = Instant::now();
        let ready = readiness
            .wait_blocking(Some(Instant::now() + Duration::from_millis(50)), &ctx())
            .expect("poll");
        assert!(!ready, "an idle socket must report no readiness");
        assert!(
            started.elapsed() >= Duration::from_millis(40),
            "wait_blocking returned before the deadline"
        );

        (&writer).write_all(b"x").expect("make the socket readable");
        assert!(
            readiness
                .wait_blocking(Some(Instant::now() + Duration::from_secs(2)), &ctx())
                .expect("poll"),
            "a socket with a pending byte must report readiness"
        );
    }

    /// The rustls handshake stalls while the server is silent, then completes
    /// once the readiness wait says the socket turned.
    ///
    /// This is the same sequence a valtron task follows: `drive_handshake`,
    /// park on readiness, drive again.
    #[cfg(feature = "ssl-rustls")]
    #[test]
    fn rustls_handshake_progresses_on_readiness() {
        use foundation_netio::netcap::ssl::SSLAcceptor;
        use foundation_testing::http::test_tls_connector;
        use zeroize::Zeroizing;

        fn fixture(name: &str) -> Vec<u8> {
            let path = format!(
                "{}/tests/tcp_and_tls/fixtures/{name}",
                env!("CARGO_MANIFEST_DIR")
            );
            std::fs::read(path).expect("read TLS fixture")
        }

        let acceptor =
            SSLAcceptor::from_pem(fixture("cert.pem"), Zeroizing::new(fixture("key.pem")))
                .expect("acceptor");
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().expect("accept");
            std::thread::sleep(Duration::from_millis(300));
            let mut tls = acceptor
                .accept(Connection::Tcp(socket))
                .expect("tls accept");
            let mut buf = [0u8; 1024];
            let _ = tls.read(&mut buf);
        });

        let plain = TcpStream::connect(addr).expect("connect");
        plain.set_nonblocking(true).expect("set non-blocking");
        let connector = test_tls_connector();
        let (stream, _addr) = connector
            .from_tcp_stream("localhost".to_string(), Connection::Tcp(plain))
            .expect("start the handshake");

        let first = stream.drive_handshake();
        let err = first.expect_err("the server has not answered the ClientHello yet");
        assert_eq!(err.kind(), ErrorKind::WouldBlock);

        let (fd, interest) = stream
            .conn_readiness()
            .poll_fd(IoInterest::Readable)
            .expect("the rustls stream has a socket fd");
        let readiness = SocketReadiness::new(fd, interest);
        let deadline = Instant::now() + Duration::from_secs(5);

        loop {
            match stream.drive_handshake() {
                Ok(()) => break,
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    assert!(
                        readiness
                            .wait_blocking(Some(deadline), &ctx())
                            .expect("poll"),
                        "the handshake did not make progress before its deadline"
                    );
                }
                Err(err) => panic!("the handshake failed: {err}"),
            }
        }

        drop(stream);
        server.join().expect("server");
    }
}

fn ctx() -> foundation_context::Ctx {
    foundation_context::Ctx::fixed(std::sync::Arc::new(
        foundation_context::MonotonicClock::new(),
    ))
}

/// A custom connector gets the HTTP connect limit and the silent TLS peer is bounded.
#[cfg(feature = "ssl-rustls")]
#[valtron_test(seed = 30_004, threads = 4, timeout = 10_000)]
fn custom_connector_receives_the_configured_connect_timeout() {
    use foundation_netio::native::connection::{Connection, Connector};
    use std::sync::mpsc;

    struct ObserveTimeout {
        address: SocketAddr,
        observed: mpsc::Sender<Option<Duration>>,
    }

    impl Connector for ObserveTimeout {
        fn connect(
            &self,
            _host: &str,
            _port: u16,
            timeout: Option<Duration>,
        ) -> std::io::Result<Connection> {
            self.observed.send(timeout).expect("test reads the timeout");
            // End the old path without waiting for a handshake with no deadline.
            let budget = timeout.ok_or(std::io::ErrorKind::TimedOut)?;
            let stream = std::net::TcpStream::connect_timeout(&self.address, budget)?;
            stream.set_nonblocking(true)?;
            Ok(Connection::Tcp(stream))
        }
    }

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind silent peer");
    let (observed, timeout) = mpsc::channel();
    let connector = ObserveTimeout {
        address: listener.local_addr().expect("listener address"),
        observed,
    };
    let pool = Arc::new(
        HttpConnectionPool::new(ConnectionPool::default(), MockDnsResolver::new())
            .with_connector(Arc::new(connector)),
    );
    let expected = Duration::from_millis(200);
    let config = ClientConfig::default().with_connect_timeout(expected);
    let started = Instant::now();
    let exchange = valtron::execute(
        HttpExchangeTask::new(get("https://custom-connector.test/"), 0, pool, config),
        None,
    )
    .expect("execute custom connector");

    let _error = drain_error(exchange);
    assert_eq!(
        timeout.try_recv().expect("connector called"),
        Some(expected)
    );
    assert!(started.elapsed() >= expected, "the TLS wait ended early");
}
