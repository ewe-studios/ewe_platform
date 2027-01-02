//! Android visual acceptance tests for the `AlertDialog` component.
//!
//! Co-located reference captures live in
//! `tests/visuals/alert_dialog/android/references/`.
//! Material 3 and `GPUIKit` tests capture every section, open modal, and
//! notification state using live element bounds across both render modes.

use std::{fs, io::Cursor, net::TcpListener, path::PathBuf, sync::Arc, thread, time::Duration};

use foundation_core::valtron::valtron_test;
use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, StillVisualSpec,
    VisualPlatform, VisualRenderMode, VisualThemeVariant, VisualThresholds,
};
use image::ImageReader;

use crate::harness::visuals_root;

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";
const ON_DEVICE_PACKAGE: &str = "io.ewe.examples.componentexplorer.local";

const AUDITED_MATERIAL_DESIGN_3_REFERENCES: [&str; 2] =
    ["material-basic.png", "material-with-icon.png"];

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const ALL_TEN_MODAL_SCENARIOS: [(&str, &str, &str, &str, &str, &str); 10] = [
    (
        "01-default",
        "alert-dialog-draft",
        "modal-default",
        "alert-dialog-cancel",
        "material-basic.png",
        "Discard unsaved changes?",
    ),
    (
        "02-imperative-api",
        "alert-dialog-file",
        "modal-imperative-api",
        "alert-dialog-cancel",
        "material-with-icon.png",
        "Delete File",
    ),
    (
        "03-icon",
        "alert-dialog-permission",
        "modal-icon",
        "alert-dialog-cancel",
        "material-with-icon.png",
        "Network Permission Required",
    ),
    (
        "04-destructive",
        "alert-dialog-account",
        "modal-destructive",
        "alert-dialog-cancel",
        "material-basic.png",
        "Delete Account",
    ),
    (
        "05-without-title",
        "alert-dialog-untitled",
        "modal-without-title",
        "alert-dialog-cancel",
        "material-basic.png",
        "Continue with this action?",
    ),
    (
        "06-custom-footer",
        "alert-dialog-session",
        "modal-custom-footer",
        "alert-dialog-confirm",
        "material-basic.png",
        "Session Expired",
    ),
    (
        "07-custom-content",
        "alert-dialog-update",
        "modal-custom-content",
        "alert-dialog-cancel",
        "material-basic.png",
        "Update Available",
    ),
    (
        "08-keyboard",
        "alert-dialog-notice",
        "modal-keyboard",
        "alert-dialog-confirm",
        "material-basic.png",
        "Important Notice",
    ),
    (
        "09-confirm-mode",
        "alert-dialog-confirmation",
        "modal-confirm-mode",
        "alert-dialog-cancel",
        "material-basic.png",
        "Are you sure?",
    ),
    (
        "10-prevent-close",
        "alert-dialog-sync",
        "modal-prevent-close",
        "alert-dialog-confirm",
        "material-basic.png",
        "Sync in progress",
    ),
];

fn mobile_golden_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.65)
        .with_max_diff_pct(35.0)
        .with_max_height_mismatch_ratio(0.60)
}

fn assert_non_uniform_png(png: &[u8], label: &str) {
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

fn critic_artefact_dir() -> PathBuf {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .expect("Resolve workspace root from CARGO_MANIFEST_DIR")
        .to_path_buf();
    repo_root.join(".artefacts/android-alert-dialog-critic")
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
    scroll_to_top(driver, package);
}

fn m3_reference_for_slug(slug: &str) -> &'static str {
    if slug.contains("icon") || slug.contains("imperative-api") {
        "material-with-icon.png"
    } else {
        "material-basic.png"
    }
}

const TRIGGER_SECTIONS: [(&str, &str); 10] = [
    ("alert-dialog-draft-frame", "section-default-light"),
    ("alert-dialog-file-frame", "section-imperative-api-light"),
    ("alert-dialog-permission-frame", "section-icon-light"),
    ("alert-dialog-account-frame", "section-destructive-light"),
    ("alert-dialog-untitled-frame", "section-without-title-light"),
    ("alert-dialog-session-frame", "section-custom-footer-light"),
    ("alert-dialog-update-frame", "section-custom-content-light"),
    ("alert-dialog-notice-frame", "section-keyboard-light"),
    (
        "alert-dialog-confirmation-frame",
        "section-confirm-mode-light",
    ),
    ("alert-dialog-sync-frame", "section-prevent-close-light"),
];

const MODAL_VARIANTS: [(&str, &str, &str); 9] = [
    (
        "alert-dialog-draft",
        "modal-default-light",
        "alert-dialog-cancel",
    ),
    (
        "alert-dialog-file",
        "modal-imperative-api-light",
        "alert-dialog-cancel",
    ),
    (
        "alert-dialog-permission",
        "modal-icon-light",
        "alert-dialog-cancel",
    ),
    (
        "alert-dialog-account",
        "modal-destructive-light",
        "alert-dialog-cancel",
    ),
    (
        "alert-dialog-untitled",
        "modal-without-title-light",
        "alert-dialog-cancel",
    ),
    (
        "alert-dialog-session",
        "modal-custom-footer-light",
        "alert-dialog-confirm",
    ),
    (
        "alert-dialog-update",
        "modal-custom-content-light",
        "alert-dialog-cancel",
    ),
    (
        "alert-dialog-notice",
        "modal-keyboard-light",
        "alert-dialog-confirm",
    ),
    (
        "alert-dialog-confirmation",
        "modal-confirm-mode-light",
        "alert-dialog-cancel",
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

fn resolve_explorer_endpoint() -> (Option<LoopbackServer>, String) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx).expect("Build component_explorer server app");
    let (server, address) = serve_loopback(app);
    (Some(server), format!("http://10.0.2.2:{}/", address.port()))
}

fn open_alert_dialog_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for_id(Some(package), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver
        .input_text("AlertDialog")
        .expect("Filter catalog to AlertDialog");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "AlertDialog catalog card", |tree| {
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
        .wait_for_id(Some(package), "mobile-detail-back")
        .expect("Wait for AlertDialog TopAppBar");
}

fn scroll_to_top(driver: &AndroidUiDriver, package: &str) {
    for _ in 0..8 {
        if driver
            .dump_hierarchy(Some(package))
            .ok()
            .and_then(|tree| tree.by_id("alert-dialog-draft-frame").cloned())
            .is_some_and(|node| node.is_visible() && node.bounds.top >= 0)
        {
            return;
        }
        if driver.scroll_up(Some(package)).is_err() {
            break;
        }
        thread::sleep(Duration::from_millis(200));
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
    scroll_to_top(driver, package);
}

fn capture_element_by_bounds(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
    scroll: bool,
) -> Vec<u8> {
    let mut node = if scroll {
        driver.scroll_to_id(Some(package), element_id)
    } else {
        driver.wait_for_id(Some(package), element_id)
    }
    .unwrap_or_else(|error| panic!("Locate Android element {element_id}: {error}"));
    if scroll {
        for _ in 0..4 {
            let hierarchy = driver
                .dump_hierarchy(Some(package))
                .unwrap_or_else(|error| panic!("Dump Android hierarchy for {element_id}: {error}"));
            let viewport = hierarchy.viewport_bounds();
            let current = hierarchy.by_id(element_id).cloned().unwrap_or(node.clone());
            let top_clipped = current.bounds.top < 0;
            let bottom_clipped = viewport.is_some_and(|vp| current.bounds.bottom > vp.bottom);
            if !top_clipped && !bottom_clipped {
                node = current;
                break;
            }
            if let Some(vp) = viewport {
                let mid_x = vp.center().0;
                let height = (vp.bottom - vp.top).max(200);
                if top_clipped {
                    let _ = driver.swipe(
                        mid_x,
                        vp.top + height / 3,
                        mid_x,
                        vp.top + (height * 2) / 3,
                        250,
                    );
                } else {
                    let _ = driver.swipe(
                        mid_x,
                        vp.top + (height * 2) / 3,
                        mid_x,
                        vp.top + height / 3,
                        250,
                    );
                }
                thread::sleep(Duration::from_millis(200));
            } else {
                break;
            }
            node = driver
                .wait_for_id(Some(package), element_id)
                .unwrap_or_else(|error| panic!("Re-locate Android element {element_id}: {error}"));
        }
    }
    assert!(
        node.bounds.top >= 0,
        "Element {element_id} must sit within viewport top bounds: {:?}",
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
    scroll: bool,
) -> Vec<u8> {
    let cropped_png = capture_element_by_bounds(driver, package, element_id, scroll);
    let root = visuals_root();
    let base = StillVisualSpec::new(&root, "alert_dialog", slug, VisualPlatform::Android)
        .with_theme_variant(theme)
        .with_render_mode(mode)
        .with_thresholds(mobile_golden_thresholds());
    let spec = match theme {
        VisualThemeVariant::Material => {
            if !slug.starts_with("modal-") {
                assert_non_uniform_png(&cropped_png, slug);
                return cropped_png;
            }
            base.with_reference_path(
                root.join("alert_dialog")
                    .join("android")
                    .join("references")
                    .join(m3_reference_for_slug(slug)),
            )
        }
        VisualThemeVariant::GpuiKit => base.against_desktop_gpui_golden(&root, "light"),
        VisualThemeVariant::AppleIos => return cropped_png,
    };
    assert_still_matches(&spec, &cropped_png);
    cropped_png
}

#[test]
fn alert_dialog_android_audited_goldens_exist_and_decode() {
    let ref_dir = visuals_root()
        .join("alert_dialog")
        .join("android")
        .join("references");
    for file in AUDITED_MATERIAL_DESIGN_3_REFERENCES {
        let path = ref_dir.join(file);
        assert!(
            path.is_file(),
            "Audited Material Design 3 golden missing at {}",
            path.display()
        );
        let bytes = fs::read(&path).expect("Read audited Material Design 3 reference");
        assert_non_uniform_png(&bytes, file);
    }
}

#[valtron_test]
#[allow(clippy::too_many_lines)]
fn alert_dialog_android_material_modals_light_and_dark() {
    let driver = AndroidUiDriver::new(AndroidUiConfig::from_env());
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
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

    open_alert_dialog_panel(&driver, SERVER_PACKAGE);
    select_theme_variant(&driver, SERVER_PACKAGE, VisualThemeVariant::Material);

    let critic_dir = critic_artefact_dir();
    fs::create_dir_all(&critic_dir).expect("Create AlertDialog critic artefact directory");
    let root = visuals_root();
    let ref_dir = root.join("alert_dialog").join("android").join("references");

    let mut light_crops: Vec<(&'static str, Vec<u8>)> = Vec::new();

    for dark in [false, true] {
        let theme_slug = if dark { "dark" } else { "light" };
        set_dark_mode(&driver, SERVER_PACKAGE, dark);
        thread::sleep(Duration::from_millis(300));

        let page_png = driver
            .capture_screenshot()
            .expect("Capture AlertDialog page screenshot");
        assert_non_uniform_png(&page_png, &format!("page-{theme_slug}"));
        fs::write(critic_dir.join(format!("page-{theme_slug}.png")), &page_png)
            .expect("Write AlertDialog page screenshot");

        for (file_slug, trigger_id, spec_slug, close_id, golden_file, expected_text) in
            ALL_TEN_MODAL_SCENARIOS
        {
            if let Ok(Some(dismiss_btn)) =
                driver.read_node(Some(SERVER_PACKAGE), "ewe-notification-dismiss")
            {
                if dismiss_btn.is_visible() {
                    let (dx, dy) = dismiss_btn.bounds.center();
                    let _ = driver.tap_point(dx, dy);
                    thread::sleep(Duration::from_millis(200));
                }
            }
            let mut trigger = driver
                .scroll_to_id(Some(SERVER_PACKAGE), trigger_id)
                .unwrap_or_else(|error| panic!("Scroll to {trigger_id}: {error}"));
            if trigger.bounds.top < 360 || trigger.bounds.bottom > 1950 {
                let dy = if trigger.bounds.top < 360 { -400 } else { 400 };
                let _ = driver.swipe(540, 1200, 540, 1200 - dy, 350);
                thread::sleep(Duration::from_millis(300));
                trigger = driver
                    .scroll_to_id(Some(SERVER_PACKAGE), trigger_id)
                    .unwrap_or_else(|error| panic!("Re-scroll to {trigger_id}: {error}"));
            }
            let (tx, ty) = trigger.bounds.center();
            driver
                .tap_point(tx, ty)
                .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
            let modal_node = driver
                .wait_for_id(Some(SERVER_PACKAGE), "alert-dialog-modal")
                .unwrap_or_else(|error| {
                    panic!("Wait for alert-dialog-modal ({file_slug}): {error}")
                });
            driver
                .wait_for_text(Some(SERVER_PACKAGE), expected_text)
                .unwrap_or_else(|error| {
                    panic!("Wait for expected text '{expected_text}' ({file_slug}): {error}")
                });
            thread::sleep(Duration::from_millis(250));

            let full_png = driver
                .capture_screenshot()
                .unwrap_or_else(|error| panic!("Capture {theme_slug}-{file_slug}: {error}"));
            assert_non_uniform_png(&full_png, &format!("{theme_slug}-{file_slug}"));
            fs::write(
                critic_dir.join(format!("{theme_slug}-{file_slug}.png")),
                &full_png,
            )
            .expect("Write opened modal critic screenshot");

            let crop = modal_node.bounds.to_visual_crop().unwrap_or_else(|| {
                panic!(
                    "Modal {file_slug} has zero-area bounds: {:?}",
                    modal_node.bounds
                )
            });
            let modal_crop = crop_png(&full_png, crop)
                .unwrap_or_else(|error| panic!("Crop modal {file_slug}: {error}"));
            assert_non_uniform_png(&modal_crop, &format!("{theme_slug}-{file_slug}-crop"));

            if !dark {
                let spec = StillVisualSpec::new(
                    &root,
                    "alert_dialog",
                    format!("{spec_slug}-light"),
                    VisualPlatform::Android,
                )
                .with_theme_variant(VisualThemeVariant::Material)
                .with_render_mode(VisualRenderMode::ServerRendered)
                .with_thresholds(mobile_golden_thresholds())
                .with_reference_path(ref_dir.join(golden_file));
                assert_still_matches(&spec, &modal_crop);
                light_crops.push((file_slug, modal_crop));
            } else if let Some((_, light_crop)) =
                light_crops.iter().find(|(slug, _)| *slug == file_slug)
            {
                assert_ne!(
                    light_crop, &modal_crop,
                    "Dark mode AlertDialog {file_slug} must visually differ from Light mode"
                );
            }

            if trigger_id == "alert-dialog-sync" {
                driver
                    .tap_id(Some(SERVER_PACKAGE), "alert-dialog-cancel")
                    .expect("Tap Wait inside sync dialog");
                let wait_card = driver
                    .wait_for(
                        Some(SERVER_PACKAGE),
                        "visible Waiting... notification card",
                        |tree| {
                            tree.by_text("Waiting...")?;
                            tree.by_id("ewe-notification-card")
                                .filter(|n| {
                                    n.is_visible() && n.bounds.width() > 0 && n.bounds.height() > 0
                                })
                                .cloned()
                        },
                    )
                    .expect("Wait for visible Waiting... notification card");
                assert!(
                    wait_card.is_visible()
                        && wait_card.bounds.width() > 0
                        && wait_card.bounds.height() > 0,
                    "Waiting... notification card must have non-zero visible bounds: {:?}",
                    wait_card.bounds
                );
                let wait_toast_png = driver
                    .capture_screenshot()
                    .expect("Capture Waiting... toast screenshot");
                fs::write(
                    critic_dir.join(format!("{theme_slug}-toast-sync-wait.png")),
                    &wait_toast_png,
                )
                .expect("Write sync wait toast screenshot");
            }

            driver
                .tap_id(Some(SERVER_PACKAGE), close_id)
                .unwrap_or_else(|error| panic!("Tap {close_id} ({file_slug}): {error}"));

            if trigger_id == "alert-dialog-sync" {
                let closed_card = driver
                    .wait_for(
                        Some(SERVER_PACKAGE),
                        "visible Sync cancelled notification card",
                        |tree| {
                            if tree.by_id("alert-dialog-modal").is_some() {
                                return None;
                            }
                            tree.by_text("Sync cancelled")?;
                            tree.by_id("ewe-notification-card")
                                .filter(|n| {
                                    n.is_visible() && n.bounds.width() > 0 && n.bounds.height() > 0
                                })
                                .cloned()
                        },
                    )
                    .expect("Wait for visible Sync cancelled notification card");
                assert!(
                    closed_card.is_visible()
                        && closed_card.bounds.width() > 0
                        && closed_card.bounds.height() > 0,
                    "Sync cancelled notification card must have non-zero visible bounds: {:?}",
                    closed_card.bounds
                );
                let closed_toast_png = driver
                    .capture_screenshot()
                    .expect("Capture Sync cancelled toast screenshot");
                fs::write(
                    critic_dir.join(format!("{theme_slug}-toast-sync-closed.png")),
                    &closed_toast_png,
                )
                .expect("Write sync closed toast screenshot");
                reset_sample(&driver, SERVER_PACKAGE);
            } else {
                driver
                    .wait_for_id_absent(Some(SERVER_PACKAGE), "alert-dialog-modal")
                    .unwrap_or_else(|error| panic!("Wait for modal close ({file_slug}): {error}"));
            }
        }
    }

    set_dark_mode(&driver, SERVER_PACKAGE, false);
    let _ = driver.force_stop(SERVER_PACKAGE);
}

fn reset_sample(driver: &AndroidUiDriver, package: &str) {
    driver
        .scroll_to_id(Some(package), "alert-dialog-reset")
        .expect("Scroll to alert-dialog-reset");
    driver
        .tap_id(Some(package), "alert-dialog-reset")
        .expect("Tap alert-dialog-reset");
    let _ = driver.wait_for_id_absent(Some(package), "alert-dialog-result");
}

#[test]
#[allow(clippy::too_many_lines)]
fn alert_dialog_android_capture_sections() {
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
            "Install {package} before running Android AlertDialog visual tests"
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

        open_alert_dialog_panel(&driver, package);

        for theme in ANDROID_THEME_VARIANTS {
            select_theme_variant(&driver, package, theme);

            let mut default_trigger_crop = Vec::new();
            for (frame_id, slug) in TRIGGER_SECTIONS {
                let crop =
                    match_element_by_bounds(&driver, package, frame_id, slug, theme, mode, true);
                if frame_id == "alert-dialog-draft-frame" {
                    default_trigger_crop = crop;
                }
            }

            for (trigger_id, slug, close_id) in MODAL_VARIANTS {
                driver
                    .scroll_to_id(Some(package), trigger_id)
                    .unwrap_or_else(|error| panic!("Scroll to {trigger_id}: {error}"));
                driver
                    .tap_id(Some(package), trigger_id)
                    .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
                driver
                    .wait_for_id(Some(package), "alert-dialog-modal")
                    .expect("Wait for alert-dialog-modal");
                let modal_crop = match_element_by_bounds(
                    &driver,
                    package,
                    "alert-dialog-modal",
                    slug,
                    theme,
                    mode,
                    false,
                );
                if trigger_id == "alert-dialog-draft" {
                    assert_ne!(
                        default_trigger_crop, modal_crop,
                        "Default AlertDialog trigger and open modal crops must differ"
                    );
                }
                driver
                    .tap_id(Some(package), close_id)
                    .unwrap_or_else(|error| panic!("Tap {close_id}: {error}"));
                driver
                    .wait_for_id_absent(Some(package), "alert-dialog-modal")
                    .expect("Wait for alert-dialog-modal to close");
            }

            // Capture Draft Cancel and Discard feedback notifications.
            driver
                .scroll_to_id(Some(package), "alert-dialog-draft")
                .expect("Scroll to alert-dialog-draft");
            driver
                .tap_id(Some(package), "alert-dialog-draft")
                .expect("Open Default draft dialog");
            driver
                .tap_id(Some(package), "alert-dialog-cancel")
                .expect("Cancel draft dialog");
            driver
                .wait_for_text(Some(package), "Continuing to edit")
                .expect("Wait for Continuing to edit toast");
            match_element_by_bounds(
                &driver,
                package,
                "ewe-notification-card",
                "toast-draft-cancel-light",
                theme,
                mode,
                false,
            );
            reset_sample(&driver, package);

            driver
                .scroll_to_id(Some(package), "alert-dialog-draft")
                .expect("Scroll to alert-dialog-draft");
            driver
                .tap_id(Some(package), "alert-dialog-draft")
                .expect("Open Default draft dialog for Discard");
            driver
                .tap_id(Some(package), "alert-dialog-confirm")
                .expect("Confirm Discard draft");
            driver
                .wait_for_text(Some(package), "Draft discarded")
                .expect("Wait for Draft discarded toast");
            match_element_by_bounds(
                &driver,
                package,
                "ewe-notification-card",
                "toast-draft-discard-light",
                theme,
                mode,
                false,
            );
            reset_sample(&driver, package);

            // Capture Prevent close modal and Wait / Close notifications.
            driver
                .scroll_to_id(Some(package), "alert-dialog-sync")
                .expect("Scroll to alert-dialog-sync");
            driver
                .tap_id(Some(package), "alert-dialog-sync")
                .expect("Open Close During Sync dialog");
            driver
                .wait_for_id(Some(package), "alert-dialog-modal")
                .expect("Wait for sync alert-dialog-modal");
            match_element_by_bounds(
                &driver,
                package,
                "alert-dialog-modal",
                "modal-prevent-close-light",
                theme,
                mode,
                false,
            );
            driver
                .tap_id(Some(package), "alert-dialog-cancel")
                .expect("Tap Wait inside sync dialog");
            driver
                .wait_for_text(Some(package), "Waiting...")
                .expect("Wait for Waiting... toast");
            match_element_by_bounds(
                &driver,
                package,
                "ewe-notification-card",
                "toast-sync-wait-light",
                theme,
                mode,
                false,
            );
            driver
                .tap_id(Some(package), "alert-dialog-confirm")
                .expect("Tap Close inside sync dialog");
            driver
                .wait_for_id_absent(Some(package), "alert-dialog-modal")
                .expect("Wait for sync dialog to close");
            driver
                .wait_for_text(Some(package), "Sync cancelled")
                .expect("Wait for Sync cancelled toast");
            match_element_by_bounds(
                &driver,
                package,
                "ewe-notification-card",
                "toast-sync-closed-light",
                theme,
                mode,
                false,
            );
            reset_sample(&driver, package);
        }

        let _ = driver.force_stop(package);
    }
}

fn open_alert_dialog_and_trigger_sync_cancelled(driver: &AndroidUiDriver) {
    open_alert_dialog_panel(driver, SERVER_PACKAGE);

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

#[valtron_test]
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
