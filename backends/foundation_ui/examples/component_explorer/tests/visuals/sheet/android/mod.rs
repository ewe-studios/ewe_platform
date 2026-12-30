//! Android visual acceptance tests for the `Sheet` component.
//!
//! Co-located Material 3 sliced reference images live in
//! `tests/visuals/sheet/android/references/`. Each live capture reads the
//! target element bounds through `AndroidUiDriver` and crops the screenshot
//! with `node.bounds.to_visual_crop()`.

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

const SHEET_STATIC_SECTIONS: [(&str, &str); 3] = [
    ("sheet-placement-frame", "section-placement-light"),
    ("sheet-scrollable-frame", "section-scrollable-light"),
    ("sheet-focus-back-frame", "section-focus-back-light"),
];

const SHEET_OPEN_PLACEMENTS: [(&str, &str); 5] = [
    ("sheet-open-left", "sheet-left-light"),
    ("sheet-open-right", "sheet-right-light"),
    ("sheet-open-top", "sheet-top-light"),
    ("sheet-open-bottom", "sheet-bottom-light"),
    (
        "sheet-open-scrollable",
        "sheet-scrollable-custom-size-light",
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
        .name("sheet-visual-loopback".to_string())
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

fn open_sheet_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for_id(Some(package), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver.input_text("Sheet").expect("Filter catalog to Sheet");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "Sheet catalog card", |tree| {
            tree.nodes
                .iter()
                .find(|node| {
                    node.is_visible()
                        && node.class_name != "android.widget.EditText"
                        && node.text == "Sheet"
                })
                .cloned()
        })
        .expect("Locate Sheet catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open Sheet detail");
    driver
        .wait_for_id(Some(package), "mobile-detail-back")
        .expect("Wait for Sheet TopAppBar");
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
    let node = driver
        .scroll_to_id(Some(package), node_id)
        .unwrap_or_else(|error| panic!("Locate {node_id} on Android: {error}"));
    let crop = node
        .bounds
        .to_visual_crop()
        .unwrap_or_else(|| panic!("{node_id} has zero-area bounds: {:?}", node.bounds));
    let full_png = driver
        .capture_screenshot()
        .unwrap_or_else(|error| panic!("Capture Android screen for {slug}: {error}"));
    let cropped_png = crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop {node_id} ({crop:?}) for {slug}: {error}"));
    let spec = StillVisualSpec::new(visuals_root(), "sheet", slug, VisualPlatform::Android)
        .with_theme_variant(theme)
        .with_render_mode(mode);
    assert_still_matches(&spec, &cropped_png);
}

#[test]
fn sheet_android_capture_sections() {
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
            "Install {package} before running Android Sheet visual tests"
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

        open_sheet_panel(&driver, package);

        for theme in ANDROID_THEME_VARIANTS {
            select_theme_variant(&driver, package, theme);

            for (node_id, slug) in SHEET_STATIC_SECTIONS {
                capture_and_match_node(&driver, package, node_id, slug, theme, mode);
            }

            for (trigger_id, slug) in SHEET_OPEN_PLACEMENTS {
                driver
                    .scroll_to_id(Some(package), trigger_id)
                    .unwrap_or_else(|error| panic!("Scroll to {trigger_id}: {error}"));
                driver
                    .tap_id(Some(package), trigger_id)
                    .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
                driver
                    .wait_for_id(Some(package), "sheet-panel")
                    .expect("Wait for sheet-panel to open");
                capture_and_match_node(&driver, package, "sheet-panel", slug, theme, mode);
                driver
                    .tap_id(Some(package), "sheet-header-close")
                    .expect("Close sheet-panel");
                driver
                    .wait_for_id_absent(Some(package), "sheet-panel")
                    .expect("Wait for sheet-panel to close");
            }
        }

        let _ = driver.force_stop(package);
    }
}
