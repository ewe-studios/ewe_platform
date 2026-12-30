//! Apple iOS visual acceptance tests for the `Dialog` component.
//!
//! Reference images live in `tests/visuals/dialog/ios/references/`.
//! On macOS, live captures read real `XCUIElement` bounds via
//! `IosAcceptanceBridge` and crop the simulator screenshot before calling
//! `assert_still_matches`.

#[cfg(target_os = "macos")]
mod macos_live {
    use std::{
        env,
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
    use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
    use foundation_ui_native::{
        infrastructure::testing::ios::{IosAcceptanceBridge, IosDriverConfig, IosElementState},
        inspect::visual::{
            assert_still_matches, crop_png, IosVisualDriver, StillVisualSpec, VisualCrop,
            VisualPlatform, VisualRenderMode, VisualThemeVariant,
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

    const IOS_THEME_VARIANTS: [VisualThemeVariant; 2] =
        [VisualThemeVariant::AppleIos, VisualThemeVariant::GpuiKit];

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

    fn serve_loopback(app: HttpApp<Arc<dyn Serve>>) -> (LoopbackServer, SocketAddr) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("Bind loopback port");
        let address = listener.local_addr().expect("Read loopback port");
        let stop = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&stop);
        let worker = thread::Builder::new()
            .name("dialog-ios-visual-loopback".to_string())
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
                    foundation_ui::components::fields::CalendarDate::new(2026, 12, 16)
                        .expect("Valid deterministic visual test date"),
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

    fn is_on_screen(state: &IosElementState) -> bool {
        state.exists
            && state.hittable
            && state
                .frame
                .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
    }

    async fn scroll_to_top(bridge: &mut IosAcceptanceBridge) {
        for _ in 0..MAX_SCROLL_STEPS {
            if let Ok(state) = bridge.read_element("dialog-open-frame").await {
                if is_on_screen(&state) {
                    return;
                }
            }
            let _ = bridge.scroll("down", None).await;
            let _ = bridge.wait_settled().await;
        }
    }

    async fn scroll_into_view(bridge: &mut IosAcceptanceBridge, element_id: &str) {
        if let Ok(state) = bridge.read_element(element_id).await {
            if is_on_screen(&state) {
                return;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match bridge.read_element(element_id).await {
                Ok(state) if is_on_screen(&state) => return,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = bridge.scroll(direction, None).await;
            let _ = bridge.wait_settled().await;
            if let Ok(state) = bridge.read_element(element_id).await {
                if is_on_screen(&state) {
                    return;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = bridge.scroll("down", None).await;
            let _ = bridge.wait_settled().await;
            if let Ok(state) = bridge.read_element(element_id).await {
                if is_on_screen(&state) {
                    return;
                }
            }
        }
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
        scroll_into_view(bridge, element_id).await;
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
        crop_png(&full_png, crop)
            .unwrap_or_else(|error| panic!("Crop iOS element {element_id} at {crop:?}: {error}"))
    }

    async fn match_element_by_bounds(
        bridge: &mut IosAcceptanceBridge,
        element_id: &str,
        slug: &str,
        theme: VisualThemeVariant,
        mode: VisualRenderMode,
    ) -> Vec<u8> {
        let cropped_png = capture_element_by_bounds(bridge, element_id, slug).await;
        let spec = StillVisualSpec::new(visuals_root(), "dialog", slug, VisualPlatform::Ios)
            .with_theme_variant(theme)
            .with_render_mode(mode);
        assert_still_matches(&spec, &cropped_png);
        cropped_png
    }

    async fn toggle_dialog_option(bridge: &mut IosAcceptanceBridge, option_id: &str) {
        scroll_into_view(bridge, "dialog-options").await;
        bridge
            .tap("dialog-options")
            .await
            .expect("Open Dialog options menu");
        bridge
            .wait_for_element("dialog-options-menu", "options menu open", |s| s.exists)
            .await
            .expect("Wait for dialog-options-menu");
        scroll_into_view(bridge, option_id).await;
        bridge
            .tap(option_id)
            .await
            .unwrap_or_else(|error| panic!("Tap {option_id}: {error}"));
        bridge
            .wait_for_element("dialog-options-menu", "options menu closed", |s| !s.exists)
            .await
            .expect("Wait for dialog-options-menu to close");
    }

    async fn capture_ios_theme_variant(
        bridge: &mut IosAcceptanceBridge,
        theme: VisualThemeVariant,
        mode: VisualRenderMode,
    ) {
        select_theme_variant(bridge, theme).await;

        let mut default_trigger_crop = Vec::new();
        for (frame_id, slug) in TRIGGER_SECTIONS {
            let crop = match_element_by_bounds(bridge, frame_id, slug, theme, mode).await;
            if frame_id == "dialog-open-frame" {
                default_trigger_crop = crop;
            }
        }

        match_element_by_bounds(
            bridge,
            "dialog-focus-heading",
            "section-focus-return-light",
            theme,
            mode,
        )
        .await;

        scroll_into_view(bridge, "dialog-options").await;
        bridge
            .tap("dialog-options")
            .await
            .expect("Open Dialog options menu");
        match_element_by_bounds(
            bridge,
            "dialog-options-menu",
            "options-menu-light",
            theme,
            mode,
        )
        .await;
        scroll_into_view(bridge, "dialog-options").await;
        bridge
            .tap("dialog-options")
            .await
            .expect("Close Dialog options menu");

        capture_ios_modals(bridge, theme, mode, &default_trigger_crop).await;
        capture_ios_share_and_locked(bridge, theme, mode).await;
    }

    async fn capture_ios_modals(
        bridge: &mut IosAcceptanceBridge,
        theme: VisualThemeVariant,
        mode: VisualRenderMode,
        default_trigger_crop: &[u8],
    ) {
        for (trigger_id, slug) in MODAL_VARIANTS {
            scroll_into_view(bridge, trigger_id).await;
            bridge
                .tap(trigger_id)
                .await
                .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
            let modal_crop =
                match_element_by_bounds(bridge, "dialog-content", slug, theme, mode).await;
            if trigger_id == "dialog-open" {
                assert_ne!(
                    default_trigger_crop,
                    modal_crop.as_slice(),
                    "Default Dialog trigger and open modal crops must differ"
                );
                scroll_into_view(bridge, "dialog-other-open").await;
                bridge
                    .tap("dialog-other-open")
                    .await
                    .expect("Open nested dialog");
                match_element_by_bounds(
                    bridge,
                    "dialog-other-content",
                    "modal-nested-light",
                    theme,
                    mode,
                )
                .await;
                scroll_into_view(bridge, "dialog-other-close").await;
                bridge
                    .tap("dialog-other-close")
                    .await
                    .expect("Close nested dialog");
            }
            if trigger_id == "dialog-table" {
                scroll_into_view(bridge, "dialog-brief").await;
                bridge
                    .tap("dialog-brief")
                    .await
                    .expect("Select Brief table row");
                match_element_by_bounds(
                    bridge,
                    "dialog-content",
                    "modal-data-table-selected-light",
                    theme,
                    mode,
                )
                .await;
            }
            scroll_into_view(bridge, "dialog-close").await;
            bridge
                .tap("dialog-close")
                .await
                .expect("Close dialog modal");
            bridge
                .wait_for_element("dialog-content", "dialog closed", |s| !s.exists)
                .await
                .expect("Wait for dialog modal to close");
        }
    }

    async fn capture_ios_share_and_locked(
        bridge: &mut IosAcceptanceBridge,
        theme: VisualThemeVariant,
        mode: VisualRenderMode,
    ) {
        scroll_into_view(bridge, "dialog-share-open").await;
        bridge
            .tap("dialog-share-open")
            .await
            .expect("Open share dialog");
        match_element_by_bounds(
            bridge,
            "dialog-share-body",
            "modal-share-form-light",
            theme,
            mode,
        )
        .await;
        scroll_into_view(bridge, "dialog-share-cancel").await;
        bridge
            .tap("dialog-share-cancel")
            .await
            .expect("Cancel share dialog");

        toggle_dialog_option(bridge, "dialog-option-closable").await;
        toggle_dialog_option(bridge, "dialog-option-close-button").await;
        toggle_dialog_option(bridge, "dialog-option-keyboard").await;
        scroll_into_view(bridge, "dialog-open").await;
        bridge
            .tap("dialog-open")
            .await
            .expect("Open non-dismissible dialog");
        match_element_by_bounds(
            bridge,
            "dialog-content",
            "modal-non-dismissible-light",
            theme,
            mode,
        )
        .await;
        scroll_into_view(bridge, "dialog-close").await;
        bridge
            .tap("dialog-close")
            .await
            .expect("Close non-dismissible dialog");
        toggle_dialog_option(bridge, "dialog-option-keyboard").await;
        toggle_dialog_option(bridge, "dialog-option-close-button").await;
        toggle_dialog_option(bridge, "dialog-option-closable").await;
    }

    #[test]
    fn dialog_ios_capture_sections() {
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
                    .open_panel("Dialog")
                    .await
                    .expect("Open Dialog panel on iOS");

                for (idx, theme) in IOS_THEME_VARIANTS.into_iter().enumerate() {
                    if idx > 0 {
                        scroll_to_top(&mut bridge).await;
                    }
                    capture_ios_theme_variant(&mut bridge, theme, mode).await;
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
fn dialog_ios_requires_macos_simulator() {
    let driver = foundation_ui_native::inspect::visual::IosVisualDriver::default();
    assert!(!driver.is_simulator_booted());
}
