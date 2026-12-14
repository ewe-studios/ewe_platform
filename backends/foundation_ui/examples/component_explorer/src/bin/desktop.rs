//! Open the same application in a native desktop window.

use std::{path::Path, sync::Arc};

use foundation_resources::BundledLaunchAssets;
use foundation_ui_native::{
    desktop::{
        point, px, run_action, run_remote_action, size, Bounds, GeneratedTheme,
        HttpActionTransport, LaunchAssets, TitlebarOptions, WindowBounds, WindowOptions,
    },
    NativeCore, NativePlatform,
};

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut args = std::env::args().skip(1);
    let server = match args.next().as_deref() {
        None => None,
        Some("--server") => Some(args.next().ok_or("Supply a server URL")?),
        Some(_) => return Err("Use component_explorer_desktop [--server URL]".into()),
    };
    if args.next().is_some() {
        return Err("Use component_explorer_desktop [--server URL]".into());
    }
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
    )
    .with_image_paths(|source| media_path(source).map(Into::into));
    let theme = GeneratedTheme::from_static("", &[]);
    if let Some(endpoint) = server {
        let transport = Arc::new(HttpActionTransport::new(
            format!("{}/action", endpoint.trim_end_matches('/')),
            foundation_netio::default_http_client(),
            foundation_ui_wire::WireLimits::default(),
        ));
        run_remote_action(
            transport,
            "component_catalog".into(),
            options,
            theme,
            launch,
        )?;
    } else {
        let ctx = foundation_core::env::try_host()?;
        component_explorer::install(&ctx);
        let core = NativeCore::builder(
            NativePlatform::Desktop,
            ctx,
            component_explorer::registry::<false>()?,
        )
        .build();
        run_action(
            core,
            "host:component_catalog".into(),
            options,
            theme,
            launch,
        )?;
    }
    Ok(())
}

fn media_path(source: &str) -> Option<std::path::PathBuf> {
    let filename @ ("visits.png" | "visits-updated.png" | "trend.png" | "shares.png") =
        source.strip_prefix("/explorer-media/")?
    else {
        return None;
    };
    Some(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("web/explorer-media")
            .join(filename),
    )
}
