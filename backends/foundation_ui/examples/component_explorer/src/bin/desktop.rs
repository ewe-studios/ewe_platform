//! Open the same application in a native desktop window.

use component_explorer::table_export::{self, Destination, TableExport};
use std::{
    io::{self, Write},
    path::PathBuf,
    sync::Arc,
};

struct ExportDirectory(PathBuf);

impl Destination for ExportDirectory {
    fn create(&self) -> io::Result<Box<dyn Write + Send>> {
        let path = self.0.join("stocks.csv");
        std::fs::File::create_new(&path)
            .map(|file| Box::new(file) as Box<dyn Write + Send>)
            .map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("Cannot export {}: {error}", path.display()),
                )
            })
    }
}

use component_explorer::desktop_assets::{launch_assets, native_theme};
use foundation_ui_native::{
    desktop::{
        point, px, run_action, run_live_remote_action, size, Bounds, DesktopStreams,
        LiveDesktopConfig, TitlebarOptions, WindowBounds, WindowOptions,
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
            size: size(px(1320.0), px(1000.0)),
        })),
        titlebar: Some(TitlebarOptions {
            title: Some("Component explorer".into()),
            ..TitlebarOptions::default()
        }),
        ..WindowOptions::default()
    };
    let ctx = foundation_core::env::try_host()?;
    if let Some(directory) =
        std::env::var_os("EWE_EXPLORER_EXPORT_DIR").filter(|dir| !dir.is_empty())
    {
        ctx.store(TableExport(Arc::new(ExportDirectory(directory.into()))));
    }
    let launch = table_export::configure(launch_assets(), ctx.clone());
    let theme = native_theme()?;
    if let Some(endpoint) = server {
        let streams = DesktopStreams::new(
            &endpoint,
            foundation_netio::default_http_client(),
            foundation_ui_wire::WireLimits::default(),
        )?;
        run_live_remote_action(
            streams,
            "component_catalog".into(),
            LiveDesktopConfig::new("/action", "/live", "reload-catalog"),
            options,
            theme,
            launch,
        )?;
    } else {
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
