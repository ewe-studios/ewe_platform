//! Android visual acceptance tests for the `Message` component.
//!
//! Verified Material 3 sliced Portable Network Graphics (PNG) references live in
//! `tests/visuals/message/android/references/`. Each live capture reads the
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

const MESSAGE_SECTIONS: [(&str, &str); 11] = [
    ("message-frame-1", "alignment-light"),
    ("message-frame-2", "avatar-light"),
    ("message-frame-3", "header-and-footer-light"),
    ("message-frame-4", "actions-light"),
    ("message-frame-5", "attachment-light"),
    ("message-frame-6", "multiple-bubbles-light"),
    ("message-frame-7", "group-light"),
    ("message-frame-8", "custom-surface-light"),
    ("message-frame-9", "ghost-light"),
    ("message-frame-10", "imessage-light"),
    ("message-frame-11", "android-messages-light"),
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
        .name("message-visual-loopback".to_string())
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

fn open_message_panel(driver: &AndroidUiDriver, package: &str) {
    let search = driver
        .wait_for(Some(package), "catalog search input", |tree| {
            tree.by_id("mobile-catalog-search")
                .or_else(|| tree.by_id("component-search"))
                .or_else(|| {
                    tree.by_class("android.widget.EditText")
                        .into_iter()
                        .find(|node| node.is_visible())
                })
                .cloned()
        })
        .expect("Locate catalog search bar");
    let (sx, sy) = search.bounds.center();
    driver.tap_point(sx, sy).expect("Focus catalog search bar");
    thread::sleep(Duration::from_millis(250));
    driver
        .input_text("Message")
        .expect("Filter catalog to Message");
    thread::sleep(Duration::from_millis(300));
    let _ = driver.press_key("KEYCODE_ENTER");
    thread::sleep(Duration::from_millis(250));
    let _ = driver.press_key("KEYCODE_ESCAPE");
    thread::sleep(Duration::from_millis(400));

    let card = driver
        .wait_for(Some(package), "Message catalog card", |tree| {
            tree.by_id("Message")
                .filter(|node| node.is_visible())
                .or_else(|| {
                    tree.nodes.iter().find(|node| {
                        node.is_visible()
                            && node.class_name != "android.widget.EditText"
                            && node.text == "Message"
                    })
                })
                .cloned()
        })
        .expect("Locate Message catalog card");
    let (cx, cy) = card.bounds.center();
    driver.tap_point(cx, cy).expect("Open Message detail");
    driver
        .wait_for(Some(package), "Message panel opened", |tree| {
            let has_header = tree.by_id("mobile-detail-back").is_some()
                || tree
                    .by_id("panel-title")
                    .is_some_and(|node| node.effective_text() == "Message")
                || tree.by_id("message-gallery").is_some();
            has_header.then_some(())
        })
        .expect("Wait for Message panel");
    let _ = driver.wait_for_settled(Some(package));
}

fn select_theme_variant(driver: &AndroidUiDriver, package: &str, theme: VisualThemeVariant) {
    let desired = match theme {
        VisualThemeVariant::Material => "Material",
        VisualThemeVariant::GpuiKit => "GPUIKit",
        VisualThemeVariant::AppleIos => return,
    };
    if let Ok(Some(toggle)) = driver.read_node(Some(package), "mobile-style-toggle") {
        if toggle.effective_text() != desired {
            let (tx, ty) = toggle.bounds.center();
            driver
                .tap_point(tx, ty)
                .expect("Switch Android theme variant");
            thread::sleep(Duration::from_millis(500));
        }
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
        if node.bounds.bottom < 2240 && node.bounds.top > 260 {
            break;
        }
        let dy = if node.bounds.bottom >= 2240 {
            (node.bounds.top - 340).clamp(160, 800)
        } else {
            -((340 - node.bounds.top).clamp(160, 800))
        };
        let _ = driver.swipe(540, 1400, 540, 1400 - dy, 650);
        let _ = driver.wait_for_settled(Some(package));
        if let Ok(Some(updated)) = driver.read_node(Some(package), node_id) {
            if updated.is_visible() {
                node = updated;
            }
        }
    }
    let crop = node
        .bounds
        .to_visual_crop()
        .unwrap_or_else(|| panic!("{node_id} has zero-area bounds: {:?}", node.bounds));
    let full_png = driver
        .capture_screenshot()
        .unwrap_or_else(|error| panic!("Capture Android screen for {slug}: {error}"));
    let cropped_png = crop_png(&full_png, crop)
        .unwrap_or_else(|error| panic!("Crop {node_id} ({crop:?}) for {slug}: {error}"));
    let spec = StillVisualSpec::new(visuals_root(), "message", slug, VisualPlatform::Android)
        .with_theme_variant(theme)
        .with_render_mode(mode);
    assert_still_matches(&spec, &cropped_png);
}

fn capture_android_mode(mode: VisualRenderMode) {
    let driver = AndroidUiDriver::new(AndroidUiConfig::from_env());
    assert!(
        driver.is_device_ready(),
        "Boot an Android emulator or attach a device before running Android visual capture"
    );

    let package = match mode {
        VisualRenderMode::ServerRendered => SERVER_PACKAGE,
        VisualRenderMode::OnDevice => ON_DEVICE_PACKAGE,
    };
    assert!(
        driver.is_package_installed(package).unwrap_or(false),
        "Install {package} before running Android Message visual tests"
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

    open_message_panel(&driver, package);

    for (idx, theme) in ANDROID_THEME_VARIANTS.into_iter().enumerate() {
        if idx > 0 {
            for _ in 0..8 {
                let _ = driver.scroll_up(Some(package));
            }
            let _ = driver.wait_for_settled(Some(package));
        }
        select_theme_variant(&driver, package, theme);

        for (node_id, slug) in MESSAGE_SECTIONS {
            capture_and_match_node(&driver, package, node_id, slug, theme, mode);
        }
    }

    let _ = driver.force_stop(package);
}

#[test]
fn message_android_server_rendered_sections() {
    capture_android_mode(VisualRenderMode::ServerRendered);
}

#[test]
fn message_android_on_device_sections() {
    capture_android_mode(VisualRenderMode::OnDevice);
}
