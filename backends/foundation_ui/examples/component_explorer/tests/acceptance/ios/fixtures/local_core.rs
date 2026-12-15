use std::sync::Arc;

use foundation_context::Ctx;
use foundation_ui_native::{CoreError, EventInput, NativeCore, NativePlatform};

uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn create_explorer_core(platform: NativePlatform) -> Result<Arc<NativeCore>, CoreError> {
    let ctx = Ctx::host();
    component_explorer::install(&ctx);
    let actions =
        component_explorer::registry::<false>().map_err(|error| CoreError::BadReference {
            detail: error.to_string(),
        })?;
    Ok(NativeCore::builder(platform, ctx, actions).build())
}

#[uniffi::export]
pub async fn initial_explorer_frame(core: Arc<NativeCore>) -> Result<Vec<u8>, CoreError> {
    core.trigger(
        "host:component_catalog".into(),
        EventInput::receiving_view(),
    )
    .await?
    .ok_or_else(|| CoreError::BadReference {
        detail: "The explorer did not provide its catalog".into(),
    })
}
