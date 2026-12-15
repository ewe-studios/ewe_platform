//! Observe which button the reader can use in the removed trigger example.

pub(crate) struct ButtonObservation {
    pub(crate) label: String,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

pub(crate) trait TooltipProtocol {
    async fn open_and_observe(&mut self) -> ButtonObservation;
    async fn remove_and_observe(&mut self) -> ButtonObservation;
    async fn restore_and_observe(&mut self) -> ButtonObservation;
}
