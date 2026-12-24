//! Synchronized in-process mobile capture, bounded live frame streaming, and opt-in external adapters.

use std::{
    collections::{BTreeMap, VecDeque},
    error::Error,
    fmt,
    sync::atomic::{AtomicU64, Ordering},
};

use serde_json::{Map, Value};

use crate::inspection::{is_sensitive_role, Device, MobileActionKind, MobileControlTree};

/// How the mobile frame and control tree were captured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureMode {
    /// Captured inside the running mobile application process on the main thread.
    InProcess,
    /// Captured out of process through an opt-in external host adapter.
    ExternalAdapter(ExternalAdapterKind),
}

/// Pixel encoding used for a captured mobile frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameEncoding {
    /// Lossless Portable Network Graphics (PNG) frame suitable for visual assertions.
    LosslessPng,
    /// Lossy compressed frame for live visual observation only.
    LossyObservationStream,
}

impl FrameEncoding {
    /// Return the canonical media label for this frame encoding.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LosslessPng => "image/png",
            Self::LossyObservationStream => "video/observation-stream",
        }
    }

    /// Return whether this encoding is lossless PNG.
    #[must_use]
    pub const fn is_lossless(self) -> bool {
        matches!(self, Self::LosslessPng)
    }
}

/// Intended consumer for a captured mobile frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FramePurpose {
    /// Pixel-accurate visual assertion such as comparison diff, color drift, or font check.
    VisualAssertion,
    /// Throttled live visual observation and state monitoring.
    LiveObservation,
}

impl FramePurpose {
    /// Return the canonical kebab-case purpose label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VisualAssertion => "visual-assertion",
            Self::LiveObservation => "live-observation",
        }
    }
}

/// Severity level for an optional platform accessibility audit diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessibilityAuditSeverity {
    /// Blocking accessibility defect reported by the platform audit.
    Error,
    /// Non-blocking accessibility warning reported by the platform audit.
    Warning,
    /// Informational note from the platform audit.
    Info,
    /// Platform audit API is not available on this operating system (OS) version.
    Unavailable,
}

impl AccessibilityAuditSeverity {
    /// Return the lowercase severity label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Unavailable => "unavailable",
        }
    }
}

/// Optional platform accessibility audit diagnostic attached to a synchronized capture.
///
/// Captures findings from iOS 17+ `performAccessibilityAudit` or Android Accessibility
/// Test Framework (ATF) without altering the paired [`MobileControlTree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessibilityAuditDiagnostic {
    /// Platform audit rule or category name (for example, `hitRegion` or `TouchTargetSizeCheck`).
    pub rule: String,
    /// Diagnostic severity or explicit unavailability status.
    pub severity: AccessibilityAuditSeverity,
    /// Optional control identifier affected by this diagnostic.
    pub target_id: Option<String>,
    /// Short human-readable summary of the finding or unavailability reason.
    pub summary: String,
}

impl AccessibilityAuditDiagnostic {
    /// Build a structured accessibility audit diagnostic.
    #[must_use]
    pub fn new(
        rule: impl Into<String>,
        severity: AccessibilityAuditSeverity,
        target_id: Option<String>,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            rule: rule.into(),
            severity,
            target_id,
            summary: summary.into(),
        }
    }

    /// Build an explicit unavailability diagnostic when the platform audit API is absent.
    #[must_use]
    pub fn unavailable(rule: impl Into<String>, summary: impl Into<String>) -> Self {
        Self {
            rule: rule.into(),
            severity: AccessibilityAuditSeverity::Unavailable,
            target_id: None,
            summary: summary.into(),
        }
    }
}

/// Typed errors returned by mobile capture, validation, streaming, and adapter operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MobileCaptureError {
    /// Visual assertions reject lossy or live observation frames and require lossless PNG.
    LossyFrameRejectedForAssertion,
    /// The PNG signature or image header (IHDR) is missing, malformed, or does not match frame size.
    InvalidPngHeader { reason: String },
    /// A captured or streamed frame exceeds the configured byte cap.
    FrameExceedsByteLimit { actual: usize, max: usize },
    /// A sensitive control still holds a plaintext value or lacks the redaction marker.
    UnredactedSensitiveControl { node_id: String },
    /// The paired control tree failed structural or metadata validation.
    InvalidControlTree { reason: String },
    /// A capture or stream configuration specifies an invalid limit.
    InvalidConfig { reason: String },
    /// The bounded live stream buffer is full under the reject-newest drop policy.
    StreamBufferFull { max_buffered_frames: usize },
    /// A live stream packet carried a non-observation purpose.
    InvalidStreamPurpose,
    /// The caller tried to use an external adapter without explicit opt-in registration.
    AdapterNotOptedIn(ExternalAdapterKind),
    /// The external adapter target identifier is empty or ambiguous.
    InvalidTargetId { reason: String },
    /// The selected external adapter does not support live observation streaming.
    LiveStreamUnsupported(ExternalAdapterKind),
    /// The host tool required by an opt-in external adapter is unavailable.
    ExternalToolUnavailable { tool: String },
    /// The underlying native or external capture bridge reported a failure.
    CaptureFailed { reason: String },
    /// The target control for an in-process action does not exist.
    ActionTargetNotFound(String),
    /// The mobile host failed to apply an in-process action.
    ActionFailed(String),
    /// The selected mobile provider or external adapter does not support actions.
    ActionUnsupported,
}

impl fmt::Display for MobileCaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LossyFrameRejectedForAssertion => {
                write!(
                    f,
                    "lossy or live observation frames are rejected for visual assertions"
                )
            }
            Self::InvalidPngHeader { reason } => write!(f, "invalid PNG header: {reason}"),
            Self::FrameExceedsByteLimit { actual, max } => {
                write!(f, "frame size {actual} bytes exceeds limit {max} bytes")
            }
            Self::UnredactedSensitiveControl { node_id } => {
                write!(f, "sensitive control '{node_id}' contains unredacted data")
            }
            Self::InvalidControlTree { reason } => write!(f, "invalid control tree: {reason}"),
            Self::InvalidConfig { reason } => write!(f, "invalid capture config: {reason}"),
            Self::StreamBufferFull {
                max_buffered_frames,
            } => write!(
                f,
                "live stream buffer reached limit of {max_buffered_frames} frames"
            ),
            Self::InvalidStreamPurpose => {
                write!(f, "live stream packets must use live-observation purpose")
            }
            Self::AdapterNotOptedIn(kind) => {
                write!(
                    f,
                    "external adapter '{}' requires explicit opt-in",
                    kind.as_str()
                )
            }
            Self::InvalidTargetId { reason } => write!(f, "invalid device target id: {reason}"),
            Self::LiveStreamUnsupported(kind) => {
                write!(
                    f,
                    "external adapter '{}' does not support live streaming",
                    kind.as_str()
                )
            }
            Self::ExternalToolUnavailable { tool } => {
                write!(f, "external host tool '{tool}' is unavailable")
            }
            Self::CaptureFailed { reason } => write!(f, "mobile capture failed: {reason}"),
            Self::ActionTargetNotFound(target_id) => {
                write!(f, "action target '{target_id}' was not found")
            }
            Self::ActionFailed(reason) => write!(f, "mobile action failed: {reason}"),
            Self::ActionUnsupported => {
                write!(f, "this mobile provider does not support actions")
            }
        }
    }
}

impl Error for MobileCaptureError {}

/// Configurable limits and options for synchronized in-process mobile capture.
///
/// Defaults follow the Story 12 mobile capture specification and typical high-resolution
/// screenshot sizes (16 MiB PNG cap, 5000 ms capture timeout, audit off by default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InProcessCaptureConfig {
    /// Maximum accepted lossless PNG payload size in bytes.
    pub max_png_bytes: usize,
    /// Maximum wait time for one synchronized capture pass in milliseconds.
    pub capture_timeout_ms: u64,
    /// Whether to collect optional iOS 17+ or Android ATF accessibility audit diagnostics.
    pub include_accessibility_audit: bool,
}

impl Default for InProcessCaptureConfig {
    fn default() -> Self {
        Self {
            // 16 MiB accommodates full-resolution retina PNG captures without unbounded memory.
            max_png_bytes: 16 * 1024 * 1024,
            // 5000 ms matches typical interactive UI test wait budgets.
            capture_timeout_ms: 5_000,
            include_accessibility_audit: false,
        }
    }
}

impl InProcessCaptureConfig {
    /// Set the maximum accepted lossless PNG payload size in bytes.
    #[must_use]
    pub const fn with_max_png_bytes(mut self, max_png_bytes: usize) -> Self {
        self.max_png_bytes = max_png_bytes;
        self
    }

    /// Set the maximum wait time for one synchronized capture in milliseconds.
    #[must_use]
    pub const fn with_capture_timeout_ms(mut self, capture_timeout_ms: u64) -> Self {
        self.capture_timeout_ms = capture_timeout_ms;
        self
    }

    /// Enable or disable optional platform accessibility audit diagnostics.
    #[must_use]
    pub const fn with_accessibility_audit(mut self, include_accessibility_audit: bool) -> Self {
        self.include_accessibility_audit = include_accessibility_audit;
        self
    }

    /// Validate that all configured limits are positive.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError::InvalidConfig`] when any limit is zero.
    pub fn validate(&self) -> Result<(), MobileCaptureError> {
        if self.max_png_bytes == 0 {
            return Err(MobileCaptureError::InvalidConfig {
                reason: "max_png_bytes must be greater than zero".to_owned(),
            });
        }
        if self.capture_timeout_ms == 0 {
            return Err(MobileCaptureError::InvalidConfig {
                reason: "capture_timeout_ms must be greater than zero".to_owned(),
            });
        }
        Ok(())
    }
}

/// One synchronized mobile control tree paired with a rendered frame from the same pass.
#[derive(Clone, Debug, PartialEq)]
pub struct SynchronizedMobileFrame {
    /// Mobile platform that produced this capture.
    pub device: Device,
    /// Native window, scene, or activity identifier.
    pub window: String,
    /// Monotonic capture revision identifier pairing tree and frame.
    pub revision: u64,
    /// Synchronized native control and accessibility hierarchy.
    pub control_tree: MobileControlTree,
    /// Raw encoded frame bytes (lossless PNG for visual assertions).
    pub png_bytes: Vec<u8>,
    /// Rendered frame width in physical pixels.
    pub width: u32,
    /// Rendered frame height in physical pixels.
    pub height: u32,
    /// Display scale factor reported by the device.
    pub scale_factor: f64,
    /// Pixel encoding of `png_bytes`.
    pub encoding: FrameEncoding,
    /// Capture route that produced this frame.
    pub capture_mode: CaptureMode,
    /// Optional iOS 17+ or Android ATF accessibility audit diagnostics.
    pub audit_diagnostics: Vec<AccessibilityAuditDiagnostic>,
}

impl SynchronizedMobileFrame {
    /// Verify that this frame meets every lossless PNG and redaction invariant for visual assertions.
    ///
    /// # Errors
    /// Returns:
    /// - [`MobileCaptureError::LossyFrameRejectedForAssertion`] when the encoding or adapter is lossy.
    /// - [`MobileCaptureError::InvalidPngHeader`] when the PNG signature or IHDR header is invalid.
    /// - [`MobileCaptureError::InvalidControlTree`] when the control tree metadata or links are invalid.
    /// - [`MobileCaptureError::UnredactedSensitiveControl`] when a sensitive node leaks plaintext.
    pub fn validate_for_visual_assertion(&self) -> Result<(), MobileCaptureError> {
        if self.encoding != FrameEncoding::LosslessPng {
            return Err(MobileCaptureError::LossyFrameRejectedForAssertion);
        }
        if let CaptureMode::ExternalAdapter(kind) = self.capture_mode {
            if !kind.default_spec().supports_lossless_png {
                return Err(MobileCaptureError::LossyFrameRejectedForAssertion);
            }
        }

        validate_png_ihdr(&self.png_bytes, self.width, self.height)?;

        if !self.scale_factor.is_finite() || self.scale_factor <= 0.0 {
            return Err(MobileCaptureError::InvalidControlTree {
                reason: "scale_factor must be finite and positive".to_owned(),
            });
        }
        if self.control_tree.device != self.device {
            return Err(MobileCaptureError::InvalidControlTree {
                reason: "control_tree device does not match frame device".to_owned(),
            });
        }
        if self.control_tree.window != self.window {
            return Err(MobileCaptureError::InvalidControlTree {
                reason: "control_tree window does not match frame window".to_owned(),
            });
        }

        self.control_tree
            .validate()
            .map_err(|err| MobileCaptureError::InvalidControlTree {
                reason: err.to_string(),
            })?;

        for node in &self.control_tree.nodes {
            let sensitive_node = node.sensitive || is_sensitive_role(&node.role);
            if sensitive_node && (node.value.is_some() || !node.redacted_value) {
                return Err(MobileCaptureError::UnredactedSensitiveControl {
                    node_id: node.id.clone(),
                });
            }
        }

        Ok(())
    }

    /// Validate byte limits from `config` and all visual assertion invariants.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError::FrameExceedsByteLimit`] or any error from
    /// [`Self::validate_for_visual_assertion`].
    pub fn validate_for_visual_assertion_with_config(
        &self,
        config: &InProcessCaptureConfig,
    ) -> Result<(), MobileCaptureError> {
        config.validate()?;
        if self.png_bytes.len() > config.max_png_bytes {
            return Err(MobileCaptureError::FrameExceedsByteLimit {
                actual: self.png_bytes.len(),
                max: config.max_png_bytes,
            });
        }
        self.validate_for_visual_assertion()
    }
}

fn validate_png_ihdr(
    bytes: &[u8],
    expected_width: u32,
    expected_height: u32,
) -> Result<(), MobileCaptureError> {
    if bytes.len() < 24 {
        return Err(MobileCaptureError::InvalidPngHeader {
            reason: "PNG payload is shorter than the 24-byte signature and IHDR header".to_owned(),
        });
    }
    if &bytes[..16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR" {
        return Err(MobileCaptureError::InvalidPngHeader {
            reason: "missing PNG signature or IHDR chunk header".to_owned(),
        });
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if width == 0 || height == 0 {
        return Err(MobileCaptureError::InvalidPngHeader {
            reason: "PNG IHDR width and height must be positive".to_owned(),
        });
    }
    if width != expected_width || height != expected_height {
        return Err(MobileCaptureError::InvalidPngHeader {
            reason: format!(
                "PNG IHDR dimensions {width}x{height} do not match frame metadata {expected_width}x{expected_height}"
            ),
        });
    }
    Ok(())
}

/// Backpressure policy when the bounded live frame ring reaches capacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamDropPolicy {
    /// Drop the oldest buffered frame so observers always see the newest state.
    DropOldest,
    /// Reject the newest incoming frame and preserve older buffered frames.
    RejectNewest,
}

/// Configurable bounds for throttled live mobile frame streaming.
///
/// Defaults follow the Story 12 live streaming specification (10 FPS cap,
/// 2 buffered frames, 2 MiB max frame size, drop-oldest backpressure).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveStreamConfig {
    /// Maximum frames per second emitted by the live stream.
    pub max_fps: u32,
    /// Maximum number of frames held in the bounded ring buffer.
    pub max_buffered_frames: usize,
    /// Maximum payload size in bytes for one live observation frame.
    pub max_frame_bytes: usize,
    /// Policy applied when a new frame arrives while the buffer is full.
    pub drop_policy: StreamDropPolicy,
}

impl Default for LiveStreamConfig {
    fn default() -> Self {
        Self {
            // 10 FPS keeps live observation responsive without starving the UI thread.
            max_fps: 10,
            // 2 buffered frames keep latency low while allowing one in-flight read.
            max_buffered_frames: 2,
            // 2 MiB caps compressed observation previews in memory.
            max_frame_bytes: 2 * 1024 * 1024,
            drop_policy: StreamDropPolicy::DropOldest,
        }
    }
}

impl LiveStreamConfig {
    /// Set the maximum frames per second cap.
    #[must_use]
    pub const fn with_max_fps(mut self, max_fps: u32) -> Self {
        self.max_fps = max_fps;
        self
    }

    /// Set the maximum number of buffered frames in the ring buffer.
    #[must_use]
    pub const fn with_max_buffered_frames(mut self, max_buffered_frames: usize) -> Self {
        self.max_buffered_frames = max_buffered_frames;
        self
    }

    /// Set the maximum byte size of each live observation frame.
    #[must_use]
    pub const fn with_max_frame_bytes(mut self, max_frame_bytes: usize) -> Self {
        self.max_frame_bytes = max_frame_bytes;
        self
    }

    /// Set the overflow drop policy.
    #[must_use]
    pub const fn with_drop_policy(mut self, drop_policy: StreamDropPolicy) -> Self {
        self.drop_policy = drop_policy;
        self
    }

    /// Validate that every stream bound is positive so queues remain strictly bounded.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError::InvalidConfig`] when any bound is zero.
    pub fn validate(&self) -> Result<(), MobileCaptureError> {
        if self.max_fps == 0 {
            return Err(MobileCaptureError::InvalidConfig {
                reason: "max_fps must be greater than zero".to_owned(),
            });
        }
        if self.max_buffered_frames == 0 {
            return Err(MobileCaptureError::InvalidConfig {
                reason: "max_buffered_frames must be greater than zero".to_owned(),
            });
        }
        if self.max_frame_bytes == 0 {
            return Err(MobileCaptureError::InvalidConfig {
                reason: "max_frame_bytes must be greater than zero".to_owned(),
            });
        }
        Ok(())
    }
}

/// One throttled observation frame emitted by a live mobile frame stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveFramePacket {
    /// Monotonic sequence number within the stream.
    pub sequence: u64,
    /// Monotonic timestamp in milliseconds supplied by the host clock.
    pub timestamp_ms: u64,
    /// Rendered preview width in pixels.
    pub width: u32,
    /// Rendered preview height in pixels.
    pub height: u32,
    /// Frame encoding used for live observation.
    pub encoding: FrameEncoding,
    /// Frame consumer purpose; live stream packets always serve live observation.
    pub purpose: FramePurpose,
    /// Encoded observation payload bytes.
    pub payload: Vec<u8>,
}

impl LiveFramePacket {
    /// Live stream packets are never eligible for pixel-accurate visual assertions.
    #[must_use]
    pub const fn is_assertion_eligible(&self) -> bool {
        false
    }

    /// Reject any attempt to feed a live stream packet into a visual assertion.
    ///
    /// # Errors
    /// Always returns [`MobileCaptureError::LossyFrameRejectedForAssertion`].
    pub const fn reject_for_visual_assertion(&self) -> Result<(), MobileCaptureError> {
        Err(MobileCaptureError::LossyFrameRejectedForAssertion)
    }
}

/// Bounded ring buffer for live mobile observation frames with explicit drop accounting.
#[derive(Clone, Debug)]
pub struct BoundedFrameRing {
    config: LiveStreamConfig,
    frames: VecDeque<LiveFramePacket>,
    dropped_frames: u64,
}

impl BoundedFrameRing {
    /// Create a bounded ring buffer using validated [`LiveStreamConfig`] limits.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError::InvalidConfig`] when `config` has a zero limit.
    pub fn new(config: LiveStreamConfig) -> Result<Self, MobileCaptureError> {
        config.validate()?;
        Ok(Self {
            frames: VecDeque::with_capacity(config.max_buffered_frames),
            config,
            dropped_frames: 0,
        })
    }

    /// Push a live observation packet into the ring buffer, enforcing byte and capacity bounds.
    ///
    /// Under [`StreamDropPolicy::DropOldest`], the oldest buffered frame is evicted and counted
    /// when the ring is full.
    ///
    /// # Errors
    /// Returns:
    /// - [`MobileCaptureError::InvalidStreamPurpose`] when `packet.purpose` is not [`FramePurpose::LiveObservation`].
    /// - [`MobileCaptureError::FrameExceedsByteLimit`] when `packet.payload` exceeds `max_frame_bytes`.
    /// - [`MobileCaptureError::StreamBufferFull`] when full under [`StreamDropPolicy::RejectNewest`].
    pub fn push(&mut self, packet: LiveFramePacket) -> Result<(), MobileCaptureError> {
        if packet.purpose != FramePurpose::LiveObservation {
            return Err(MobileCaptureError::InvalidStreamPurpose);
        }
        if packet.payload.len() > self.config.max_frame_bytes {
            return Err(MobileCaptureError::FrameExceedsByteLimit {
                actual: packet.payload.len(),
                max: self.config.max_frame_bytes,
            });
        }
        if self.frames.len() >= self.config.max_buffered_frames {
            match self.config.drop_policy {
                StreamDropPolicy::DropOldest => {
                    let _ = self.frames.pop_front();
                    self.dropped_frames = self.dropped_frames.saturating_add(1);
                }
                StreamDropPolicy::RejectNewest => {
                    self.dropped_frames = self.dropped_frames.saturating_add(1);
                    return Err(MobileCaptureError::StreamBufferFull {
                        max_buffered_frames: self.config.max_buffered_frames,
                    });
                }
            }
        }
        self.frames.push_back(packet);
        Ok(())
    }

    /// Pop the oldest buffered live observation frame.
    pub fn pop(&mut self) -> Option<LiveFramePacket> {
        self.frames.pop_front()
    }

    /// Return the current number of buffered frames.
    #[must_use]
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Return whether the ring buffer currently holds zero frames.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Return the total count of dropped frames since this ring was created.
    #[must_use]
    pub const fn dropped_frames(&self) -> u64 {
        self.dropped_frames
    }

    /// Return the active [`LiveStreamConfig`] bounds.
    #[must_use]
    pub const fn config(&self) -> &LiveStreamConfig {
        &self.config
    }

    /// Remove all buffered frames while keeping drop accounting intact.
    pub fn clear(&mut self) {
        self.frames.clear();
    }
}

/// Supported opt-in external host adapters for out-of-process mobile capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExternalAdapterKind {
    /// Apple `xcrun simctl io` lossless PNG capture for iOS Simulators.
    IosSimctl,
    /// Apple `XCTest` attachment bridge for iOS simulators and devices.
    IosXctestBridge,
    /// `pymobiledevice3` developer screenshot bridge for physical iOS devices.
    IosPymobiledevice3,
    /// `dadb` or Android Debug Bridge (`adb`) `screencap -p` lossless PNG capture.
    AndroidDadbScreencap,
    /// `scrcpy-server` live observation video stream for Android devices.
    AndroidScrcpyServer,
}

impl ExternalAdapterKind {
    /// Return the canonical kebab-case adapter identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::IosSimctl => "ios-simctl",
            Self::IosXctestBridge => "ios-xctest-bridge",
            Self::IosPymobiledevice3 => "ios-pymobiledevice3",
            Self::AndroidDadbScreencap => "android-dadb-screencap",
            Self::AndroidScrcpyServer => "android-scrcpy-server",
        }
    }

    /// Return the mobile platform targeted by this adapter.
    #[must_use]
    pub const fn device_kind(self) -> Device {
        match self {
            Self::IosSimctl | Self::IosXctestBridge | Self::IosPymobiledevice3 => Device::Ios,
            Self::AndroidDadbScreencap | Self::AndroidScrcpyServer => Device::Android,
        }
    }

    /// Return the default capability and pure-Rust transport descriptor for this adapter.
    #[must_use]
    pub fn default_spec(self) -> ExternalAdapterSpec {
        match self {
            Self::IosSimctl => ExternalAdapterSpec {
                kind: self,
                supports_lossless_png: true,
                supports_live_stream: false,
                requires_consent_dialog: false,
                device_kind: Device::Ios,
                transport: ExternalAdapterTransport::DirectCommand {
                    program: "xcrun".to_owned(),
                    args_template: vec![
                        "simctl".to_owned(),
                        "io".to_owned(),
                        "{udid}".to_owned(),
                        "screenshot".to_owned(),
                        "--type=png".to_owned(),
                        "-".to_owned(),
                    ],
                },
            },
            Self::IosXctestBridge => ExternalAdapterSpec {
                kind: self,
                supports_lossless_png: true,
                supports_live_stream: false,
                requires_consent_dialog: false,
                device_kind: Device::Ios,
                transport: ExternalAdapterTransport::ProtocolBridge {
                    endpoint_scheme: "xctest-attachment".to_owned(),
                    protocol_name: "xctest-bridge".to_owned(),
                },
            },
            Self::IosPymobiledevice3 => ExternalAdapterSpec {
                kind: self,
                supports_lossless_png: true,
                supports_live_stream: false,
                requires_consent_dialog: false,
                device_kind: Device::Ios,
                transport: ExternalAdapterTransport::DirectCommand {
                    program: "pymobiledevice3".to_owned(),
                    args_template: vec![
                        "developer".to_owned(),
                        "dvt".to_owned(),
                        "screenshot".to_owned(),
                        "--udid".to_owned(),
                        "{udid}".to_owned(),
                        "-".to_owned(),
                    ],
                },
            },
            Self::AndroidDadbScreencap => ExternalAdapterSpec {
                kind: self,
                supports_lossless_png: true,
                supports_live_stream: false,
                requires_consent_dialog: false,
                device_kind: Device::Android,
                transport: ExternalAdapterTransport::DirectCommand {
                    program: "adb".to_owned(),
                    args_template: vec![
                        "-s".to_owned(),
                        "{serial}".to_owned(),
                        "exec-out".to_owned(),
                        "screencap".to_owned(),
                        "-p".to_owned(),
                    ],
                },
            },
            Self::AndroidScrcpyServer => ExternalAdapterSpec {
                kind: self,
                supports_lossless_png: false,
                supports_live_stream: true,
                requires_consent_dialog: false,
                device_kind: Device::Android,
                transport: ExternalAdapterTransport::ProtocolBridge {
                    endpoint_scheme: "scrcpy-localabstract".to_owned(),
                    protocol_name: "scrcpy-server".to_owned(),
                },
            },
        }
    }
}

/// Pure-Rust command or protocol transport descriptor for an opt-in external adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExternalAdapterTransport {
    /// Direct host executable invocation with explicit arguments and no shell script wrapper.
    DirectCommand {
        /// Executable binary name resolved on the host.
        program: String,
        /// Ordered argument templates using `{udid}` or `{serial}` placeholders.
        args_template: Vec<String>,
    },
    /// Structured local socket or library protocol bridge.
    ProtocolBridge {
        /// Local transport scheme (for example, `scrcpy-localabstract` or `xctest-attachment`).
        endpoint_scheme: String,
        /// Protocol identifier handled by the host bridge.
        protocol_name: String,
    },
}

/// Capability and invocation specification for one opt-in external mobile adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalAdapterSpec {
    /// Selected external adapter kind.
    pub kind: ExternalAdapterKind,
    /// Whether this adapter can emit lossless PNG frames eligible for visual assertions.
    pub supports_lossless_png: bool,
    /// Whether this adapter supports live observation streaming.
    pub supports_live_stream: bool,
    /// Whether this adapter triggers an OS recording consent dialog.
    pub requires_consent_dialog: bool,
    /// Target mobile platform for this adapter.
    pub device_kind: Device,
    /// Pure-Rust command or protocol invocation descriptor.
    pub transport: ExternalAdapterTransport,
}

/// Explicit opt-in registry of enabled external mobile adapters.
///
/// The default registry is empty so in-process capture remains the default path until a
/// caller explicitly enables an external adapter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExternalAdapterRegistry {
    adapters: BTreeMap<ExternalAdapterKind, ExternalAdapterSpec>,
}

impl ExternalAdapterRegistry {
    /// Create an empty opt-in registry with no external adapters enabled.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Explicitly opt into one external adapter using a custom specification.
    pub fn opt_in(&mut self, spec: ExternalAdapterSpec) {
        self.adapters.insert(spec.kind, spec);
    }

    /// Explicitly opt into one external adapter using its default specification.
    pub fn opt_in_kind(&mut self, kind: ExternalAdapterKind) {
        self.opt_in(kind.default_spec());
    }

    /// Look up an opted-in external adapter specification.
    #[must_use]
    pub fn get(&self, kind: ExternalAdapterKind) -> Option<&ExternalAdapterSpec> {
        self.adapters.get(&kind)
    }

    /// Return whether `kind` has been explicitly opted in.
    #[must_use]
    pub fn is_enabled(&self, kind: ExternalAdapterKind) -> bool {
        self.adapters.contains_key(&kind)
    }

    /// Return all opted-in external adapter specifications in deterministic order.
    #[must_use]
    pub fn enabled_specs(&self) -> Vec<&ExternalAdapterSpec> {
        self.adapters.values().collect()
    }
}

/// Action kind supported by in-process mobile hosts.
pub type InProcessActionKind = MobileActionKind;

/// Action request dispatched to an in-process mobile host.
///
/// The [`fmt::Debug`] implementation redacts `text` so secret inputs do not leak into logs.
#[derive(Clone, PartialEq)]
pub struct InProcessActionRequest {
    /// Target control identifier in the active mobile control tree.
    pub target_id: String,
    /// Action kind to execute on the target control.
    pub action: InProcessActionKind,
    /// Optional text input for [`MobileActionKind::TypeText`] actions.
    pub text: Option<String>,
    /// Optional horizontal scroll delta for [`MobileActionKind::Scroll`] actions.
    pub scroll_dx: Option<f64>,
    /// Optional vertical scroll delta for [`MobileActionKind::Scroll`] actions.
    pub scroll_dy: Option<f64>,
}

impl fmt::Debug for InProcessActionRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InProcessActionRequest")
            .field("target_id", &self.target_id)
            .field("action", &self.action)
            .field("text", &self.text.as_ref().map(|_| "<redacted>"))
            .field("scroll_dx", &self.scroll_dx)
            .field("scroll_dy", &self.scroll_dy)
            .finish()
    }
}

impl InProcessActionRequest {
    /// Create a click action request for `target_id`.
    #[must_use]
    pub fn click(target_id: impl Into<String>) -> Self {
        Self {
            target_id: target_id.into(),
            action: MobileActionKind::Click,
            text: None,
            scroll_dx: None,
            scroll_dy: None,
        }
    }

    /// Create a text-entry action request for `target_id`.
    #[must_use]
    pub fn type_text(target_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            target_id: target_id.into(),
            action: MobileActionKind::TypeText,
            text: Some(text.into()),
            scroll_dx: None,
            scroll_dy: None,
        }
    }

    /// Create a toggle action request for `target_id`.
    #[must_use]
    pub fn toggle(target_id: impl Into<String>) -> Self {
        Self {
            target_id: target_id.into(),
            action: MobileActionKind::Toggle,
            text: None,
            scroll_dx: None,
            scroll_dy: None,
        }
    }

    /// Create an activate action request for `target_id`.
    #[must_use]
    pub fn activate(target_id: impl Into<String>) -> Self {
        Self {
            target_id: target_id.into(),
            action: MobileActionKind::Activate,
            text: None,
            scroll_dx: None,
            scroll_dy: None,
        }
    }

    /// Create a scroll action request for `target_id` with horizontal and vertical deltas.
    #[must_use]
    pub fn scroll(target_id: impl Into<String>, dx: f64, dy: f64) -> Self {
        Self {
            target_id: target_id.into(),
            action: MobileActionKind::Scroll,
            text: None,
            scroll_dx: Some(dx),
            scroll_dy: Some(dy),
        }
    }

    /// Validate that the target identifier and action parameters are valid.
    ///
    /// # Errors
    /// Returns:
    /// - [`MobileCaptureError::InvalidTargetId`] when `target_id` is empty.
    /// - [`MobileCaptureError::ActionFailed`] when `TypeText` has no text or scroll deltas are not finite.
    pub fn validate(&self) -> Result<(), MobileCaptureError> {
        if self.target_id.trim().is_empty() {
            return Err(MobileCaptureError::InvalidTargetId {
                reason: "action target_id must not be empty".to_owned(),
            });
        }
        if self.action == MobileActionKind::TypeText && self.text.is_none() {
            return Err(MobileCaptureError::ActionFailed(
                "type-text action requires text input".to_owned(),
            ));
        }
        if let Some(dx) = self.scroll_dx {
            if !dx.is_finite() {
                return Err(MobileCaptureError::ActionFailed(
                    "scroll_dx must be finite".to_owned(),
                ));
            }
        }
        if let Some(dy) = self.scroll_dy {
            if !dy.is_finite() {
                return Err(MobileCaptureError::ActionFailed(
                    "scroll_dy must be finite".to_owned(),
                ));
            }
        }
        Ok(())
    }

    /// Encode this action request as a JavaScript Object Notation (JSON) object.
    #[must_use]
    pub fn to_json_value(&self) -> Value {
        let mut obj = Map::new();
        obj.insert(
            "target_id".to_owned(),
            Value::String(self.target_id.clone()),
        );
        obj.insert("action".to_owned(), self.action.to_json_value());
        if let Some(text) = &self.text {
            obj.insert("text".to_owned(), Value::String(text.clone()));
        }
        if let Some(scroll_dx) = self.scroll_dx {
            obj.insert("scroll_dx".to_owned(), serde_json::json!(scroll_dx));
        }
        if let Some(scroll_dy) = self.scroll_dy {
            obj.insert("scroll_dy".to_owned(), serde_json::json!(scroll_dy));
        }
        Value::Object(obj)
    }

    /// Parse and validate an action request from a JSON object.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError::InvalidTargetId`] or [`MobileCaptureError::ActionFailed`]
    /// when required fields are missing or invalid.
    pub fn from_json_value(value: &Value) -> Result<Self, MobileCaptureError> {
        let obj = value.as_object().ok_or_else(|| {
            MobileCaptureError::ActionFailed("action request must be a JSON object".to_owned())
        })?;

        let target_id = obj
            .get("target_id")
            .and_then(Value::as_str)
            .ok_or_else(|| MobileCaptureError::InvalidTargetId {
                reason: "missing or non-string target_id".to_owned(),
            })?
            .to_owned();

        let action_name = obj.get("action").and_then(Value::as_str).ok_or_else(|| {
            MobileCaptureError::ActionFailed("missing or non-string action".to_owned())
        })?;
        let action = MobileActionKind::from_str_name(action_name)
            .map_err(|err| MobileCaptureError::ActionFailed(err.to_string()))?;

        let text = parse_optional_json_string(obj, "text")?;
        let horizontal_delta = parse_optional_json_f64(obj, "scroll_dx")?;
        let vertical_delta = parse_optional_json_f64(obj, "scroll_dy")?;

        let request = Self {
            target_id,
            action,
            text,
            scroll_dx: horizontal_delta,
            scroll_dy: vertical_delta,
        };
        request.validate()?;
        Ok(request)
    }
}

/// Structured receipt returned after executing one mobile control action.
///
/// Receipts never include typed text or sensitive control values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InProcessActionReceipt {
    /// Mobile platform that executed the action.
    pub device: Device,
    /// Target control identifier that received the action.
    pub target_id: String,
    /// Action kind executed by the mobile host.
    pub action: InProcessActionKind,
    /// Whether the host applied the action to the target control.
    pub applied: bool,
    /// Monotonic capture revision recorded after the action.
    pub revision: u64,
    /// Whether the host preserved accessibility or input focus as expected.
    pub focus_preserved: bool,
    /// Optional failure summary when the action did not apply.
    pub error: Option<String>,
}

impl InProcessActionReceipt {
    /// Encode this action receipt as a JSON object.
    #[must_use]
    pub fn to_json_value(&self) -> Value {
        let mut obj = Map::new();
        obj.insert(
            "device".to_owned(),
            Value::String(self.device.as_str().to_owned()),
        );
        obj.insert(
            "target_id".to_owned(),
            Value::String(self.target_id.clone()),
        );
        obj.insert("action".to_owned(), self.action.to_json_value());
        obj.insert("applied".to_owned(), Value::Bool(self.applied));
        obj.insert("revision".to_owned(), serde_json::json!(self.revision));
        obj.insert(
            "focus_preserved".to_owned(),
            Value::Bool(self.focus_preserved),
        );
        if let Some(error) = &self.error {
            obj.insert("error".to_owned(), Value::String(error.clone()));
        }
        Value::Object(obj)
    }

    /// Parse an action receipt from a JSON object.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError::InvalidTargetId`] or [`MobileCaptureError::ActionFailed`]
    /// when required fields are missing or invalid.
    pub fn from_json_value(value: &Value) -> Result<Self, MobileCaptureError> {
        let obj = value.as_object().ok_or_else(|| {
            MobileCaptureError::ActionFailed("action receipt must be a JSON object".to_owned())
        })?;

        let device_name = obj.get("device").and_then(Value::as_str).ok_or_else(|| {
            MobileCaptureError::ActionFailed("missing or non-string device".to_owned())
        })?;
        let device = Device::from_str_name(device_name)
            .map_err(|err| MobileCaptureError::ActionFailed(err.to_string()))?;

        let target_id = obj
            .get("target_id")
            .and_then(Value::as_str)
            .ok_or_else(|| MobileCaptureError::InvalidTargetId {
                reason: "missing or non-string target_id".to_owned(),
            })?
            .to_owned();
        if target_id.trim().is_empty() {
            return Err(MobileCaptureError::InvalidTargetId {
                reason: "receipt target_id must not be empty".to_owned(),
            });
        }

        let action_name = obj.get("action").and_then(Value::as_str).ok_or_else(|| {
            MobileCaptureError::ActionFailed("missing or non-string action".to_owned())
        })?;
        let action = MobileActionKind::from_str_name(action_name)
            .map_err(|err| MobileCaptureError::ActionFailed(err.to_string()))?;

        let applied = obj.get("applied").and_then(Value::as_bool).ok_or_else(|| {
            MobileCaptureError::ActionFailed("missing or non-boolean applied".to_owned())
        })?;

        let revision = obj.get("revision").and_then(Value::as_u64).ok_or_else(|| {
            MobileCaptureError::ActionFailed("missing or non-integer revision".to_owned())
        })?;

        let focus_preserved = obj
            .get("focus_preserved")
            .and_then(Value::as_bool)
            .ok_or_else(|| {
                MobileCaptureError::ActionFailed(
                    "missing or non-boolean focus_preserved".to_owned(),
                )
            })?;

        let error = parse_optional_json_string(obj, "error")?;

        Ok(Self {
            device,
            target_id,
            action,
            applied,
            revision,
            focus_preserved,
            error,
        })
    }
}

fn parse_optional_json_string(
    obj: &Map<String, Value>,
    key: &str,
) -> Result<Option<String>, MobileCaptureError> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(MobileCaptureError::ActionFailed(format!(
            "expected string for optional field '{key}'"
        ))),
    }
}

fn parse_optional_json_f64(
    obj: &Map<String, Value>,
    key: &str,
) -> Result<Option<f64>, MobileCaptureError> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(value)) => {
            let number = value.as_f64().ok_or_else(|| {
                MobileCaptureError::ActionFailed(format!(
                    "expected finite number for optional field '{key}'"
                ))
            })?;
            Ok(Some(number))
        }
        Some(_) => Err(MobileCaptureError::ActionFailed(format!(
            "expected number for optional field '{key}'"
        ))),
    }
}

/// Request parameters for one synchronized mobile capture operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobileCaptureRequest {
    /// Explicit mobile target identifier (app session ID, iOS UDID, or Android ADB serial).
    pub target_id: String,
    /// Intended consumer purpose for this capture.
    pub purpose: FramePurpose,
    /// Capture byte, timeout, and audit configuration.
    pub config: InProcessCaptureConfig,
}

impl MobileCaptureRequest {
    /// Create a visual assertion capture request with default limits.
    #[must_use]
    pub fn visual_assertion(target_id: impl Into<String>) -> Self {
        Self {
            target_id: target_id.into(),
            purpose: FramePurpose::VisualAssertion,
            config: InProcessCaptureConfig::default(),
        }
    }

    /// Attach a custom [`InProcessCaptureConfig`] to this request.
    #[must_use]
    pub const fn with_config(mut self, config: InProcessCaptureConfig) -> Self {
        self.config = config;
        self
    }

    /// Set the frame purpose for this request.
    #[must_use]
    pub const fn with_purpose(mut self, purpose: FramePurpose) -> Self {
        self.purpose = purpose;
        self
    }
}

/// Shared capture and live streaming provider contract for in-process and external mobile hosts.
pub trait MobileCaptureProvider {
    /// Return whether this provider runs in process or through an opt-in external adapter.
    fn capture_mode(&self) -> CaptureMode;

    /// Return the target mobile platform served by this provider.
    fn device(&self) -> Device;

    /// Capture one synchronized [`MobileControlTree`] and frame according to `request`.
    ///
    /// # Errors
    /// Returns a typed [`MobileCaptureError`] when configuration, capture, redaction, or
    /// lossless PNG invariants fail.
    fn capture_synchronized(
        &mut self,
        request: &MobileCaptureRequest,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError>;

    /// Open a bounded live observation frame stream using `config`.
    ///
    /// # Errors
    /// Returns a typed [`MobileCaptureError`] when streaming is unsupported or `config` is invalid.
    fn start_live_stream(
        &mut self,
        config: LiveStreamConfig,
    ) -> Result<BoundedFrameRing, MobileCaptureError>;

    /// Execute one mobile control action and return a structured receipt.
    ///
    /// # Errors
    /// Returns a typed [`MobileCaptureError`] when validation fails, the target is missing,
    /// actions are unsupported, or the host rejects the action.
    fn perform_action(
        &self,
        request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError>;
}

/// Injected bridge trait representing the native iOS (`@MainActor`) or Android (main-thread) runtime.
pub trait InProcessCaptureBridge: Send {
    /// Execute one synchronized main-thread tree walk and lossless PNG capture.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError`] when the native host capture fails.
    fn capture(
        &mut self,
        device: Device,
        revision: u64,
        request: &MobileCaptureRequest,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError>;

    /// Execute one control action on the active mobile runtime.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError`] when the target is missing or the host rejects the action.
    fn perform_action(
        &self,
        device: Device,
        revision: u64,
        request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError>;
}

/// Default in-process mobile capture provider backed by an injected native runtime bridge.
pub struct InProcessMobileProvider {
    device: Device,
    revision: AtomicU64,
    bridge: Box<dyn InProcessCaptureBridge>,
}

impl InProcessMobileProvider {
    /// Create a new in-process mobile capture provider for `device`.
    #[must_use]
    pub fn new(device: Device, bridge: Box<dyn InProcessCaptureBridge>) -> Self {
        Self {
            device,
            revision: AtomicU64::new(0),
            bridge,
        }
    }

    fn next_revision(&self) -> u64 {
        self.revision
            .fetch_add(1, Ordering::AcqRel)
            .saturating_add(1)
    }
}

impl MobileCaptureProvider for InProcessMobileProvider {
    fn capture_mode(&self) -> CaptureMode {
        CaptureMode::InProcess
    }

    fn device(&self) -> Device {
        self.device
    }

    fn capture_synchronized(
        &mut self,
        request: &MobileCaptureRequest,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError> {
        request.config.validate()?;
        let revision = self.next_revision();
        let mut frame = self.bridge.capture(self.device, revision, request)?;
        frame.capture_mode = CaptureMode::InProcess;
        frame.control_tree.redact_sensitive();
        if !request.config.include_accessibility_audit {
            frame.audit_diagnostics.clear();
        }
        if frame.png_bytes.len() > request.config.max_png_bytes {
            return Err(MobileCaptureError::FrameExceedsByteLimit {
                actual: frame.png_bytes.len(),
                max: request.config.max_png_bytes,
            });
        }
        if request.purpose == FramePurpose::VisualAssertion {
            frame.validate_for_visual_assertion()?;
        }
        Ok(frame)
    }

    fn start_live_stream(
        &mut self,
        config: LiveStreamConfig,
    ) -> Result<BoundedFrameRing, MobileCaptureError> {
        BoundedFrameRing::new(config)
    }

    fn perform_action(
        &self,
        request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError> {
        request.validate()?;
        let revision = self.next_revision();
        let mut receipt = self.bridge.perform_action(self.device, revision, request)?;
        receipt.device = self.device;
        receipt.revision = revision;
        Ok(receipt)
    }
}

/// Injected host bridge trait for opt-in external mobile tooling adapters.
pub trait ExternalAdapterBridge: Send {
    /// Execute one out-of-process capture through the configured host tool.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError::ExternalToolUnavailable`] when the host tool is absent,
    /// or another [`MobileCaptureError`] on capture failure.
    fn capture(
        &mut self,
        spec: &ExternalAdapterSpec,
        target_id: &str,
        revision: u64,
        request: &MobileCaptureRequest,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError>;

    /// Execute one control action through the external adapter when supported.
    ///
    /// # Errors
    /// Returns [`MobileCaptureError::ActionUnsupported`] by default when the adapter does not
    /// implement control actions.
    fn perform_action(
        &self,
        _spec: &ExternalAdapterSpec,
        _target_id: &str,
        _revision: u64,
        _request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError> {
        Err(MobileCaptureError::ActionUnsupported)
    }
}

/// Opt-in external adapter provider implementing [`MobileCaptureProvider`].
pub struct ExternalAdapterProvider {
    spec: ExternalAdapterSpec,
    target_id: String,
    revision: AtomicU64,
    bridge: Box<dyn ExternalAdapterBridge>,
}

impl ExternalAdapterProvider {
    /// Construct an opt-in external adapter provider after verifying opt-in and target identity.
    ///
    /// # Errors
    /// Returns:
    /// - [`MobileCaptureError::AdapterNotOptedIn`] when `kind` is not enabled in `registry`.
    /// - [`MobileCaptureError::InvalidTargetId`] when `target_id` is empty or ambiguous (`booted`).
    pub fn new(
        kind: ExternalAdapterKind,
        target_id: impl Into<String>,
        registry: &ExternalAdapterRegistry,
        bridge: Box<dyn ExternalAdapterBridge>,
    ) -> Result<Self, MobileCaptureError> {
        let spec = registry
            .get(kind)
            .cloned()
            .ok_or(MobileCaptureError::AdapterNotOptedIn(kind))?;
        let target_id = target_id.into();
        let trimmed = target_id.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("booted") {
            return Err(MobileCaptureError::InvalidTargetId {
                reason: "external adapters require an explicit UDID or ADB serial".to_owned(),
            });
        }
        Ok(Self {
            spec,
            target_id: trimmed.to_owned(),
            revision: AtomicU64::new(0),
            bridge,
        })
    }

    /// Return the active capability and transport specification for this adapter.
    #[must_use]
    pub const fn spec(&self) -> &ExternalAdapterSpec {
        &self.spec
    }

    /// Return the explicit UDID or ADB serial bound to this provider.
    #[must_use]
    pub fn target_id(&self) -> &str {
        &self.target_id
    }

    fn next_revision(&self) -> u64 {
        self.revision
            .fetch_add(1, Ordering::AcqRel)
            .saturating_add(1)
    }
}

impl MobileCaptureProvider for ExternalAdapterProvider {
    fn capture_mode(&self) -> CaptureMode {
        CaptureMode::ExternalAdapter(self.spec.kind)
    }

    fn device(&self) -> Device {
        self.spec.device_kind
    }

    fn capture_synchronized(
        &mut self,
        request: &MobileCaptureRequest,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError> {
        request.config.validate()?;
        if request.purpose == FramePurpose::VisualAssertion && !self.spec.supports_lossless_png {
            return Err(MobileCaptureError::LossyFrameRejectedForAssertion);
        }
        let revision = self.next_revision();
        let mut frame = self
            .bridge
            .capture(&self.spec, &self.target_id, revision, request)?;
        frame.capture_mode = CaptureMode::ExternalAdapter(self.spec.kind);
        frame.control_tree.redact_sensitive();
        if frame.png_bytes.len() > request.config.max_png_bytes {
            return Err(MobileCaptureError::FrameExceedsByteLimit {
                actual: frame.png_bytes.len(),
                max: request.config.max_png_bytes,
            });
        }
        if request.purpose == FramePurpose::VisualAssertion {
            frame.validate_for_visual_assertion()?;
        }
        Ok(frame)
    }

    fn start_live_stream(
        &mut self,
        config: LiveStreamConfig,
    ) -> Result<BoundedFrameRing, MobileCaptureError> {
        if !self.spec.supports_live_stream {
            return Err(MobileCaptureError::LiveStreamUnsupported(self.spec.kind));
        }
        BoundedFrameRing::new(config)
    }

    fn perform_action(
        &self,
        request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError> {
        request.validate()?;
        let revision = self.next_revision();
        let mut receipt =
            self.bridge
                .perform_action(&self.spec, &self.target_id, revision, request)?;
        receipt.device = self.spec.device_kind;
        receipt.revision = revision;
        Ok(receipt)
    }
}
