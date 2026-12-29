//! Android visual acceptance tests for the `AlertDialog` component.
//!
//! Co-located reference captures live in
//! `tests/visuals/alert_dialog/android/references/`.
//! Material 3 and `GPUIKit` theme variants share per-section crop definitions
//! across on-device and server-rendered frame modes.

use std::{fs, net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, AndroidVisualDriver,
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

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
        .name("alert-dialog-visual-loopback".to_string())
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

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const ALERT_DIALOG_SECTIONS: [(&str, VisualCrop); 12] = [
    ("section-default-light", VisualCrop::new(32, 240, 1016, 280)),
    (
        "section-imperative-api-light",
        VisualCrop::new(32, 540, 1016, 280),
    ),
    ("section-icon-light", VisualCrop::new(32, 840, 1016, 280)),
    (
        "section-destructive-light",
        VisualCrop::new(32, 1140, 1016, 280),
    ),
    (
        "section-without-title-light",
        VisualCrop::new(32, 1440, 1016, 280),
    ),
    (
        "section-custom-footer-light",
        VisualCrop::new(32, 240, 1016, 280),
    ),
    (
        "section-custom-content-light",
        VisualCrop::new(32, 540, 1016, 280),
    ),
    (
        "section-keyboard-light",
        VisualCrop::new(32, 840, 1016, 280),
    ),
    (
        "section-confirm-mode-light",
        VisualCrop::new(32, 1140, 1016, 280),
    ),
    (
        "section-prevent-close-light",
        VisualCrop::new(32, 1440, 1016, 280),
    ),
    ("modal-default-light", VisualCrop::new(80, 760, 920, 680)),
    (
        "modal-prevent-close-light",
        VisualCrop::new(80, 760, 920, 720),
    ),
];

fn build_android_specs() -> Vec<(StillVisualSpec, VisualCrop)> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in ANDROID_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for (section, crop) in ALERT_DIALOG_SECTIONS {
                let spec =
                    StillVisualSpec::new(&root, "alert_dialog", section, VisualPlatform::Android)
                        .with_theme_variant(theme)
                        .with_render_mode(mode)
                        .with_actual_crop(crop);
                specs.push((spec, crop));
            }
        }
    }
    specs
}

#[test]
fn alert_dialog_android_capture_sections() {
    let driver = AndroidVisualDriver::default();
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );

    for (spec, crop) in build_android_specs() {
        let cropped_png = driver
            .capture_cropped_png(crop)
            .unwrap_or_else(|error| panic!("Capture Android {}: {error}", spec.artifact_name()));
        let spec_without_double_crop = StillVisualSpec::new(
            visuals_root(),
            "alert_dialog",
            spec.name,
            VisualPlatform::Android,
        )
        .with_theme_variant(spec.theme_variant.expect("Android theme variant"))
        .with_render_mode(spec.render_mode.expect("Android render mode"));
        assert_still_matches(&spec_without_double_crop, &cropped_png);
    }
}

fn open_alert_dialog_and_trigger_sync_cancelled(driver: &AndroidUiDriver) {
    let search = driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver
        .input_text("AlertDialog")
        .expect("Filter catalog to AlertDialog");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(SERVER_PACKAGE), "AlertDialog catalog card", |tree| {
            tree.nodes
                .iter()
                .find(|node| {
                    node.is_visible()
                        && node.class_name != "android.widget.EditText"
                        && node.text == "AlertDialog"
                })
                .cloned()
        })
        .expect("Locate AlertDialog catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open AlertDialog detail");
    driver
        .wait_for_id(Some(SERVER_PACKAGE), "mobile-detail-back")
        .expect("Wait for AlertDialog TopAppBar");

    driver
        .scroll_to_id(Some(SERVER_PACKAGE), "alert-dialog-sync")
        .expect("Scroll to Close During Sync button");
    driver
        .tap_id(Some(SERVER_PACKAGE), "alert-dialog-sync")
        .expect("Open Close During Sync dialog");
    driver
        .wait_for_text(Some(SERVER_PACKAGE), "Sync in progress")
        .expect("Wait for Sync in progress modal");
    let confirm = driver
        .wait_for(Some(SERVER_PACKAGE), "Sync dialog Close button", |tree| {
            tree.by_id("alert-dialog-confirm")
                .or_else(|| tree.by_text("Close"))
                .cloned()
        })
        .expect("Locate Close button in Sync in progress modal");
    let (btn_x, btn_y) = confirm.bounds.center();
    driver
        .tap_point(btn_x, btn_y)
        .expect("Tap Close in Sync in progress modal");
    driver
        .wait_for(Some(SERVER_PACKAGE), "Sync cancelled toast", |tree| {
            tree.by_id("alert-dialog-result")
                .or_else(|| tree.by_text("Sync cancelled"))
                .cloned()
        })
        .expect("Wait for Sync cancelled notification");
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

fn assert_sync_notification_layout(
    driver: &AndroidUiDriver,
    screenshot: &[u8],
    scan_path: &std::path::Path,
) -> (i32, i32) {
    let tree = driver
        .dump_hierarchy(Some(SERVER_PACKAGE))
        .expect("Dump live Android hierarchy with Sync cancelled visible");
    let viewport = tree
        .viewport_bounds()
        .expect("Read Android viewport bounds");
    let back_button = tree
        .by_id("mobile-detail-back")
        .expect("Locate Back arrow in TopAppBar");
    let title_node = tree
        .by_text("AlertDialog")
        .expect("Locate AlertDialog title in TopAppBar");
    let card_node = tree
        .by_id("ewe-notification-card")
        .or_else(|| tree.by_id("alert-dialog-notification"))
        .or_else(|| tree.by_id("alert-dialog-result"))
        .or_else(|| tree.by_text("Sync cancelled"))
        .expect("Locate Sync cancelled notification");

    assert!(
        !card_node.bounds.overlaps(&back_button.bounds),
        "Notification {:?} overlaps Back button {:?} (see {})",
        card_node.bounds,
        back_button.bounds,
        scan_path.display()
    );
    assert!(
        !card_node.bounds.overlaps(&title_node.bounds),
        "Notification {:?} overlaps TopAppBar title {:?} (see {})",
        card_node.bounds,
        title_node.bounds,
        scan_path.display()
    );
    assert!(
        card_node.bounds.top >= back_button.bounds.bottom,
        "Notification top ({}) must sit below TopAppBar bottom ({}) (see {})",
        card_node.bounds.top,
        back_button.bounds.bottom,
        scan_path.display()
    );
    assert!(
        card_node.bounds.left >= 16 && card_node.bounds.right <= viewport.right - 16,
        "Notification {:?} exceeds horizontal margins of viewport {:?} (see {})",
        card_node.bounds,
        viewport,
        scan_path.display()
    );

    let card_crop = card_node
        .bounds
        .to_visual_crop()
        .expect("Notification card must have visible crop bounds");
    assert!(
        card_crop.height >= 96,
        "Notification card height ({}px) is too small for a padded elevated Material 3 card (see {})",
        card_crop.height,
        scan_path.display()
    );
    let _cropped = crop_png(screenshot, card_crop).expect("Crop notification card from live PNG");

    assert!(
        tree.by_id("ewe-notification-dismiss").is_some(),
        "Floating notification must expose a dismiss button (ewe-notification-dismiss)"
    );
    back_button.bounds.center()
}

#[test]
fn alert_dialog_android_sync_notification_visual_and_back_navigation() {
    let driver = AndroidUiDriver::new(AndroidUiConfig::from_env());
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual tests"
    );
    assert!(
        driver.is_package_installed(SERVER_PACKAGE).unwrap_or(false),
        "Install {SERVER_PACKAGE} before running Android AlertDialog visual tests"
    );

    let (_server, endpoint) = resolve_explorer_endpoint();
    driver
        .force_stop(SERVER_PACKAGE)
        .expect("Stop previous Component Explorer instance");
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

    open_alert_dialog_and_trigger_sync_cancelled(&driver);

    let screenshot = driver
        .capture_screenshot()
        .expect("Capture live Android AlertDialog notification screenshot");
    let scan_dir = visuals_root().join(".scans/alert_dialog");
    fs::create_dir_all(&scan_dir).expect("Create AlertDialog visual scan directory");
    let scan_path = scan_dir.join("android-sync-notification-live.png");
    fs::write(&scan_path, &screenshot).expect("Write live AlertDialog notification screenshot");

    let (bx, by) = assert_sync_notification_layout(&driver, &screenshot, &scan_path);
    driver
        .tap_point(bx, by)
        .expect("Tap Back arrow while notification is visible");
    driver
        .wait_for(Some(SERVER_PACKAGE), "Returned to catalog", |after| {
            let at_catalog = after.by_id("mobile-catalog-search").is_some()
                || after.by_text("Components").is_some();
            at_catalog.then_some(())
        })
        .expect("Back arrow must return to catalog even while notification is visible");

    let _ = driver.force_stop(SERVER_PACKAGE);
}
