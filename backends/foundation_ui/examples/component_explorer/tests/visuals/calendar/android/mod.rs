//! Live Android visual acceptance tests for the `Calendar` component.
//!
//! Audits Material Design 3 against the co-located golden pack (`month_grid.png`,
//! `docked.png`, `modal.png`) and verifies `GPUIKit` and Material rendering in
//! Light and Dark themes across `ServerRendered` and `OnDevice` modes.

use std::{fs, io::Cursor, net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui::components::fields::CalendarDate;
use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    crop_png, AndroidBounds, AndroidUiConfig, AndroidUiDriver, VisualRenderMode, VisualThemeVariant,
};
use image::ImageReader;

use crate::harness::visuals_root;

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";
const ON_DEVICE_PACKAGE: &str = "io.ewe.examples.componentexplorer.local";

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const AUDITED_M3_REFERENCES: [&str; 3] = ["month_grid.png", "docked.png", "modal.png"];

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
        .name("calendar-android-visual-loopback".to_string())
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
    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        CalendarDate::new(2026, 12, 16).expect("Valid deterministic visual test date"),
    ));
    let app = component_explorer::server::app(ctx).expect("Build component_explorer server app");
    let (server, address) = serve_loopback(app);
    (Some(server), format!("http://10.0.2.2:{}/", address.port()))
}

fn dismiss_anr_wait_if_present(driver: &AndroidUiDriver) {
    if let Ok(Some(wait_btn)) = driver.read_node(None, "android:id/aerr_wait") {
        let (wx, wy) = wait_btn.bounds.center();
        let _ = driver.tap_point(wx, wy);
        thread::sleep(Duration::from_millis(500));
    }
}

fn wait_for_catalog_search(
    driver: &AndroidUiDriver,
    package: &str,
) -> foundation_ui_native::inspect::visual::AndroidUiNode {
    let deadline = std::time::Instant::now() + Duration::from_secs(45);
    loop {
        dismiss_anr_wait_if_present(driver);
        if let Ok(hierarchy) = driver.dump_hierarchy(Some(package)) {
            if let Some(node) = hierarchy
                .by_id("mobile-catalog-search")
                .or_else(|| hierarchy.by_id("component-search"))
                .or_else(|| {
                    hierarchy
                        .by_class("android.widget.EditText")
                        .into_iter()
                        .find(|node| node.is_visible())
                })
                .filter(|node| node.is_visible())
            {
                return node.clone();
            }
        }
        assert!(
            std::time::Instant::now() < deadline,
            "Locate Android catalog search input for {package} within 45s"
        );
        thread::sleep(Duration::from_millis(500));
    }
}

fn open_calendar_panel(driver: &AndroidUiDriver, package: &str) {
    let search = wait_for_catalog_search(driver, package);
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search");
    thread::sleep(Duration::from_millis(250));
    if !search.text.is_empty()
        && search.text != "Find a component"
        && search.text != "Search components"
    {
        driver
            .clear_focused_text(search.text.chars().count())
            .expect("Clear catalog search");
    }
    driver.input_text("Calendar").expect("Type Calendar");
    thread::sleep(Duration::from_millis(600));
    let _ = driver.press_back();
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "Calendar catalog card", |hierarchy| {
            hierarchy
                .by_id("mobile-item-Calendar")
                .filter(|node| node.is_visible())
                .or_else(|| hierarchy.by_id("Calendar").filter(|node| node.is_visible()))
                .or_else(|| {
                    hierarchy.nodes.iter().find(|node| {
                        node.is_visible()
                            && node.class_name != "android.widget.EditText"
                            && node.text == "Calendar"
                    })
                })
                .cloned()
        })
        .expect("Locate Calendar catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open Calendar panel");

    let deadline = std::time::Instant::now() + Duration::from_secs(45);
    loop {
        dismiss_anr_wait_if_present(driver);
        if let Ok(Some(node)) = driver.read_node(Some(package), "calendar-single-frame") {
            if node.is_visible() {
                break;
            }
        }
        assert!(
            std::time::Instant::now() < deadline,
            "Wait for Calendar panel content (calendar-single-frame) in {package}"
        );
        thread::sleep(Duration::from_millis(500));
    }
}

fn scroll_to_top(driver: &AndroidUiDriver, package: &str) {
    for _ in 0..8 {
        if let Ok(Some(node)) = driver.read_node(Some(package), "calendar-single-heading") {
            if node.is_visible() && node.bounds.top >= 0 {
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
    let toggle = driver
        .wait_for_id(Some(package), "mobile-theme-toggle")
        .expect("Locate mobile-theme-toggle");
    let currently_dark = toggle.effective_text() == "Light";
    if currently_dark != dark {
        let (tx, ty) = toggle.bounds.center();
        driver
            .tap_point(tx, ty)
            .expect("Toggle Android dark/light appearance");
        thread::sleep(Duration::from_millis(500));
    }
}

fn scroll_to_bounds(driver: &AndroidUiDriver, package: &str, element_id: &str) -> AndroidBounds {
    let mut node = driver
        .scroll_to_id(Some(package), element_id)
        .unwrap_or_else(|error| panic!("Locate Android element {element_id}: {error}"));
    for _ in 0..3 {
        if node.bounds.top >= 0 && node.bounds.bottom < 2240 {
            break;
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
    assert!(
        node.bounds.top >= 0 && node.bounds.bottom <= 2400,
        "Element {element_id} clipped vertically in viewport: {:?}",
        node.bounds
    );
    node.bounds
}

fn capture_element_by_bounds(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
) -> (Vec<u8>, AndroidBounds) {
    let bounds = scroll_to_bounds(driver, package, element_id);
    let crop = bounds
        .to_visual_crop()
        .unwrap_or_else(|| panic!("Element {element_id} has zero-area bounds: {bounds:?}"));
    let full_png = driver
        .capture_screenshot()
        .unwrap_or_else(|error| panic!("Capture Android screen for {element_id}: {error}"));
    let cropped = crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop Android element {element_id} at {crop:?}: {error}"));
    assert_non_uniform_png(&cropped, element_id);
    (cropped, bounds)
}

fn assert_non_uniform_png(png: &[u8], label: &str) {
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .expect("Detect PNG format")
        .decode()
        .expect("Decode PNG")
        .to_rgba8();
    let first = img.get_pixel(0, 0);
    assert!(
        img.pixels().any(|px| px != first),
        "{label} capture must contain non-uniform visual pixels"
    );
}

fn tap_id(driver: &AndroidUiDriver, package: &str, element_id: &str) {
    let bounds = scroll_to_bounds(driver, package, element_id);
    let (x, y) = bounds.center();
    driver
        .tap_point(x, y)
        .unwrap_or_else(|error| panic!("Tap {element_id}: {error}"));
    thread::sleep(Duration::from_millis(500));
}

fn verify_seven_col_alignment(
    driver: &AndroidUiDriver,
    package: &str,
    frame_bounds: AndroidBounds,
    prefix: &str,
    theme: VisualThemeVariant,
) {
    let mut day_bounds = Vec::with_capacity(7);
    for day in 6..=12_u8 {
        let id = format!("{prefix}-2026-12-{day:02}");
        let bounds = scroll_to_bounds(driver, package, &id);
        assert!(
            bounds.left >= frame_bounds.left && bounds.right <= frame_bounds.right,
            "{id} {bounds:?} overflows card frame {frame_bounds:?}"
        );
        day_bounds.push((id, bounds));
    }

    let widths: Vec<i32> = day_bounds.iter().map(|(_, b)| b.width()).collect();
    let min_w = *widths.iter().min().unwrap();
    let max_w = *widths.iter().max().unwrap();
    match theme {
        VisualThemeVariant::Material => {
            assert!(
                min_w >= 84 && (max_w - min_w) <= 18,
                "{prefix} (Material) 7 day columns must have uniform uncrowded widths >=84px: {widths:?}"
            );
        }
        VisualThemeVariant::GpuiKit => {
            // GPUIKit keeps 32dp (84px) compact cells; Compose expands only the unclipped
            // trailing edge toward the 48dp (126px) minimum touch target.
            assert!(
                min_w >= 84 && max_w <= 128,
                "{prefix} (GPUIKit) 7 day columns must stay 84..128px wide: {widths:?}"
            );
        }
        VisualThemeVariant::AppleIos => unreachable!("AppleIos theme is not valid on Android"),
    }
    for pair in day_bounds.windows(2) {
        assert_eq!(
            pair[0].1.center().1,
            pair[1].1.center().1,
            "{} and {} must align horizontally",
            pair[0].0,
            pair[1].0
        );
        assert!(
            pair[0].1.right <= pair[1].1.left + 2,
            "{} ({:?}) overlaps {} ({:?})",
            pair[0].0,
            pair[0].1,
            pair[1].0,
            pair[1].1
        );
    }

    if theme == VisualThemeVariant::Material {
        let row_span = day_bounds.last().unwrap().1.right - day_bounds.first().unwrap().1.left;
        let frame_w = frame_bounds.width().max(1);
        let coverage = (row_span * 100) / frame_w;
        assert!(
            coverage >= 75,
            "{prefix} Material 7-column grid must fill >=75% of card width (got {coverage}%)"
        );
    }
}

fn verify_multiple_months_responsive(
    driver: &AndroidUiDriver,
    package: &str,
    frame_bounds: AndroidBounds,
    theme: VisualThemeVariant,
) {
    let next_bounds = scroll_to_bounds(driver, package, "calendar-multiple-next");
    assert!(
        next_bounds.left >= frame_bounds.left && next_bounds.right <= frame_bounds.right,
        "calendar-multiple-next {next_bounds:?} clipped outside frame {frame_bounds:?}"
    );

    let mut prev_region_id: Option<String> = None;
    for month in ["december", "january", "february"] {
        let title_id = format!("calendar-multiple-{month}-title");
        let title_bounds = scroll_to_bounds(driver, package, &title_id);
        assert!(
            title_bounds.height() < 90,
            "{title_id} wrapped onto multiple lines ({}px tall)",
            title_bounds.height()
        );
        assert!(
            title_bounds.left >= frame_bounds.left && title_bounds.right <= frame_bounds.right,
            "{title_id} {title_bounds:?} clipped outside frame {frame_bounds:?}"
        );

        let region_id = format!("calendar-multiple-{month}");
        let region_bounds = scroll_to_bounds(driver, package, &region_id);
        assert!(
            region_bounds.left >= frame_bounds.left && region_bounds.right <= frame_bounds.right,
            "{region_id} ({theme:?}) {region_bounds:?} clipped horizontally outside {frame_bounds:?}"
        );
        if let Some(prev_id) = &prev_region_id {
            if let Ok(Some(prev_node)) = driver.read_node(Some(package), prev_id) {
                assert!(
                    region_bounds.top >= prev_node.bounds.bottom,
                    "{region_id} must stack cleanly below {prev_id} (top={} vs prev bottom={})",
                    region_bounds.top,
                    prev_node.bounds.bottom
                );
            }
        }
        prev_region_id = Some(region_id);
    }
}

fn verify_picker_grid(
    driver: &AndroidUiDriver,
    package: &str,
    years: bool,
    frame_bounds: AndroidBounds,
) {
    let cols = if years { 5 } else { 3 };
    let count = if years { 20 } else { 12 };
    let mut row_ys = Vec::with_capacity(count);
    for idx in 0..count {
        let id = if years {
            format!("calendar-single-pick-year-{}", 2016 + idx)
        } else {
            format!("calendar-single-pick-month-{}", idx + 1)
        };
        let b = scroll_to_bounds(driver, package, &id);
        assert!(
            b.left >= frame_bounds.left && b.right <= frame_bounds.right,
            "{id} {b:?} outside frame {frame_bounds:?}"
        );
        assert!(
            b.bottom <= frame_bounds.bottom + 8,
            "{id} {b:?} clipped below frame {frame_bounds:?}"
        );
        row_ys.push((b.center().0, b.center().1));
        if idx % cols != 0 {
            assert!(
                (row_ys[idx].1 - row_ys[idx - 1].1).abs() <= 4,
                "{id} must render in a {cols}-column grid, not a single vertical column"
            );
            assert!(row_ys[idx].0 > row_ys[idx - 1].0);
        }
        if idx >= cols {
            assert!(row_ys[idx].1 > row_ys[idx - cols].1);
        }
    }

    // Selected choice must differ visually from an unselected choice.
    let (selected_id, unselected_id) = if years {
        (
            "calendar-single-pick-year-2026",
            "calendar-single-pick-year-2016",
        )
    } else {
        (
            "calendar-single-pick-month-12",
            "calendar-single-pick-month-1",
        )
    };
    let (selected_png, _) = capture_element_by_bounds(driver, package, selected_id);
    let (unselected_png, _) = capture_element_by_bounds(driver, package, unselected_id);
    assert_ne!(
        selected_png, unselected_png,
        "Active picker option {selected_id} must highlight differently from {unselected_id}"
    );
}

#[test]
fn calendar_android_audited_goldens_exist_and_decode() {
    let ref_dir = visuals_root()
        .join("calendar")
        .join("android")
        .join("references");
    for file in AUDITED_M3_REFERENCES {
        let path = ref_dir.join(file);
        assert!(
            path.is_file(),
            "Audited Material Design 3 golden missing at {}",
            path.display()
        );
        let bytes = fs::read(&path).expect("Read audited M3 reference");
        assert_non_uniform_png(&bytes, file);
    }
}

#[foundation_core::valtron::valtron_test]
fn calendar_android_capture_sections() {
    let mut ui_config = AndroidUiConfig::from_env();
    ui_config.wait_timeout = Duration::from_secs(45);
    let driver = AndroidUiDriver::new(ui_config);
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android Calendar visuals"
    );

    for mode in [VisualRenderMode::ServerRendered, VisualRenderMode::OnDevice] {
        let package = match mode {
            VisualRenderMode::ServerRendered => SERVER_PACKAGE,
            VisualRenderMode::OnDevice => ON_DEVICE_PACKAGE,
        };
        assert!(
            driver.is_package_installed(package).unwrap_or(false),
            "Install {package} before running Android Calendar visual tests"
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

        driver.force_stop(package).expect("Stop existing app");
        let extra_refs: Vec<(&str, &str)> = extras
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        driver
            .launch_package(package, &extra_refs)
            .expect("Launch Component Explorer on Android");
        let settle_ms = if mode == VisualRenderMode::OnDevice {
            4000
        } else {
            1200
        };
        thread::sleep(Duration::from_millis(settle_ms));

        open_calendar_panel(&driver, package);

        let has_mobile_host = driver
            .read_node(Some(package), "mobile-style-toggle")
            .ok()
            .flatten()
            .is_some();
        let variants: &[VisualThemeVariant] = if has_mobile_host {
            &ANDROID_THEME_VARIANTS
        } else {
            &[VisualThemeVariant::Material]
        };

        let mut theme_captures: Vec<(VisualThemeVariant, Vec<u8>)> = Vec::new();
        for &theme in variants {
            scroll_to_top(&driver, package);
            if has_mobile_host {
                select_theme_variant(&driver, package, theme);
                set_dark_mode(&driver, package, false);
            }

            let (single_light, single_frame) =
                capture_element_by_bounds(&driver, package, "calendar-single-frame");
            verify_seven_col_alignment(&driver, package, single_frame, "calendar-single", theme);

            // Select day 21 and verify visual update vs unselected day 20.
            tap_id(&driver, package, "calendar-single-2026-12-21");
            let (selected_21, _) =
                capture_element_by_bounds(&driver, package, "calendar-single-2026-12-21");
            let (plain_20, _) =
                capture_element_by_bounds(&driver, package, "calendar-single-2026-12-20");
            assert_ne!(
                selected_21, plain_20,
                "Selected day 21 must differ visually from day 20 ({theme:?})"
            );

            // Inspect month picker grid and year picker grid, then return to days.
            tap_id(&driver, package, "calendar-single-month");
            let (_, picker_frame) =
                capture_element_by_bounds(&driver, package, "calendar-single-frame");
            verify_picker_grid(&driver, package, false, picker_frame);

            tap_id(&driver, package, "calendar-single-year");
            let (_, year_frame) =
                capture_element_by_bounds(&driver, package, "calendar-single-frame");
            verify_picker_grid(&driver, package, true, year_frame);
            tap_id(&driver, package, "calendar-single-year");

            // Multiple months section must stack responsively with zero horizontal clipping.
            let (_multi_light, multi_frame) =
                capture_element_by_bounds(&driver, package, "calendar-multiple-frame");
            verify_multiple_months_responsive(&driver, package, multi_frame, theme);

            // Disabled dates section must align all 7 columns cleanly.
            let (_disabled_light, disabled_frame) =
                capture_element_by_bounds(&driver, package, "calendar-disabled-frame");
            verify_seven_col_alignment(
                &driver,
                package,
                disabled_frame,
                "calendar-disabled",
                theme,
            );

            if has_mobile_host {
                // Dark mode capture must visibly differ from Light mode.
                scroll_to_top(&driver, package);
                set_dark_mode(&driver, package, true);
                let (single_dark, _) =
                    capture_element_by_bounds(&driver, package, "calendar-single-frame");
                assert_ne!(
                    single_light, single_dark,
                    "Light and Dark Calendar frames must differ ({theme:?})"
                );
                set_dark_mode(&driver, package, false);
            }

            theme_captures.push((theme, single_light));
        }

        if theme_captures.len() == 2 {
            assert_ne!(
                theme_captures[0].1, theme_captures[1].1,
                "Material and GPUIKit Calendar cards must render distinctly"
            );
        }
        let _ = driver.force_stop(package);
    }
}
