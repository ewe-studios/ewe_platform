//! Launch the Component Explorer inside a native desktop GPUI window.

use std::{
    error::Error,
    io::{self, Write},
    path::PathBuf,
    sync::Arc,
};

use foundation_ui_native::{
    desktop::{
        point, px, run_action, run_live_remote_action, size, Bounds, DesktopStreams,
        LiveDesktopConfig, TitlebarOptions, WindowBounds, WindowOptions,
    },
    NativeCore, NativePlatform,
};

use crate::{
    desktop_assets::{launch_assets, native_theme},
    table_export::{self, Destination, TableExport},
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

/// Start the native desktop Component Explorer window.
///
/// Pass `Some(endpoint)` to connect to a running server, or `None` for local mode.
///
/// # Errors
/// Return an error when the host environment, theme, or window runner fails.
pub fn run(server: Option<String>) -> Result<(), Box<dyn Error + Send + Sync>> {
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
        crate::install(&ctx);
        let core =
            NativeCore::builder(NativePlatform::Desktop, ctx, crate::registry::<false>()?).build();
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
