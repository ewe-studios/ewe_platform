//! Observe the greeting form through the selected rendering host.

/// The painted border of the name field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BorderState {
    Neutral,
    Error,
}

/// Values measured from one host after an operation.
#[derive(Debug)]
pub(crate) struct FormObservation {
    pub(crate) value: String,
    pub(crate) field_bottom: f64,
    pub(crate) button_top: f64,
    pub(crate) border: BorderState,
    pub(crate) greeting: Option<String>,
}

pub(crate) trait GreetingProtocol {
    async fn open_and_observe(&mut self) -> FormObservation;
    async fn submit_empty_and_observe(&mut self) -> FormObservation;
    async fn enter_and_observe(&mut self, value: &str) -> FormObservation;
    async fn submit_and_observe(&mut self) -> FormObservation;
}
