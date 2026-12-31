//! Android visual acceptance tests for the `Input` component.
//!
//! Co-located Material 3 and GPUI Kit references live in
//! `tests/visuals/input/android/references/`.
//! Each live capture reads target bounds through `AndroidUiDriver` and crops
//! the screenshot with `node.bounds.to_visual_crop()`.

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

const ANDROID_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::Material, VisualThemeVariant::GpuiKit];

const INPUT_SECTION_FRAMES: [(&str, &str); 18] = [
    ("input-default-frame", "default-light"),
    ("input-states-frame", "states-light"),
    ("input-content-type-frame", "content-type-light"),
    ("input-alignment-frame", "alignment-light"),
    ("input-prefix-suffix-frame", "prefix-suffix-light"),
    ("input-composed-states-frame", "composed-states-light"),
    ("input-currency-sec-frame", "currency-light"),
    ("input-phone-sec-frame", "phone-mask-light"),
    ("input-pattern-sec-frame", "mask-pattern-light"),
    ("input-validation-sec-frame", "validation-light"),
    ("input-escape-sec-frame", "clear-on-escape-light"),
    ("input-focused-sec-frame", "focused-value-light"),
    ("input-custom-sec-frame", "custom-appearance-light"),
    ("input-context-sec-frame", "context-menu-light"),
    ("input-color-sec-frame", "text-color-light"),
    ("input-tokens-sec-frame", "atomic-inline-tokens-light"),
    ("input-list-sec-frame", "list-light"),
    ("input-completion-sec-frame", "completion-light"),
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
        .name("input-visual-loopback".to_string())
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

fn open_input_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for_id(Some(package), "mobile-catalog-search")
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver.input_text("Input").expect("Filter catalog to Input");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "Input catalog card", |tree| {
            tree.nodes
                .iter()
                .find(|node| {
                    node.is_visible()
                        && node.class_name != "android.widget.EditText"
                        && node.text == "Input"
                })
                .cloned()
        })
        .expect("Locate Input catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open Input detail");
    driver
        .wait_for_id(Some(package), "mobile-detail-back")
        .expect("Wait for Input TopAppBar");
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

fn scroll_to_top(driver: &AndroidUiDriver, package: &str) {
    for _ in 0..8 {
        if let Ok(Some(node)) = driver.read_node(Some(package), "input-story-size") {
            if node.is_visible() && node.bounds.top >= 0 {
                return;
            }
        }
        let _ = driver.scroll_up(Some(package));
        let _ = driver.wait_for_settled(Some(package));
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
        node.bounds.top >= 0 && node.bounds.bottom < 2240,
        "Element {element_id} remained outside viewport: {:?}",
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
    let spec = StillVisualSpec::new(visuals_root(), "input", slug, VisualPlatform::Android)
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

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "Single Android session verifies all Input sections, sizes, and states in order"
)]
fn input_android_capture_sections() {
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
            "Install {package} before running Android Input visual tests"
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

        open_input_panel(&driver, package);

        for (idx, theme) in ANDROID_THEME_VARIANTS.into_iter().enumerate() {
            if idx > 0 {
                scroll_to_top(&driver, package);
            }
            select_theme_variant(&driver, package, theme);

            for (node_id, slug) in INPUT_SECTION_FRAMES {
                match_element_by_bounds(&driver, package, node_id, slug, theme, mode);
            }

            // Capture size menu, XSmall, Small, and Large sizes, then restore Medium.
            scroll_to_top(&driver, package);
            tap_and_wait_present(
                &driver,
                package,
                "input-story-size",
                "input-story-size-menu",
            );
            match_element_by_bounds(
                &driver,
                package,
                "input-story-size-menu",
                "size-menu-light",
                theme,
                mode,
            );
            tap_and_wait_absent(
                &driver,
                package,
                "input-story-size-xsmall",
                "input-story-size-menu",
            );
            let xsmall_crop = match_element_by_bounds(
                &driver,
                package,
                "input-default-frame",
                "size-xsmall-light",
                theme,
                mode,
            );

            tap_and_wait_present(
                &driver,
                package,
                "input-story-size",
                "input-story-size-menu",
            );
            tap_and_wait_absent(
                &driver,
                package,
                "input-story-size-small",
                "input-story-size-menu",
            );
            match_element_by_bounds(
                &driver,
                package,
                "input-default-frame",
                "size-small-light",
                theme,
                mode,
            );

            tap_and_wait_present(
                &driver,
                package,
                "input-story-size",
                "input-story-size-menu",
            );
            tap_and_wait_absent(
                &driver,
                package,
                "input-story-size-large",
                "input-story-size-menu",
            );
            let large_crop = match_element_by_bounds(
                &driver,
                package,
                "input-default-frame",
                "size-large-light",
                theme,
                mode,
            );
            assert_ne!(
                xsmall_crop, large_crop,
                "XSmall and Large Input layouts must differ visually"
            );

            tap_and_wait_present(
                &driver,
                package,
                "input-story-size",
                "input-story-size-menu",
            );
            tap_and_wait_absent(
                &driver,
                package,
                "input-story-size-medium",
                "input-story-size-menu",
            );

            // Capture password reveal toggle in States section, then restore masked state.
            let masked_states = capture_element_by_bounds(&driver, package, "input-states-frame");
            driver
                .scroll_to_id(Some(package), "input-state-password-toggle")
                .expect("Scroll to password toggle");
            driver
                .tap_id(Some(package), "input-state-password-toggle")
                .expect("Reveal password");
            let _ = driver.wait_for_settled(Some(package));
            let revealed_states = match_element_by_bounds(
                &driver,
                package,
                "input-states-frame",
                "states-password-revealed-light",
                theme,
                mode,
            );
            assert_ne!(
                masked_states, revealed_states,
                "Revealing the password must change the States section visually"
            );
            driver
                .scroll_to_id(Some(package), "input-state-password-toggle")
                .expect("Scroll to password toggle to restore");
            driver
                .tap_id(Some(package), "input-state-password-toggle")
                .expect("Mask password again");
            let _ = driver.wait_for_settled(Some(package));

            // Capture clear and typed states in Default section.
            let initial_default =
                capture_element_by_bounds(&driver, package, "input-default-frame");
            tap_and_wait_absent(
                &driver,
                package,
                "input-default-1-clear",
                "input-default-1-clear",
            );
            let cleared_default = match_element_by_bounds(
                &driver,
                package,
                "input-default-frame",
                "default-cleared-light",
                theme,
                mode,
            );
            assert_ne!(
                initial_default, cleared_default,
                "Clearing the Default input must change the frame visually"
            );

            driver
                .scroll_to_id(Some(package), "input-default-1")
                .expect("Scroll to input-default-1");
            driver
                .type_into_id(Some(package), "input-default-1", "Typed visual text")
                .expect("Type into input-default-1");
            driver
                .wait_for_id(Some(package), "input-default-1-clear")
                .expect("Wait for clear button after typing");
            let typed_default = match_element_by_bounds(
                &driver,
                package,
                "input-default-frame",
                "default-typed-light",
                theme,
                mode,
            );
            assert_ne!(
                cleared_default, typed_default,
                "Typing into the Default input must change the frame visually"
            );
        }

        let _ = driver.force_stop(package);
    }
}
