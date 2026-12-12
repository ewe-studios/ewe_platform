//! Open the greeting application in a native desktop window.

mod theme;

use std::sync::Arc;

use foundation_ui_native::desktop::{
    point, px, run_remote_action, size, Bounds, HttpActionTransport, LaunchAssets, TitlebarOptions,
    WindowBounds, WindowOptions,
};
use foundation_ui_wire::WireLimits;

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let endpoint = match args.next().as_deref() {
        Some("--server") => args.next().ok_or("The server option needs an endpoint")?,
        Some(_) => return Err("Use foundation-desktop-greeting --server URL".into()),
        None => return Err("Use foundation-desktop-greeting --server URL".into()),
    };
    if args.next().is_some() {
        return Err("Unexpected desktop argument".into());
    }

    let launch = LaunchAssets::new(
        foundation_resources::bundled_desktop_launch!(),
        "Greeting startup artwork",
    );
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(100.0), px(100.0)),
            size: size(px(570.0), px(600.0)),
        })),
        titlebar: Some(TitlebarOptions {
            title: Some("Greeting".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let transport = Arc::new(HttpActionTransport::new(
        format!("{endpoint}/action"),
        foundation_netio::default_http_client(),
        WireLimits::default(),
    ));
    run_remote_action(
        transport,
        "greeting_form".into(),
        options,
        theme::greeting_theme(),
        launch,
    )?;
    Ok(())
}
