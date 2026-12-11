//! Observe Hello through the rendering host.

pub(crate) struct HelloObservation {
    pub(crate) text: String,
    pub(crate) native_window: bool,
}

pub(crate) trait HelloProtocol {
    async fn open_and_observe(&mut self) -> HelloObservation;
}

pub(crate) struct RemoteObservation {
    pub(crate) local_text: String,
    pub(crate) server_text: String,
    pub(crate) local_top: f64,
    pub(crate) server_top: f64,
    pub(crate) session: String,
}

pub(crate) trait RemoteHelloProtocol {
    async fn configure_service(&mut self, greeting: &str);
    async fn open_and_observe(&mut self) -> RemoteObservation;
    async fn publish_and_observe(&mut self, greeting: &str) -> RemoteObservation;
}
