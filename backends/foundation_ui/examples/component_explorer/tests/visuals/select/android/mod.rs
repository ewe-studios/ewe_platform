//! Android visual acceptance tests for the `Select` component.
//!
//! Co-located Material 3 and GPUI Kit reference images live in
//! `tests/visuals/select/android/references/`. Each live capture reads target
//! element bounds through `AndroidUiDriver` and crops the screenshot with
//! `node.bounds.to_visual_crop()`.

use std::{net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui::components::fields::CalendarDate;
use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, StillVisualSpec,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";
const ON_DEVICE_PACKAGE: &str = "io.ewe.examples.componentexplorer.local";
const ANDROID_SCROLL_STEPS: usize = 8;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const STATIC_SECTIONS: [(&str, &str); 11] = [
    ("select-country-frame", "search-and-clear-light"),
    ("select-fruit-frame", "menu-width-light"),
    ("select-locked-frame", "disabled-light"),
    ("select-interface-frame", "title-prefix-light"),
    ("select-compact-frame", "menu-height-light"),
    ("var-select-location-frame", "variable-height-light"),
    ("var-select-channel-frame", "variable-long-text-light"),
    ("select-language-frame", "search-light"),
    ("select-empty-frame", "empty-light"),
    ("select-region-frame", "custom-appearance-light"),
    ("select-values-frame", "values-light"),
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
        .name("select-android-visual-loopback".to_string())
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
    let app = component_explorer::server::app(ctx).expect("Build component_explorer server app");
    let (server, address) = serve_loopback(app);
    (Some(server), format!("http://10.0.2.2:{}/", address.port()))
}

fn open_select_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for_id(Some(package), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver
        .input_text("Select")
        .expect("Filter catalog to Select");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "Select catalog card", |tree| {
            tree.nodes
                .iter()
                .find(|node| {
                    node.is_visible()
                        && node.class_name != "android.widget.EditText"
                        && node.text == "Select"
                })
                .cloned()
        })
        .expect("Locate Select catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open Select detail");
    driver
        .wait_for_id(Some(package), "mobile-detail-back")
        .expect("Wait for Select TopAppBar");
}

fn scroll_to_top(driver: &AndroidUiDriver, package: &str) {
    for _ in 0..ANDROID_SCROLL_STEPS {
        if let Ok(Some(node)) = driver.read_node(Some(package), "select-country-frame") {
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

fn capture_element_by_bounds(driver: &AndroidUiDriver, package: &str, element_id: &str) -> Vec<u8> {
    if let Ok(Some(existing)) = driver.read_node(Some(package), element_id) {
        if existing.is_visible() && existing.bounds.top < 0 {
            for _ in 0..ANDROID_SCROLL_STEPS {
                let _ = driver.scroll_up(Some(package));
                let _ = driver.wait_for_settled(Some(package));
                if let Ok(Some(updated)) = driver.read_node(Some(package), element_id) {
                    if updated.is_visible() && updated.bounds.top >= 0 {
                        break;
                    }
                }
            }
        }
    }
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
        node.bounds.top >= 0 && node.bounds.bottom < 2240,
        "Element {element_id} is clipped outside the viewport: {:?}",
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
    crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop Android element {element_id} at {crop:?}: {error}"))
}

fn match_element_by_bounds(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
    slug: &str,
    theme: VisualThemeVariant,
    mode: VisualRenderMode,
) -> Vec<u8> {
    let cropped_png = capture_element_by_bounds(driver, package, element_id);
    let spec = StillVisualSpec::new(visuals_root(), "select", slug, VisualPlatform::Android)
        .with_theme_variant(theme)
        .with_render_mode(mode);
    assert_still_matches(&spec, &cropped_png);
    cropped_png
}

fn tap_and_wait_present(
    driver: &AndroidUiDriver,
    package: &str,
    trigger_id: &str,
    target_id: &str,
) {
    driver
        .scroll_to_id(Some(package), trigger_id)
        .unwrap_or_else(|error| panic!("Scroll to {trigger_id}: {error}"));
    driver
        .tap_id(Some(package), trigger_id)
        .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
    driver
        .wait_for_id(Some(package), target_id)
        .unwrap_or_else(|error| panic!("Wait for {target_id}: {error}"));
}

fn tap_and_wait_absent(driver: &AndroidUiDriver, package: &str, trigger_id: &str, absent_id: &str) {
    driver
        .scroll_to_id(Some(package), trigger_id)
        .unwrap_or_else(|error| panic!("Scroll to {trigger_id}: {error}"));
    driver
        .tap_id(Some(package), trigger_id)
        .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
    driver
        .wait_for_id_absent(Some(package), absent_id)
        .unwrap_or_else(|error| panic!("Wait for {absent_id} closed: {error}"));
}

fn dismiss_popup(driver: &AndroidUiDriver, package: &str, menu_id: &str) {
    driver
        .press_back()
        .expect("Dismiss open Android select popup");
    driver
        .wait_for_id_absent(Some(package), menu_id)
        .unwrap_or_else(|error| panic!("Wait for {menu_id} closed: {error}"));
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "Single Android session verifies all Select sections, popups, and size variants in order"
)]
fn select_android_capture_sections() {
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
            driver.is_package_installed(package).unwrap_or(false),
            "Install {package} before running Android Select visual tests"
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

        open_select_panel(&driver, package);

        for (idx, theme) in ANDROID_THEME_VARIANTS.into_iter().enumerate() {
            if idx > 0 {
                scroll_to_top(&driver, package);
            }
            select_theme_variant(&driver, package, theme);

            for (node_id, slug) in STATIC_SECTIONS {
                match_element_by_bounds(&driver, package, node_id, slug, theme, mode);
            }

            // Capture Fruit dropdown popup and post-selection state.
            tap_and_wait_present(
                &driver,
                package,
                "select-fruit-trigger",
                "select-fruit-menu",
            );
            match_element_by_bounds(
                &driver,
                package,
                "select-fruit-menu",
                "dropdown-open-light",
                theme,
                mode,
            );
            tap_and_wait_absent(&driver, package, "select-fruit-apple", "select-fruit-menu");
            match_element_by_bounds(
                &driver,
                package,
                "select-fruit-frame",
                "fruit-selected-light",
                theme,
                mode,
            );

            // Capture searchable Country popup and cleared frame.
            scroll_to_top(&driver, package);
            let initial_country =
                capture_element_by_bounds(&driver, package, "select-country-frame");
            tap_and_wait_present(
                &driver,
                package,
                "select-country-trigger",
                "select-country-menu",
            );
            match_element_by_bounds(
                &driver,
                package,
                "select-country-menu",
                "searchable-popup-light",
                theme,
                mode,
            );
            tap_and_wait_absent(
                &driver,
                package,
                "select-clear-country",
                "select-country-menu",
            );
            let cleared_country = match_element_by_bounds(
                &driver,
                package,
                "select-country-frame",
                "search-and-clear-cleared-light",
                theme,
                mode,
            );
            assert_ne!(
                initial_country, cleared_country,
                "Clearing Country must change the Search and clear frame visually"
            );

            // Capture Variable item height and Empty popups.
            tap_and_wait_present(
                &driver,
                package,
                "var-select-location-trigger",
                "var-select-location-menu",
            );
            let variable_popup = match_element_by_bounds(
                &driver,
                package,
                "var-select-location-menu",
                "variable-height-popup-light",
                theme,
                mode,
            );
            dismiss_popup(&driver, package, "var-select-location-menu");

            tap_and_wait_present(
                &driver,
                package,
                "select-empty-trigger",
                "select-empty-menu",
            );
            let empty_popup = match_element_by_bounds(
                &driver,
                package,
                "select-empty-menu",
                "empty-popup-light",
                theme,
                mode,
            );
            assert_ne!(
                variable_popup, empty_popup,
                "Variable height and Empty popups must differ visually"
            );
            dismiss_popup(&driver, package, "select-empty-menu");

            // Capture Size menu and Large variant, then restore Medium and Argentina.
            scroll_to_top(&driver, package);
            tap_and_wait_present(&driver, package, "select-size", "select-size-menu");
            match_element_by_bounds(
                &driver,
                package,
                "select-size-menu",
                "size-menu-light",
                theme,
                mode,
            );
            tap_and_wait_absent(&driver, package, "select-size-large", "select-size-menu");
            match_element_by_bounds(
                &driver,
                package,
                "select-country-frame",
                "size-large-light",
                theme,
                mode,
            );

            tap_and_wait_present(&driver, package, "select-size", "select-size-menu");
            tap_and_wait_absent(&driver, package, "select-size-medium", "select-size-menu");
        }

        let _ = driver.force_stop(package);
    }
}
