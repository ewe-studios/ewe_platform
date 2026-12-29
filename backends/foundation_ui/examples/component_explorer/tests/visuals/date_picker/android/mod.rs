//! Live Android visual acceptance tests for the `DatePicker` component.
//!
//! Launches Component Explorer on a booted Android emulator in `ServerRendered` mode,
//! drives real `DatePicker` and `DateTime` interactions, verifies Material Design 3
//! layout and visual parity from live element bounds and pixels, and compares cropped
//! captures against co-located references in `tests/visuals/date_picker/android/references/`.

use std::{net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui::components::fields::CalendarDate;
use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidBounds, AndroidUiConfig, AndroidUiDriver,
    StillVisualSpec, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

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
    let worker = thread::spawn(move || {
        app.server(&address.to_string())
            .serve_with_listener(&listener, &signal);
    });
    (
        LoopbackServer {
            stop,
            worker: Some(worker),
        },
        address,
    )
}

fn capture_element_by_bounds(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
) -> (Vec<u8>, AndroidBounds) {
    let node = driver
        .wait_for_id(Some(package), element_id)
        .unwrap_or_else(|error| panic!("Locate Android element {element_id}: {error}"));
    let crop = node.bounds.to_visual_crop().unwrap_or_else(|| {
        panic!(
            "Element {element_id} has zero-area bounds: {:?}",
            node.bounds
        )
    });
    let full_png = driver
        .visual()
        .capture_screen_png()
        .unwrap_or_else(|error| panic!("Capture Android screen for {element_id}: {error}"));
    let cropped = crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop Android element {element_id} at {crop:?}: {error}"));
    (cropped, node.bounds)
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
        "{label} 7-column calendar grid must fill >=75% of popup width without a blank right void \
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

    let package = std::env::var("EWE_ANDROID_SERVER_PACKAGE")
        .unwrap_or_else(|_| "io.ewe.examples.componentexplorer".to_string());
    assert!(
        driver
            .is_package_installed(&package)
            .expect("Check Android Component Explorer package"),
        "Install {package} on the emulator before running live visual captures"
    );

    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        CalendarDate::new(2026, 12, 16).expect("Valid deterministic visual date"),
    ));
    let app = component_explorer::server::app(ctx).expect("Build explorer server app");
    let (_server, addr) = serve_loopback(app);
    let endpoint = format!("http://10.0.2.2:{}/", addr.port());

    driver.force_stop(&package).expect("Stop existing app");
    driver
        .launch_package(
            &package,
            &[
                ("server", endpoint.as_str()),
                ("index_path", "/catalog/frame"),
            ],
        )
        .expect("Launch Component Explorer on Android");
    thread::sleep(Duration::from_millis(800));

    open_date_picker_panel(&driver, &package);

    let spec_for = |slug: &str| {
        StillVisualSpec::new(visuals_root(), "date_picker", slug, VisualPlatform::Android)
            .with_theme_variant(VisualThemeVariant::Material)
            .with_render_mode(VisualRenderMode::ServerRendered)
    };

    // 1. Default DatePicker popup in Material Design 3 mode.
    tap_element(&driver, &package, "date-picker-default-open");
    assert_material_chrome_present(&driver, &package, "Default DatePicker popup");
    let (default_popup_png, default_popup_bounds) =
        capture_element_by_bounds(&driver, &package, "date-picker-default-popup");
    assert_calendar_fills_popup_width(
        &driver,
        &package,
        default_popup_bounds,
        "date-picker-default-calendar-2026-12-06",
        "date-picker-default-calendar-2026-12-05",
        "Default DatePicker popup",
    );
    let (default_day_png, default_day_bounds) =
        capture_element_by_bounds(&driver, &package, "date-picker-default-calendar-2026-12-16");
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
    assert_still_matches(&spec_for("popover-default-light"), &default_popup_png);

    driver.press_back().expect("Dismiss Default popup");
    thread::sleep(Duration::from_millis(600));

    // 2. DateTime popup (`date-picker-minute`) in Material Design 3 mode.
    tap_element(&driver, &package, "date-picker-minute-open");
    assert_material_chrome_present(&driver, &package, "DateTime DatePicker popup");
    let (datetime_popup_png, datetime_popup_bounds) =
        capture_element_by_bounds(&driver, &package, "date-picker-minute-popup");
    assert_calendar_fills_popup_width(
        &driver,
        &package,
        datetime_popup_bounds,
        "date-picker-minute-calendar-2026-12-06",
        "date-picker-minute-calendar-2026-12-05",
        "DateTime DatePicker popup",
    );
    let (datetime_day_png, datetime_day_bounds) =
        capture_element_by_bounds(&driver, &package, "date-picker-minute-calendar-2026-12-16");
    let dt_day_w = datetime_day_bounds
        .right
        .saturating_sub(datetime_day_bounds.left);
    let dt_day_h = datetime_day_bounds
        .bottom
        .saturating_sub(datetime_day_bounds.top);
    assert!(
        dt_day_w >= 100 && dt_day_h >= 100 && dt_day_w <= 145 && dt_day_h <= 145,
        "DateTime selected day 16 must render a >=40dp Material 3 day cell (observed {dt_day_w}x{dt_day_h}px)"
    );
    assert!(
        datetime_day_png.len() > 8,
        "DateTime selected day 16 capture must return valid PNG bytes"
    );

    let hour_node = driver
        .wait_for_id(Some(&package), "date-picker-minute-time-hour")
        .expect("Locate DateTime hour segment");
    let minute_node = driver
        .wait_for_id(Some(&package), "date-picker-minute-time-minute")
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
    assert_still_matches(&spec_for("popover-datetime-light"), &datetime_popup_png);

    driver.press_back().expect("Dismiss DateTime popup");
    thread::sleep(Duration::from_millis(600));

    // 3. Range DatePicker popup (`date-picker-filled`) in Material Design 3 mode.
    tap_element(&driver, &package, "date-picker-filled-open");
    assert_material_chrome_present(&driver, &package, "Range DatePicker popup");
    let (range_popup_png, _) =
        capture_element_by_bounds(&driver, &package, "date-picker-filled-popup");
    assert_still_matches(&spec_for("popover-range-light"), &range_popup_png);

    let _ = driver.force_stop(&package);
}
