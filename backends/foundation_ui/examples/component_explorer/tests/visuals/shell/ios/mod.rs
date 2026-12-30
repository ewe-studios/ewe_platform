//! Apple iOS visual acceptance tests for the Component Explorer shell.
//!
//! Verify booted iOS Simulator capture, catalog search bar bounds, and shell
//! specifications across `AppleIos` and `GpuiKit` theme variants.

use foundation_ui_native::inspect::visual::{
    IosVisualDriver, StillVisualSpec, VisualPlatform, VisualRenderMode, VisualThemeVariant,
};

use crate::harness::visuals_root;

const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
    [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

const IOS_SHELL_STATES: [&str; 8] = [
    "home-light",
    "home-dark",
    "catalog-search-light",
    "catalog-search-dark",
    "search-datepicker-light",
    "search-datepicker-dark",
    "detail-datepicker-light",
    "detail-datepicker-dark",
];

fn build_ios_shell_specs() -> Vec<StillVisualSpec> {
    let root = visuals_root();
    let mut specs = Vec::new();
    for theme in IOS_THEME_VARIANTS {
        for mode in VisualRenderMode::ALL {
            for state in IOS_SHELL_STATES {
                let spec = StillVisualSpec::new(&root, "shell", state, VisualPlatform::Ios)
                    .with_theme_variant(theme)
                    .with_render_mode(mode);
                specs.push(spec);
            }
        }
    }
    specs
}

#[test]
fn shell_ios_live_capture_and_theme_specs() {
    let specs = build_ios_shell_specs();
    assert_eq!(
        specs.len(),
        IOS_THEME_VARIANTS.len() * VisualRenderMode::ALL.len() * IOS_SHELL_STATES.len()
    );
    for spec in &specs {
        assert!(spec.reference_path().starts_with(spec.references_dir()));
        assert!(spec.platform_dir.ends_with("shell/ios"));
    }

    let driver = IosVisualDriver::default();
    assert!(
        driver.is_simulator_booted(),
        "Boot an iOS Simulator before running iOS shell visual capture"
    );

    let screen_png = driver
        .capture_screen_png()
        .expect("Capture booted iOS Simulator display");
    assert_ne!(
        screen_png,
        [] as [u8; 0],
        "Booted iOS Simulator capture must return PNG bytes"
    );
    let image = image::load_from_memory(&screen_png)
        .expect("Decode booted iOS Simulator PNG capture")
        .to_rgba8();
    assert!(
        image.width() > 0 && image.height() > 0,
        "Decoded iOS Simulator capture must have non-zero dimensions"
    );
}

#[cfg(target_os = "macos")]
mod macos_live {
    use std::{
        env,
        io::Cursor,
        net::{SocketAddr, TcpListener},
        path::{Path, PathBuf},
        sync::Arc,
        thread,
    };

    use foundation_context::Ctx;
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_tasks::{TaskContext, TaskEnv, TaskError};
    use foundation_ui::components::fields::CalendarDate;
    use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
    use foundation_ui_native::{
        infrastructure::testing::ios::{IosAcceptanceBridge, IosDriverConfig, IosElementState},
        inspect::visual::{
            crop_png, IosVisualDriver, VisualCrop, VisualRenderMode, VisualThemeVariant,
        },
        tasks::NativeBuildEnv,
    };
    use image::ImageReader;

    use super::IOS_THEME_VARIANTS;

    const DEFAULT_IOS_UDID: &str = "3EB9B00E-CB1F-43CE-9112-87F089994590";
    const DEFAULT_DEVELOPER_DIR: &str = "/Applications/Xcode.app/Contents/Developer";
    const EXPLORER_SCHEME: &str = "component_explorer";
    const EXPLORER_TEST_ID: &str = "LanguageUITests/ExplorerUITests/testExplorerCommandLoop";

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

    fn serve_loopback(app: HttpApp<Arc<dyn Serve>>) -> (LoopbackServer, SocketAddr) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("Bind loopback port");
        let address = listener.local_addr().expect("Read loopback port");
        let stop = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&stop);
        let worker = thread::Builder::new()
            .name("shell-ios-visual-loopback".to_string())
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

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(4)
            .expect("component_explorer sits 4 levels below workspace root")
            .to_path_buf()
    }

    fn explorer_xcodeproj() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("ios/component_explorer.xcodeproj")
    }

    fn task_context() -> TaskContext {
        let root = Ctx::host();
        foundation_core::env::install(&root, foundation_core::env::system)
            .expect("Install native task effects");
        root.store(TaskEnv::native(&root));
        root.store(NativeBuildEnv::from_workspace());
        TaskContext::new(root)
    }

    fn server_config() -> IosDriverConfig {
        let udid = env::var("EWE_IOS_UDID").unwrap_or_else(|_| DEFAULT_IOS_UDID.to_owned());
        let developer_dir = env::var_os("DEVELOPER_DIR")
            .map_or_else(|| PathBuf::from(DEFAULT_DEVELOPER_DIR), PathBuf::from);
        let workspace = workspace_root();
        let derived_data = env::var_os("EWE_EXPLORER_IOS_DERIVED_DATA").map_or_else(
            || workspace.join(".artefacts/component-explorer-ios"),
            PathBuf::from,
        );
        let result_bundles = workspace.join(".artefacts/component-explorer-ios/results");
        IosDriverConfig::default()
            .with_udid(udid)
            .with_developer_dir(developer_dir)
            .with_render_mode(VisualRenderMode::ServerRendered)
            .with_derived_data_dir(derived_data)
            .with_result_bundle_dir(result_bundles)
    }

    async fn start_server_bridge() -> Result<(IosAcceptanceBridge, LoopbackServer), TaskError> {
        let host_ctx = foundation_core::env::try_host()
            .map_err(|error| TaskError::operation(format!("Host env failed: {error}")))?;
        host_ctx.store(component_explorer::CalendarToday(
            CalendarDate::new(2026, 12, 16).expect("Valid deterministic visual test date"),
        ));
        let app = component_explorer::server::app(host_ctx)
            .map_err(|error| TaskError::operation(format!("Explorer app failed: {error}")))?;
        let (loopback, addr) = serve_loopback(app);
        let bridge = IosAcceptanceBridge::launch(
            task_context(),
            &explorer_xcodeproj(),
            EXPLORER_SCHEME,
            EXPLORER_TEST_ID,
            server_config(),
            Some(&format!("http://{addr}")),
        )
        .await?;
        Ok((bridge, loopback))
    }

    async fn select_theme_variant(bridge: &mut IosAcceptanceBridge, theme: VisualThemeVariant) {
        let desired = match theme {
            VisualThemeVariant::AppleIos => "iOS",
            VisualThemeVariant::GpuiKit => "GPUIKit",
            VisualThemeVariant::Material => return,
        };
        let state = bridge
            .read_element("ewe-design-style-toggle")
            .await
            .expect("Read iOS design style toggle");
        if state.exists && state.label != desired {
            bridge
                .tap("ewe-design-style-toggle")
                .await
                .expect("Switch iOS theme variant");
            bridge
                .wait_settled()
                .await
                .expect("Settle iOS theme variant switch");
        }
    }

    fn is_on_screen(state: &IosElementState) -> bool {
        state.exists
            && state.hittable
            && state
                .frame
                .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
    }

    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "Simulator pixel dimensions and scale fit cleanly in f64 and f32"
    )]
    async fn capture_search_bar(bridge: &mut IosAcceptanceBridge, slug: &str) -> Vec<u8> {
        let state = bridge
            .wait_for_element(
                "component-search",
                "catalog search bar on screen",
                is_on_screen,
            )
            .await
            .expect("Locate catalog search bar");
        let frame = state.frame.expect("Read catalog search bar frame");
        assert!(frame.height > 0.0 && frame.height <= 72.0);
        let full_png = bridge
            .capture_screenshot(slug)
            .await
            .expect("Capture iOS catalog shell");
        let (pixel_w, _) = ImageReader::new(Cursor::new(&full_png))
            .with_guessed_format()
            .expect("Detect iOS PNG format")
            .into_dimensions()
            .expect("Read iOS PNG dimensions");
        let app_frame = bridge
            .read_element("application")
            .await
            .ok()
            .and_then(|app| app.frame)
            .filter(|app| app.width > 0.0);
        let scale = app_frame.map_or(3.0_f32, |app| (f64::from(pixel_w) / app.width) as f32);
        let crop = VisualCrop::from_logical(frame.x, frame.y, frame.width, frame.height, scale)
            .expect("Compute catalog search bar crop");
        crop_png(&full_png, crop).expect("Crop catalog search bar PNG")
    }

    #[test]
    fn shell_ios_catalog_search_bar_covers_themes() {
        let driver = IosVisualDriver::default();
        assert!(
            driver.is_simulator_booted(),
            "Boot an iOS Simulator before running iOS shell search bar verification"
        );

        block_on_future_scoped(async {
            let (mut bridge, _server) = start_server_bridge()
                .await
                .expect("Start iOS Component Explorer server shell");

            let mut theme_crops = Vec::new();
            for theme in IOS_THEME_VARIANTS {
                select_theme_variant(&mut bridge, theme).await;
                let crop = capture_search_bar(&mut bridge, "catalog-search").await;
                let image = image::load_from_memory(&crop)
                    .expect("Decode cropped catalog search bar PNG")
                    .to_rgba8();
                assert!(image.width() > 0 && image.height() > 0);
                theme_crops.push(crop);
            }
            assert_ne!(
                theme_crops[0], theme_crops[1],
                "AppleIos and GpuiKit catalog search bar captures must differ"
            );

            bridge
                .type_text("component-search", "DatePicker")
                .await
                .expect("Filter catalog via component-search");
            bridge
                .wait_for_element(
                    "gallery-card-DatePicker",
                    "DatePicker card visible",
                    |state| state.exists,
                )
                .await
                .expect("Show filtered DatePicker catalog card");

            bridge
                .finish()
                .await
                .expect("Finish iOS Component Explorer shell session");
        });
    }
}
