//! Live Android visual acceptance tests for the `StatusBar` component.
//!
//! Audits Material Design 3 against the co-located golden (`bottom_bar.png`)
//! and verifies live element-bounded captures across `Material` and `GpuiKit`
//! in Light and Dark themes.

use std::{fs, io::Cursor, net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_ui::components::fields::CalendarDate;
use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
use foundation_ui_native::inspect::visual::{
    assert_still_matches, crop_png, AndroidUiConfig, AndroidUiDriver, AndroidUiNode,
    StillVisualSpec, VisualCrop, VisualPlatform, VisualRenderMode, VisualThemeVariant,
    VisualThresholds,
};
use image::ImageReader;

use crate::harness::visuals_root;

const SERVER_PACKAGE: &str = "io.ewe.examples.componentexplorer";
const ON_DEVICE_PACKAGE: &str = "io.ewe.examples.componentexplorer.local";
const ANDROID_SCROLL_STEPS: usize = 8;

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const AUDITED_MATERIAL_DESIGN_3_REFERENCES: [&str; 1] = ["bottom_bar.png"];
const DESKTOP_EDITOR_BAR_CROP: VisualCrop = VisualCrop::new(318, 220, 760, 29);
const MATERIAL_EDITOR_BAR_CROP: VisualCrop = VisualCrop::new(0, 0, 904, 116);
const MATERIAL_APP_BAR_CROP: VisualCrop = VisualCrop::new(0, 116, 904, 116);

fn mobile_golden_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.60)
        .with_max_diff_pct(40.0)
        .with_max_height_mismatch_ratio(0.40)
}

fn compare_against_golden(
    png: &[u8],
    theme: VisualThemeVariant,
    mode: VisualRenderMode,
    case_name: &str,
    material_crop: VisualCrop,
) {
    let root = visuals_root();
    let mut spec = StillVisualSpec::new(&root, "status_bar", case_name, VisualPlatform::Android)
        .with_theme_variant(theme)
        .with_render_mode(mode)
        .with_thresholds(mobile_golden_thresholds());
    spec = match theme {
        VisualThemeVariant::Material => spec
            .with_reference_path(
                root.join("status_bar")
                    .join("android")
                    .join("references")
                    .join("bottom_bar.png"),
            )
            .with_reference_crop(material_crop),
        VisualThemeVariant::GpuiKit => spec
            .against_desktop_gpui_golden(&root, "light")
            .with_reference_crop(DESKTOP_EDITOR_BAR_CROP),
        VisualThemeVariant::AppleIos => return,
    };
    assert_still_matches(&spec, png);
}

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
        .name("status-bar-android-visual-loopback".to_string())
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

fn open_status_bar_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for_id(Some(package), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver
        .input_text("StatusBar")
        .expect("Filter catalog to StatusBar");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "StatusBar catalog card", |tree| {
            tree.nodes
                .iter()
                .find(|node| {
                    node.is_visible()
                        && node.class_name != "android.widget.EditText"
                        && node.text == "StatusBar"
                })
                .cloned()
        })
        .expect("Locate StatusBar catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open StatusBar detail");
    driver
        .wait_for_id(Some(package), "mobile-detail-back")
        .expect("Wait for StatusBar TopAppBar");
}

fn is_in_viewport(node: &AndroidUiNode) -> bool {
    node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
}

fn scroll_to_top(driver: &AndroidUiDriver, package: &str) {
    for _ in 0..ANDROID_SCROLL_STEPS {
        if let Ok(Some(node)) = driver.read_node(Some(package), "status-bar-editor-heading") {
            if is_in_viewport(&node) {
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
    let expected_label = if dark { "Light" } else { "Dark" };
    let toggle = driver
        .wait_for_id(Some(package), "mobile-theme-toggle")
        .expect("Locate mobile-theme-toggle");
    if toggle.effective_text().trim() != expected_label {
        let (tx, ty) = toggle.bounds.center();
        driver.tap_point(tx, ty).expect("Switch Android dark mode");
        thread::sleep(Duration::from_millis(500));
    }
}

fn find_element_in_viewport(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
) -> Option<AndroidUiNode> {
    if let Ok(Some(existing)) = driver.read_node(Some(package), element_id) {
        if is_in_viewport(&existing) {
            return Some(existing);
        }
        if existing.is_visible() && existing.bounds.top < 0 {
            for _ in 0..ANDROID_SCROLL_STEPS {
                let _ = driver.scroll_up(Some(package));
                let _ = driver.wait_for_settled(Some(package));
                if let Ok(Some(updated)) = driver.read_node(Some(package), element_id) {
                    if is_in_viewport(&updated) {
                        return Some(updated);
                    }
                }
            }
        }
    }
    let mut node = driver.scroll_to_id(Some(package), element_id).ok()?;
    for _ in 0..4 {
        if is_in_viewport(&node) {
            return Some(node);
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
    is_in_viewport(&node).then_some(node)
}

fn ensure_element_visible(
    driver: &AndroidUiDriver,
    package: &str,
    element_id: &str,
) -> AndroidUiNode {
    find_element_in_viewport(driver, package, element_id).unwrap_or_else(|| {
        panic!("Android element {element_id} remained outside viewport [0, 2240)")
    })
}

fn assert_non_uniform_png(png: &[u8], label: &str) {
    assert!(!png.is_empty(), "{label} PNG must not be empty");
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
    let cropped = crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop Android element {element_id} at {crop:?}: {error}"));
    assert_non_uniform_png(&cropped, element_id);
    cropped
}

#[test]
fn status_bar_android_audited_goldens_exist_and_decode() {
    let ref_dir = visuals_root()
        .join("status_bar")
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

#[test]
#[allow(clippy::too_many_lines)]
fn status_bar_android_capture_sections() {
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
            "Install {package} before running Android StatusBar visual tests"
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

        open_status_bar_panel(&driver, package);

        let mut theme_captures: Vec<Vec<u8>> = Vec::new();
        for (idx, theme) in ANDROID_THEME_VARIANTS.into_iter().enumerate() {
            if idx > 0 {
                scroll_to_top(&driver, package);
            }
            select_theme_variant(&driver, package, theme);
            set_dark_mode(&driver, package, false);

            let editor_light = capture_element_by_bounds(&driver, package, "status-bar-editor");
            compare_against_golden(
                &editor_light,
                theme,
                mode,
                "editor-bar-light",
                MATERIAL_EDITOR_BAR_CROP,
            );
            let app_light = capture_element_by_bounds(&driver, package, "status-bar-app");
            if theme == VisualThemeVariant::Material {
                compare_against_golden(
                    &app_light,
                    theme,
                    mode,
                    "app-bar-light",
                    MATERIAL_APP_BAR_CROP,
                );
            }
            let align_light = capture_element_by_bounds(&driver, package, "status-bar-align-frame");
            theme_captures.push(editor_light.clone());

            let branch = ensure_element_visible(&driver, package, "status-bar-branch");
            let (bx, by) = branch.bounds.center();
            driver.tap_point(bx, by).expect("Tap status-bar-branch");
            let _ = driver.wait_for_settled(Some(package));
            let notice_light = capture_element_by_bounds(&driver, package, "status-bar-notice");

            scroll_to_top(&driver, package);
            set_dark_mode(&driver, package, true);
            let editor_dark = capture_element_by_bounds(&driver, package, "status-bar-editor");
            let app_dark = capture_element_by_bounds(&driver, package, "status-bar-app");
            let align_dark = capture_element_by_bounds(&driver, package, "status-bar-align-frame");
            let notice_dark = capture_element_by_bounds(&driver, package, "status-bar-notice");
            assert_ne!(
                editor_light, editor_dark,
                "Light and Dark StatusBar editor bars must differ on Android ({theme:?})"
            );
            assert_ne!(
                app_light, app_dark,
                "Light and Dark StatusBar application frames must differ on Android ({theme:?})"
            );
            assert_ne!(
                align_light, align_dark,
                "Light and Dark StatusBar alignment frames must differ on Android ({theme:?})"
            );
            assert_ne!(
                notice_light, notice_dark,
                "Light and Dark StatusBar notices must differ on Android ({theme:?})"
            );
            let close = ensure_element_visible(&driver, package, "status-bar-notice-close");
            let (cx, cy) = close.bounds.center();
            driver
                .tap_point(cx, cy)
                .expect("Dismiss status-bar-notice on Android");
            let _ = driver.wait_for_settled(Some(package));
            scroll_to_top(&driver, package);
            set_dark_mode(&driver, package, false);
        }

        if theme_captures.len() == 2 {
            assert_ne!(
                theme_captures[0], theme_captures[1],
                "Material and GPUIKit StatusBar frames must render distinctly"
            );
        }
        let _ = driver.force_stop(package);
    }
}
