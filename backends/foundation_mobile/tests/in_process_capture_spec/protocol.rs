//! Protocol boundary for the Story 12 mobile capture and streaming specification.
//!
//! Defines domain capabilities and typed observations only.
//! Implementations translate operations without making business assertions.

use foundation_mobile::capture::{
    AccessibilityAuditDiagnostic, BoundedFrameRing, ExternalAdapterKind, ExternalAdapterSpec,
    InProcessActionReceipt, InProcessActionRequest, InProcessCaptureConfig, InProcessCommand,
    LiveFramePacket, LiveStreamBatch, LiveStreamConfig, LiveStreamStatus, MobileCaptureError,
    SynchronizedMobileFrame,
};
use foundation_mobile::inspection::{Device, MobileControlTree};
use serde_json::Value;

/// Staged host payload used to configure an in-process or external capture target.
#[derive(Clone, Debug)]
pub(crate) struct StagedHostFrame {
    pub(crate) window: String,
    pub(crate) tree: MobileControlTree,
    pub(crate) png_bytes: Vec<u8>,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) audits: Vec<AccessibilityAuditDiagnostic>,
}

/// Domain protocol implemented by the Story 12 mobile capture driver.
pub(crate) trait MobileCaptureProtocol {
    /// Stage an in-process mobile host with a synchronized tree, encoded frame, and optional audits.
    fn stage_in_process_host(&mut self, device: Device, staged: StagedHostFrame);

    /// Request a synchronized in-process visual assertion capture for `device`.
    fn capture_in_process(
        &mut self,
        device: Device,
        target_id: &str,
        config: InProcessCaptureConfig,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError>;

    /// Validate a captured frame against the visual assertion lossless PNG invariant.
    fn validate_visual_assertion(
        &mut self,
        frame: &SynchronizedMobileFrame,
    ) -> Result<(), MobileCaptureError>;

    /// Open a bounded live observation ring buffer with `config`.
    fn open_live_stream(
        &mut self,
        config: LiveStreamConfig,
    ) -> Result<BoundedFrameRing, MobileCaptureError>;

    /// Push one live observation packet into `ring`.
    fn push_live_packet(
        &mut self,
        ring: &mut BoundedFrameRing,
        packet: LiveFramePacket,
    ) -> Result<(), MobileCaptureError>;

    /// Explicitly opt into an external adapter kind in the session registry.
    fn opt_in_external_adapter(&mut self, kind: ExternalAdapterKind) -> ExternalAdapterSpec;

    /// Attempt to capture a visual assertion frame through an external adapter.
    fn capture_with_external_adapter(
        &mut self,
        kind: ExternalAdapterKind,
        target_id: &str,
        tree: MobileControlTree,
        png_bytes: Vec<u8>,
        width: u32,
        height: u32,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError>;

    /// Attempt to open a live observation stream through an external adapter.
    fn start_external_live_stream(
        &mut self,
        kind: ExternalAdapterKind,
        target_id: &str,
        config: LiveStreamConfig,
    ) -> Result<BoundedFrameRing, MobileCaptureError>;

    /// Dispatch one in-process mobile control action to `device`.
    fn perform_in_process_action(
        &mut self,
        device: Device,
        request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError>;

    /// Encode and decode one [`InProcessActionRequest`] through its wire JSON format.
    fn round_trip_action_request_json(
        &mut self,
        request: &InProcessActionRequest,
    ) -> Result<(Value, InProcessActionRequest), MobileCaptureError>;

    /// Encode and decode one [`InProcessActionReceipt`] through its wire JSON format.
    fn round_trip_action_receipt_json(
        &mut self,
        receipt: &InProcessActionReceipt,
    ) -> Result<(Value, InProcessActionReceipt), MobileCaptureError>;

    /// Attempt to dispatch one control action through an external adapter.
    fn perform_external_adapter_action(
        &mut self,
        kind: ExternalAdapterKind,
        target_id: &str,
        request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError>;

    /// Stage an in-process mobile host backed by [`foundation_mobile::capture::JsonInProcessBridge`].
    fn stage_json_in_process_host(
        &mut self,
        device: Device,
        staged: StagedHostFrame,
        config: InProcessCaptureConfig,
    );

    /// Capture only the mobile control tree for `window` on `device`.
    fn capture_control_tree_in_process(
        &mut self,
        device: Device,
        window: &str,
    ) -> Result<MobileControlTree, MobileCaptureError>;

    /// Capture only a lossless PNG frame for `window` on `device`.
    fn capture_lossless_png_in_process(
        &mut self,
        device: Device,
        window: &str,
    ) -> Result<Vec<u8>, MobileCaptureError>;

    /// Start a remote live observation stream on `device` for `window`.
    fn start_remote_live_stream_in_process(
        &mut self,
        device: Device,
        window: &str,
        config: LiveStreamConfig,
    ) -> Result<LiveStreamStatus, MobileCaptureError>;

    /// Drain buffered frames from the active remote live observation stream on `device`.
    fn drain_remote_live_stream_in_process(
        &mut self,
        device: Device,
    ) -> Result<LiveStreamBatch, MobileCaptureError>;

    /// Stop the active remote live observation stream on `device`.
    fn stop_remote_live_stream_in_process(
        &mut self,
        device: Device,
    ) -> Result<LiveStreamStatus, MobileCaptureError>;

    /// Encode and decode one [`InProcessCommand`] through its wire JSON format.
    fn round_trip_in_process_command_json(
        &mut self,
        command: &InProcessCommand,
    ) -> Result<(Value, InProcessCommand), MobileCaptureError>;
}
