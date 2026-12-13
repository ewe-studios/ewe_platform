//! Serve and verify the remote application for each Hello host.

use std::time::Duration;

use foundation_ui_native::infrastructure::testing::{
    RemoteApplication, RemoteFixture, RemoteObservation,
};

use crate::app::application::{greeting_update, IndexSource, IndexView, LIVE_ROUTE, STREAM_ID};
use crate::hosts::{PreparationError, PrepareHello};
use crate::protocol::RemoteHelloProtocol;

pub(crate) struct RemoteHelloDriver<A: RemoteApplication>(RemoteFixture<A>);

impl<A: RemoteApplication> Default for RemoteHelloDriver<A> {
    fn default() -> Self {
        Self(RemoteFixture::default())
    }
}

impl<A: RemoteApplication<Index = IndexView>> RemoteHelloProtocol for RemoteHelloDriver<A> {
    async fn configure_service(&mut self, greeting: &str) {
        self.0
            .configure(
                IndexView::new(greeting, IndexSource::ServerBacked),
                STREAM_ID,
                LIVE_ROUTE,
            )
            .await;
    }

    async fn open_and_observe(&mut self) -> RemoteObservation {
        self.0.open().await
    }

    async fn publish_and_observe(&mut self, greeting: &str) -> RemoteObservation {
        let messages =
            greeting_update(self.0.context(), greeting).expect("prepare the view change");
        self.0
            .publish_and_observe(messages, Duration::from_secs(10))
            .await
    }
}

impl<A: RemoteApplication + PrepareHello> RemoteHelloDriver<A> {
    pub(crate) async fn prepare(&mut self) -> Result<(), PreparationError> {
        self.0.application_mut().prepare().await
    }

    pub(crate) async fn shutdown(self) {
        self.0.shutdown().await;
    }
}
