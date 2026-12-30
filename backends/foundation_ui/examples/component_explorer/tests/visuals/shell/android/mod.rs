//! Live Android visual acceptance tests for the Component Explorer shell.
//!
//! Verifies the home screen, typed search text visibility, uniform surface color,
//! and component detail `TopAppBar` across Material Design 3 and `GPUIKit` themes.

use std::{net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    crop_png, AndroidBounds, AndroidUiConfig, AndroidUiDriver,
};

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";

struct LoopbackServer {
    stop: Arc<ShutdownSignal>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Drop for LoopbackServer {
    fn drop(&mut self) {
        self.stop.turn_on();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn serve_loopback(app: HttpApp<Arc<dyn Serve>>) -> (LoopbackServer, std::net::SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Bind loopback port");
    let address = listener.local_addr().expect("Read loopback port");
    let stop = Arc::new(ShutdownSignal::new());
    let signal = Arc::clone(&stop);
    let worker = thread::Builder::new()
        .name("shell-visual-loopback".to_string())
        .stack_size(16 * 1024 * 1024)
        .spawn(move || {
            app.server(&address.to_string())
                .serve_with_listener(&listener, &signal);
        })
        .expect("Spawn loopback server thread");
    (
        LoopbackServer {
            stop,
            worker: Some(worker),
        },
        address,
    )
}

fn sample_rgba(png_bytes: &[u8], x: u32, y: u32) -> [u8; 4] {
    let img = image::load_from_memory(png_bytes)
        .expect("Decode Android screen PNG")
        .to_rgba8();
    let cx = x.min(img.width().saturating_sub(1));
    let cy = y.min(img.height().saturating_sub(1));
    img.get_pixel(cx, cy).0
}

fn max_rgb_delta(a: [u8; 4], b: [u8; 4]) -> u8 {
    let dr = a[0].abs_diff(b[0]);
    let dg = a[1].abs_diff(b[1]);
    let db = a[2].abs_diff(b[2]);
    dr.max(dg).max(db)
}

fn assert_uniform_header_and_body_surface(png_bytes: &[u8], label: &str) {
    let img = image::load_from_memory(png_bytes)
        .unwrap_or_else(|error| panic!("Decode {label} PNG: {error}"))
        .to_rgba8();
    let w = img.width();
    let header_bg = sample_rgba(png_bytes, 16, 130);
    let header_right_bg = sample_rgba(png_bytes, w.saturating_sub(16), 130);
    let body_margin_bg = sample_rgba(png_bytes, 16, 360);
    let delta_left = max_rgb_delta(header_bg, body_margin_bg);
    let delta_right = max_rgb_delta(header_right_bg, body_margin_bg);
    assert!(
        delta_left <= 8 && delta_right <= 8,
        "{label}: mismatched header vs body surface colors (header_left={header_bg:?}, header_right={header_right_bg:?}, body_margin={body_margin_bg:?}, delta_left={delta_left}, delta_right={delta_right})"
    );
}

fn assert_search_bar_has_tonal_fill_and_visible_text(
    full_png: &[u8],
    bounds: AndroidBounds,
    require_tonal_fill: bool,
    label: &str,
) {
    let crop = bounds
        .to_visual_crop()
        .unwrap_or_else(|| panic!("{label}: search bar has zero-area bounds: {bounds:?}"));
    assert!(
        crop.height >= 120,
        "{label}: search bar height must be >= 120px for readable Material 3 SearchBar (observed {}px)",
        crop.height
    );
    let cropped = crop_png(full_png, crop)
        .unwrap_or_else(|error| panic!("{label}: crop search bar at {crop:?}: {error}"));
    let img = image::load_from_memory(&cropped)
        .unwrap_or_else(|error| panic!("{label}: decode search bar PNG: {error}"))
        .to_rgba8();
    let width = img.width();
    let height = img.height();

    if require_tonal_fill {
        // Sample the interior of the search pill near the right side before the clear button.
        let sample_x = (width * 72 / 100).min(width.saturating_sub(1));
        let sample_y = height / 2;
        let bg = img.get_pixel(sample_x, sample_y).0;
        let max_channel = bg[0].max(bg[1]).max(bg[2]);
        let min_channel = bg[0].min(bg[1]).min(bg[2]);
        let is_pure_white = min_channel >= 250 && max_channel >= 252;
        assert!(
            !is_pure_white,
            "{label}: Material 3 SearchBar must use tonal surfaceContainerHigh fill, not pure white {bg:?}"
        );
    }

    // Count dark foreground pixels inside the text strip (skip leading search icon and trailing clear icon).
    let x_start = (width * 15 / 100).min(width.saturating_sub(1));
    let x_end = (width * 70 / 100).min(width);
    let y_start = (height * 25 / 100).min(height.saturating_sub(1));
    let y_end = (height * 75 / 100).min(height);
    let mut dark_text_pixels = 0usize;
    for py in y_start..y_end {
        for px in x_start..x_end {
            let [red, green, blue, alpha] = img.get_pixel(px, py).0;
            if alpha < 200 {
                continue;
            }
            let luma =
                (u32::from(red) * 299 + u32::from(green) * 587 + u32::from(blue) * 114) / 1000;
            if luma < 140 {
                dark_text_pixels += 1;
            }
        }
    }
    assert!(
        dark_text_pixels >= 40,
        "{label}: typed text 'DatePicker' must be visibly rendered inside search bar (observed only {dark_text_pixels} dark text pixels in x={x_start}..{x_end}, y={y_start}..{y_end})"
    );
}

fn verify_home_and_search(driver: &AndroidUiDriver) {
    let style_toggle = driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-style-toggle")
        .expect("Locate Material/GPUIKit toggle in TopAppBar");
    let theme_toggle = driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-theme-toggle")
        .expect("Locate Light/Dark toggle in TopAppBar");
    assert_eq!(style_toggle.effective_text(), "Material");
    assert_eq!(theme_toggle.effective_text(), "Dark");

    let home_tree = driver
        .dump_hierarchy(Some(SERVER_PACKAGE))
        .expect("Dump Android home hierarchy");
    assert!(
        home_tree.by_text("Component Explorer").is_some(),
        "TopAppBar must display 'Component Explorer' title"
    );
    assert!(
        home_tree
            .by_text_contains("Preview a control, then open its full example")
            .is_none(),
        "Mobile shell must not dump redundant desktop intro text"
    );

    let home_png = driver
        .visual()
        .capture_screen_png()
        .expect("Capture Android home screen");
    assert_uniform_header_and_body_surface(&home_png, "ServerRendered home (Material)");

    let search_node = driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-catalog-search")
        .expect("Locate mobile-catalog-search");
    let (sx, sy) = search_node.bounds.center();
    driver.tap_point(sx, sy).expect("Tap catalog search bar");
    thread::sleep(Duration::from_millis(400));
    driver
        .input_text("DatePicker")
        .expect("Type DatePicker in catalog search");
    thread::sleep(Duration::from_millis(700));

    let search_png = driver
        .visual()
        .capture_screen_png()
        .expect("Capture Android search screen");
    let search_after = driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-catalog-search")
        .expect("Re-locate mobile-catalog-search");
    assert_search_bar_has_tonal_fill_and_visible_text(
        &search_png,
        search_after.bounds,
        true,
        "ServerRendered catalog search (Material)",
    );
}

fn verify_detail_material_and_gpuikit(driver: &AndroidUiDriver) {
    let date_picker_row = driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-item-DatePicker")
        .expect("Locate filtered DatePicker row");
    let (dx, dy) = date_picker_row.bounds.center();
    driver.tap_point(dx, dy).expect("Tap DatePicker row");
    thread::sleep(Duration::from_millis(900));

    let detail_back = driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-detail-back")
        .expect("Locate TopAppBar back button on detail screen");
    assert!(
        detail_back.bounds.width() > 0 && detail_back.bounds.height() > 0,
        "Detail TopAppBar back button must have non-zero bounds"
    );

    let detail_tree = driver
        .dump_hierarchy(Some(SERVER_PACKAGE))
        .expect("Dump Android detail hierarchy");
    assert!(
        detail_tree.by_text("DatePicker").is_some(),
        "Detail TopAppBar must display 'DatePicker' title"
    );
    assert!(
        detail_tree.by_text("Component Explorer").is_none(),
        "Detail screen must not display redundant 'Component Explorer' heading"
    );
    assert!(
        detail_tree.by_text("Back to components").is_none(),
        "Detail screen must not display duplicate 'Back to components' pill"
    );
    assert!(
        detail_tree
            .by_text_contains("Preview a control, then open its full example")
            .is_none(),
        "Detail screen must not display redundant desktop subtitle"
    );

    let detail_material_png = driver
        .visual()
        .capture_screen_png()
        .expect("Capture Android detail screen (Material)");
    assert_uniform_header_and_body_surface(
        &detail_material_png,
        "ServerRendered detail (Material)",
    );

    let toggle = driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-style-toggle")
        .expect("Locate style toggle on detail screen");
    let (tx, ty) = toggle.bounds.center();
    driver.tap_point(tx, ty).expect("Switch to GPUIKit theme");
    thread::sleep(Duration::from_millis(600));

    let toggle_after = driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-style-toggle")
        .expect("Re-locate style toggle after switch");
    assert_eq!(toggle_after.effective_text(), "GPUIKit");

    let detail_gpui_tree = driver
        .dump_hierarchy(Some(SERVER_PACKAGE))
        .expect("Dump Android detail hierarchy in GPUIKit mode");
    assert!(
        detail_gpui_tree.by_text("DatePicker").is_some(),
        "Detail TopAppBar must keep 'DatePicker' title in GPUIKit mode"
    );
    assert!(
        detail_gpui_tree.by_text("Component Explorer").is_none(),
        "Detail screen must not show redundant 'Component Explorer' heading in GPUIKit mode"
    );
}

#[test]
fn shell_android_live_home_search_and_detail() {
    let driver = AndroidUiDriver::new(AndroidUiConfig::from_env());
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator before running live shell visual tests"
    );
    assert!(
        driver
            .is_package_installed(SERVER_PACKAGE)
            .expect("Check Android Component Explorer package"),
        "Install {SERVER_PACKAGE} on the emulator before running shell visual tests"
    );

    let (_server, endpoint) = if std::net::TcpStream::connect_timeout(
        &"127.0.0.1:8191".parse().expect("Valid default server addr"),
        Duration::from_millis(200),
    )
    .is_ok()
    {
        (None, "http://10.0.2.2:8191/".to_string())
    } else {
        let ctx = foundation_core::env::host();
        let app = component_explorer::server::app(ctx).expect("Build explorer server app");
        let (server, addr) = serve_loopback(app);
        (Some(server), format!("http://10.0.2.2:{}/", addr.port()))
    };

    driver
        .force_stop(SERVER_PACKAGE)
        .expect("Stop existing app");
    driver
        .launch_package(
            SERVER_PACKAGE,
            &[
                ("server", endpoint.as_str()),
                ("index_path", "/catalog/frame"),
            ],
        )
        .expect("Launch Component Explorer on Android");
    thread::sleep(Duration::from_millis(1200));

    verify_home_and_search(&driver);
    verify_detail_material_and_gpuikit(&driver);

    let _ = driver.force_stop(SERVER_PACKAGE);
}
