use std::{
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener},
    sync::{mpsc, Arc},
    time::Duration,
};

use foundation_context::Ctx;
use foundation_core::valtron::{PipeReceiver, PipeSender};
use foundation_http::native::serve::BoxFuture;
use foundation_http::native::server::ServerConfig;
use foundation_netio::http2::types::{H2Frame, H2IncomingFrame, SimpleIncomingRequestHeader};

use super::{
    build_router, client_for, ctx, valtron_test, ConnectRpcServeH2, H2Serve, HttpApp, HttpServer,
    Msg, Request, ServerApp, ShutdownSignal, UNARY,
};

struct RecordAuthority {
    inner: ConnectRpcServeH2,
    seen: mpsc::Sender<String>,
}

impl H2Serve for RecordAuthority {
    fn serve_h2(
        &self,
        context: Ctx,
        header: SimpleIncomingRequestHeader,
        body: PipeReceiver<H2IncomingFrame>,
        responses: PipeSender<H2Frame>,
    ) -> BoxFuture<'static, io::Result<()>> {
        self.seen.send(header.authority.clone()).unwrap();
        self.inner.serve_h2(context, header, body, responses)
    }
}

async fn round_trip(loopback: IpAddr) {
    let listener = TcpListener::bind((loopback, 0)).unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (seen, received) = mpsc::channel();
    let mut app = HttpApp::new_h2_serve();
    app.route_any_h2(
        UNARY,
        Arc::new(RecordAuthority {
            inner: ConnectRpcServeH2::new(build_router().into_handler()),
            seen,
        }),
    );
    let server = HttpServer::from_app_with_config(
        ServerApp::http2(app),
        &address,
        ServerConfig::defaults().with_shutdown_grace(Duration::ZERO),
    );
    let shutdown = Arc::new(ShutdownSignal::new());
    let signal = Arc::clone(&shutdown);
    let thread = std::thread::spawn(move || server.serve_with_listener(&listener, &signal));

    let result = client_for(&address, UNARY)
        .unary(ctx(), Request::new(Msg::of("numeric loopback")))
        .await;
    shutdown.turn_on();
    thread.join().unwrap();

    assert_eq!(result.unwrap().msg.text, "echo:numeric loopback");
    assert_eq!(received.try_recv().unwrap(), address);
}

#[valtron_test(timeout = 5_000)]
async fn sends_ipv4_authority() {
    round_trip(Ipv4Addr::LOCALHOST.into()).await;
}

#[valtron_test(timeout = 5_000)]
async fn sends_bracketed_ipv6_authority() {
    round_trip(Ipv6Addr::LOCALHOST.into()).await;
}
