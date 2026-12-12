//! Bind the embedded greeting form to the Android application.

use std::sync::Arc;

use foundation_ui_native::{CoreError, NativeCore, NativePlatform};

#[path = "../application.rs"]
#[allow(
    dead_code,
    unused_imports,
    reason = "The server and browser use the other shared views"
)]
mod application;

uniffi::setup_scaffolding!();

/// Create the embedded greeting core for the selected host.
#[must_use]
#[uniffi::export]
pub fn create_greeting_core(platform: NativePlatform) -> Arc<NativeCore> {
    let (context, actions) = application::action_registry();
    NativeCore::builder(platform, context, actions).build()
}

/// Run the initial action in the receiving view.
///
/// # Errors
/// Returns an error if the action fails or does not return a view.
#[uniffi::export]
pub async fn initial_greeting_frame(core: Arc<NativeCore>) -> Result<Vec<u8>, CoreError> {
    core.open_index::<application::GreetingView>().await
}
