//! Live Android visual acceptance tests for the Component Explorer shell and `Shell` panel.
//!
//! Audits Material Design 3 against the co-located golden pack (`scaffold.png`,
//! `top_app_bar.png`, `navigation_bar.png`) and verifies the live home screen,
//! catalog search, detail `TopAppBar`, and `Shell` panel sections across
//! `Material` and `GpuiKit` in Light and Dark themes.

use std::{fs, io::Cursor, net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui::components::fields::CalendarDate;
use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    crop_png, AndroidBounds, AndroidUiConfig, AndroidUiDriver, AndroidUiNode, VisualRenderMode,
    VisualThemeVariant,
};
use image::ImageReader;

use crate::harness::visuals_root;

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";
const ON_DEVICE_PACKAGE: &str = "io.ewe.examples.componentexplorer.local";
const ANDROID_SCROLL_STEPS: usize = 8;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const AUDITED_M3_GOLDENS: [&str; 3] = ["scaffold.png", "top_app_bar.png", "navigation_bar.png"];

const PANEL_SECTION_FRAMES: [&str; 4] = [
    "shell-rust-card",
    "shell-freq-card",
    "shell-motion-panel",
    "shell-boundary-card",
];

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

fn resolve_explorer_endpoint() -> (Option<LoopbackServer>, String) {
    if std::net::TcpStream::connect_timeout(
        &"127.0.0.1:8191".parse().expect("Valid default server addr"),
        Duration::from_millis(200),
    )
    .is_ok()
    {
        return (None, "http://10.0.2.2:8191/".to_string());
    }
    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        CalendarDate::new(2026, 12, 16).expect("Valid deterministic visual test date"),
    ));
    let app = component_explorer::server::app(ctx).expect("Build explorer server app");
    let (server, addr) = serve_loopback(app);
    (Some(server), format!("http://10.0.2.2:{}/", addr.port()))
}

fn assert_non_uniform_png(png: &[u8], label: &str) {
    assert!(!png.is_empty(), "{label} PNG must not be empty");
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .expect("Detect Android PNG format")
        .decode()
        .expect("Decode Android PNG")
        .to_rgba8();
    let first = img.get_pixel(0, 0);
    assert!(
        img.pixels().any(|px| px != first),
        "{label} PNG must contain non-uniform visual content"
    );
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

fn is_in_viewport(node: &AndroidUiNode) -> bool {
    node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
}

fn scroll_to_top(driver: &AndroidUiDriver, package: &str) {
    for _ in 0..ANDROID_SCROLL_STEPS {
        if let Ok(Some(node)) = driver.read_node(Some(package), "shell-rust-heading") {
            if is_in_viewport(&node) {
                return;
            }
        }
        let _ = driver.scroll_up(Some(package));
        let _ = driver.wait_for_settled(Some(package));
    }
}

fn select_theme_variant(driver: &AndroidUiDriver, package: &str, theme: VisualThemeVariant) {
    let desired = match theme {
        VisualThemeVariant::Material => "Material",
        VisualThemeVariant::GpuiKit => "GPUIKit",
        VisualThemeVariant::AppleIos => return,
    };
    let toggle = driver
        .wait_for_id(Some(package), "mobile-style-toggle")
        .expect("Locate mobile-style-toggle");
    if toggle.effective_text() != desired {
        let (tx, ty) = toggle.bounds.center();
        driver
            .tap_point(tx, ty)
            .expect("Switch Android theme variant");
        thread::sleep(Duration::from_millis(500));
    }
}

fn set_dark_mode(driver: &AndroidUiDriver, package: &str, dark: bool) {
    let expected_label = if dark { "Light" } else { "Dark" };
    let toggle = driver
        .wait_for_id(Some(package), "mobile-theme-toggle")
        .expect("Locate mobile-theme-toggle");
    if toggle.effective_text().trim() != expected_label {
        let (tx, ty) = toggle.bounds.center();
        driver.tap_point(tx, ty).expect("Switch Android dark mode");
        thread::sleep(Duration::from_millis(500));
    }
}

fn try_scroll_into_viewport(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
) -> Option<AndroidUiNode> {
    if let Ok(Some(existing)) = driver.read_node(Some(package), element_id) {
        if is_in_viewport(&existing) {
            return Some(existing);
        }
        if existing.is_visible() && existing.bounds.top < 0 {
            for _ in 0..ANDROID_SCROLL_STEPS {
                let _ = driver.scroll_up(Some(package));
                let _ = driver.wait_for_settled(Some(package));
                if let Ok(Some(updated)) = driver.read_node(Some(package), element_id) {
                    if is_in_viewport(&updated) {
                        return Some(updated);
                    }
                }
            }
        }
    }
    let mut node = driver.scroll_to_id(Some(package), element_id).ok()?;
    for _ in 0..3 {
        if is_in_viewport(&node) {
            return Some(node);
        }
        let dy = if node.bounds.top < 0 {
            -((340 - node.bounds.top).clamp(160, 800))
        } else {
            (node.bounds.top - 340).clamp(160, 800)
        };
        let _ = driver.swipe(540, 1400, 540, 1400 - dy, 650);
        let _ = driver.wait_for_settled(Some(package));
        if let Ok(Some(updated)) = driver.read_node(Some(package), element_id) {
            if updated.is_visible() {
                node = updated;
            }
        }
    }
    if is_in_viewport(&node) {
        Some(node)
    } else {
        None
    }
}

fn ensure_element_visible(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
) -> AndroidUiNode {
    try_scroll_into_viewport(driver, package, element_id).unwrap_or_else(|| {
        panic!("Android element {element_id} remained outside viewport bounds (0..2240)")
    })
}

fn capture_element_by_bounds(driver: &AndroidUiDriver, package: &str, element_id: &str) -> Vec<u8> {
    let node = ensure_element_visible(driver, package, element_id);
    let crop = node.bounds.to_visual_crop().unwrap_or_else(|| {
        panic!(
            "Element {element_id} has zero-area bounds: {:?}",
            node.bounds
        )
    });
    let full_png = driver
        .capture_screenshot()
        .unwrap_or_else(|error| panic!("Capture Android screen for {element_id}: {error}"));
    let cropped = crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop Android element {element_id} at {crop:?}: {error}"));
    assert_non_uniform_png(&cropped, element_id);
    cropped
}

fn open_shell_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for_id(Some(package), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver.input_text("Shell").expect("Filter catalog to Shell");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "Shell catalog card", |tree| {
            tree.nodes
                .iter()
                .find(|node| {
                    node.is_visible()
                        && node.class_name != "android.widget.EditText"
                        && node.text == "Shell"
                })
                .cloned()
        })
        .expect("Locate Shell catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open Shell detail");
    driver
        .wait_for_id(Some(package), "mobile-detail-back")
        .expect("Wait for Shell TopAppBar");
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
fn shell_android_audited_goldens_exist_and_decode() {
    let refs_dir = visuals_root()
        .join("shell")
        .join("android")
        .join("references");
    for file in AUDITED_M3_GOLDENS {
        let path = refs_dir.join(file);
        assert!(
            path.is_file(),
            "Audited Material Design 3 golden missing at {}",
            path.display()
        );
        let bytes = fs::read(&path).expect("Read audited M3 reference");
        assert_non_uniform_png(&bytes, file);
    }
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

    let (_server, endpoint) = resolve_explorer_endpoint();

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

#[test]
fn shell_android_capture_panel_sections() {
    let driver = AndroidUiDriver::new(AndroidUiConfig::from_env());
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator before running live Shell panel visual tests"
    );

    for mode in VisualRenderMode::ALL {
        let package = match mode {
            VisualRenderMode::ServerRendered => SERVER_PACKAGE,
            VisualRenderMode::OnDevice => ON_DEVICE_PACKAGE,
        };
        assert!(
            driver.is_package_installed(package).unwrap_or(false),
            "Install {package} before running Android Shell visual tests"
        );

        let (_server, extras) = match mode {
            VisualRenderMode::ServerRendered => {
                let (server, endpoint) = resolve_explorer_endpoint();
                (
                    server,
                    vec![
                        ("server".to_string(), endpoint),
                        ("index_path".to_string(), "/catalog/frame".to_string()),
                    ],
                )
            }
            VisualRenderMode::OnDevice => (None, Vec::new()),
        };

        driver
            .force_stop(package)
            .expect("Stop previous Component Explorer instance");
        let extra_refs: Vec<(&str, &str)> = extras
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect();
        driver
            .launch_package(package, &extra_refs)
            .expect("Launch Component Explorer on Android");
        thread::sleep(Duration::from_millis(1200));

        open_shell_panel(&driver, package);
        ensure_element_visible(&driver, package, "shell-feed-off");
        driver
            .tap_id(Some(package), "shell-feed-off")
            .expect("Pause Shell quote feed on Android");
        let _ = driver.wait_for_settled(Some(package));

        let mut theme_captures: Vec<Vec<u8>> = Vec::new();
        for (idx, theme) in ANDROID_THEME_VARIANTS.into_iter().enumerate() {
            if idx > 0 {
                scroll_to_top(&driver, package);
            }
            select_theme_variant(&driver, package, theme);
            set_dark_mode(&driver, package, false);

            let rust_light = capture_element_by_bounds(&driver, package, PANEL_SECTION_FRAMES[0]);
            for &section in &PANEL_SECTION_FRAMES[1..] {
                let _ = capture_element_by_bounds(&driver, package, section);
            }
            theme_captures.push(rust_light.clone());

            scroll_to_top(&driver, package);
            set_dark_mode(&driver, package, true);
            let rust_dark = capture_element_by_bounds(&driver, package, PANEL_SECTION_FRAMES[0]);
            assert_ne!(
                rust_light, rust_dark,
                "Light and Dark Shell board cards must differ on Android ({theme:?})"
            );
            set_dark_mode(&driver, package, false);
        }

        if theme_captures.len() == 2 {
            assert_ne!(
                theme_captures[0], theme_captures[1],
                "Material and GPUIKit Shell board cards must render distinctly"
            );
        }
        let _ = driver.force_stop(package);
    }
}
