//! Serve and verify the remote application for each Hello host.

use std::time::Duration;

use foundation_context::Ctx;
use foundation_netio::shared::http::{RequestDescriptor, SimpleHeader, SimpleMethod};
use foundation_ui_native::test_infrastructure::{Selection, ServerStub};
use foundation_ui_runtime::view::ViewIds;

use super::{
    shared::application::{greeting_update, IndexSource, IndexView, LIVE_ROUTE, STREAM_ID},
    PreparationError, PrepareHello, RemoteHelloProtocol, RemoteObservation,
};

type Error = Box<dyn std::error::Error + Send + Sync>;

pub(super) enum IndexRepresentation {
    WebDocument,
    NativeFrame,
}

pub(super) trait RemoteApplication: Default + PrepareHello {
    async fn configure(server: &ServerStub, index: IndexView) -> IndexRepresentation;
    async fn open(&mut self, server: &ServerStub) -> RemoteObservation;
    async fn observe_update(&mut self) -> RemoteObservation;
    async fn finish(&mut self);

    async fn abort(self) -> Result<(), Error> {
        drop(self);
        Ok(())
    }
}

pub(super) struct RemoteHelloDriver<A> {
    app: A,
    service: Option<GreetingService>,
}

struct GreetingService {
    server: ServerStub,
    ctx: Ctx,
    representation: IndexRepresentation,
}

impl<A: Default> Default for RemoteHelloDriver<A> {
    fn default() -> Self {
        Self {
            app: A::default(),
            service: None,
        }
    }
}

impl<A: RemoteApplication> RemoteHelloProtocol for RemoteHelloDriver<A> {
    async fn configure_service(&mut self, greeting: &str) {
        assert!(
            self.service.is_none(),
            "start one greeting service per case"
        );
        let ctx = Ctx::host();
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
        ctx.store(ViewIds::range(1, u32::MAX));
        let server_ctx = ctx.clone();
        let server =
            blocking::unblock(move || ServerStub::start(server_ctx, Some((STREAM_ID, LIVE_ROUTE))))
                .await
                .expect("start the fixture server");
        let index = IndexView::new(greeting, IndexSource::ServerBacked);
        let representation = A::configure(&server, index).await;
        self.service = Some(GreetingService {
            server,
            ctx,
            representation,
        });
    }

    async fn open_and_observe(&mut self) -> RemoteObservation {
        let service = self
            .service
            .as_ref()
            .expect("configure the greeting service");
        self.app.open(&service.server).await
    }

    async fn publish_and_observe(&mut self, greeting: &str) -> RemoteObservation {
        let service = self
            .service
            .as_mut()
            .expect("configure the greeting service");
        let messages = greeting_update(&service.ctx, greeting).expect("prepare the view change");
        service
            .server
            .wait_for_subscription(Duration::from_secs(10))
            .await
            .expect("observe the open subscription");
        let requests_before_update = service.server.requests();
        service
            .server
            .publish(messages)
            .expect("publish the prepared view change");
        let observed = self.app.observe_update().await;
        self.app.finish().await;

        verify_traffic(
            &service.server,
            &service.representation,
            &requests_before_update,
        );
        service
            .server
            .shutdown()
            .await
            .expect("stop the fixture server");
        self.service = None;
        observed
    }
}

impl<A: RemoteApplication> RemoteHelloDriver<A> {
    pub(super) async fn prepare(&mut self) -> Result<(), PreparationError> {
        self.app.prepare().await
    }

    pub(super) async fn shutdown(self) {
        if let Err(error) = self.app.abort().await {
            eprintln!("Could not clean up the Hello application: {error}");
        }
        if let Some(GreetingService { mut server, .. }) = self.service {
            if let Err(error) = server.shutdown().await {
                eprintln!("Could not stop the Hello server: {error}");
            }
        }
    }
}

fn verify_traffic(
    server: &ServerStub,
    representation: &IndexRepresentation,
    requests_before_update: &[RequestDescriptor],
) {
    let requests = server.requests();
    let before: Vec<_> = requests_before_update
        .iter()
        .map(|request| (&request.method, request.request_url.url.as_str()))
        .collect();
    let after: Vec<_> = requests
        .iter()
        .map(|request| (&request.method, request.request_url.url.as_str()))
        .collect();
    assert_eq!(after, before, "the update needs no additional request");
    let view_requests: Vec<_> = requests
        .iter()
        .filter(|request| matches!(request.request_url.path(), "/" | LIVE_ROUTE))
        .collect();
    let routes: Vec<_> = view_requests
        .iter()
        .map(|request| (&request.method, request.request_url.path()))
        .collect();
    let negotiation: Vec<_> = view_requests
        .iter()
        .map(|request| {
            (
                request.headers.get(&SimpleHeader::ACCEPT),
                request
                    .headers
                    .contains_key(&SimpleHeader::custom("x-ewe-hello")),
            )
        })
        .collect();
    assert_eq!(
        routes,
        [
            (&SimpleMethod::GET, "/"),
            (&SimpleMethod::GET, LIVE_ROUTE),
        ],
        "request the initial view once and open one subscription: Accept and capability presence {negotiation:?}",
    );
    let exchanges = server.exchanges();
    let initial_exchange = exchanges
        .iter()
        .find(|entry| !entry.control && entry.request.request_url.path() == "/")
        .expect("record the actual initial exchange");
    let Selection::Response(response) = initial_exchange.selection() else {
        panic!("record the negotiated response before sending it");
    };
    assert_eq!(response.get_status().into_usize(), 200);
    let expected_type = match representation {
        IndexRepresentation::NativeFrame => "application/vnd.ewe.frame",
        IndexRepresentation::WebDocument => "text/html; charset=utf-8",
    };
    assert_eq!(
        response.get_headers_ref().get(&SimpleHeader::CONTENT_TYPE),
        Some(&vec![expected_type.to_owned()]),
        "send the representation accepted by the host",
    );
    if matches!(representation, IndexRepresentation::NativeFrame) {
        assert_eq!(
            view_requests[0]
                .headers
                .get(&SimpleHeader::ACCEPT)
                .map(Vec::as_slice),
            Some(&["application/vnd.ewe.frame".to_owned()][..]),
            "request the native representation explicitly",
        );
        assert!(view_requests[0]
            .headers
            .contains_key(&SimpleHeader::custom("x-ewe-hello")));
        assert!(view_requests[1]
            .headers
            .contains_key(&SimpleHeader::custom("x-ewe-hello")));
        let query = view_requests[1].request_uri.query_params();
        let stream = STREAM_ID.to_string();
        assert_eq!(query.get("stream_id"), Some(stream.as_str()));
        assert_eq!(query.get("resume_from"), Some("0"));
    }
    assert_eq!(
        view_requests[1]
            .headers
            .get(&SimpleHeader::ACCEPT)
            .map(Vec::as_slice),
        Some(&["text/event-stream".to_owned()][..]),
        "request the live stream representation",
    );
    println!("Hello stream requests: {routes:?}");
}
