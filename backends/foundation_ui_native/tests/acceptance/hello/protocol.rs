//! Observe Hello through the rendering host.

pub(crate) struct HelloObservation {
    pub(crate) text: String,
    pub(crate) native_window: bool,
}

pub(crate) trait HelloProtocol {
    async fn open_and_observe(&mut self) -> HelloObservation;
}

pub(crate) use foundation_ui_native::infrastructure::testing::RemoteObservation;

pub(crate) trait RemoteHelloProtocol {
    async fn configure_service(&mut self, greeting: &str);
    async fn open_and_observe(&mut self) -> RemoteObservation;
    async fn publish_and_observe(&mut self, greeting: &str) -> RemoteObservation;
}
