//! Android visual acceptance tests for the `Tabs` component.
//!
//! Verified Material 3 sliced Portable Network Graphics (PNG) references live in
//! `tests/visuals/tabs/android/references/`. Each live capture reads target
//! element bounds through `AndroidUiDriver` and crops the screenshot with
//! `node.bounds.to_visual_crop()`.

use std::{net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui::components::fields::CalendarDate;
use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, AndroidUiNode,
    StillVisualSpec, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";
const ON_DEVICE_PACKAGE: &str = "io.ewe.examples.componentexplorer.local";
const ANDROID_SCROLL_STEPS: usize = 8;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const TABS_SECTIONS: [(&str, &str); 8] = [
    ("tabs-standard-frame", "standard-light"),
    ("tabs-underline-frame", "underline-light"),
    ("tabs-pill-frame", "pill-light"),
    ("tabs-outline-frame", "outline-light"),
    ("tabs-segmented-frame", "segmented-light"),
    ("tabs-folder-frame", "folder-light"),
    ("tabs-dynamic-frame", "dynamic-light"),
    ("tabs-fill-frame", "fill-light"),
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
        .name("tabs-android-visual-loopback".to_string())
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

fn open_tabs_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for_id(Some(package), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver.input_text("Tabs").expect("Filter catalog to Tabs");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "Tabs catalog card", |tree| {
            tree.nodes
                .iter()
                .find(|node| {
                    node.is_visible()
                        && node.class_name != "android.widget.EditText"
                        && node.text == "Tabs"
                })
                .cloned()
        })
        .expect("Locate Tabs catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open Tabs detail");
    driver
        .wait_for_id(Some(package), "mobile-detail-back")
        .expect("Wait for Tabs TopAppBar");
}

fn is_in_viewport(node: &AndroidUiNode) -> bool {
    node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
}

fn scroll_to_top(driver: &AndroidUiDriver, package: &str) {
    for _ in 0..ANDROID_SCROLL_STEPS {
        if let Ok(Some(node)) = driver.read_node(Some(package), "tabs-size") {
            if is_in_viewport(&node) {
                return;
            }
        }
        let _ = driver.scroll_up(Some(package));
    }
    let _ = driver.wait_for_settled(Some(package));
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

fn ensure_element_visible(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
) -> AndroidUiNode {
    if let Ok(Some(existing)) = driver.read_node(Some(package), element_id) {
        if is_in_viewport(&existing) {
            return existing;
        }
        if existing.is_visible() && existing.bounds.top < 0 {
            for _ in 0..ANDROID_SCROLL_STEPS {
                let _ = driver.scroll_up(Some(package));
                let _ = driver.wait_for_settled(Some(package));
                if let Ok(Some(updated)) = driver.read_node(Some(package), element_id) {
                    if is_in_viewport(&updated) {
                        return updated;
                    }
                }
            }
        }
    }
    let mut node = driver
        .scroll_to_id(Some(package), element_id)
        .unwrap_or_else(|error| panic!("Locate Android element {element_id}: {error}"));
    for _ in 0..3 {
        if is_in_viewport(&node) {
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
        "Element {element_id} remained outside viewport: {:?}",
        node.bounds
    );
    node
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
    let spec = StillVisualSpec::new(visuals_root(), "tabs", slug, VisualPlatform::Android)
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
    ensure_element_visible(driver, package, trigger_id);
    driver
        .tap_id(Some(package), trigger_id)
        .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
    driver
        .wait_for_id(Some(package), target_id)
        .unwrap_or_else(|error| panic!("Wait for {target_id}: {error}"));
}

fn tap_and_wait_absent(driver: &AndroidUiDriver, package: &str, trigger_id: &str, absent_id: &str) {
    ensure_element_visible(driver, package, trigger_id);
    driver
        .tap_id(Some(package), trigger_id)
        .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
    driver
        .wait_for_id_absent(Some(package), absent_id)
        .unwrap_or_else(|error| panic!("Wait for {absent_id} closed: {error}"));
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "Single Android session verifies all Tabs sections, sizes, widths, and interactive states in order"
)]
fn tabs_android_capture_sections() {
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
            "Install {package} before running Android Tabs visual tests"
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

        open_tabs_panel(&driver, package);

        for (idx, theme) in ANDROID_THEME_VARIANTS.into_iter().enumerate() {
            if idx > 0 {
                scroll_to_top(&driver, package);
            }
            select_theme_variant(&driver, package, theme);

            let mut section_crops = Vec::with_capacity(TABS_SECTIONS.len());
            for (element_id, slug) in TABS_SECTIONS {
                let crop = match_element_by_bounds(&driver, package, element_id, slug, theme, mode);
                section_crops.push((slug, crop));
            }
            let standard_crop = &section_crops[0].1;
            let underline_crop = &section_crops[1].1;
            let dynamic_crop = &section_crops[6].1;

            // Switch active tab in Underline Tabs and restore Account.
            ensure_element_visible(&driver, package, "tabs-underline-documents");
            driver
                .tap_id(Some(package), "tabs-underline-documents")
                .expect("Select Documents tab in Underline Tabs");
            let _ = driver.wait_for_settled(Some(package));
            let switched_underline = match_element_by_bounds(
                &driver,
                package,
                "tabs-underline-frame",
                "underline-active-switch-light",
                theme,
                mode,
            );
            assert_ne!(
                underline_crop, &switched_underline,
                "Selecting Documents must change Underline Tabs visually"
            );
            ensure_element_visible(&driver, package, "tabs-underline-account");
            driver
                .tap_id(Some(package), "tabs-underline-account")
                .expect("Restore Account tab");
            let _ = driver.wait_for_settled(Some(package));

            // Capture size menu, XSmall, and Large layouts, then restore Medium.
            scroll_to_top(&driver, package);
            tap_and_wait_present(&driver, package, "tabs-size", "tabs-size-menu");
            match_element_by_bounds(
                &driver,
                package,
                "tabs-size-menu",
                "size-menu-light",
                theme,
                mode,
            );
            tap_and_wait_absent(&driver, package, "tabs-size-xsmall", "tabs-size-menu");
            let xsmall_crop = match_element_by_bounds(
                &driver,
                package,
                "tabs-underline-frame",
                "size-xsmall-light",
                theme,
                mode,
            );

            tap_and_wait_present(&driver, package, "tabs-size", "tabs-size-menu");
            tap_and_wait_absent(&driver, package, "tabs-size-large", "tabs-size-menu");
            let large_crop = match_element_by_bounds(
                &driver,
                package,
                "tabs-underline-frame",
                "size-large-light",
                theme,
                mode,
            );
            assert_ne!(
                xsmall_crop, large_crop,
                "XSmall and Large Tabs layouts must differ visually"
            );
            tap_and_wait_present(&driver, package, "tabs-size", "tabs-size-menu");
            tap_and_wait_absent(&driver, package, "tabs-size-medium", "tabs-size-menu");

            // Capture 90px max-width cap and restore Unlimited.
            tap_and_wait_present(&driver, package, "tabs-max-width", "tabs-width-menu");
            tap_and_wait_absent(&driver, package, "tabs-width-90", "tabs-width-menu");
            let narrow_crop = match_element_by_bounds(
                &driver,
                package,
                "tabs-underline-frame",
                "max-width-90-light",
                theme,
                mode,
            );
            assert_ne!(
                underline_crop, &narrow_crop,
                "Applying 90px max width must change Underline Tabs visually"
            );
            tap_and_wait_present(&driver, package, "tabs-max-width", "tabs-width-menu");
            tap_and_wait_absent(&driver, package, "tabs-width-unlimited", "tabs-width-menu");

            // Capture Dynamic Add Tab and Show More states, then Reset.
            tap_and_wait_present(&driver, package, "tabs-dynamic-add", "tabs-dynamic-3");
            let added_dynamic = match_element_by_bounds(
                &driver,
                package,
                "tabs-dynamic-frame",
                "dynamic-added-light",
                theme,
                mode,
            );
            assert_ne!(
                dynamic_crop, &added_dynamic,
                "Adding a dynamic tab must change Dynamic Tabs visually"
            );

            scroll_to_top(&driver, package);
            tap_and_wait_present(&driver, package, "tabs-options", "tabs-options-menu");
            tap_and_wait_present(&driver, package, "tabs-show-more", "tabs-standard-more");
            let show_more_crop = match_element_by_bounds(
                &driver,
                package,
                "tabs-standard-frame",
                "show-more-light",
                theme,
                mode,
            );
            assert_ne!(
                standard_crop, &show_more_crop,
                "Enabling Show More must change Standard Tabs visually"
            );

            ensure_element_visible(&driver, package, "tabs-reset");
            driver
                .tap_id(Some(package), "tabs-reset")
                .expect("Reset Tabs state");
            let _ = driver.wait_for_settled(Some(package));
        }

        let _ = driver.force_stop(package);
    }
}
