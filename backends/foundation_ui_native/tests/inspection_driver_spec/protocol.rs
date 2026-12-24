//! Protocol boundary for the Story 02 shared inspection driver specification.
//!
//! This module defines domain capabilities and typed observations only.
//! Implementations translate operations without making business assertions.

use core::future::Future;

use foundation_inspect::shared::Snapshot;
use foundation_ui::inspection::{
    ActionInput, ActionReceipt, Capabilities, ControlHandle, ControlTree, DriverError,
};
use foundation_ui_native::inspection_activation::{ActivationError, InspectionLaunchState};

/// Initial view preset loaded by the validation application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ViewPreset {
    /// Intentional skipped heading and em-dash overuse state.
    Failing,
    /// Missing semantic heading and body-copy evidence state.
    MissingEvidence,
}

/// Raw outcome observed when resolving the four-state activation matrix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ActivationOutcome {
    /// Result returned by build and launch activation resolution.
    pub(crate) launch_result: Result<InspectionLaunchState, ActivationError>,
    /// Number of driver channels opened during startup.
    pub(crate) open_channel_count: usize,
    /// Number of network listeners opened during startup.
    pub(crate) listener_count: usize,
}

/// Raw observation returned by one control discovery pass.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DiscoveryObservation {
    /// Control tree reported by the session.
    pub(crate) tree: ControlTree,
    /// Total number of keyboard focus changes recorded by the host.
    pub(crate) focus_change_count: usize,
    /// Currently focused control identifier, if any.
    pub(crate) focused_control: Option<String>,
    /// Active foreground window name observed on the host.
    pub(crate) foreground_window: String,
    /// Physical system pointer coordinates observed on the host.
    pub(crate) system_pointer_position: (i32, i32),
}

/// Raw outcome returned after sending one targeted control action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ActionOutcome {
    /// Typed receipt or driver error returned by the session.
    pub(crate) result: Result<ActionReceipt, DriverError>,
    /// Total number of keyboard focus changes recorded by the host.
    pub(crate) focus_change_count: usize,
    /// Active foreground window name observed after the action.
    pub(crate) foreground_window: String,
    /// Physical system pointer coordinates observed after the action.
    pub(crate) system_pointer_position: (i32, i32),
}

/// Raw outcome returned after closing an active session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SessionCloseOutcome {
    /// Result of closing the session transport.
    pub(crate) close_result: Result<(), DriverError>,
    /// Result of a follow-up capability request after close.
    pub(crate) post_close_capabilities: Result<Capabilities, DriverError>,
    /// Number of times the backend executed disconnect cleanup.
    pub(crate) disconnect_count: usize,
}

/// Domain protocol implemented by each inspection driver transport.
pub(crate) trait InspectionDriverProtocol {
    /// Evaluate build support and command-line arguments without starting a channel.
    fn resolve_launch(
        &mut self,
        build_enabled: bool,
        args: &[String],
    ) -> impl Future<Output = ActivationOutcome> + Send;

    /// Open a primary driver session for one named window and view preset.
    fn open_session(
        &mut self,
        session_id: &str,
        window_name: &str,
        preset: ViewPreset,
        allow_foreground_activation: bool,
        unrelated_secret: &str,
    ) -> impl Future<Output = Result<Capabilities, DriverError>> + Send;

    /// Open a second independent driver session against the same application host.
    fn open_second_session(
        &mut self,
        session_id: &str,
    ) -> impl Future<Output = Result<Capabilities, DriverError>> + Send;

    /// Discover visible controls in the named window.
    fn discover_controls(
        &mut self,
        window_name: &str,
    ) -> impl Future<Output = Result<DiscoveryObservation, DriverError>> + Send;

    /// Dispatch one action to a control selected by author name.
    fn perform_named_action(
        &mut self,
        window_name: &str,
        author_name: &str,
        input: ActionInput,
        preserve_foreground: bool,
    ) -> impl Future<Output = ActionOutcome> + Send;

    /// Dispatch one action on the primary session using a scoped handle.
    fn perform_handle_action(
        &mut self,
        handle: ControlHandle,
        input: ActionInput,
        preserve_foreground: bool,
    ) -> impl Future<Output = ActionOutcome> + Send;

    /// Dispatch one action on the second session using a scoped handle.
    fn perform_handle_action_on_second_session(
        &mut self,
        handle: ControlHandle,
        input: ActionInput,
        preserve_foreground: bool,
    ) -> impl Future<Output = ActionOutcome> + Send;

    /// Collect one versioned snapshot from the named window.
    fn observe_view(
        &mut self,
        window_name: &str,
    ) -> impl Future<Output = Result<Snapshot, DriverError>> + Send;

    /// Close the primary session and record cleanup observations.
    fn close_active_session(&mut self) -> impl Future<Output = SessionCloseOutcome> + Send;

    /// Release any remaining sessions and background threads at test shutdown.
    fn finish(&mut self) -> impl Future<Output = ()> + Send;
}
