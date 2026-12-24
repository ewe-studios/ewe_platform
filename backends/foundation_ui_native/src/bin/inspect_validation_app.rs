//! Standalone desktop validation binary for the shared inspection driver.
//!
//! This executable proves all four build-time and launch-time activation states.
//! Without the `inspection-driver` feature, the binary compiles zero driver code
//! and exits with code 2 when `--inspection-driver` is passed.

use std::process::ExitCode;

use foundation_ui_native::{resolve_inspection_launch, ActivationError, InspectionLaunchState};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match resolve_inspection_launch(&args) {
        Err(ActivationError::FeatureUnavailable) => {
            eprintln!("feature-unavailable");
            ExitCode::from(2)
        }
        Ok(InspectionLaunchState::Disabled) => {
            println!("normal-startup");
            ExitCode::SUCCESS
        }
        Ok(InspectionLaunchState::Active) => run_active_driver(&args),
    }
}

#[cfg(not(feature = "inspection-driver"))]
fn run_active_driver(_args: &[String]) -> ExitCode {
    eprintln!("feature-unavailable");
    ExitCode::from(2)
}

#[cfg(all(feature = "inspection-driver", not(unix)))]
fn run_active_driver(_args: &[String]) -> ExitCode {
    eprintln!("unix-socket-unavailable");
    ExitCode::from(2)
}

#[cfg(all(feature = "inspection-driver", unix))]
fn run_active_driver(args: &[String]) -> ExitCode {
    active::run(args)
}

#[cfg(all(feature = "inspection-driver", unix))]
mod active {
    //! Active Unix domain socket session host for the desktop validation binary.

    use core::future::Future;
    use std::fs;
    use std::io::{self, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::process::ExitCode;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    use foundation_inspect::shared::{BodyCopy, Heading, Snapshot, SNAPSHOT_VERSION};
    use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
    use foundation_ui::inspection::{
        serve_unix_session, ActionInput, ActionReceipt, Capabilities, ControlAction, ControlHandle,
        ControlNode, ControlRole, ControlState, ControlTree, DriverError, DriverLimits,
        EvidenceFamily, InspectionBackend, ObservationRequest, Scope, SessionId,
        SharedInspectionHandler, TargetedAction, ViewRevision, PROTOCOL_VERSION,
    };

    const DEFAULT_WINDOW_NAME: &str = "validation";
    const DEFAULT_SESSION_ID: &str = "desktop-validation-session";
    const FIX_ISSUES_CONTROL: &str = "fix-issues";
    const SWITCH_MISSING_CONTROL: &str = "switch-missing-evidence";
    const PASSWORD_CONTROL: &str = "secret-password";
    const INITIAL_SECRET: &str = "hunter2-secret";

    const FAILING_PROSE: &str =
        "Status — alpha — beta — gamma — delta — epsilon — zeta — eta — theta — iota — kappa.";
    const CLEAN_PROSE: &str = "Status report is clear and uses standard punctuation.";

    struct LaunchConfig {
        socket_path: PathBuf,
        window_name: String,
        session_id: String,
    }

    struct SocketCleanupGuard {
        path: PathBuf,
    }

    impl Drop for SocketCleanupGuard {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum ValidationViewState {
        Failing,
        EditedClear,
        MissingEvidence,
    }

    struct AppState {
        view_state: ValidationViewState,
        revision: ViewRevision,
        password_value: String,
    }

    struct DesktopValidationBackend {
        session_id: SessionId,
        window_name: String,
        state: Mutex<AppState>,
        disconnected: AtomicBool,
    }

    impl DesktopValidationBackend {
        fn new(session_id: String, window_name: String) -> Self {
            Self {
                session_id: SessionId::new(session_id),
                window_name,
                state: Mutex::new(AppState {
                    view_state: ValidationViewState::Failing,
                    revision: ViewRevision::new(1),
                    password_value: INITIAL_SECRET.to_owned(),
                }),
                disconnected: AtomicBool::new(false),
            }
        }

        const fn coordinate_space() -> CoordinateSpace {
            #[cfg(target_os = "macos")]
            {
                CoordinateSpace::WindowPoints
            }
            #[cfg(not(target_os = "macos"))]
            {
                CoordinateSpace::WindowPixels
            }
        }

        #[allow(clippy::too_many_arguments)]
        fn make_control(
            &self,
            revision: ViewRevision,
            control_id: &str,
            author_name: &str,
            accessible_name: &str,
            role: ControlRole,
            supported_actions: Vec<ControlAction>,
            bounds: Bounds,
            redacted_value: bool,
        ) -> ControlNode {
            ControlNode {
                handle: ControlHandle::new(
                    self.session_id.clone(),
                    self.window_name.clone(),
                    revision,
                    control_id,
                ),
                parent: None,
                author_name: Some(author_name.to_owned()),
                accessible_name: Some(accessible_name.to_owned()),
                declared_role: Some(role.clone()),
                role,
                supported_actions,
                state: ControlState::default()
                    .with_enabled(true)
                    .with_focused(false),
                accessibility_bounds: Fact::Measured(bounds),
                hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
                redacted_value,
            }
        }

        fn build_controls(&self, revision: ViewRevision) -> Vec<ControlNode> {
            vec![
                self.make_control(
                    revision,
                    "ctrl-title",
                    "page-title",
                    "Validation App",
                    ControlRole::Heading,
                    Vec::new(),
                    Bounds {
                        x: 24.0,
                        y: 24.0,
                        width: 320.0,
                        height: 32.0,
                    },
                    false,
                ),
                self.make_control(
                    revision,
                    "ctrl-fix-issues",
                    FIX_ISSUES_CONTROL,
                    "Fix issues",
                    ControlRole::Button,
                    vec![ControlAction::Click, ControlAction::Activate],
                    Bounds {
                        x: 24.0,
                        y: 120.0,
                        width: 140.0,
                        height: 36.0,
                    },
                    false,
                ),
                self.make_control(
                    revision,
                    "ctrl-missing-evidence",
                    SWITCH_MISSING_CONTROL,
                    "Switch to missing evidence",
                    ControlRole::Button,
                    vec![ControlAction::Click, ControlAction::Activate],
                    Bounds {
                        x: 180.0,
                        y: 120.0,
                        width: 180.0,
                        height: 36.0,
                    },
                    false,
                ),
                self.make_control(
                    revision,
                    "ctrl-password",
                    PASSWORD_CONTROL,
                    "Password",
                    ControlRole::TextInput,
                    vec![ControlAction::Click, ControlAction::TypeText],
                    Bounds {
                        x: 24.0,
                        y: 180.0,
                        width: 240.0,
                        height: 36.0,
                    },
                    true,
                ),
            ]
        }

        fn heading(identity: &str, level: u8, text: &str) -> Heading {
            Heading {
                identity: identity.to_owned(),
                level,
                text: text.to_owned(),
                footer: None,
                source_offset: None,
                line: None,
            }
        }

        fn build_snapshot(
            view_state: ValidationViewState,
            target: String,
            revision: ViewRevision,
        ) -> Snapshot {
            let document = Some(format!("desktop-validation-rev-{revision}"));
            match view_state {
                ValidationViewState::Failing => Snapshot {
                    version: SNAPSHOT_VERSION,
                    surface: "browser".to_owned(),
                    target,
                    document,
                    headings: Some(vec![
                        Self::heading("heading-1", 1, "Validation App"),
                        Self::heading("heading-3", 3, "Skipped Section"),
                    ]),
                    body_copy: Some(BodyCopy {
                        text: FAILING_PROSE.to_owned(),
                        separator_count: 0,
                        separator_limits: Vec::new(),
                        truncated_reason: None,
                    }),
                    ..Snapshot::default()
                },
                ValidationViewState::EditedClear => Snapshot {
                    version: SNAPSHOT_VERSION,
                    surface: "browser".to_owned(),
                    target,
                    document,
                    headings: Some(vec![
                        Self::heading("heading-1", 1, "Validation App"),
                        Self::heading("heading-2", 2, "Ordered Section"),
                    ]),
                    body_copy: Some(BodyCopy {
                        text: CLEAN_PROSE.to_owned(),
                        separator_count: 0,
                        separator_limits: Vec::new(),
                        truncated_reason: None,
                    }),
                    ..Snapshot::default()
                },
                ValidationViewState::MissingEvidence => Snapshot {
                    version: SNAPSHOT_VERSION,
                    surface: "gpui".to_owned(),
                    target,
                    document,
                    notes: vec![
                        format!(
                            "Unavailable({:?}): native desktop surface omits heading levels.",
                            Unavailable::HeadingLevelsNotReported
                        ),
                        format!(
                            "Unavailable({:?}): native desktop surface omits prose structure.",
                            Unavailable::BodyCopyStructureNotReported
                        ),
                        format!(
                            "Unavailable({:?}): separate hit bounds are not reported.",
                            Unavailable::HitBoundsNotReported
                        ),
                    ],
                    ..Snapshot::default()
                },
            }
        }
    }

    impl InspectionBackend for DesktopValidationBackend {
        fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
            core::future::ready(Ok(Capabilities {
                protocol_version: PROTOCOL_VERSION,
                source: WindowSource::Gpui,
                supported_actions: vec![
                    ControlAction::Click,
                    ControlAction::Activate,
                    ControlAction::TypeText,
                ],
                supported_observations: vec![
                    EvidenceFamily::TextAndOrder,
                    EvidenceFamily::Geometry,
                ],
                supports_foreground_activation: false,
                supports_hit_bounds: false,
                supports_focus_order: true,
                platform_notes: vec![
                    "Standalone desktop validation binary over a private Unix domain socket."
                        .to_owned(),
                ],
            }))
        }

        fn discover(
            &self,
            scope: Scope,
        ) -> impl Future<Output = Result<ControlTree, DriverError>> + Send {
            if scope.window_name != self.window_name {
                return core::future::ready(Err(DriverError::TargetNotFound));
            }

            let state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let revision = state.revision;
            drop(state);

            let nodes = self.build_controls(revision);
            let focus_order = nodes
                .iter()
                .filter(|node| !node.supported_actions.is_empty())
                .map(|node| node.handle.clone())
                .collect();

            core::future::ready(Ok(ControlTree {
                session_id: self.session_id.clone(),
                window_name: scope.window_name,
                view_revision: revision,
                coordinates: Self::coordinate_space(),
                scale_factor: 1.0,
                nodes,
                focus_order,
                active_descendant: None,
                semantic_mismatches: Vec::new(),
            }))
        }

        fn perform(
            &self,
            resolved_target: &ControlNode,
            action: &TargetedAction,
        ) -> impl Future<Output = Result<ActionReceipt, DriverError>> + Send {
            if !action.preserve_foreground {
                return core::future::ready(Err(DriverError::ForegroundActivationDenied));
            }

            let target_name = resolved_target
                .author_name
                .as_deref()
                .unwrap_or(&resolved_target.handle.control_id);

            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let change_note = match (target_name, &action.action) {
                (FIX_ISSUES_CONTROL, _) => {
                    state.view_state = ValidationViewState::EditedClear;
                    "transitioned validation view to edited-clear"
                }
                (SWITCH_MISSING_CONTROL, _) => {
                    state.view_state = ValidationViewState::MissingEvidence;
                    "transitioned validation view to missing-evidence"
                }
                (PASSWORD_CONTROL, ActionInput::TypeText { text }) => {
                    state.password_value.clone_from(text);
                    "updated redacted password input"
                }
                _ => "executed control action without state transition",
            };
            state.revision = state.revision.next();
            let revision = state.revision;
            drop(state);

            core::future::ready(Ok(ActionReceipt {
                requested_action: action.action.kind(),
                resolved_target: resolved_target.handle.clone(),
                delivered_event_count: 1,
                observed_change: Some(change_note.to_owned()),
                view_revision: revision,
                foreground_preserved: action.preserve_foreground,
            }))
        }

        fn observe(
            &self,
            request: ObservationRequest,
        ) -> impl Future<Output = Result<Snapshot, DriverError>> + Send {
            if request.window_name != self.window_name {
                return core::future::ready(Err(DriverError::TargetNotFound));
            }

            let state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let view_state = state.view_state;
            let revision = state.revision;
            drop(state);

            core::future::ready(Ok(Self::build_snapshot(
                view_state,
                request.window_name,
                revision,
            )))
        }

        fn on_disconnect(&self) -> impl Future<Output = ()> + Send {
            self.disconnected.store(true, Ordering::Release);
            core::future::ready(())
        }
    }

    fn parse_launch_config(args: &[String]) -> Result<LaunchConfig, String> {
        let mut socket_path: Option<PathBuf> = None;
        let mut window_name = DEFAULT_WINDOW_NAME.to_owned();
        let mut session_id = DEFAULT_SESSION_ID.to_owned();

        let mut iter = args.iter().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--" => break,
                "--socket" => {
                    let value = iter
                        .next()
                        .ok_or_else(|| "missing path after --socket".to_owned())?;
                    socket_path = Some(PathBuf::from(value));
                }
                "--window" => {
                    let value = iter
                        .next()
                        .ok_or_else(|| "missing name after --window".to_owned())?;
                    window_name.clone_from(value);
                }
                "--session-id" => {
                    let value = iter
                        .next()
                        .ok_or_else(|| "missing identifier after --session-id".to_owned())?;
                    session_id.clone_from(value);
                }
                _ => {}
            }
        }

        let socket_path =
            socket_path.ok_or_else(|| "missing required --socket <path> argument".to_owned())?;
        Ok(LaunchConfig {
            socket_path,
            window_name,
            session_id,
        })
    }

    pub fn run(args: &[String]) -> ExitCode {
        let config = match parse_launch_config(args) {
            Ok(config) => config,
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::from(2);
            }
        };

        if config.socket_path.exists() {
            let _ = fs::remove_file(&config.socket_path);
        }

        let listener = match UnixListener::bind(&config.socket_path) {
            Ok(listener) => listener,
            Err(error) => {
                eprintln!("failed to bind socket: {error}");
                return ExitCode::FAILURE;
            }
        };
        let _cleanup = SocketCleanupGuard {
            path: config.socket_path.clone(),
        };

        if let Err(error) =
            fs::set_permissions(&config.socket_path, fs::Permissions::from_mode(0o600))
        {
            eprintln!("failed to set socket permissions: {error}");
            return ExitCode::FAILURE;
        }

        println!("ready:{}", config.socket_path.display());
        if let Err(error) = io::stdout().flush() {
            eprintln!("failed to flush stdout: {error}");
            return ExitCode::FAILURE;
        }

        let (stream, _address) = match listener.accept() {
            Ok(accepted) => accepted,
            Err(error) => {
                eprintln!("failed to accept inspection client: {error}");
                return ExitCode::FAILURE;
            }
        };

        let handler = Arc::new(SharedInspectionHandler::new(
            SessionId::new(config.session_id.clone()),
            DriverLimits::default(),
            DesktopValidationBackend::new(config.session_id, config.window_name),
        ));

        match futures_lite::future::block_on(serve_unix_session(handler, stream)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("inspection session failed: {error}");
                ExitCode::FAILURE
            }
        }
    }
}
