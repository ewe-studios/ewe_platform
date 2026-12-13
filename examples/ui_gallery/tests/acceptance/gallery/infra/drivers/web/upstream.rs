//! Check an interrupted Server image transfer through the standalone host.

use std::{net::TcpListener, num::NonZeroU32, sync::Arc, thread::JoinHandle};

use foundation_netio::{
    http::{ClientRequestBuilder, NativeHttpClient},
    shared::client::{body_reader::AsyncSendSafeBody, SystemDnsResolver},
};
use foundation_ui_http::http::{
    native::writer::{render_message, ResponseWriter, WriterConfig},
    shared::app::HttpApp,
    ConnectionResult, Serve, ServeOutcome, ShutdownSignal, SimpleHeader, SimpleHeaders,
    SimpleMethod, SimpleOutgoingResponse, Status,
};
use futures_util::StreamExt;
use ui_gallery::server::{self, HostConfig};

#[crate::spec::valtron::test]
async fn interrupted_server_image_reports_an_incomplete_body() {
    let context = foundation_core::env::host();
    let mut source = HttpApp::with_context(context.clone());
    source
        .router
        .at(
            "/images/interrupted.png",
            foundation_ui_http::http::get(|ctx, _, connection| {
                ConnectionResult::Async(Box::pin(async move {
                    let headers = SimpleHeaders::from([
                        (SimpleHeader::CONTENT_TYPE, vec!["image/png".into()]),
                        (SimpleHeader::CONTENT_LENGTH, vec!["32".into()]),
                        (SimpleHeader::CONNECTION, vec!["close".into()]),
                    ]);
                    let response = SimpleOutgoingResponse::builder()
                        .with_status(Status::OK)
                        .with_headers(headers)
                        .build()
                        .expect("Build the interrupted response");
                    let head = render_message(response).expect("Render the interrupted response");
                    let mut writer = ResponseWriter::new(connection, WriterConfig::default(), ctx);
                    writer
                        .write_all(&head)
                        .await
                        .expect("Write the response head");
                    writer
                        .write_all(b"partial image")
                        .await
                        .expect("Write only part of the body");
                    writer.flush().await.expect("Send the partial body");
                    ServeOutcome::Close(None)
                }))
            }),
        )
        .expect("Register the interrupted image");
    let source = LoopbackServer::start(source);
    let relay = server::app(
        context,
        &HostConfig {
            wasm_dir: server::wasm_dir(),
            snapshot_endpoint: Some(
                format!("{}/api/gallery/gallery/snapshot", source.endpoint)
                    .parse()
                    .expect("Build the test snapshot URL"),
            ),
            folder_depth: None,
            request_timeout_ms: NonZeroU32::new(5_000),
        },
    )
    .expect("Build the standalone Gallery relay");
    let relay = LoopbackServer::start(relay);

    let address = format!("{}/images/interrupted.png", relay.endpoint);
    let request =
        ClientRequestBuilder::new(SimpleMethod::GET, &address).expect("Build the image request");
    let (response, socket, _) = NativeHttpClient::new(SystemDnsResolver)
        .full_body_threshold(0)
        .request(request)
        .expect("Prepare the image request")
        .with_async_body_reader()
        .send_detached_async()
        .await
        .expect("Read the image response head");
    let (status, _, body) = response.into_parts();
    assert_eq!(status, Status::OK);

    socket
        .set_nonblocking(true)
        .expect("Make the body socket nonblocking");
    let mut body = AsyncSendSafeBody::from(body);
    if let Some(wake) = socket.read_wake_source() {
        body = body.with_read_wake(wake);
    }
    while let Some(part) = body.next().await {
        if part.is_err() {
            return;
        }
    }
    panic!("The relay reported a complete body after an upstream interruption");
}

struct LoopbackServer {
    endpoint: String,
    shutdown: Arc<ShutdownSignal>,
    worker: Option<JoinHandle<()>>,
}

impl LoopbackServer {
    fn start(app: HttpApp<Arc<dyn Serve>>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("Bind a test loopback port");
        let address = listener.local_addr().expect("Read the test address");
        let server = app.server(&address.to_string());
        let shutdown = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&shutdown);
        let worker = std::thread::spawn(move || server.serve_with_listener(&listener, &signal));
        Self {
            endpoint: format!("http://{address}"),
            shutdown,
            worker: Some(worker),
        }
    }
}

impl Drop for LoopbackServer {
    fn drop(&mut self) {
        self.shutdown.turn_on();
        if let Some(worker) = self.worker.take() {
            worker.join().expect("Stop the test loopback server");
        }
    }
}
