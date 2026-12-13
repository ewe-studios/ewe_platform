//! Open the same application in a native desktop window.

use foundation_resources::BundledLaunchAssets;
use foundation_ui_native::{
    desktop::{
        point, px, run_action, size, Bounds, GeneratedTheme, LaunchAssets, TitlebarOptions,
        WindowBounds, WindowOptions,
    },
    NativeCore, NativePlatform,
};

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let ctx = foundation_core::env::try_host()?;
    component_explorer::install(&ctx);
    let core = NativeCore::builder(
        NativePlatform::Desktop,
        ctx,
        component_explorer::registry::<false>()?,
    )
    .build();
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(100.0), px(100.0)),
            size: size(px(880.0), px(620.0)),
        })),
        titlebar: Some(TitlebarOptions {
            title: Some("Component explorer".into()),
            ..TitlebarOptions::default()
        }),
        ..WindowOptions::default()
    };
    let launch = LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!("../../public/splash.png"),
            light: 0x00FA_FAFC,
            dark: 0x001D_1E22,
        },
        "Component explorer",
    );
    run_action(
        core,
        "host:component_catalog".into(),
        options,
        GeneratedTheme::from_static("", &[]),
        launch,
    )?;
    Ok(())
}
