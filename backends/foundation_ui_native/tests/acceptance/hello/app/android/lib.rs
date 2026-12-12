//! Bind the embedded Hello action to the Android application.

use std::sync::Arc;

use foundation_ui_native::{CoreError, NativeCore, NativePlatform};

#[cfg(test)]
#[allow(
    dead_code,
    unused_imports,
    reason = "The server and browser use the other shared views"
)]
use crate::app::application;
#[cfg(not(test))]
#[path = "../application.rs"]
#[allow(
    dead_code,
    unused_imports,
    reason = "The server and browser use the other shared views"
)]
mod application;

uniffi::setup_scaffolding!();

/// Create the embedded Hello core for the selected host.
#[must_use]
#[uniffi::export]
pub fn create_hello_core(platform: NativePlatform) -> Arc<NativeCore> {
    let (context, actions) =
        application::action_registry("hello", application::IndexSource::Embedded);
    NativeCore::builder(platform, context, actions).build()
}

/// Run the initial action in the receiving view.
///
/// # Errors
/// Returns an error if the action fails or does not return a view.
#[uniffi::export]
pub async fn initial_hello_frame(core: Arc<NativeCore>) -> Result<Vec<u8>, CoreError> {
    core.open_index::<application::IndexView>().await
}
