//! Apple iPhone Operating System (iOS) visual acceptance tests for `Table`.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference image lives in
//! `tests/visuals/table/ios/references/`. On macOS, live captures read real
//! `XCUIElement` bounds through `IosAcceptanceBridge` and crop the simulator
//! screenshot.

#[cfg(target_os = "macos")]
mod macos_live {
    use std::{
        env, fs,
        io::Cursor,
        net::{SocketAddr, TcpListener},
        path::{Path, PathBuf},
        process::Command,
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

    use crate::harness::visuals_root;

    const DEFAULT_IOS_UDID: &str = "3EB9B00E-CB1F-43CE-9112-87F089994590";
    const DEFAULT_DEVELOPER_DIR: &str = "/Applications/Xcode.app/Contents/Developer";
    const DEFAULT_LOCAL_BUNDLE_ID: &str = "io.ewe.examples.componentexplorer.local";
    const EXPLORER_SCHEME: &str = "component_explorer";
    const EXPLORER_TEST_ID: &str = "LanguageUITests/ExplorerUITests/testExplorerCommandLoop";
    const MAX_SCROLL_STEPS: usize = 8;
    const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

    const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
        [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

    const SECTION_FRAMES: [(&str, &str); 3] = [
        ("table-toolbar", "section-toolbar"),
        ("table-default-frame", "section-default"),
        ("table-bordered-frame", "section-bordered"),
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

    fn serve_loopback(app: HttpApp<Arc<dyn Serve>>) -> (LoopbackServer, SocketAddr) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("Bind loopback port");
        let address = listener.local_addr().expect("Read loopback port");
        let stop = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&stop);
        let worker = thread::Builder::new()
            .name("table-ios-visual-loopback".to_string())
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

    fn default_config(mode: VisualRenderMode) -> IosDriverConfig {
        let udid = env::var("EWE_IOS_UDID").unwrap_or_else(|_| DEFAULT_IOS_UDID.to_owned());
        let developer_dir = env::var_os("DEVELOPER_DIR")
            .map_or_else(|| PathBuf::from(DEFAULT_DEVELOPER_DIR), PathBuf::from);
        let workspace = workspace_root();
        let derived_data = env::var_os("EWE_EXPLORER_IOS_DERIVED_DATA").map_or_else(
            || workspace.join(".artefacts/component-explorer-ios"),
            PathBuf::from,
        );
        let result_bundles = workspace.join(".artefacts/component-explorer-ios/results");
        let local_bundle = env::var("EWE_EXPLORER_IOS_LOCAL_APP")
            .unwrap_or_else(|_| DEFAULT_LOCAL_BUNDLE_ID.to_owned());
        let mut config = IosDriverConfig::default()
            .with_udid(udid)
            .with_developer_dir(developer_dir)
            .with_render_mode(mode)
            .with_local_bundle_id(local_bundle)
            .with_derived_data_dir(derived_data)
            .with_result_bundle_dir(result_bundles);
        if let Ok(server_app) = env::var("EWE_EXPLORER_IOS_SERVER_APP") {
            if !server_app.is_empty() {
                config = config.with_server_bundle_id(server_app);
            }
        }
        config
    }

    fn ensure_app_installed(config: &IosDriverConfig, bundle_id: &str) -> Result<(), TaskError> {
        let mut cmd = Command::new("xcrun");
        if let Some(dir) = &config.developer_dir {
            cmd.env("DEVELOPER_DIR", dir);
        }
        let output = cmd
            .args([
                "simctl",
                "get_app_container",
                &config.udid,
                bundle_id,
                "app",
            ])
            .output()
            .map_err(TaskError::operation)?;
        if !output.status.success() {
            return Err(TaskError::operation(format!(
                "OnDevice iOS app '{bundle_id}' is not installed on simulator '{}'",
                config.udid
            )));
        }
        Ok(())
    }

    async fn start_bridge(
        mode: VisualRenderMode,
    ) -> Result<(IosAcceptanceBridge, Option<LoopbackServer>), TaskError> {
        let config = default_config(mode);
        let project = explorer_xcodeproj();
        let (server, endpoint) = match mode {
            VisualRenderMode::ServerRendered => {
                let host_ctx = foundation_core::env::try_host()
                    .map_err(|error| TaskError::operation(format!("Host env failed: {error}")))?;
                host_ctx.store(component_explorer::CalendarToday(
                    CalendarDate::new(2026, 12, 16).expect("Valid deterministic visual test date"),
                ));
                let app = component_explorer::server::app(host_ctx).map_err(|error| {
                    TaskError::operation(format!("Explorer app failed: {error}"))
                })?;
                let (loopback, addr) = serve_loopback(app);
                (Some(loopback), Some(format!("http://{addr}")))
            }
            VisualRenderMode::OnDevice => {
                let bundle_id = config.local_bundle_id.as_deref().ok_or_else(|| {
                    TaskError::operation("OnDevice mode requires local_bundle_id")
                })?;
                ensure_app_installed(&config, bundle_id)?;
                (None, None)
            }
        };
        let bridge = IosAcceptanceBridge::launch(
            task_context(),
            &project,
            EXPLORER_SCHEME,
            EXPLORER_TEST_ID,
            config,
            endpoint.as_deref(),
        )
        .await?;
        Ok((bridge, server))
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

    async fn set_dark_mode(bridge: &mut IosAcceptanceBridge, dark: bool) {
        assert!(
            scroll_into_view(bridge, "ewe-appearance-toggle").await,
            "Scroll iOS ewe-appearance-toggle into viewport"
        );
        let state = bridge
            .read_element("ewe-appearance-toggle")
            .await
            .expect("Read iOS appearance toggle");
        assert!(
            state.exists,
            "ewe-appearance-toggle must exist before toggling"
        );
        let currently_dark = state.label.to_ascii_lowercase().contains("light");
        if currently_dark != dark {
            bridge
                .tap("ewe-appearance-toggle")
                .await
                .expect("Toggle iOS appearance mode");
            bridge
                .wait_settled()
                .await
                .expect("Settle iOS appearance switch");
        }
    }

    fn is_on_screen(state: &IosElementState) -> bool {
        state.exists
            && state.hittable
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    async fn scroll_to_top(bridge: &mut IosAcceptanceBridge) {
        for _ in 0..MAX_SCROLL_STEPS {
            if let Ok(state) = bridge.read_element("table-toolbar").await {
                if is_on_screen(&state) {
                    return;
                }
            }
            let _ = bridge.scroll("down", None).await;
            let _ = bridge.wait_settled().await;
        }
    }

    async fn scroll_into_view(bridge: &mut IosAcceptanceBridge, element_id: &str) -> bool {
        if let Ok(state) = bridge.read_element(element_id).await {
            if is_on_screen(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match bridge.read_element(element_id).await {
                Ok(state) if is_on_screen(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = bridge.scroll(direction, None).await;
            let _ = bridge.wait_settled().await;
            if let Ok(state) = bridge.read_element(element_id).await {
                if is_on_screen(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = bridge.scroll("down", None).await;
            let _ = bridge.wait_settled().await;
            if let Ok(state) = bridge.read_element(element_id).await {
                if is_on_screen(&state) {
                    return true;
                }
            }
        }
        false
    }

    fn assert_non_uniform_png(png: &[u8], label: &str) {
        assert!(!png.is_empty(), "{label} PNG must not be empty");
        let img = ImageReader::new(Cursor::new(png))
            .with_guessed_format()
            .expect("Detect iOS PNG format")
            .decode()
            .expect("Decode iOS PNG")
            .to_rgba8();
        let first = img.get_pixel(0, 0);
        assert!(
            img.pixels().any(|px| px != first),
            "{label} PNG must contain non-uniform visual content"
        );
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "Simulator screen width in pixels fits cleanly in f64"
    )]
    async fn capture_element_by_bounds(
        bridge: &mut IosAcceptanceBridge,
        element_id: &str,
        slug: &str,
    ) -> Vec<u8> {
        assert!(
            scroll_into_view(bridge, element_id).await,
            "Scroll iOS element {element_id} into viewport"
        );
        let state = bridge
            .wait_for_element(
                element_id,
                &format!("iOS element {element_id} on screen"),
                is_on_screen,
            )
            .await
            .unwrap_or_else(|error| panic!("Locate iOS element {element_id}: {error}"));
        let frame = state
            .frame
            .unwrap_or_else(|| panic!("Missing iOS frame for {element_id}"));
        let full_png = bridge
            .capture_screenshot(slug)
            .await
            .unwrap_or_else(|error| panic!("Capture iOS screenshot for {slug}: {error}"));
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
        #[allow(
            clippy::cast_possible_truncation,
            reason = "Device scale factor fits cleanly in f32"
        )]
        let scale = app_frame.map_or(3.0_f32, |app| (f64::from(pixel_w) / app.width) as f32);
        let crop = VisualCrop::from_logical(frame.x, frame.y, frame.width, frame.height, scale)
            .unwrap_or_else(|| panic!("Element {element_id} has zero-area bounds: {frame:?}"));
        let cropped = crop_png(&full_png, crop)
            .unwrap_or_else(|error| panic!("Crop iOS element {element_id} at {crop:?}: {error}"));
        assert_non_uniform_png(&cropped, element_id);
        cropped
    }

    #[test]
    fn table_ios_audited_golden_exists_and_decodes() {
        let path = visuals_root()
            .join("table")
            .join("ios")
            .join("references")
            .join("table-grouped-ios.png");
        assert!(
            path.is_file(),
            "Audited iOS golden missing at {}",
            path.display()
        );
        let bytes = fs::read(&path).expect("Read audited iOS reference");
        assert_non_uniform_png(&bytes, "table-grouped-ios.png");
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn table_ios_capture_sections() {
        let visual_driver = IosVisualDriver::default();
        assert!(
            visual_driver.is_simulator_booted(),
            "Boot an iOS Simulator before running iOS visual capture"
        );

        block_on_future_scoped(async {
            for mode in VisualRenderMode::ALL {
                let (mut bridge, _server) = start_bridge(mode)
                    .await
                    .unwrap_or_else(|error| panic!("Start iOS explorer ({mode:?}): {error}"));
                bridge
                    .open_panel("Table")
                    .await
                    .expect("Open Table panel on iOS");

                let mut theme_captures: Vec<Vec<u8>> = Vec::new();
                for (idx, theme) in IOS_THEME_VARIANTS.into_iter().enumerate() {
                    if idx > 0 {
                        scroll_to_top(&mut bridge).await;
                    }
                    select_theme_variant(&mut bridge, theme).await;
                    set_dark_mode(&mut bridge, false).await;

                    let _ = capture_element_by_bounds(
                        &mut bridge,
                        SECTION_FRAMES[0].0,
                        SECTION_FRAMES[0].1,
                    )
                    .await;
                    let frame_default = capture_element_by_bounds(
                        &mut bridge,
                        SECTION_FRAMES[1].0,
                        SECTION_FRAMES[1].1,
                    )
                    .await;
                    let _ = capture_element_by_bounds(
                        &mut bridge,
                        SECTION_FRAMES[2].0,
                        SECTION_FRAMES[2].1,
                    )
                    .await;
                    theme_captures.push(frame_default.clone());

                    scroll_to_top(&mut bridge).await;
                    set_dark_mode(&mut bridge, true).await;
                    let frame_default_dark = capture_element_by_bounds(
                        &mut bridge,
                        SECTION_FRAMES[1].0,
                        "section-default-dark",
                    )
                    .await;
                    assert_ne!(
                        frame_default, frame_default_dark,
                        "Light and Dark Table frames must differ on iOS ({theme:?})"
                    );
                    scroll_to_top(&mut bridge).await;
                    set_dark_mode(&mut bridge, false).await;

                    // Capture size menu and compare XSmall vs Large density presets.
                    scroll_to_top(&mut bridge).await;
                    bridge
                        .tap("table-size")
                        .await
                        .expect("Open iOS table-size menu");
                    bridge
                        .wait_for_element("table-size-menu", "table-size-menu visible", |s| {
                            s.exists
                        })
                        .await
                        .expect("Wait for iOS table-size-menu");
                    let _ = capture_element_by_bounds(&mut bridge, "table-size-menu", "size-menu")
                        .await;
                    bridge
                        .tap("table-size-xsmall")
                        .await
                        .expect("Select iOS table-size-xsmall");
                    bridge
                        .wait_for_element("table-size-menu", "table-size-menu closed", |s| {
                            !s.exists
                        })
                        .await
                        .expect("Wait for iOS table-size-menu to close");
                    let xsmall_default =
                        capture_element_by_bounds(&mut bridge, "table-default-frame", "xsmall")
                            .await;

                    scroll_to_top(&mut bridge).await;
                    bridge
                        .tap("table-size")
                        .await
                        .expect("Reopen iOS table-size menu");
                    bridge
                        .wait_for_element("table-size-menu", "table-size-menu visible", |s| {
                            s.exists
                        })
                        .await
                        .expect("Wait for iOS table-size-menu");
                    bridge
                        .tap("table-size-large")
                        .await
                        .expect("Select iOS table-size-large");
                    bridge
                        .wait_for_element("table-size-menu", "table-size-menu closed", |s| {
                            !s.exists
                        })
                        .await
                        .expect("Wait for iOS table-size-menu to close");
                    let large_default =
                        capture_element_by_bounds(&mut bridge, "table-default-frame", "large")
                            .await;
                    assert_ne!(
                        xsmall_default, large_default,
                        "XSmall and Large Table density presets must render distinctly ({theme:?})"
                    );

                    scroll_to_top(&mut bridge).await;
                    bridge
                        .tap("table-size")
                        .await
                        .expect("Open iOS table-size menu");
                    bridge
                        .wait_for_element("table-size-menu", "table-size-menu visible", |s| {
                            s.exists
                        })
                        .await
                        .expect("Wait for iOS table-size-menu");
                    bridge
                        .tap("table-size-medium")
                        .await
                        .expect("Restore iOS table-size-medium");
                    bridge
                        .wait_for_element("table-size-menu", "table-size-menu closed", |s| {
                            !s.exists
                        })
                        .await
                        .expect("Wait for iOS table-size-menu to close");
                }

                if theme_captures.len() == 2 {
                    assert_ne!(
                        theme_captures[0], theme_captures[1],
                        "Apple iOS and GPUIKit Table cards must render distinctly"
                    );
                }

                bridge
                    .finish()
                    .await
                    .expect("Finish iOS Component Explorer session");
            }
        });
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn table_ios_requires_macos_simulator() {
    let driver = foundation_ui_native::inspect::visual::IosVisualDriver::default();
    assert!(!driver.is_simulator_booted());
}
