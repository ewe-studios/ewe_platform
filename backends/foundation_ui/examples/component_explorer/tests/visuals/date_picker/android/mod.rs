//! Live Android visual acceptance tests for the `DatePicker` component.
//!
//! Launches Component Explorer on a booted Android emulator across both
//! `ServerRendered` and `OnDevice` modes, switches between Material Design 3
//! and `GPUIKit` theme variants, captures every `DatePicker` section and
//! interactive popover by live element bounds, and compares against references
//! in `tests/visuals/date_picker/android/references/`.

use std::{net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui::components::fields::CalendarDate;
use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidBounds, AndroidUiConfig, AndroidUiDriver,
    StillVisualSpec, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";
const ON_DEVICE_PACKAGE: &str = "io.ewe.examples.componentexplorer.local";

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const DATE_PICKER_STATIC_SECTIONS: [(&str, &str); 7] = [
    ("date-picker-sec-default-frame", "default-light"),
    ("date-picker-sec-datetime-frame", "datetime-light"),
    ("date-picker-sec-disabled-frame", "disabled-light"),
    ("date-picker-sec-range-frame", "range-light"),
    ("date-picker-sec-empty-range-frame", "empty-range-light"),
    ("date-picker-sec-year-range-frame", "year-range-light"),
    ("date-picker-sec-custom-frame", "custom-style-light"),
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
        .name("date-picker-visual-loopback".to_string())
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
        CalendarDate::new(2026, 12, 16).expect("Valid deterministic visual date"),
    ));
    let app = component_explorer::server::app(ctx).expect("Build explorer server app");
    let (server, addr) = serve_loopback(app);
    (Some(server), format!("http://10.0.2.2:{}/", addr.port()))
}

fn capture_element_by_bounds(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
) -> (Vec<u8>, AndroidBounds) {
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
        node.bounds.top >= 0,
        "Element {element_id} is clipped above the viewport: {:?}",
        node.bounds
    );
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
    (cropped, node.bounds)
}

fn match_element_by_bounds(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
    slug: &str,
    theme: VisualThemeVariant,
    mode: VisualRenderMode,
) -> (Vec<u8>, AndroidBounds) {
    let (cropped_png, bounds) = capture_element_by_bounds(driver, package, element_id);
    let spec = StillVisualSpec::new(visuals_root(), "date_picker", slug, VisualPlatform::Android)
        .with_theme_variant(theme)
        .with_render_mode(mode);
    assert_still_matches(&spec, &cropped_png);
    (cropped_png, bounds)
}

fn tap_element(driver: &AndroidUiDriver, package: &str, element_id: &str) {
    let node = driver
        .scroll_to_id(Some(package), element_id)
        .unwrap_or_else(|error| panic!("Locate Android element {element_id}: {error}"));
    let (x, y) = node.bounds.center();
    driver
        .tap_point(x, y)
        .unwrap_or_else(|error| panic!("Tap Android element {element_id}: {error}"));
    thread::sleep(Duration::from_millis(700));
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

fn assert_calendar_fills_popup_width(
    driver: &AndroidUiDriver,
    package: &str,
    popup_bounds: AndroidBounds,
    sunday_id: &str,
    saturday_id: &str,
    label: &str,
) {
    let sun = driver
        .wait_for_id(Some(package), sunday_id)
        .unwrap_or_else(|error| panic!("Locate {sunday_id}: {error}"));
    let sat = driver
        .wait_for_id(Some(package), saturday_id)
        .unwrap_or_else(|error| panic!("Locate {saturday_id}: {error}"));
    let popup_width = popup_bounds.right.saturating_sub(popup_bounds.left).max(1);
    let grid_span = sat.bounds.right.saturating_sub(sun.bounds.left);
    let coverage_pct = (grid_span * 100) / popup_width;
    assert!(
        coverage_pct >= 75,
        "{label} 7-column calendar grid must fill >=75% of popup width \
         (observed {coverage_pct}%: grid_span={grid_span}px, popup_width={popup_width}px)"
    );
}

fn assert_material_chrome_present(driver: &AndroidUiDriver, package: &str, label: &str) {
    driver
        .wait_for(Some(package), &format!("{label} Material 3 chrome"), |hierarchy| {
            let has_header = hierarchy.by_text("Select date").is_some();
            let has_actions =
                hierarchy.by_text("Cancel").is_some() && hierarchy.by_text("OK").is_some();
            (has_header && has_actions).then_some(())
        })
        .unwrap_or_else(|error| {
            panic!(
                "{label} must render Material Design 3 'Select date' header and 'Cancel'/'OK' actions: {error}"
            )
        });
}

fn open_date_picker_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for(Some(package), "catalog search input", |hierarchy| {
            hierarchy
                .by_id("mobile-catalog-search")
                .or_else(|| hierarchy.by_id("component-search"))
                .or_else(|| {
                    hierarchy
                        .by_class("android.widget.EditText")
                        .into_iter()
                        .find(|node| node.is_visible())
                })
                .cloned()
        })
        .expect("Locate Android catalog search input");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search");
    thread::sleep(Duration::from_millis(250));
    driver.input_text("DatePicker").expect("Type DatePicker");
    thread::sleep(Duration::from_millis(600));
    let card = driver
        .wait_for(Some(package), "DatePicker catalog card", |hierarchy| {
            hierarchy
                .by_id("DatePicker")
                .filter(|node| node.is_visible())
                .or_else(|| {
                    hierarchy.nodes.iter().find(|node| {
                        node.is_visible()
                            && node.class_name != "android.widget.EditText"
                            && node.text == "DatePicker"
                    })
                })
                .cloned()
        })
        .expect("Locate DatePicker catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open DatePicker panel");
    driver
        .wait_for_id(Some(package), "date-picker-default-open")
        .expect("Wait for DatePicker panel content");
}

#[foundation_core::valtron::valtron_test]
fn date_picker_android_capture_sections() {
    let driver = AndroidUiDriver::new(AndroidUiConfig::from_env());
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );

    for mode in VisualRenderMode::ALL {
        let package = match mode {
            VisualRenderMode::ServerRendered => SERVER_PACKAGE,
            VisualRenderMode::OnDevice => ON_DEVICE_PACKAGE,
        };
        assert!(
            driver
                .is_package_installed(package)
                .expect("Check Android Component Explorer package"),
            "Install {package} on the emulator before running live visual captures"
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
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect();
        driver
            .launch_package(package, &extra_refs)
            .expect("Launch Component Explorer on Android");
        thread::sleep(Duration::from_millis(800));

        open_date_picker_panel(&driver, package);

        for (idx, theme) in ANDROID_THEME_VARIANTS.into_iter().enumerate() {
            if idx > 0 {
                for _ in 0..8 {
                    let _ = driver.scroll_up(Some(package));
                }
                let _ = driver.wait_for_settled(Some(package));
            }
            select_theme_variant(&driver, package, theme);

            // Capture every static section card in this theme and render mode.
            let mut default_section_png = Vec::new();
            for (frame_id, slug) in DATE_PICKER_STATIC_SECTIONS {
                let (png, _) =
                    match_element_by_bounds(&driver, package, frame_id, slug, theme, mode);
                if frame_id == "date-picker-sec-default-frame" {
                    default_section_png = png;
                }
            }

            // Capture size toolbar popover and dismiss it.
            tap_element(&driver, package, "date-picker-size");
            driver
                .wait_for_id(Some(package), "date-picker-size-menu")
                .expect("Wait for date-picker-size-menu");
            match_element_by_bounds(
                &driver,
                package,
                "date-picker-size-menu",
                "size-menu-light",
                theme,
                mode,
            );
            tap_element(&driver, package, "date-picker-size");
            driver
                .wait_for_id_absent(Some(package), "date-picker-size-menu")
                .expect("Wait for date-picker-size-menu to close");

            // 1. Default DatePicker popup.
            tap_element(&driver, package, "date-picker-default-open");
            if theme == VisualThemeVariant::Material {
                assert_material_chrome_present(&driver, package, "Default DatePicker popup");
            }
            let (default_popup_png, default_popup_bounds) = match_element_by_bounds(
                &driver,
                package,
                "date-picker-default-popup",
                "popover-default-light",
                theme,
                mode,
            );
            assert_ne!(
                default_section_png, default_popup_png,
                "Default section and open Default popover crops must differ"
            );
            if theme == VisualThemeVariant::Material {
                assert_calendar_fills_popup_width(
                    &driver,
                    package,
                    default_popup_bounds,
                    "date-picker-default-calendar-2026-12-06",
                    "date-picker-default-calendar-2026-12-05",
                    "Default DatePicker popup",
                );
                let (default_day_png, default_day_bounds) = capture_element_by_bounds(
                    &driver,
                    package,
                    "date-picker-default-calendar-2026-12-16",
                );
                let day_w = default_day_bounds
                    .right
                    .saturating_sub(default_day_bounds.left);
                let day_h = default_day_bounds
                    .bottom
                    .saturating_sub(default_day_bounds.top);
                assert!(
                    day_w >= 100 && day_h >= 100 && day_w <= 145 && day_h <= 145,
                    "Default selected day 16 must render a >=40dp Material 3 day cell (observed {day_w}x{day_h}px)"
                );
                assert!(
                    default_day_png.len() > 8,
                    "Default selected day 16 capture must return valid PNG bytes"
                );
            }
            driver.press_back().expect("Dismiss Default popup");
            thread::sleep(Duration::from_millis(600));

            // 2. DateTime popup (`date-picker-minute`).
            tap_element(&driver, package, "date-picker-minute-open");
            if theme == VisualThemeVariant::Material {
                assert_material_chrome_present(&driver, package, "DateTime DatePicker popup");
            }
            let (_, datetime_popup_bounds) = match_element_by_bounds(
                &driver,
                package,
                "date-picker-minute-popup",
                "popover-datetime-light",
                theme,
                mode,
            );
            if theme == VisualThemeVariant::Material {
                assert_calendar_fills_popup_width(
                    &driver,
                    package,
                    datetime_popup_bounds,
                    "date-picker-minute-calendar-2026-12-06",
                    "date-picker-minute-calendar-2026-12-05",
                    "DateTime DatePicker popup",
                );
                let hour_node = driver
                    .wait_for_id(Some(package), "date-picker-minute-time-hour")
                    .expect("Locate DateTime hour segment");
                let minute_node = driver
                    .wait_for_id(Some(package), "date-picker-minute-time-minute")
                    .expect("Locate DateTime minute segment");
                let hour_h = hour_node.bounds.bottom.saturating_sub(hour_node.bounds.top);
                let minute_h = minute_node
                    .bounds
                    .bottom
                    .saturating_sub(minute_node.bounds.top);
                assert!(
                    hour_h >= 100 && minute_h >= 100,
                    "DateTime hour and minute inputs must render Material 3 tonal boxes (>=100px tall; observed hour={hour_h}px, minute={minute_h}px)"
                );
            }
            driver.press_back().expect("Dismiss DateTime popup");
            thread::sleep(Duration::from_millis(600));

            // 3. Range DatePicker popup (`date-picker-filled`).
            tap_element(&driver, package, "date-picker-filled-open");
            if theme == VisualThemeVariant::Material {
                assert_material_chrome_present(&driver, package, "Range DatePicker popup");
            }
            match_element_by_bounds(
                &driver,
                package,
                "date-picker-filled-popup",
                "popover-range-light",
                theme,
                mode,
            );
            driver.press_back().expect("Dismiss Range popup");
            thread::sleep(Duration::from_millis(600));

            // 4. Disabled dates DatePicker popup (`date-picker-interval`).
            tap_element(&driver, package, "date-picker-interval-open");
            match_element_by_bounds(
                &driver,
                package,
                "date-picker-interval-popup",
                "popover-disabled-light",
                theme,
                mode,
            );
            driver.press_back().expect("Dismiss Disabled popup");
            thread::sleep(Duration::from_millis(600));
        }

        let _ = driver.force_stop(package);
    }
}
