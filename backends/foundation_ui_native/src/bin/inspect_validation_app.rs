//! Standalone desktop validation binary for the shared inspection driver.
//!
//! This executable proves all four build-time and launch-time activation states.
//! Without the `inspection-driver` feature, the binary compiles zero driver code
//! and exits with code 2 when `--inspection-driver` is passed.
//!
//! Pass `--window` (or `--headful`) when built with `--features desktop` to open
//! a visible Graphics Processing Unit Interface (GPUI) desktop window.
//! Pass `--stream-file <path>` to append each snapshot and state transition as a
//! flushed Newline-Delimited JavaScript Object Notation (NDJSON) line.

use std::process::ExitCode;

use foundation_ui_native::{resolve_inspection_launch, ActivationError, InspectionLaunchState};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let window_mode = has_window_flag(&args);

    match resolve_inspection_launch(&args) {
        Err(ActivationError::FeatureUnavailable) => {
            eprintln!("feature-unavailable");
            ExitCode::from(2)
        }
        Ok(InspectionLaunchState::Disabled) => {
            if window_mode {
                run_window_only(&args)
            } else {
                println!("normal-startup");
                ExitCode::SUCCESS
            }
        }
        Ok(InspectionLaunchState::Active) => {
            if window_mode {
                run_window_with_driver(&args)
            } else {
                run_headless_driver(&args)
            }
        }
    }
}

fn has_window_flag(args: &[String]) -> bool {
    for arg in args.iter().skip(1) {
        if arg == "--" {
            break;
        }
        if arg == "--window" || arg == "--headful" {
            return true;
        }
    }
    false
}

#[cfg(not(feature = "inspection-driver"))]
fn run_headless_driver(_args: &[String]) -> ExitCode {
    eprintln!("feature-unavailable");
    ExitCode::from(2)
}

#[cfg(all(feature = "inspection-driver", not(unix)))]
fn run_headless_driver(_args: &[String]) -> ExitCode {
    eprintln!("unix-socket-unavailable");
    ExitCode::from(2)
}

#[cfg(all(feature = "inspection-driver", unix))]
fn run_headless_driver(args: &[String]) -> ExitCode {
    active::run_headless(args)
}

#[cfg(not(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "windows", target_os = "linux")
)))]
fn run_window_only(_args: &[String]) -> ExitCode {
    eprintln!("desktop-window-unavailable: rebuild with --features desktop");
    ExitCode::from(2)
}

#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "windows", target_os = "linux")
))]
fn run_window_only(args: &[String]) -> ExitCode {
    let window_name = state::parse_window_name(args);
    let stream_path = match state::parse_stream_file(args) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    let stream_sink = match state::StreamSink::open_optional(stream_path) {
        Ok(sink) => sink,
        Err(error) => {
            eprintln!("failed to open stream file: {error}");
            return ExitCode::FAILURE;
        }
    };
    let shared_state =
        std::sync::Arc::new(std::sync::Mutex::new(state::AppState::new(stream_sink)));
    state::record_stream_event(&shared_state, &window_name, "initial");
    let (_notify_tx, notify_rx) = async_channel::bounded(1);
    gui::run_window(window_name, shared_state, notify_rx, None);
    ExitCode::SUCCESS
}

#[cfg(not(feature = "inspection-driver"))]
fn run_window_with_driver(_args: &[String]) -> ExitCode {
    eprintln!("feature-unavailable");
    ExitCode::from(2)
}

#[cfg(all(
    feature = "inspection-driver",
    not(all(
        feature = "desktop",
        unix,
        any(target_os = "macos", target_os = "linux")
    ))
))]
fn run_window_with_driver(_args: &[String]) -> ExitCode {
    #[cfg(not(unix))]
    {
        eprintln!("unix-socket-unavailable");
    }
    #[cfg(unix)]
    {
        eprintln!("desktop-window-unavailable: rebuild with --features desktop,inspection-driver");
    }
    ExitCode::from(2)
}

#[cfg(all(
    feature = "inspection-driver",
    feature = "desktop",
    unix,
    any(target_os = "macos", target_os = "linux")
))]
fn run_window_with_driver(args: &[String]) -> ExitCode {
    let stream_path = match state::parse_stream_file(args) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    let stream_sink = match state::StreamSink::open_optional(stream_path) {
        Ok(sink) => sink,
        Err(error) => {
            eprintln!("failed to open stream file: {error}");
            return ExitCode::FAILURE;
        }
    };
    let shared_state =
        std::sync::Arc::new(std::sync::Mutex::new(state::AppState::new(stream_sink)));
    let (notify_tx, notify_rx) = async_channel::bounded(1);

    let (socket_path, window_name, _cleanup_guard) = match active::start_background_driver(
        args,
        std::sync::Arc::clone(&shared_state),
        notify_tx,
    ) {
        Ok(started) => started,
        Err(code) => return code,
    };

    state::record_stream_event(&shared_state, &window_name, "initial");
    gui::run_window(window_name, shared_state, notify_rx, Some(socket_path));
    ExitCode::SUCCESS
}

#[cfg(any(
    feature = "inspection-driver",
    all(
        feature = "desktop",
        any(target_os = "macos", target_os = "windows", target_os = "linux")
    )
))]
mod state {
    //! Shared validation application state and NDJSON stream writer.

    use std::fs::{self, File, OpenOptions};
    use std::io::{self, BufWriter, Write};
    #[cfg(all(
        feature = "desktop",
        any(target_os = "macos", target_os = "windows", target_os = "linux")
    ))]
    use std::path::Path;
    use std::path::PathBuf;
    #[cfg(all(
        feature = "desktop",
        any(target_os = "macos", target_os = "windows", target_os = "linux")
    ))]
    use std::sync::{Arc, Mutex};

    pub const DEFAULT_WINDOW_NAME: &str = "validation";
    #[cfg(all(feature = "inspection-driver", unix))]
    pub const DEFAULT_SESSION_ID: &str = "desktop-validation-session";
    #[cfg(all(feature = "inspection-driver", feature = "desktop", unix))]
    pub const DEFAULT_WINDOW_SOCKET: &str = "/tmp/ewe-inspect-validation.sock";

    pub const FIX_ISSUES_CONTROL: &str = "fix-issues";
    pub const SWITCH_MISSING_CONTROL: &str = "switch-missing-evidence";
    pub const RESET_FAILING_CONTROL: &str = "reset-failing";
    pub const PASSWORD_CONTROL: &str = "secret-password";
    #[cfg(all(feature = "inspection-driver", unix))]
    pub const INITIAL_SECRET: &str = "hunter2-secret";
    #[cfg(all(
        feature = "desktop",
        any(target_os = "macos", target_os = "windows", target_os = "linux")
    ))]
    pub const REDACTED_PASSWORD_MASK: &str = "••••••••••••••";

    pub const FAILING_PROSE: &str =
        "Status — alpha — beta — gamma — delta — epsilon — zeta — eta — theta — iota — kappa.";
    pub const CLEAN_PROSE: &str = "Status report is clear and uses standard punctuation.";

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ValidationViewState {
        Failing,
        EditedClear,
        MissingEvidence,
    }

    impl ValidationViewState {
        pub const fn label(self) -> &'static str {
            match self {
                Self::Failing => "Failing",
                Self::EditedClear => "EditedClear",
                Self::MissingEvidence => "MissingEvidence",
            }
        }
    }

    pub struct StreamSink {
        #[cfg(all(
            feature = "desktop",
            any(target_os = "macos", target_os = "windows", target_os = "linux")
        ))]
        path: PathBuf,
        writer: BufWriter<File>,
        lines_written: u64,
    }

    impl StreamSink {
        pub fn open_optional(path: Option<PathBuf>) -> io::Result<Option<Self>> {
            let Some(path) = path else {
                return Ok(None);
            };
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent)?;
                }
            }
            let file = OpenOptions::new().create(true).append(true).open(&path)?;
            Ok(Some(Self {
                #[cfg(all(
                    feature = "desktop",
                    any(target_os = "macos", target_os = "windows", target_os = "linux")
                ))]
                path,
                writer: BufWriter::new(file),
                lines_written: 0,
            }))
        }

        #[cfg(all(
            feature = "desktop",
            any(target_os = "macos", target_os = "windows", target_os = "linux")
        ))]
        pub fn path(&self) -> &Path {
            &self.path
        }

        #[cfg(all(
            feature = "desktop",
            any(target_os = "macos", target_os = "windows", target_os = "linux")
        ))]
        pub const fn lines_written(&self) -> u64 {
            self.lines_written
        }

        pub fn write_line(&mut self, line: &str) -> io::Result<()> {
            writeln!(self.writer, "{line}")?;
            self.writer.flush()?;
            self.lines_written = self.lines_written.saturating_add(1);
            Ok(())
        }
    }

    pub struct AppState {
        pub view_state: ValidationViewState,
        pub revision: u64,
        #[cfg(all(feature = "inspection-driver", unix))]
        pub password_value: String,
        pub stream_sink: Option<StreamSink>,
    }

    impl AppState {
        pub fn new(stream_sink: Option<StreamSink>) -> Self {
            Self {
                view_state: ValidationViewState::Failing,
                revision: 1,
                #[cfg(all(feature = "inspection-driver", unix))]
                password_value: INITIAL_SECRET.to_owned(),
                stream_sink,
            }
        }

        pub fn set_view_state(&mut self, next: ValidationViewState) -> u64 {
            self.view_state = next;
            self.revision = self.revision.saturating_add(1);
            self.revision
        }

        #[cfg(all(feature = "inspection-driver", unix))]
        pub fn set_password(&mut self, value: &str) -> u64 {
            self.password_value.clear();
            self.password_value.push_str(value);
            self.revision = self.revision.saturating_add(1);
            self.revision
        }

        pub fn write_stream_event(&mut self, window_name: &str, event: &str) {
            let line = format_ndjson_event(self.view_state, self.revision, window_name, event);
            if let Some(sink) = &mut self.stream_sink {
                if let Err(error) = sink.write_line(&line) {
                    eprintln!("failed to write NDJSON stream event: {error}");
                }
            }
        }
    }

    #[cfg(all(
        feature = "desktop",
        any(target_os = "macos", target_os = "windows", target_os = "linux")
    ))]
    pub fn record_stream_event(state: &Arc<Mutex<AppState>>, window_name: &str, event: &str) {
        let mut guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.write_stream_event(window_name, event);
    }

    #[cfg(feature = "inspection-driver")]
    fn format_ndjson_event(
        view_state: ValidationViewState,
        revision: u64,
        window_name: &str,
        event: &str,
    ) -> String {
        use foundation_ui::inspection::ViewRevision;

        let snapshot = crate::inspection_model::build_snapshot(
            view_state,
            window_name.to_owned(),
            ViewRevision::new(revision),
        );
        let results = crate::inspection_model::evaluate_pilot_check_results(&snapshot);
        let payload = serde_json::json!({
            "event": event,
            "revision": revision,
            "state": view_state.label(),
            "window": window_name,
            "snapshot": snapshot,
            "findings": results,
        });
        serde_json::to_string(&payload).unwrap_or_else(|_| {
            format!(
                "{{\"event\":\"{event}\",\"revision\":{revision},\"state\":\"{}\"}}",
                view_state.label()
            )
        })
    }

    #[cfg(not(feature = "inspection-driver"))]
    fn format_ndjson_event(
        view_state: ValidationViewState,
        revision: u64,
        window_name: &str,
        event: &str,
    ) -> String {
        format!(
            "{{\"event\":\"{event}\",\"revision\":{revision},\"state\":\"{}\",\"window\":\"{window_name}\"}}",
            view_state.label()
        )
    }

    pub fn parse_stream_file(args: &[String]) -> Result<Option<PathBuf>, String> {
        let mut iter = args.iter().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--" => break,
                "--stream-file" => {
                    let value = iter
                        .next()
                        .ok_or_else(|| "missing path after --stream-file".to_owned())?;
                    return Ok(Some(PathBuf::from(value)));
                }
                _ => {}
            }
        }
        Ok(None)
    }

    #[cfg(all(
        feature = "desktop",
        any(target_os = "macos", target_os = "windows", target_os = "linux")
    ))]
    pub fn parse_window_name(args: &[String]) -> String {
        let mut iter = args.iter().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--" => break,
                "--window-name" => {
                    if let Some(value) = iter.next() {
                        return value.clone();
                    }
                }
                _ => {}
            }
        }
        DEFAULT_WINDOW_NAME.to_owned()
    }
}

#[cfg(feature = "inspection-driver")]
mod inspection_model {
    //! Snapshot construction and live `foundation_inspect` pilot rule evaluation.

    use foundation_inspect::shared::{
        evaluate, BodyCopy, CheckResult, Heading, RuleSettings, Snapshot, SNAPSHOT_VERSION,
    };
    use foundation_inspect::window::Unavailable;
    use foundation_ui::inspection::ViewRevision;

    use crate::state::{ValidationViewState, CLEAN_PROSE, FAILING_PROSE};

    pub const RULE_SKIPPED_HEADING: &str = "skipped-heading";
    pub const RULE_EM_DASH_OVERUSE: &str = "em-dash-overuse";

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

    pub fn build_snapshot(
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
                    heading("heading-1", 1, "Validation App"),
                    heading("heading-3", 3, "Skipped Section"),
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
                    heading("heading-1", 1, "Validation App"),
                    heading("heading-2", 2, "Ordered Section"),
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

    pub fn evaluate_pilot_check_results(snapshot: &Snapshot) -> Vec<CheckResult> {
        let settings = RuleSettings::default();
        vec![
            evaluate(RULE_SKIPPED_HEADING, snapshot, &settings),
            evaluate(RULE_EM_DASH_OVERUSE, snapshot, &settings),
        ]
    }

    #[cfg(all(
        feature = "desktop",
        any(target_os = "macos", target_os = "windows", target_os = "linux")
    ))]
    pub struct LiveRuleFinding {
        pub rule_id: &'static str,
        pub display_name: &'static str,
        pub status: foundation_inspect::shared::Status,
        pub summary: String,
    }

    #[cfg(all(
        feature = "desktop",
        any(target_os = "macos", target_os = "windows", target_os = "linux")
    ))]
    pub fn evaluate_pilot_rules(
        view_state: ValidationViewState,
        window_name: &str,
        revision: u64,
    ) -> (Snapshot, Vec<LiveRuleFinding>) {
        use foundation_inspect::shared::Status;

        let snapshot = build_snapshot(
            view_state,
            window_name.to_owned(),
            ViewRevision::new(revision),
        );
        let results = evaluate_pilot_check_results(&snapshot);
        let labels = [
            (RULE_SKIPPED_HEADING, "Heading Hierarchy (skipped-heading)"),
            (RULE_EM_DASH_OVERUSE, "Em-Dash Overuse (em-dash-overuse)"),
        ];

        let findings = labels
            .into_iter()
            .zip(results)
            .map(|((rule_id, display_name), result)| {
                let summary = if let Some(first) = result.findings.first() {
                    first.message.clone()
                } else if let Some(note) = result.notes.first() {
                    note.clone()
                } else {
                    match result.status {
                        Status::Pass => "No issues found in the current snapshot.".to_owned(),
                        Status::Fail => "Rule failed with no finding message.".to_owned(),
                        Status::Advisory => "Rule raised an advisory notice.".to_owned(),
                        Status::Unknown => "Required surface evidence is unavailable.".to_owned(),
                        Status::NotApplicable => "Rule does not apply to this surface.".to_owned(),
                    }
                };
                LiveRuleFinding {
                    rule_id,
                    display_name,
                    status: result.status,
                    summary,
                }
            })
            .collect();

        (snapshot, findings)
    }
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

    use foundation_inspect::shared::Snapshot;
    use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
    use foundation_ui::inspection::{
        serve_unix_session, ActionInput, ActionReceipt, Capabilities, ControlAction, ControlHandle,
        ControlNode, ControlRole, ControlState, ControlTree, DriverError, DriverLimits,
        EvidenceFamily, InspectionBackend, ObservationRequest, Scope, SessionId,
        SharedInspectionHandler, TargetedAction, ViewRevision, PROTOCOL_VERSION,
    };

    use crate::inspection_model::build_snapshot;
    use crate::state::{
        parse_stream_file, AppState, StreamSink, ValidationViewState, DEFAULT_SESSION_ID,
        DEFAULT_WINDOW_NAME, FIX_ISSUES_CONTROL, PASSWORD_CONTROL, RESET_FAILING_CONTROL,
        SWITCH_MISSING_CONTROL,
    };

    struct LaunchConfig {
        socket_path: PathBuf,
        window_name: String,
        session_id: String,
        stream_file: Option<PathBuf>,
    }

    pub struct SocketCleanupGuard {
        path: PathBuf,
    }

    impl Drop for SocketCleanupGuard {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
        }
    }

    struct DesktopValidationBackend {
        session_id: SessionId,
        window_name: String,
        state: Arc<Mutex<AppState>>,
        notify_tx: Option<async_channel::Sender<()>>,
        disconnected: AtomicBool,
    }

    impl DesktopValidationBackend {
        fn new(
            session_id: String,
            window_name: String,
            state: Arc<Mutex<AppState>>,
            notify_tx: Option<async_channel::Sender<()>>,
        ) -> Self {
            Self {
                session_id: SessionId::new(session_id),
                window_name,
                state,
                notify_tx,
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
                    "ctrl-reset-failing",
                    RESET_FAILING_CONTROL,
                    "Reset failing state",
                    ControlRole::Button,
                    vec![ControlAction::Click, ControlAction::Activate],
                    Bounds {
                        x: 376.0,
                        y: 120.0,
                        width: 160.0,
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
            let revision = ViewRevision::new(state.revision);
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
            let (change_note, revision_num) = match (target_name, &action.action) {
                (FIX_ISSUES_CONTROL, _) => (
                    "transitioned validation view to edited-clear",
                    state.set_view_state(ValidationViewState::EditedClear),
                ),
                (SWITCH_MISSING_CONTROL, _) => (
                    "transitioned validation view to missing-evidence",
                    state.set_view_state(ValidationViewState::MissingEvidence),
                ),
                (RESET_FAILING_CONTROL, _) => (
                    "transitioned validation view to failing",
                    state.set_view_state(ValidationViewState::Failing),
                ),
                (PASSWORD_CONTROL, ActionInput::TypeText { text }) => {
                    ("updated redacted password input", state.set_password(text))
                }
                _ => {
                    state.revision = state.revision.saturating_add(1);
                    (
                        "executed control action without state transition",
                        state.revision,
                    )
                }
            };
            state.write_stream_event(&self.window_name, "state_transition");
            drop(state);

            if let Some(notify_tx) = &self.notify_tx {
                let _ = notify_tx.try_send(());
            }

            core::future::ready(Ok(ActionReceipt {
                requested_action: action.action.kind(),
                resolved_target: resolved_target.handle.clone(),
                delivered_event_count: 1,
                observed_change: Some(change_note.to_owned()),
                view_revision: ViewRevision::new(revision_num),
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

            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let view_state = state.view_state;
            let revision = ViewRevision::new(state.revision);
            state.write_stream_event(&request.window_name, "observe");
            drop(state);

            if let Some(notify_tx) = &self.notify_tx {
                let _ = notify_tx.try_send(());
            }

            core::future::ready(Ok(build_snapshot(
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

    fn parse_launch_config(
        args: &[String],
        default_socket: Option<&str>,
    ) -> Result<LaunchConfig, String> {
        let mut socket_path: Option<PathBuf> = default_socket.map(PathBuf::from);
        let mut window_name = DEFAULT_WINDOW_NAME.to_owned();
        let mut session_id = DEFAULT_SESSION_ID.to_owned();
        let stream_file = parse_stream_file(args)?;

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
                "--window-name" => {
                    let value = iter
                        .next()
                        .ok_or_else(|| "missing name after --window-name".to_owned())?;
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
            stream_file,
        })
    }

    fn bind_private_socket(path: &PathBuf) -> Result<(UnixListener, SocketCleanupGuard), ExitCode> {
        if path.exists() {
            let _ = fs::remove_file(path);
        }

        let listener = match UnixListener::bind(path) {
            Ok(listener) => listener,
            Err(error) => {
                eprintln!("failed to bind socket: {error}");
                return Err(ExitCode::FAILURE);
            }
        };
        let cleanup = SocketCleanupGuard { path: path.clone() };

        if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o600)) {
            eprintln!("failed to set socket permissions: {error}");
            return Err(ExitCode::FAILURE);
        }

        println!("ready:{}", path.display());
        if let Err(error) = io::stdout().flush() {
            eprintln!("failed to flush stdout: {error}");
            return Err(ExitCode::FAILURE);
        }

        Ok((listener, cleanup))
    }

    pub fn run_headless(args: &[String]) -> ExitCode {
        let config = match parse_launch_config(args, None) {
            Ok(config) => config,
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::from(2);
            }
        };

        let stream_sink = match StreamSink::open_optional(config.stream_file) {
            Ok(sink) => sink,
            Err(error) => {
                eprintln!("failed to open stream file: {error}");
                return ExitCode::FAILURE;
            }
        };

        let (listener, _cleanup) = match bind_private_socket(&config.socket_path) {
            Ok(bound) => bound,
            Err(code) => return code,
        };

        let (stream, _address) = match listener.accept() {
            Ok(accepted) => accepted,
            Err(error) => {
                eprintln!("failed to accept inspection client: {error}");
                return ExitCode::FAILURE;
            }
        };

        let shared_state = Arc::new(Mutex::new(AppState::new(stream_sink)));
        let handler = Arc::new(SharedInspectionHandler::new(
            SessionId::new(config.session_id.clone()),
            DriverLimits::default(),
            DesktopValidationBackend::new(
                config.session_id,
                config.window_name,
                shared_state,
                None,
            ),
        ));

        match futures_lite::future::block_on(serve_unix_session(handler, stream)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("inspection session failed: {error}");
                ExitCode::FAILURE
            }
        }
    }

    #[cfg(all(feature = "desktop", any(target_os = "macos", target_os = "linux")))]
    pub fn start_background_driver(
        args: &[String],
        state: Arc<Mutex<AppState>>,
        notify_tx: async_channel::Sender<()>,
    ) -> Result<(PathBuf, String, SocketCleanupGuard), ExitCode> {
        let config = match parse_launch_config(args, Some(crate::state::DEFAULT_WINDOW_SOCKET)) {
            Ok(config) => config,
            Err(error) => {
                eprintln!("{error}");
                return Err(ExitCode::from(2));
            }
        };

        let (listener, cleanup) = bind_private_socket(&config.socket_path)?;
        let socket_path = config.socket_path.clone();
        let window_name = config.window_name.clone();
        let session_id = config.session_id;
        let thread_window_name = window_name.clone();

        std::thread::spawn(move || {
            for accepted in listener.incoming() {
                let Ok(stream) = accepted else {
                    break;
                };
                let handler = Arc::new(SharedInspectionHandler::new(
                    SessionId::new(session_id.clone()),
                    DriverLimits::default(),
                    DesktopValidationBackend::new(
                        session_id.clone(),
                        thread_window_name.clone(),
                        Arc::clone(&state),
                        Some(notify_tx.clone()),
                    ),
                ));
                if let Err(error) =
                    futures_lite::future::block_on(serve_unix_session(handler, stream))
                {
                    eprintln!("inspection session ended with error: {error}");
                }
            }
        });

        Ok((socket_path, window_name, cleanup))
    }
}

#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "windows", target_os = "linux")
))]
mod gui {
    //! Visible Graphics Processing Unit Interface (GPUI) window for `inspect_validation_app`.

    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    use gpui::{
        div, point, px, rgb, size, AppContext, Bounds, Context, FontWeight, InteractiveElement,
        IntoElement, ParentElement, QuitMode, Render, StatefulInteractiveElement, Styled,
        TitlebarOptions, Window, WindowBounds, WindowOptions,
    };

    use crate::state::{
        AppState, ValidationViewState, CLEAN_PROSE, FAILING_PROSE, FIX_ISSUES_CONTROL,
        PASSWORD_CONTROL, REDACTED_PASSWORD_MASK, RESET_FAILING_CONTROL, SWITCH_MISSING_CONTROL,
    };

    const WINDOW_TITLE: &str = "Foundation Inspect — Validation App";

    const COLOR_CANVAS: u32 = 0x00F1_F5F9;
    const COLOR_SURFACE: u32 = 0x00FF_FFFF;
    const COLOR_SUBTLE: u32 = 0x00F8_FAFC;
    const COLOR_BORDER: u32 = 0x00CB_D5E1;
    const COLOR_INK: u32 = 0x000F_172A;
    const COLOR_MUTED: u32 = 0x0047_5569;

    const COLOR_PASS_BG: u32 = 0x00DC_FCE7;
    const COLOR_PASS_FG: u32 = 0x0016_6534;
    const COLOR_FAIL_BG: u32 = 0x00FE_E2E2;
    const COLOR_FAIL_FG: u32 = 0x0099_1B1B;
    #[cfg(feature = "inspection-driver")]
    const COLOR_ADVISORY_BG: u32 = 0x00FE_F3C7;
    #[cfg(feature = "inspection-driver")]
    const COLOR_ADVISORY_FG: u32 = 0x0092_400E;
    const COLOR_UNKNOWN_BG: u32 = 0x00E2_E8F0;
    const COLOR_UNKNOWN_FG: u32 = 0x0033_4155;

    const COLOR_PRIMARY_BTN: u32 = 0x001D_4ED8;
    const COLOR_PRIMARY_BTN_HOVER: u32 = 0x001E_40AF;
    const COLOR_SECONDARY_BTN: u32 = 0x0033_4155;
    const COLOR_SECONDARY_BTN_HOVER: u32 = 0x001E_293B;
    const COLOR_DANGER_BTN: u32 = 0x00B9_1C1C;
    const COLOR_DANGER_BTN_HOVER: u32 = 0x0099_1B1B;
    const COLOR_SWATCH_SKY: u32 = 0x0002_84C7;
    const COLOR_SWATCH_TEAL: u32 = 0x000D_9488;
    const COLOR_SWATCH_AMBER: u32 = 0x00D9_7706;

    struct ViewSnapshot {
        view_state: ValidationViewState,
        revision: u64,
        stream_path: Option<PathBuf>,
        stream_lines: u64,
    }

    struct ValidationWindowView {
        window_name: String,
        state: Arc<Mutex<AppState>>,
        driver_socket: Option<PathBuf>,
    }

    impl ValidationWindowView {
        fn new(
            window_name: String,
            state: Arc<Mutex<AppState>>,
            driver_socket: Option<PathBuf>,
            notify_rx: async_channel::Receiver<()>,
            cx: &mut Context<Self>,
        ) -> Self {
            cx.spawn(async move |this, cx| {
                while notify_rx.recv().await.is_ok() {
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
            .detach();

            Self {
                window_name,
                state,
                driver_socket,
            }
        }

        fn snapshot_state(&self) -> ViewSnapshot {
            let state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let (stream_path, stream_lines) = match &state.stream_sink {
                Some(sink) => (Some(sink.path().to_path_buf()), sink.lines_written()),
                None => (None, 0),
            };
            ViewSnapshot {
                view_state: state.view_state,
                revision: state.revision,
                stream_path,
                stream_lines,
            }
        }

        fn transition_to(&mut self, next: ValidationViewState, cx: &mut Context<Self>) {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            state.set_view_state(next);
            state.write_stream_event(&self.window_name, "state_transition");
            drop(state);
            cx.notify();
        }

        fn render_header(&self, snap: &ViewSnapshot) -> impl IntoElement {
            let (state_fill, state_ink) = state_badge_colors(snap.view_state);
            let (driver_label, driver_fill, driver_ink) = match &self.driver_socket {
                Some(path) => (
                    format!("Active: {}", path.display()),
                    COLOR_PASS_BG,
                    COLOR_PASS_FG,
                ),
                None => ("Disabled".to_owned(), COLOR_UNKNOWN_BG, COLOR_UNKNOWN_FG),
            };
            let stream_badge = render_stream_badge(snap);

            card_container("validation-header")
                .gap_2()
                .child(
                    div()
                        .id("header-title-row")
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .id("page-title")
                                .text_xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(COLOR_INK))
                                .child(WINDOW_TITLE),
                        )
                        .child(
                            div()
                                .id("header-badges")
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(status_pill(
                                    "state-badge",
                                    snap.view_state.label(),
                                    state_fill,
                                    state_ink,
                                ))
                                .child(status_pill(
                                    "revision-badge",
                                    &format!("Rev {}", snap.revision),
                                    COLOR_UNKNOWN_BG,
                                    COLOR_INK,
                                )),
                        ),
                )
                .child(
                    div()
                        .id("driver-status-row")
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .id("driver-and-stream-pills")
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(status_pill(
                                    "driver-status-badge",
                                    &driver_label,
                                    driver_fill,
                                    driver_ink,
                                ))
                                .child(stream_badge),
                        )
                        .child(
                            div()
                                .id("window-target-name")
                                .text_xs()
                                .text_color(rgb(COLOR_MUTED))
                                .child(format!("Window target: {}", self.window_name)),
                        ),
                )
        }

        #[cfg_attr(
            not(feature = "inspection-driver"),
            expect(
                clippy::unused_self,
                reason = "The inspection driver reads the window name"
            )
        )]
        fn render_findings_and_snapshot_panel(&self, snap: &ViewSnapshot) -> impl IntoElement {
            let mut panel = card_container("findings-panel").child(section_heading(
                "findings-heading",
                "Live Rule Findings & Snapshot",
            ));

            #[cfg(feature = "inspection-driver")]
            {
                let (snapshot, findings) = crate::inspection_model::evaluate_pilot_rules(
                    snap.view_state,
                    &self.window_name,
                    snap.revision,
                );
                for finding in findings {
                    panel = panel.child(render_finding_row(finding));
                }
                panel = panel.child(render_snapshot_summary(&snapshot));
            }

            #[cfg(not(feature = "inspection-driver"))]
            {
                let _ = snap;
                panel = panel.child(
                    div()
                        .id("findings-unavailable")
                        .p_3()
                        .bg(rgb(COLOR_SUBTLE))
                        .border_1()
                        .border_color(rgb(COLOR_BORDER))
                        .rounded_md()
                        .text_sm()
                        .text_color(rgb(COLOR_MUTED))
                        .child(
                            "Live foundation_inspect rule evaluation requires building with \
                             --features desktop,inspection-driver.",
                        ),
                );
            }

            panel
        }

        fn render_preview_card(view_state: ValidationViewState) -> impl IntoElement {
            card_container("preview-card")
                .child(section_heading(
                    "preview-heading",
                    "Rendered Interface Preview",
                ))
                .child(
                    div()
                        .id("preview-surface")
                        .p_3()
                        .bg(rgb(COLOR_SUBTLE))
                        .border_1()
                        .border_color(rgb(COLOR_BORDER))
                        .rounded_md()
                        .child(render_preview_content(view_state)),
                )
                .child(render_redacted_password_group())
        }

        fn render_visual_swatch_panel(view_state: ValidationViewState) -> impl IntoElement {
            card_container("visual-swatch-card")
                .child(section_heading(
                    "swatch-panel-heading",
                    "Visual Layout Cards & Color Swatches",
                ))
                .child(
                    div()
                        .id("swatch-card-row")
                        .flex()
                        .flex_wrap()
                        .gap_3()
                        .child(color_swatch_tile(
                            "swatch-primary",
                            "Primary",
                            "#1D4ED8",
                            COLOR_PRIMARY_BTN,
                        ))
                        .child(color_swatch_tile(
                            "swatch-pass",
                            "Pass",
                            "#166534",
                            COLOR_PASS_FG,
                        ))
                        .child(color_swatch_tile(
                            "swatch-fail",
                            "Fail",
                            "#991B1B",
                            COLOR_FAIL_FG,
                        ))
                        .child(color_swatch_tile(
                            "swatch-advisory",
                            "Advisory",
                            "#D97706",
                            COLOR_SWATCH_AMBER,
                        ))
                        .child(render_visual_graphic_tile(view_state)),
                )
        }

        fn render_actions(&self, cx: &mut Context<Self>) -> impl IntoElement {
            let _ = self;
            div()
                .id("action-controls-card")
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .bg(rgb(COLOR_SURFACE))
                .border_1()
                .border_color(rgb(COLOR_BORDER))
                .rounded_lg()
                .child(
                    div()
                        .id("actions-heading")
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(COLOR_INK))
                        .child("Interactive State Controls"),
                )
                .child(
                    div()
                        .id("actions-button-row")
                        .flex()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            action_button(
                                FIX_ISSUES_CONTROL,
                                "Fix Issues",
                                COLOR_PRIMARY_BTN,
                                COLOR_PRIMARY_BTN_HOVER,
                            )
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.transition_to(ValidationViewState::EditedClear, cx);
                            })),
                        )
                        .child(
                            action_button(
                                SWITCH_MISSING_CONTROL,
                                "Switch Missing Evidence",
                                COLOR_SECONDARY_BTN,
                                COLOR_SECONDARY_BTN_HOVER,
                            )
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.transition_to(ValidationViewState::MissingEvidence, cx);
                            })),
                        )
                        .child(
                            action_button(
                                RESET_FAILING_CONTROL,
                                "Reset Failing State",
                                COLOR_DANGER_BTN,
                                COLOR_DANGER_BTN_HOVER,
                            )
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.transition_to(ValidationViewState::Failing, cx);
                            })),
                        ),
                )
        }
    }

    impl Render for ValidationWindowView {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let snap = self.snapshot_state();

            div()
                .id("validation-window-root")
                .size_full()
                .overflow_y_scroll()
                .bg(rgb(COLOR_CANVAS))
                .text_color(rgb(COLOR_INK))
                .p_5()
                .child(
                    div()
                        .id("validation-window-stack")
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(self.render_header(&snap))
                        .child(self.render_findings_and_snapshot_panel(&snap))
                        .child(Self::render_preview_card(snap.view_state))
                        .child(Self::render_visual_swatch_panel(snap.view_state))
                        .child(self.render_actions(cx)),
                )
        }
    }

    fn card_container(id: &'static str) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(COLOR_SURFACE))
            .border_1()
            .border_color(rgb(COLOR_BORDER))
            .rounded_lg()
    }

    fn section_heading(id: &'static str, title: &'static str) -> impl IntoElement {
        div()
            .id(id)
            .text_base()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(COLOR_INK))
            .child(title)
    }

    const fn state_badge_colors(view_state: ValidationViewState) -> (u32, u32) {
        match view_state {
            ValidationViewState::Failing => (COLOR_FAIL_BG, COLOR_FAIL_FG),
            ValidationViewState::EditedClear => (COLOR_PASS_BG, COLOR_PASS_FG),
            ValidationViewState::MissingEvidence => (COLOR_UNKNOWN_BG, COLOR_UNKNOWN_FG),
        }
    }

    fn render_stream_badge(snap: &ViewSnapshot) -> impl IntoElement {
        match &snap.stream_path {
            Some(path) => status_pill(
                "stream-status-badge",
                &format!("NDJSON: {} ({} lines)", path.display(), snap.stream_lines),
                COLOR_PASS_BG,
                COLOR_PASS_FG,
            ),
            None => status_pill(
                "stream-status-badge",
                "NDJSON Stream: Off",
                COLOR_UNKNOWN_BG,
                COLOR_UNKNOWN_FG,
            ),
        }
    }

    #[cfg(feature = "inspection-driver")]
    fn render_finding_row(finding: crate::inspection_model::LiveRuleFinding) -> impl IntoElement {
        let (status_text, fill, ink) = status_style(finding.status);
        let row_id = format!("finding-row-{}", finding.rule_id);
        let badge_id = format!("finding-status-{}", finding.rule_id);
        let summary_id = format!("finding-summary-{}", finding.rule_id);
        div()
            .id(row_id)
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .bg(rgb(COLOR_SUBTLE))
            .border_1()
            .border_color(rgb(COLOR_BORDER))
            .rounded_md()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(COLOR_INK))
                            .child(finding.display_name),
                    )
                    .child(status_pill(badge_id, status_text, fill, ink)),
            )
            .child(
                div()
                    .id(summary_id)
                    .text_xs()
                    .text_color(rgb(COLOR_MUTED))
                    .child(finding.summary),
            )
    }

    #[cfg(feature = "inspection-driver")]
    fn render_snapshot_summary(
        snapshot: &foundation_inspect::shared::Snapshot,
    ) -> impl IntoElement {
        let doc_id = snapshot.document.as_deref().unwrap_or("none");
        let heading_count = snapshot.headings.as_ref().map_or(0, Vec::len);
        let prose_len = snapshot
            .body_copy
            .as_ref()
            .map_or(0, |copy| copy.text.len());
        div()
            .id("snapshot-summary-card")
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .p_3()
            .bg(rgb(COLOR_SUBTLE))
            .border_1()
            .border_color(rgb(COLOR_BORDER))
            .rounded_md()
            .child(
                div()
                    .id("snapshot-meta")
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(COLOR_INK))
                    .child(format!(
                        "Snapshot: {doc_id} | surface={} | headings={heading_count} | prose={prose_len}B",
                        snapshot.surface
                    )),
            )
    }

    fn render_preview_content(view_state: ValidationViewState) -> impl IntoElement {
        match view_state {
            ValidationViewState::Failing => div()
                .id("preview-content-failing")
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .id("preview-h1")
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(COLOR_INK))
                        .child("H1: Validation App"),
                )
                .child(
                    div()
                        .id("preview-h3")
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(COLOR_FAIL_FG))
                        .child("H3: Skipped Section (skips H2)"),
                )
                .child(
                    div()
                        .id("preview-prose")
                        .text_sm()
                        .text_color(rgb(COLOR_INK))
                        .child(FAILING_PROSE),
                ),
            ValidationViewState::EditedClear => div()
                .id("preview-content-clear")
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .id("preview-h1")
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(COLOR_INK))
                        .child("H1: Validation App"),
                )
                .child(
                    div()
                        .id("preview-h2")
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(COLOR_PASS_FG))
                        .child("H2: Ordered Section"),
                )
                .child(
                    div()
                        .id("preview-prose")
                        .text_sm()
                        .text_color(rgb(COLOR_INK))
                        .child(CLEAN_PROSE),
                ),
            ValidationViewState::MissingEvidence => div()
                .id("preview-content-missing")
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .id("preview-missing-headings")
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(COLOR_UNKNOWN_FG))
                        .child("Headings unavailable on this native surface."),
                )
                .child(
                    div()
                        .id("preview-missing-prose")
                        .text_sm()
                        .text_color(rgb(COLOR_MUTED))
                        .child("Prose structure evidence is not reported in MissingEvidence mode."),
                ),
        }
    }

    fn render_redacted_password_group() -> impl IntoElement {
        div()
            .id("password-field-group")
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .id("password-field-label")
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(COLOR_MUTED))
                    .child("Password (Redacted — never exposed to inspection snapshots)"),
            )
            .child(
                div()
                    .id(PASSWORD_CONTROL)
                    .px_3()
                    .py_2()
                    .bg(rgb(COLOR_SUBTLE))
                    .border_1()
                    .border_color(rgb(COLOR_BORDER))
                    .rounded_md()
                    .text_sm()
                    .text_color(rgb(COLOR_INK))
                    .child(REDACTED_PASSWORD_MASK),
            )
    }

    fn render_visual_graphic_tile(view_state: ValidationViewState) -> impl IntoElement {
        let accent = match view_state {
            ValidationViewState::Failing => COLOR_FAIL_FG,
            ValidationViewState::EditedClear => COLOR_PASS_FG,
            ValidationViewState::MissingEvidence => COLOR_UNKNOWN_FG,
        };
        div()
            .id("visual-graphic-preview")
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .min_w(px(220.0))
            .bg(rgb(COLOR_SUBTLE))
            .border_1()
            .border_color(rgb(COLOR_BORDER))
            .rounded_md()
            .child(
                div()
                    .id("graphic-banner")
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(36.0))
                    .px_2()
                    .rounded_md()
                    .bg(rgb(COLOR_INK))
                    .child(
                        div()
                            .id("graphic-bar-accent")
                            .w(px(14.0))
                            .h(px(20.0))
                            .rounded_sm()
                            .bg(rgb(accent)),
                    )
                    .child(
                        div()
                            .id("graphic-bar-sky")
                            .w(px(28.0))
                            .h(px(14.0))
                            .rounded_sm()
                            .bg(rgb(COLOR_SWATCH_SKY)),
                    )
                    .child(
                        div()
                            .id("graphic-bar-teal")
                            .w(px(40.0))
                            .h(px(10.0))
                            .rounded_sm()
                            .bg(rgb(COLOR_SWATCH_TEAL)),
                    ),
            )
            .child(
                div()
                    .id("graphic-caption")
                    .text_xs()
                    .text_color(rgb(COLOR_MUTED))
                    .child(format!("Visual Surface Tile ({})", view_state.label())),
            )
    }

    fn color_swatch_tile(
        id: &'static str,
        name: &'static str,
        hex_label: &'static str,
        color: u32,
    ) -> impl IntoElement {
        div()
            .id(id)
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .w(px(116.0))
            .bg(rgb(COLOR_SUBTLE))
            .border_1()
            .border_color(rgb(COLOR_BORDER))
            .rounded_md()
            .child(div().w_full().h(px(32.0)).rounded_sm().bg(rgb(color)))
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(COLOR_INK))
                    .child(name),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(COLOR_MUTED))
                    .child(hex_label),
            )
    }

    fn status_pill(
        id: impl Into<gpui::ElementId>,
        label: &str,
        bg: u32,
        fg: u32,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgb(bg))
            .text_color(rgb(fg))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .child(label.to_owned())
    }

    fn action_button(
        id: &'static str,
        label: &'static str,
        bg: u32,
        hover_bg: u32,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .px_4()
            .py_2()
            .rounded_md()
            .bg(rgb(bg))
            .hover(move |style| style.bg(rgb(hover_bg)))
            .text_color(rgb(COLOR_SURFACE))
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .child(label)
    }

    #[cfg(feature = "inspection-driver")]
    const fn status_style(status: foundation_inspect::shared::Status) -> (&'static str, u32, u32) {
        use foundation_inspect::shared::Status;
        match status {
            Status::Pass => ("Pass", COLOR_PASS_BG, COLOR_PASS_FG),
            Status::Fail => ("Fail", COLOR_FAIL_BG, COLOR_FAIL_FG),
            Status::Advisory => ("Advisory", COLOR_ADVISORY_BG, COLOR_ADVISORY_FG),
            Status::Unknown => ("Unknown", COLOR_UNKNOWN_BG, COLOR_UNKNOWN_FG),
            Status::NotApplicable => ("NotApplicable", COLOR_UNKNOWN_BG, COLOR_UNKNOWN_FG),
        }
    }

    pub fn run_window(
        window_name: String,
        state: Arc<Mutex<AppState>>,
        notify_rx: async_channel::Receiver<()>,
        driver_socket: Option<PathBuf>,
    ) {
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: point(px(120.0), px(60.0)),
                size: size(px(860.0), px(780.0)),
            })),
            titlebar: Some(TitlebarOptions {
                title: Some(WINDOW_TITLE.into()),
                ..Default::default()
            }),
            ..Default::default()
        };

        gpui_platform::application()
            .with_quit_mode(QuitMode::LastWindowClosed)
            .run(move |cx| {
                cx.spawn(async move |cx| {
                    let opened = cx
                        .update(|cx| {
                            cx.open_window(options, |_, cx| {
                                cx.new(|cx| {
                                    ValidationWindowView::new(
                                        window_name,
                                        state,
                                        driver_socket,
                                        notify_rx,
                                        cx,
                                    )
                                })
                            })
                        })
                        .await;
                    if let Err(error) = opened {
                        eprintln!("failed to open validation window: {error}");
                        cx.update(|cx| cx.quit());
                        return;
                    }
                    cx.update(|cx| cx.activate(true));
                })
                .detach();
            });
    }
}
