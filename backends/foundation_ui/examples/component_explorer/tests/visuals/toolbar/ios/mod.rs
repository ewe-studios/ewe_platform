//! Apple iOS visual acceptance tests for the `Toolbar` component.
//!
//! Co-located Apple Human Interface Guidelines (HIG) reference images live in
//! `tests/visuals/toolbar/ios/references/`. On macOS, live captures read
//! real `XCUIElement` bounds through `IosAcceptanceBridge` and crop the
//! simulator screenshot.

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
            assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop,
            VisualPlatform, VisualRenderMode, VisualThemeVariant, VisualThresholds,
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

    const AUDITED_HIG_REFERENCES: [&str; 2] = ["navigation-bar.png", "toolbar-pills.png"];
    const DESKTOP_DEFAULT_CROP: VisualCrop = VisualCrop::new(271, 251, 854, 84);
    const DESKTOP_MIXED_CROP: VisualCrop = VisualCrop::new(271, 434, 854, 84);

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
            .name("toolbar-ios-visual-loopback".to_string())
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
        let state = bridge
            .read_element("ewe-appearance-toggle")
            .await
            .expect("Read iOS appearance toggle");
        let is_dark = state.label.to_ascii_lowercase().contains("light");
        if state.exists && is_dark != dark {
            bridge
                .tap("ewe-appearance-toggle")
                .await
                .expect("Switch iOS appearance mode");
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
            if let Ok(state) = bridge.read_element("toolbar-default-heading").await {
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

    fn ios_golden_thresholds() -> VisualThresholds {
        VisualThresholds::default()
            .with_min_ssim(0.45)
            .with_max_diff_pct(45.0)
            .with_max_height_mismatch_ratio(0.60)
    }

    fn compare_ios_capture_with_golden(
        png: &[u8],
        slug: &str,
        theme: VisualThemeVariant,
        mode: VisualRenderMode,
        hig_reference_file: &str,
        desktop_crop: VisualCrop,
    ) {
        let root = visuals_root();
        let base = StillVisualSpec::new(&root, "toolbar", slug, VisualPlatform::Ios)
            .with_theme_variant(theme)
            .with_render_mode(mode)
            .with_thresholds(ios_golden_thresholds());
        let spec = match theme {
            VisualThemeVariant::AppleIos => base.with_reference_path(
                root.join("toolbar")
                    .join("ios")
                    .join("references")
                    .join(hig_reference_file),
            ),
            VisualThemeVariant::GpuiKit => base
                .against_desktop_gpui_golden(&root, "light")
                .with_reference_crop(desktop_crop),
            VisualThemeVariant::Material => return,
        };
        assert_still_matches(&spec, png);
    }

    #[test]
    fn toolbar_ios_audited_goldens_exist_and_decode() {
        let ref_dir = visuals_root()
            .join("toolbar")
            .join("ios")
            .join("references");
        for file in AUDITED_HIG_REFERENCES {
            let path = ref_dir.join(file);
            assert!(
                path.is_file(),
                "Audited iOS golden missing at {}",
                path.display()
            );
            let bytes = fs::read(&path).expect("Read audited iOS reference");
            assert_non_uniform_png(&bytes, file);
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn toolbar_ios_capture_sections() {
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
                    .open_panel("Toolbar")
                    .await
                    .expect("Open Toolbar panel on iOS");

                let mut theme_captures: Vec<Vec<u8>> = Vec::new();
                for (idx, theme) in IOS_THEME_VARIANTS.into_iter().enumerate() {
                    if idx > 0 {
                        scroll_to_top(&mut bridge).await;
                    }
                    select_theme_variant(&mut bridge, theme).await;
                    set_dark_mode(&mut bridge, false).await;

                    let default_light = capture_element_by_bounds(
                        &mut bridge,
                        "toolbar-default-frame",
                        "default-frame-light",
                    )
                    .await;
                    let mixed_light = capture_element_by_bounds(
                        &mut bridge,
                        "toolbar-mixed-frame",
                        "mixed-frame-light",
                    )
                    .await;
                    compare_ios_capture_with_golden(
                        &default_light,
                        "default-frame-light",
                        theme,
                        mode,
                        "navigation-bar.png",
                        DESKTOP_DEFAULT_CROP,
                    );
                    compare_ios_capture_with_golden(
                        &mixed_light,
                        "mixed-frame-light",
                        theme,
                        mode,
                        "toolbar-pills.png",
                        DESKTOP_MIXED_CROP,
                    );
                    theme_captures.push(default_light.clone());

                    // Capture open font menu in Light and Dark themes.
                    assert!(
                        scroll_into_view(&mut bridge, "toolbar-font-trigger").await,
                        "Scroll iOS toolbar-font-trigger into viewport"
                    );
                    bridge
                        .tap("toolbar-font-trigger")
                        .await
                        .expect("Open iOS font menu");
                    let _ = bridge.wait_settled().await;
                    let menu_light = capture_element_by_bounds(
                        &mut bridge,
                        "toolbar-font-menu",
                        "open-font-menu-light",
                    )
                    .await;
                    scroll_to_top(&mut bridge).await;
                    set_dark_mode(&mut bridge, true).await;
                    let menu_dark = capture_element_by_bounds(
                        &mut bridge,
                        "toolbar-font-menu",
                        "open-font-menu-dark",
                    )
                    .await;
                    assert_ne!(
                        menu_light, menu_dark,
                        "Light and Dark Toolbar font menu must differ on iOS ({theme:?})"
                    );
                    bridge
                        .tap("toolbar-font-trigger")
                        .await
                        .expect("Close iOS font menu");
                    let _ = bridge.wait_settled().await;

                    let default_dark = capture_element_by_bounds(
                        &mut bridge,
                        "toolbar-default-frame",
                        "default-frame-dark",
                    )
                    .await;
                    let mixed_dark = capture_element_by_bounds(
                        &mut bridge,
                        "toolbar-mixed-frame",
                        "mixed-frame-dark",
                    )
                    .await;
                    assert_ne!(
                        default_light, default_dark,
                        "Light and Dark Toolbar default frames must differ on iOS ({theme:?})"
                    );
                    assert_ne!(
                        mixed_light, mixed_dark,
                        "Light and Dark Toolbar mixed frames must differ on iOS ({theme:?})"
                    );
                    scroll_to_top(&mut bridge).await;
                    set_dark_mode(&mut bridge, false).await;
                }

                if theme_captures.len() == 2 {
                    assert_ne!(
                        theme_captures[0], theme_captures[1],
                        "Apple iOS and GPUIKit Toolbar frames must render distinctly"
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
fn toolbar_ios_requires_macos_simulator() {
    let driver = foundation_ui_native::inspect::visual::IosVisualDriver::default();
    assert!(!driver.is_simulator_booted());
}
