//! Observe the greeting form on the Android emulator.

use crate::{
    protocol::{FormObservation, GreetingProtocol},
    PrepareGreeting, PreparationError,
};

pub(crate) struct AndroidGreetingDriver;

impl Default for AndroidGreetingDriver {
    fn default() -> Self {
        Self
    }
}

impl PrepareGreeting for AndroidGreetingDriver {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        Err(
            "The greeting Android case needs the emulator fixture and the prepared Android package. \
             Run it on a mobile host with a started emulator and EWE_ANDROID_SERIAL."
                .into(),
        )
    }
}

impl GreetingProtocol for AndroidGreetingDriver {
    async fn open_and_observe(&mut self) -> FormObservation {
        unreachable!("The Android fixture preparation must succeed first")
    }

    async fn submit_empty_and_observe(&mut self) -> FormObservation {
        unreachable!("The Android fixture preparation must succeed first")
    }

    async fn enter_and_observe(&mut self, _value: &str) -> FormObservation {
        unreachable!("The Android fixture preparation must succeed first")
    }

    async fn submit_and_observe(&mut self) -> FormObservation {
        unreachable!("The Android fixture preparation must succeed first")
    }
}
