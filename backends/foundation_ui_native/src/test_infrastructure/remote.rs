//! Drive one remote application through a fixture server.

use std::time::Duration;

use foundation_context::Ctx;
use foundation_netio::shared::http::{RequestDescriptor, SimpleHeader, SimpleMethod};
use foundation_ui_runtime::view::ViewIds;
use foundation_ui_wire::MessageT;

use super::{Selection, ServerStub};

type Error = Box<dyn std::error::Error + Send + Sync>;

/// The representation that a host accepts from the index route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexRepresentation {
    /// A Hypertext Markup Language (HTML) document.
    WebDocument,
    /// A native Foundation frame.
    NativeFrame,
}

/// Text and bounds observed from one remote application.
#[derive(Clone, Debug)]
pub struct RemoteObservation {
    /// Text of the upper local element.
    pub local_text: String,
    /// Text of the lower server element.
    pub server_text: String,
    /// Top edge of the local element.
    pub local_top: f64,
    /// Top edge of the server element.
    pub server_top: f64,
    /// Host-specific session identity.
    pub session: String,
}

/// A host-specific remote application driven through a fixture server.
#[allow(async_fn_in_trait, clippy::future_not_send)]
pub trait RemoteApplication: Default {
    /// The index value that configures the application view.
    type Index;

    /// Register the application index on the server.
    async fn configure(server: &ServerStub, index: Self::Index) -> IndexRepresentation;

    /// Open the application and observe the initial view.
    async fn open(&mut self, server: &ServerStub) -> RemoteObservation;

    /// Observe the open view after the server publishes an update.
    async fn observe_update(&mut self) -> RemoteObservation;

    /// Stop the application after the update.
    async fn finish(&mut self);

    /// Stop the application after an error.
    ///
    /// # Errors
    /// Returns the host cleanup error.
    async fn abort(self) -> Result<(), Error> {
        drop(self);
        Ok(())
    }
}

/// One fixture server and its host application.
pub struct RemoteFixture<A: RemoteApplication> {
    app: A,
    service: Option<Service>,
}

struct Service {
    server: ServerStub,
    ctx: Ctx,
    representation: IndexRepresentation,
    stream: u64,
    live_route: String,
}

impl<A: RemoteApplication> Default for RemoteFixture<A> {
    fn default() -> Self {
        Self {
            app: A::default(),
            service: None,
        }
    }
}

impl<A: RemoteApplication> RemoteFixture<A> {
    /// Return the host application.
    #[must_use]
    pub fn application_mut(&mut self) -> &mut A {
        &mut self.app
    }

    /// Start a fixture server and register the application index.
    ///
    /// `stream` identifies the live stream and `live_route` is its request path.
    ///
    /// # Panics
    /// Panics when a service is already open or the fixture effects cannot be
    /// installed.
    pub async fn configure(&mut self, index: A::Index, stream: u64, live_route: &str) {
        assert!(self.service.is_none(), "start one service per case");
        let ctx = Ctx::host();
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
        ctx.store(ViewIds::range(1, u32::MAX));
        let server_ctx = ctx.clone();
        let route = live_route.to_owned();
        let opened = route.clone();
        let server = blocking::unblock(move || {
            ServerStub::start(server_ctx, Some((stream, opened.as_str())))
        })
        .await
        .expect("start the fixture server");
        let representation = A::configure(&server, index).await;
        self.service = Some(Service {
            server,
            ctx,
            representation,
            stream,
            live_route: route,
        });
    }

    /// Return the context that the application uses to build updates.
    ///
    /// # Panics
    /// Panics when the service is not configured.
    #[must_use]
    pub fn context(&self) -> &Ctx {
        &self
            .service
            .as_ref()
            .expect("configure the fixture service")
            .ctx
    }

    /// Open the application and observe the initial view.
    ///
    /// # Panics
    /// Panics when the service is not configured.
    pub async fn open(&mut self) -> RemoteObservation {
        let service = self
            .service
            .as_ref()
            .expect("configure the fixture service");
        self.app.open(&service.server).await
    }

    /// Publish prepared messages and observe the same open view.
    ///
    /// # Panics
    /// Panics when the service is not configured or the subscription is absent.
    pub async fn publish_and_observe(
        &mut self,
        messages: Vec<MessageT>,
        subscription_timeout: Duration,
    ) -> RemoteObservation {
        let service = self
            .service
            .as_mut()
            .expect("configure the fixture service");
        service
            .server
            .wait_for_subscription(subscription_timeout)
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
            service.representation,
            &requests_before_update,
            service.stream,
            &service.live_route,
        );
        service
            .server
            .shutdown()
            .await
            .expect("stop the fixture server");
        self.service = None;
        observed
    }

    /// Stop the application and the fixture server after any outcome.
    pub async fn shutdown(self) {
        if let Err(error) = self.app.abort().await {
            eprintln!("Could not clean up the application: {error}");
        }
        if let Some(Service { mut server, .. }) = self.service {
            if let Err(error) = server.shutdown().await {
                eprintln!("Could not stop the fixture server: {error}");
            }
        }
    }
}

fn verify_traffic(
    server: &ServerStub,
    representation: IndexRepresentation,
    requests_before_update: &[RequestDescriptor],
    stream: u64,
    live_route: &str,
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
        .filter(|request| {
            let path = request.request_url.path();
            path == "/" || path == live_route
        })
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
            (&SimpleMethod::GET, live_route),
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
        let stream = stream.to_string();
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
    println!("Remote stream requests: {routes:?}");
}
