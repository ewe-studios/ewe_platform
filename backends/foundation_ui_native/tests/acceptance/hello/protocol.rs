//! Observe Hello through the rendering host.

pub(crate) struct HelloObservation {
    pub(crate) text: String,
    pub(crate) native_window: bool,
}

pub(crate) trait HelloProtocol {
    async fn open_and_observe(&mut self, frames: &[u8]) -> HelloObservation;
}

pub(crate) struct RemoteObservation {
    pub(crate) local_text: String,
    pub(crate) server_text: String,
    pub(crate) local_top: f64,
    pub(crate) server_top: f64,
    pub(crate) session: String,
}

pub(crate) trait RemoteHelloProtocol {
    async fn open(&mut self, endpoint: &str) -> RemoteObservation;
    async fn observe_update(&mut self) -> RemoteObservation;
    async fn finish(&mut self) {}
}
