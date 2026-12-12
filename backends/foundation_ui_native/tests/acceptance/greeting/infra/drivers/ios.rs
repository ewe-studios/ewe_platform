//! Observe the greeting form on the iPhone simulator.

use crate::{
    protocol::{FormObservation, GreetingProtocol},
    PrepareGreeting, PreparationError,
};

pub(crate) struct IosGreetingDriver;

impl Default for IosGreetingDriver {
    fn default() -> Self {
        Self
    }
}

impl PrepareGreeting for IosGreetingDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        Err(
            "The greeting iPhone case needs the simulator fixture and the prepared Swift binding. \
             Run it on a mobile host with an iPhone simulator and EWE_GREETING_IOS_DESTINATION."
                .into(),
        )
    }
}

impl GreetingProtocol for IosGreetingDriver {
    async fn open_and_observe(&mut self) -> FormObservation {
        unreachable!("The iPhone fixture preparation must succeed first")
    }

    async fn submit_empty_and_observe(&mut self) -> FormObservation {
        unreachable!("The iPhone fixture preparation must succeed first")
    }

    async fn enter_and_observe(&mut self, _value: &str) -> FormObservation {
        unreachable!("The iPhone fixture preparation must succeed first")
    }

    async fn submit_and_observe(&mut self) -> FormObservation {
        unreachable!("The iPhone fixture preparation must succeed first")
    }
}
