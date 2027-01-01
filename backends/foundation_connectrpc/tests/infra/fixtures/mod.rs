//! Shared server fixtures for HTTP/1.1, HTTP/2, WebSocket, and HTTP/3 tests.

use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use foundation_connectrpc::{ConnectRpcHandler, ConnectRpcServe, ConnectRpcServeH2, ConnectRpcServeWs};
use foundation_http::native::app::ServerApp;
use foundation_http::native::serve::{H2Serve, Serve};
use foundation_http::native::server::HttpServer;
use foundation_http::shared::app::HttpApp;
use foundation_http::ShutdownSignal;

/// Running loopback HTTP/1.1 server fixture.
pub struct H1ServerFixture {
    pub addr: String,
    shutdown: Arc<ShutdownSignal>,
}

impl H1ServerFixture {
    #[must_use]
    pub fn start(handler: ConnectRpcHandler, routes: &[&str]) -> Self {
        let serve: Arc<dyn Serve> = Arc::new(ConnectRpcServe::new(handler));
        let mut app = HttpApp::new_serve();
        for route in routes {
            app.router.add_route_any(*route, &serve);
        }
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind h1");
        let addr = listener.local_addr().expect("h1 addr");
        let shutdown = Arc::new(ShutdownSignal::new());
        let server_shutdown = Arc::clone(&shutdown);
        let server = HttpServer::from_app(ServerApp::http1(app), &addr.to_string());
        thread::spawn(move || server.serve_with_listener(&listener, &server_shutdown));
        Self {
            addr: addr.to_string(),
            shutdown,
        }
    }
}

impl Drop for H1ServerFixture {
    fn drop(&mut self) {
        self.shutdown.turn_on();
    }
}

/// Running loopback HTTP/2 server fixture.
pub struct H2ServerFixture {
    pub addr: String,
    shutdown: Arc<ShutdownSignal>,
}

impl H2ServerFixture {
    #[must_use]
    pub fn start(handler: ConnectRpcHandler, routes: &[&str]) -> Self {
        let rpc: Arc<dyn H2Serve> = Arc::new(ConnectRpcServeH2::new(handler));
        let mut app = HttpApp::new_h2_serve();
        for route in routes {
            app.route_any_h2(*route, Arc::clone(&rpc));
        }
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind h2");
        let addr = listener.local_addr().expect("h2 addr");
        let shutdown = Arc::new(ShutdownSignal::new());
        let server_shutdown = Arc::clone(&shutdown);
        let server = HttpServer::from_app(ServerApp::http2(app), &addr.to_string());
        thread::spawn(move || server.serve_with_listener(&listener, &server_shutdown));
        Self {
            addr: addr.to_string(),
            shutdown,
        }
    }
}

impl Drop for H2ServerFixture {
    fn drop(&mut self) {
        self.shutdown.turn_on();
    }
}

/// Running loopback WebSocket ConnectRPC server fixture.
pub struct WsServerFixture {
    pub addr: String,
    shutdown: Arc<ShutdownSignal>,
}

impl WsServerFixture {
    #[must_use]
    pub fn start(handler: ConnectRpcHandler, routes: &[&str]) -> Self {
        let serve: Arc<dyn Serve> = Arc::new(ConnectRpcServeWs::new(handler));
        let mut app = HttpApp::new_serve();
        for route in routes {
            app.router.add_route_any(*route, &serve);
        }
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ws");
        let addr = listener.local_addr().expect("ws addr");
        let shutdown = Arc::new(ShutdownSignal::new());
        let server_shutdown = Arc::clone(&shutdown);
        let server = HttpServer::from_app(ServerApp::http1(app), &addr.to_string());
        thread::spawn(move || server.serve_with_listener(&listener, &server_shutdown));
        Self {
            addr: addr.to_string(),
            shutdown,
        }
    }
}

impl Drop for WsServerFixture {
    fn drop(&mut self) {
        self.shutdown.turn_on();
    }
}
