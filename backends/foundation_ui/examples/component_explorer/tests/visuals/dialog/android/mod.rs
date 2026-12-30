//! Android visual acceptance tests for the `Dialog` component.
//!
//! Reference images live in `tests/visuals/dialog/android/references/`.
//! Each live capture reads target bounds through `AndroidUiDriver` and crops
//! the screenshot with `node.bounds.to_visual_crop()`.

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

const TRIGGER_SECTIONS: [(&str, &str); 9] = [
    ("dialog-open-frame", "section-default-light"),
    ("dialog-custom-frame", "section-custom-actions-light"),
    ("dialog-scroll-frame", "section-scrollable-light"),
    ("dialog-table-frame", "section-data-table-light"),
    ("dialog-untitled-frame", "section-without-title-light"),
    ("dialog-padding-frame", "section-padding-light"),
    ("dialog-style-frame", "section-custom-style-light"),
    ("dialog-width-frame", "section-custom-content-light"),
    ("dialog-text-frame", "section-selectable-text-light"),
];

const MODAL_VARIANTS: [(&str, &str); 9] = [
    ("dialog-open", "modal-default-light"),
    ("dialog-custom", "modal-custom-actions-light"),
    ("dialog-scroll", "modal-scrollable-light"),
    ("dialog-table", "modal-data-table-light"),
    ("dialog-untitled", "modal-without-title-light"),
    ("dialog-padding", "modal-padding-light"),
    ("dialog-style", "modal-custom-style-light"),
    ("dialog-width", "modal-custom-content-light"),
    ("dialog-text", "modal-selectable-text-light"),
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
        .name("dialog-visual-loopback".to_string())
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

fn open_dialog_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for_id(Some(package), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver
        .input_text("Dialog")
        .expect("Filter catalog to Dialog");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "Dialog catalog card", |tree| {
            tree.nodes
                .iter()
                .find(|node| {
                    node.is_visible()
                        && node.class_name != "android.widget.EditText"
                        && node.text == "Dialog"
                })
                .cloned()
        })
        .expect("Locate Dialog catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open Dialog detail");
    driver
        .wait_for_id(Some(package), "mobile-detail-back")
        .expect("Wait for Dialog TopAppBar");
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
    let spec = StillVisualSpec::new(visuals_root(), "dialog", slug, VisualPlatform::Android)
        .with_theme_variant(theme)
        .with_render_mode(mode);
    assert_still_matches(&spec, &cropped_png);
    cropped_png
}

fn toggle_dialog_option(driver: &AndroidUiDriver, package: &str, option_id: &str) {
    driver
        .scroll_to_id(Some(package), "dialog-options")
        .expect("Scroll to dialog-options");
    driver
        .tap_id(Some(package), "dialog-options")
        .expect("Tap dialog-options");
    driver
        .wait_for_id(Some(package), "dialog-options-menu")
        .expect("Wait for dialog-options-menu");
    driver
        .tap_id(Some(package), option_id)
        .unwrap_or_else(|error| panic!("Tap {option_id}: {error}"));
    driver
        .wait_for_id_absent(Some(package), "dialog-options-menu")
        .expect("Wait for dialog-options-menu to close");
}

fn capture_android_theme_variant(
    driver: &AndroidUiDriver,
    package: &str,
    theme: VisualThemeVariant,
    mode: VisualRenderMode,
) {
    select_theme_variant(driver, package, theme);

    let mut default_trigger_crop = Vec::new();
    for (frame_id, slug) in TRIGGER_SECTIONS {
        let crop = match_element_by_bounds(driver, package, frame_id, slug, theme, mode);
        if frame_id == "dialog-open-frame" {
            default_trigger_crop = crop;
        }
    }

    match_element_by_bounds(
        driver,
        package,
        "dialog-focus-heading",
        "section-focus-return-light",
        theme,
        mode,
    );

    capture_android_options_menu(driver, package, theme, mode);
    capture_android_modals(driver, package, theme, mode, &default_trigger_crop);
    capture_android_share_and_locked(driver, package, theme, mode);
}

fn capture_android_options_menu(
    driver: &AndroidUiDriver,
    package: &str,
    theme: VisualThemeVariant,
    mode: VisualRenderMode,
) {
    driver
        .scroll_to_id(Some(package), "dialog-options")
        .expect("Scroll to dialog-options");
    driver
        .tap_id(Some(package), "dialog-options")
        .expect("Open Dialog options menu");
    driver
        .wait_for_id(Some(package), "dialog-options-menu")
        .expect("Wait for Dialog options menu");
    match_element_by_bounds(
        driver,
        package,
        "dialog-options-menu",
        "options-menu-light",
        theme,
        mode,
    );
    driver
        .tap_id(Some(package), "dialog-options")
        .expect("Close Dialog options menu");
    driver
        .wait_for_id_absent(Some(package), "dialog-options-menu")
        .expect("Wait for Dialog options menu to close");
}

fn capture_android_modals(
    driver: &AndroidUiDriver,
    package: &str,
    theme: VisualThemeVariant,
    mode: VisualRenderMode,
    default_trigger_crop: &[u8],
) {
    for (trigger_id, slug) in MODAL_VARIANTS {
        driver
            .scroll_to_id(Some(package), trigger_id)
            .unwrap_or_else(|error| panic!("Scroll to {trigger_id}: {error}"));
        driver
            .tap_id(Some(package), trigger_id)
            .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
        driver
            .wait_for_id(Some(package), "dialog-content")
            .expect("Wait for dialog-content");
        let modal_crop =
            match_element_by_bounds(driver, package, "dialog-content", slug, theme, mode);
        if trigger_id == "dialog-open" {
            assert_ne!(
                default_trigger_crop,
                modal_crop.as_slice(),
                "Default Dialog trigger and open modal crops must differ"
            );
            driver
                .tap_id(Some(package), "dialog-other-open")
                .expect("Open nested dialog");
            driver
                .wait_for_id(Some(package), "dialog-other-content")
                .expect("Wait for nested dialog-other-content");
            match_element_by_bounds(
                driver,
                package,
                "dialog-other-content",
                "modal-nested-light",
                theme,
                mode,
            );
            driver
                .tap_id(Some(package), "dialog-other-close")
                .expect("Close nested dialog");
            driver
                .wait_for_id_absent(Some(package), "dialog-other-content")
                .expect("Wait for nested dialog to close");
        }
        if trigger_id == "dialog-table" {
            driver
                .tap_id(Some(package), "dialog-brief")
                .expect("Select Brief table row");
            thread::sleep(Duration::from_millis(250));
            match_element_by_bounds(
                driver,
                package,
                "dialog-content",
                "modal-data-table-selected-light",
                theme,
                mode,
            );
        }
        driver
            .tap_id(Some(package), "dialog-close")
            .expect("Close dialog modal");
        driver
            .wait_for_id_absent(Some(package), "dialog-content")
            .expect("Wait for dialog modal to close");
    }
}

fn capture_android_share_and_locked(
    driver: &AndroidUiDriver,
    package: &str,
    theme: VisualThemeVariant,
    mode: VisualRenderMode,
) {
    driver
        .scroll_to_id(Some(package), "dialog-share-open")
        .expect("Scroll to dialog-share-open");
    driver
        .tap_id(Some(package), "dialog-share-open")
        .expect("Open share dialog");
    driver
        .wait_for_id(Some(package), "dialog-share-body")
        .expect("Wait for dialog-share-body");
    match_element_by_bounds(
        driver,
        package,
        "dialog-share-body",
        "modal-share-form-light",
        theme,
        mode,
    );
    driver
        .tap_id(Some(package), "dialog-share-cancel")
        .expect("Cancel share dialog");
    driver
        .wait_for_id_absent(Some(package), "dialog-share-body")
        .expect("Wait for share dialog to close");

    toggle_dialog_option(driver, package, "dialog-option-closable");
    toggle_dialog_option(driver, package, "dialog-option-close-button");
    toggle_dialog_option(driver, package, "dialog-option-keyboard");
    driver
        .scroll_to_id(Some(package), "dialog-open")
        .expect("Scroll to dialog-open");
    driver
        .tap_id(Some(package), "dialog-open")
        .expect("Open non-dismissible dialog");
    driver
        .wait_for_id(Some(package), "dialog-content")
        .expect("Wait for non-dismissible dialog-content");
    match_element_by_bounds(
        driver,
        package,
        "dialog-content",
        "modal-non-dismissible-light",
        theme,
        mode,
    );
    driver
        .tap_id(Some(package), "dialog-close")
        .expect("Close non-dismissible dialog");
    driver
        .wait_for_id_absent(Some(package), "dialog-content")
        .expect("Wait for non-dismissible dialog to close");
    toggle_dialog_option(driver, package, "dialog-option-keyboard");
    toggle_dialog_option(driver, package, "dialog-option-close-button");
    toggle_dialog_option(driver, package, "dialog-option-closable");
}

#[test]
fn dialog_android_capture_sections() {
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
            "Install {package} before running Android Dialog visual tests"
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

        open_dialog_panel(&driver, package);
        for (idx, theme) in ANDROID_THEME_VARIANTS.into_iter().enumerate() {
            if idx > 0 {
                for _ in 0..8 {
                    let _ = driver.scroll_up(Some(package));
                }
                let _ = driver.wait_for_settled(Some(package));
            }
            capture_android_theme_variant(&driver, package, theme, mode);
        }

        let _ = driver.force_stop(package);
    }
}
