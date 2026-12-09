//! Bind the embedded Hello action to the Android application.

use std::sync::Arc;

use foundation_ui_native::{CoreError, EventInput, NativeCore, NativePlatform};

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
    let (context, actions) = application::embedded_action();
    NativeCore::builder(platform, context, actions).build()
}

/// Run the initial action in the receiving view.
///
/// # Errors
/// Returns an error if the action fails or does not return a view.
#[uniffi::export]
pub async fn initial_hello_frame(core: Arc<NativeCore>) -> Result<Vec<u8>, CoreError> {
    core.trigger("host:show_hello".into(), EventInput::receiving_view())
        .await?
        .ok_or_else(|| CoreError::Write {
            detail: "The Hello action returned no initial view.".into(),
        })
}
