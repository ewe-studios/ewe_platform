//! Open the Hello application in a native desktop window.

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
#[allow(dead_code, reason = "The server also uses this shared view")]
mod application;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod theme;

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use foundation_ui_native::desktop::{
        point, px, run_index, run_remote_view, size, Bounds, DesktopStreams, LaunchAssets,
        TitlebarOptions, WindowBounds, WindowOptions,
    };
    use foundation_ui_native::{NativeCore, NativePlatform};
    use foundation_ui_wire::WireLimits;

    let mut args = std::env::args().skip(1);
    let endpoint = match args.next().as_deref() {
        None => None,
        Some("--server") => Some(args.next().ok_or("The server option needs an endpoint")?),
        Some(_) => return Err("Use foundation-desktop-hello [--server URL]".into()),
    };
    if args.next().is_some() {
        return Err("Unexpected desktop argument".into());
    }

    let launch = LaunchAssets::new(
        foundation_resources::bundled_desktop_launch!(),
        "Hello startup artwork",
    );
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(100.0), px(100.0)),
            size: size(px(570.0), px(600.0)),
        })),
        titlebar: Some(TitlebarOptions {
            title: Some("Foundation Desktop".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let theme = theme::hello_theme();

    if let Some(endpoint) = endpoint {
        let streams = DesktopStreams::new(
            &endpoint,
            foundation_netio::default_http_client(),
            WireLimits::default(),
        )?;
        run_remote_view("/", streams, options, theme, launch)?;
    } else {
        let (ctx, actions) =
            application::action_registry("hello", application::IndexSource::Embedded);
        let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
        run_index::<application::IndexView>(core, options, theme, launch)?;
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn main() -> Result<(), &'static str> {
    Err("A native desktop window is not available on this platform")
}
