//! Apple iOS visual acceptance tests for the `AlertDialog` component.
//!
//! Co-located reference captures live in
//! `tests/visuals/alert_dialog/ios/references/`.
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

    fn serve_loopback(app: HttpApp<Arc<dyn Serve>>) -> (LoopbackServer, SocketAddr) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("Bind loopback port");
        let address = listener.local_addr().expect("Read loopback port");
        let stop = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&stop);
        let worker = thread::Builder::new()
            .name("alert-dialog-ios-visual-loopback".to_string())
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

    fn is_on_screen(state: &IosElementState) -> bool {
        state.exists
            && state.hittable
            && state
                .frame
                .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
    }

    async fn scroll_to_top(bridge: &mut IosAcceptanceBridge) {
        for _ in 0..MAX_SCROLL_STEPS {
            if let Ok(state) = bridge.read_element("alert-dialog-draft-frame").await {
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
        scroll_to_top(bridge).await;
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
            .wait_for_element(element_id, &format!("iOS element {element_id}"), |item| {
                is_on_screen(item)
            })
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
        let spec = StillVisualSpec::new(visuals_root(), "alert_dialog", slug, VisualPlatform::Ios)
            .with_theme_variant(theme)
            .with_render_mode(mode);
        assert_still_matches(&spec, &cropped_png);
        cropped_png
    }

    async fn reset_sample(bridge: &mut IosAcceptanceBridge) {
        scroll_into_view(bridge, "alert-dialog-reset").await;
        bridge
            .tap("alert-dialog-reset")
            .await
            .expect("Tap alert-dialog-reset");
        let _ = bridge
            .wait_for_element("alert-dialog-result", "result cleared", |s| !s.exists)
            .await;
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn alert_dialog_ios_capture_sections() {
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
                    .open_panel("AlertDialog")
                    .await
                    .expect("Open AlertDialog panel on iOS");

                for theme in IOS_THEME_VARIANTS {
                    select_theme_variant(&mut bridge, theme).await;

                    let mut default_trigger_crop = Vec::new();
                    for (frame_id, slug) in TRIGGER_SECTIONS {
                        let crop =
                            match_element_by_bounds(&mut bridge, frame_id, slug, theme, mode).await;
                        if frame_id == "alert-dialog-draft-frame" {
                            default_trigger_crop = crop;
                        }
                    }

                    for (trigger_id, slug, close_id) in MODAL_VARIANTS {
                        scroll_into_view(&mut bridge, trigger_id).await;
                        bridge
                            .tap(trigger_id)
                            .await
                            .unwrap_or_else(|error| panic!("Tap {trigger_id}: {error}"));
                        let modal_crop = match_element_by_bounds(
                            &mut bridge,
                            "alert-dialog-modal",
                            slug,
                            theme,
                            mode,
                        )
                        .await;
                        if trigger_id == "alert-dialog-draft" {
                            assert_ne!(
                                default_trigger_crop, modal_crop,
                                "Default AlertDialog trigger and open modal crops must differ"
                            );
                        }
                        bridge
                            .tap(close_id)
                            .await
                            .unwrap_or_else(|error| panic!("Tap {close_id}: {error}"));
                        bridge
                            .wait_for_element("alert-dialog-modal", "alert dialog closed", |s| {
                                !s.exists
                            })
                            .await
                            .expect("Wait for alert-dialog-modal to close");
                    }

                    // Capture Draft Cancel and Discard feedback notifications.
                    scroll_into_view(&mut bridge, "alert-dialog-draft").await;
                    bridge
                        .tap("alert-dialog-draft")
                        .await
                        .expect("Open Default draft dialog");
                    bridge
                        .tap("alert-dialog-cancel")
                        .await
                        .expect("Cancel draft dialog");
                    bridge
                        .wait_for_element("alert-dialog-result", "Continuing to edit", |s| {
                            s.exists && s.label == "Continuing to edit"
                        })
                        .await
                        .expect("Wait for Continuing to edit toast");
                    match_element_by_bounds(
                        &mut bridge,
                        "ewe-notification-card",
                        "toast-draft-cancel-light",
                        theme,
                        mode,
                    )
                    .await;
                    reset_sample(&mut bridge).await;

                    scroll_into_view(&mut bridge, "alert-dialog-draft").await;
                    bridge
                        .tap("alert-dialog-draft")
                        .await
                        .expect("Open Default draft dialog for Discard");
                    bridge
                        .tap("alert-dialog-confirm")
                        .await
                        .expect("Discard draft dialog");
                    bridge
                        .wait_for_element("alert-dialog-result", "Draft discarded", |s| {
                            s.exists && s.label == "Draft discarded"
                        })
                        .await
                        .expect("Wait for Draft discarded toast");
                    match_element_by_bounds(
                        &mut bridge,
                        "ewe-notification-card",
                        "toast-draft-discard-light",
                        theme,
                        mode,
                    )
                    .await;
                    reset_sample(&mut bridge).await;

                    // Capture Prevent close modal and Wait / Close notifications.
                    scroll_into_view(&mut bridge, "alert-dialog-sync").await;
                    bridge
                        .tap("alert-dialog-sync")
                        .await
                        .expect("Open Close During Sync dialog");
                    match_element_by_bounds(
                        &mut bridge,
                        "alert-dialog-modal",
                        "modal-prevent-close-light",
                        theme,
                        mode,
                    )
                    .await;
                    bridge
                        .tap("alert-dialog-cancel")
                        .await
                        .expect("Tap Wait inside sync dialog");
                    bridge
                        .wait_for_element("alert-dialog-result", "Waiting...", |s| {
                            s.exists && s.label == "Waiting..."
                        })
                        .await
                        .expect("Wait for Waiting... toast");
                    match_element_by_bounds(
                        &mut bridge,
                        "ewe-notification-card",
                        "toast-sync-wait-light",
                        theme,
                        mode,
                    )
                    .await;
                    bridge
                        .tap("alert-dialog-confirm")
                        .await
                        .expect("Tap Close inside sync dialog");
                    bridge
                        .wait_for_element("alert-dialog-modal", "sync dialog closed", |s| !s.exists)
                        .await
                        .expect("Wait for sync dialog to close");
                    bridge
                        .wait_for_element("alert-dialog-result", "Sync cancelled", |s| {
                            s.exists && s.label == "Sync cancelled"
                        })
                        .await
                        .expect("Wait for Sync cancelled toast");
                    match_element_by_bounds(
                        &mut bridge,
                        "ewe-notification-card",
                        "toast-sync-closed-light",
                        theme,
                        mode,
                    )
                    .await;
                    reset_sample(&mut bridge).await;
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
fn alert_dialog_ios_requires_macos_simulator() {
    let driver = foundation_ui_native::inspect::visual::IosVisualDriver::default();
    assert!(!driver.is_simulator_booted());
}
