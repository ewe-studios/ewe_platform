//! Install the shared application's local browser actions.
#[cfg(all(feature = "web", target_family = "wasm"))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn init_component_explorer() -> u32 {
    let Ok(ctx) = foundation_core::env::try_host() else {
        return 1;
    };
    component_explorer::install(&ctx);
    let Ok(actions) = component_explorer::registry::<false>() else {
        return 2;
    };
    foundation_wasm_ui::actions::LocalApp::builder(ctx, actions).install();
    0
}
