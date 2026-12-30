//! Android visual acceptance tests for the `Combobox` component.
//!
//! Co-located reference captures live in
//! `tests/visuals/combobox/android/references/`.
//! Material 3 and `GPUIKit` tests verify all `Combobox` sections and popup
//! states across on-device and server-rendered frame modes.

use std::{net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, StillVisualSpec,
    VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";
const ON_DEVICE_PACKAGE: &str = "io.ewe.examples.componentexplorer.local";

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const COMBOBOX_STATIC_SECTIONS: [(&str, &str); 15] = [
    ("combobox-default-frame", "default-light"),
    ("combobox-multiple-frame", "multiple-light"),
    ("combobox-groups-frame", "groups-light"),
    ("combobox-disabled-frame", "disabled-light"),
    ("combobox-icons-frame", "icons-light"),
    ("combobox-check-frame", "check-light"),
    ("combobox-footer-frame", "footer-light"),
    ("combobox-custom-frame", "custom-light"),
    ("combobox-badges-frame", "badges-light"),
    ("combobox-maximum-frame", "maximum-light"),
    ("combobox-pinned-frame", "pinned-light"),
    ("combobox-rich-frame", "rich-light"),
    ("combobox-overflow-frame", "overflow-light"),
    ("combobox-count-frame", "count-light"),
    ("combobox-values-frame", "values-light"),
];

const COMBOBOX_POPUP_STATES: [(&str, &str, &str, &str); 7] = [
    (
        "combobox-default-trigger",
        "combobox-default-popup",
        "combobox-default-query",
        "popup-open-light",
    ),
    (
        "combobox-groups-trigger",
        "combobox-groups-popup",
        "combobox-groups-heading-0",
        "groups-popup-light",
    ),
    (
        "combobox-disabled-trigger",
        "combobox-disabled-popup",
        "combobox-disabled-row-1",
        "disabled-popup-light",
    ),
    (
        "combobox-icons-trigger",
        "combobox-icons-popup",
        "combobox-icons-row-0-icon",
        "icons-popup-light",
    ),
    (
        "combobox-check-trigger",
        "combobox-check-popup",
        "combobox-check-row-0",
        "check-popup-light",
    ),
    (
        "combobox-footer-trigger",
        "combobox-footer-popup",
        "combobox-footer-add",
        "footer-popup-light",
    ),
    (
        "combobox-rich-trigger",
        "combobox-rich-popup",
        "combobox-rich-row-0-badge",
        "rich-popup-light",
    ),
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
        .name("combobox-visual-loopback".to_string())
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
    let app = component_explorer::server::app(ctx).expect("Build component_explorer server app");
    let (server, address) = serve_loopback(app);
    (Some(server), format!("http://10.0.2.2:{}/", address.port()))
}

fn open_combobox_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for_id(Some(package), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver
        .input_text("Combobox")
        .expect("Filter catalog to Combobox");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "Combobox catalog card", |tree| {
            tree.nodes
                .iter()
                .find(|node| {
                    node.is_visible()
                        && node.class_name != "android.widget.EditText"
                        && node.text == "Combobox"
                })
                .cloned()
        })
        .expect("Locate Combobox catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open Combobox detail");
    driver
        .wait_for_id(Some(package), "mobile-detail-back")
        .expect("Wait for Combobox TopAppBar");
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

fn capture_and_match_node(
    driver: &AndroidUiDriver,
    package: &str,
    node_id: &str,
    slug: &str,
    theme: VisualThemeVariant,
    mode: VisualRenderMode,
) {
    let mut node = driver
        .scroll_to_id(Some(package), node_id)
        .unwrap_or_else(|error| panic!("Locate {node_id} on Android: {error}"));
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
        if let Ok(Some(updated)) = driver.read_node(Some(package), node_id) {
            if updated.is_visible() {
                node = updated;
            }
        }
    }
    assert!(
        node.bounds.top >= 0,
        "Element {node_id} is clipped above the viewport: {:?}",
        node.bounds
    );
    let crop = node
        .bounds
        .to_visual_crop()
        .unwrap_or_else(|| panic!("{node_id} has zero-area bounds: {:?}", node.bounds));
    let full_png = driver
        .capture_screenshot()
        .unwrap_or_else(|error| panic!("Capture Android screen for {slug}: {error}"));
    let cropped_png = crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop {node_id} ({crop:?}) for {slug}: {error}"));
    let spec = StillVisualSpec::new(visuals_root(), "combobox", slug, VisualPlatform::Android)
        .with_theme_variant(theme)
        .with_render_mode(mode);
    assert_still_matches(&spec, &cropped_png);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "Single Android session verifies all Combobox sections, popups, and empty state in order"
)]
fn combobox_android_capture_sections() {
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
            "Install {package} before running Android Combobox visual tests"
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

        open_combobox_panel(&driver, package);

        for (idx, theme) in ANDROID_THEME_VARIANTS.into_iter().enumerate() {
            if idx > 0 {
                for _ in 0..8 {
                    let _ = driver.scroll_up(Some(package));
                }
                let _ = driver.wait_for_settled(Some(package));
            }
            select_theme_variant(&driver, package, theme);

            for (node_id, slug) in COMBOBOX_STATIC_SECTIONS {
                capture_and_match_node(&driver, package, node_id, slug, theme, mode);
            }

            for (trigger_id, popup_id, ready_id, slug) in COMBOBOX_POPUP_STATES {
                driver
                    .scroll_to_id(Some(package), trigger_id)
                    .unwrap_or_else(|error| panic!("Scroll to {trigger_id}: {error}"));
                driver
                    .tap_id(Some(package), trigger_id)
                    .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
                driver
                    .wait_for_id(Some(package), ready_id)
                    .unwrap_or_else(|error| panic!("Wait for {ready_id}: {error}"));
                capture_and_match_node(&driver, package, popup_id, slug, theme, mode);
                driver
                    .tap_id(Some(package), trigger_id)
                    .unwrap_or_else(|error| panic!("Close {trigger_id}: {error}"));
                driver
                    .wait_for_id_absent(Some(package), popup_id)
                    .unwrap_or_else(|error| panic!("Wait for {popup_id} closed: {error}"));
            }

            // Capture empty search state inside the Default combobox popup.
            driver
                .scroll_to_id(Some(package), "combobox-default-trigger")
                .expect("Scroll to combobox-default-trigger");
            driver
                .tap_id(Some(package), "combobox-default-trigger")
                .expect("Open default combobox for empty search capture");
            driver
                .type_into_id(Some(package), "combobox-default-query", "zzzz-no-match")
                .expect("Type unmatched query into combobox-default-query");
            driver
                .wait_for_id(Some(package), "combobox-default-empty-icon")
                .expect("Wait for empty state icon");
            capture_and_match_node(
                &driver,
                package,
                "combobox-default-popup",
                "empty-search-light",
                theme,
                mode,
            );
            driver
                .tap_id(Some(package), "combobox-default-trigger")
                .expect("Close default combobox after empty search capture");
            driver
                .wait_for_id_absent(Some(package), "combobox-default-popup")
                .expect("Wait for default popup to close");
        }

        let _ = driver.force_stop(package);
    }
}
