//! Concrete Rust protocol driver for the Story 12 mobile capture specification.
//!
//! Translates protocol calls directly to `foundation_mobile::capture` APIs.
//! Contains zero business assertions.

use std::{collections::BTreeMap, sync::Mutex};

use foundation_mobile::capture::{
    encode_base64, AccessibilityAuditDiagnostic, BoundedFrameRing, CaptureMode,
    ExternalAdapterBridge, ExternalAdapterKind, ExternalAdapterProvider, ExternalAdapterRegistry,
    ExternalAdapterSpec, FrameEncoding, FramePurpose, InProcessActionKind, InProcessActionReceipt,
    InProcessActionRequest, InProcessCaptureBridge, InProcessCaptureConfig, InProcessCommand,
    InProcessMobileProvider, JsonInProcessBridge, LiveFramePacket, LiveStreamBatch,
    LiveStreamConfig, LiveStreamStatus, MobileCaptureError, MobileCaptureProvider,
    MobileCaptureRequest, SynchronizedMobileFrame,
};
use foundation_mobile::inspection::{Device, MobileControlTree};
use serde_json::{json, Value};

use crate::protocol::{MobileCaptureProtocol, StagedHostFrame};

struct StagedInProcessBridge {
    staged: Mutex<StagedHostFrame>,
}

impl InProcessCaptureBridge for StagedInProcessBridge {
    fn capture(
        &mut self,
        device: Device,
        revision: u64,
        _request: &MobileCaptureRequest,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError> {
        let staged = self
            .staged
            .lock()
            .map_err(|_| MobileCaptureError::CaptureFailed {
                reason: "staged host lock poisoned".to_owned(),
            })?;
        Ok(SynchronizedMobileFrame {
            device,
            window: staged.window.clone(),
            revision,
            control_tree: staged.tree.clone(),
            png_bytes: staged.png_bytes.clone(),
            width: staged.width,
            height: staged.height,
            scale_factor: staged.tree.scale_factor,
            encoding: FrameEncoding::LosslessPng,
            capture_mode: CaptureMode::InProcess,
            audit_diagnostics: staged.audits.clone(),
        })
    }

    fn perform_action(
        &self,
        device: Device,
        revision: u64,
        request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError> {
        let mut staged = self.staged.lock().map_err(|_| {
            MobileCaptureError::ActionFailed("staged host lock poisoned".to_owned())
        })?;
        let Some(node) = staged.tree.nodes.iter_mut().find(|node| {
            node.id == request.target_id
                || node.author_id.as_deref() == Some(request.target_id.as_str())
        }) else {
            return Err(MobileCaptureError::ActionTargetNotFound(
                request.target_id.clone(),
            ));
        };

        match request.action {
            InProcessActionKind::Click | InProcessActionKind::Activate => {
                node.selected = Some(true);
            }
            InProcessActionKind::TypeText => {
                node.value.clone_from(&request.text);
                if node.sensitive {
                    node.redacted_value = false;
                }
            }
            InProcessActionKind::Toggle => {
                node.checked = Some(!node.checked.unwrap_or(false));
            }
            InProcessActionKind::Scroll => {
                if !node.sensitive {
                    let dx = request.scroll_dx.unwrap_or(0.0);
                    let dy = request.scroll_dy.unwrap_or(0.0);
                    node.value = Some(format!("scroll:{dx},{dy}"));
                }
            }
        }

        Ok(InProcessActionReceipt {
            device,
            target_id: request.target_id.clone(),
            action: request.action,
            applied: true,
            revision,
            focus_preserved: true,
            error: None,
        })
    }
}

struct StagedExternalBridge {
    tree: MobileControlTree,
    png_bytes: Vec<u8>,
    width: u32,
    height: u32,
}

impl ExternalAdapterBridge for StagedExternalBridge {
    fn capture(
        &mut self,
        spec: &ExternalAdapterSpec,
        _target_id: &str,
        revision: u64,
        _request: &MobileCaptureRequest,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError> {
        let encoding = if spec.supports_lossless_png {
            FrameEncoding::LosslessPng
        } else {
            FrameEncoding::LossyObservationStream
        };
        Ok(SynchronizedMobileFrame {
            device: spec.device_kind,
            window: self.tree.window.clone(),
            revision,
            control_tree: self.tree.clone(),
            png_bytes: self.png_bytes.clone(),
            width: self.width,
            height: self.height,
            scale_factor: self.tree.scale_factor,
            encoding,
            capture_mode: CaptureMode::ExternalAdapter(spec.kind),
            audit_diagnostics: Vec::new(),
        })
    }
}

struct FakeJsonMobileHost {
    device: Device,
    staged: StagedHostFrame,
    stream_running: bool,
    stream_ring: Option<BoundedFrameRing>,
    stream_dropped_frames: u64,
}

impl FakeJsonMobileHost {
    fn new(device: Device, staged: StagedHostFrame) -> Self {
        Self {
            device,
            staged,
            stream_running: false,
            stream_ring: None,
            stream_dropped_frames: 0,
        }
    }

    fn dispatch_command_json(&mut self, command_json: &str) -> Result<String, MobileCaptureError> {
        let value: Value = serde_json::from_str(command_json).map_err(|err| {
            MobileCaptureError::CaptureFailed {
                reason: format!("invalid command JSON: {err}"),
            }
        })?;
        let command = InProcessCommand::from_json_value(&value)?;
        let response = match command {
            InProcessCommand::CaptureControlTree { window } => {
                self.handle_capture_control_tree(&window)
            }
            InProcessCommand::CaptureLosslessPng { window } => {
                self.handle_capture_lossless_png(&window)
            }
            InProcessCommand::CaptureSynchronizedFrame {
                window,
                revision,
                include_accessibility_audit,
            } => self.handle_capture_synchronized_frame(
                &window,
                revision,
                include_accessibility_audit,
            ),
            InProcessCommand::PerformAction { revision, request } => {
                self.handle_perform_action(revision, &request)
            }
            InProcessCommand::StartLiveStream {
                window,
                max_fps,
                max_buffered_frames,
                max_frame_bytes,
            } => self.handle_start_live_stream(
                &window,
                max_fps,
                max_buffered_frames,
                max_frame_bytes,
            )?,
            InProcessCommand::DrainLiveStream => self.handle_drain_live_stream(),
            InProcessCommand::StopLiveStream => self.handle_stop_live_stream(),
        };
        Ok(response.to_string())
    }

    fn handle_capture_control_tree(&self, window: &str) -> Value {
        if window == self.staged.window {
            json!({
                "ok": true,
                "control_tree": self.staged.tree.to_json_value(),
            })
        } else {
            json!({ "ok": false, "error": format!("unknown window '{window}'") })
        }
    }

    fn handle_capture_lossless_png(&self, window: &str) -> Value {
        if window == self.staged.window {
            json!({
                "ok": true,
                "png_base64": encode_base64(&self.staged.png_bytes),
                "width": self.staged.width,
                "height": self.staged.height,
                "encoding": FrameEncoding::LosslessPng.wire_str(),
            })
        } else {
            json!({ "ok": false, "error": format!("unknown window '{window}'") })
        }
    }

    fn handle_capture_synchronized_frame(
        &self,
        window: &str,
        revision: u64,
        include_accessibility_audit: bool,
    ) -> Value {
        let audits: Vec<Value> = if include_accessibility_audit {
            self.staged
                .audits
                .iter()
                .map(AccessibilityAuditDiagnostic::to_json_value)
                .collect()
        } else {
            Vec::new()
        };
        json!({
            "ok": true,
            "frame": {
                "device": self.device.as_str(),
                "window": window,
                "revision": revision,
                "width": self.staged.width,
                "height": self.staged.height,
                "scale_factor": self.staged.tree.scale_factor,
                "encoding": FrameEncoding::LosslessPng.wire_str(),
                "assertion_eligible": true,
                "control_tree": self.staged.tree.to_json_value(),
                "png_base64": encode_base64(&self.staged.png_bytes),
                "audit_diagnostics": audits,
            }
        })
    }

    fn handle_perform_action(&mut self, revision: u64, request: &InProcessActionRequest) -> Value {
        let Some(node) = self.staged.tree.nodes.iter_mut().find(|node| {
            node.id == request.target_id
                || node.author_id.as_deref() == Some(request.target_id.as_str())
        }) else {
            return json!({
                "ok": false,
                "error": format!("target '{}' not found", request.target_id),
            });
        };
        match request.action {
            InProcessActionKind::Click | InProcessActionKind::Activate => {
                node.selected = Some(true);
            }
            InProcessActionKind::TypeText => {
                node.value.clone_from(&request.text);
                if node.sensitive {
                    node.redacted_value = false;
                }
            }
            InProcessActionKind::Toggle => {
                node.checked = Some(!node.checked.unwrap_or(false));
            }
            InProcessActionKind::Scroll => {
                if !node.sensitive {
                    let dx = request.scroll_dx.unwrap_or(0.0);
                    let dy = request.scroll_dy.unwrap_or(0.0);
                    node.value = Some(format!("scroll:{dx},{dy}"));
                }
            }
        }
        json!({
            "ok": true,
            "receipt": {
                "device": self.device.as_str(),
                "target_id": request.target_id,
                "action": request.action.as_str(),
                "applied": true,
                "revision": revision,
                "focus_preserved": true,
                "error": Value::Null,
            }
        })
    }

    fn handle_start_live_stream(
        &mut self,
        window: &str,
        max_fps: u32,
        max_buffered_frames: usize,
        max_frame_bytes: usize,
    ) -> Result<Value, MobileCaptureError> {
        if window == self.staged.window {
            let config = LiveStreamConfig::default()
                .with_max_fps(max_fps)
                .with_max_buffered_frames(max_buffered_frames)
                .with_max_frame_bytes(max_frame_bytes);
            let mut ring = BoundedFrameRing::new(config)?;
            for seq in 0..4_u64 {
                let _ = ring.push(LiveFramePacket {
                    sequence: seq,
                    timestamp_ms: seq * 100,
                    width: 320,
                    height: 640,
                    encoding: FrameEncoding::LossyObservationStream,
                    purpose: FramePurpose::LiveObservation,
                    payload: vec![u8::try_from(seq).expect("seq fits u8"); 16],
                });
            }
            self.stream_dropped_frames = ring.dropped_frames();
            self.stream_ring = Some(ring);
            self.stream_running = true;
            Ok(json!({
                "ok": true,
                "running": true,
                "dropped_frames": 0,
            }))
        } else {
            Ok(json!({ "ok": false, "error": format!("unknown window '{window}'") }))
        }
    }

    fn handle_drain_live_stream(&mut self) -> Value {
        let mut frames = Vec::new();
        if let Some(ring) = self.stream_ring.as_mut() {
            while let Some(packet) = ring.pop() {
                frames.push(json!({
                    "sequence": packet.sequence,
                    "timestamp_ms": packet.timestamp_ms,
                    "width": packet.width,
                    "height": packet.height,
                    "encoding": packet.encoding.wire_str(),
                    "assertion_eligible": false,
                    "payload_base64": encode_base64(&packet.payload),
                }));
            }
        }
        json!({
            "ok": true,
            "running": self.stream_running,
            "dropped_frames": self.stream_dropped_frames,
            "frames": frames,
        })
    }

    fn handle_stop_live_stream(&mut self) -> Value {
        self.stream_running = false;
        self.stream_ring = None;
        json!({
            "ok": true,
            "running": false,
            "dropped_frames": self.stream_dropped_frames,
        })
    }
}

/// In-process Rust driver backed by `foundation_mobile::capture`.
#[derive(Default)]
pub(crate) struct RustMobileCaptureDriver {
    in_process_providers: BTreeMap<&'static str, InProcessMobileProvider>,
    external_registry: ExternalAdapterRegistry,
}

impl MobileCaptureProtocol for RustMobileCaptureDriver {
    fn stage_in_process_host(&mut self, device: Device, staged: StagedHostFrame) {
        let provider = InProcessMobileProvider::new(
            device,
            Box::new(StagedInProcessBridge {
                staged: Mutex::new(staged),
            }),
        );
        self.in_process_providers.insert(device.as_str(), provider);
    }

    fn capture_in_process(
        &mut self,
        device: Device,
        target_id: &str,
        config: InProcessCaptureConfig,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError> {
        let provider = self
            .in_process_providers
            .get_mut(device.as_str())
            .ok_or_else(|| MobileCaptureError::CaptureFailed {
                reason: format!("no staged in-process host for {}", device.as_str()),
            })?;
        let request = MobileCaptureRequest::visual_assertion(target_id).with_config(config);
        provider.capture_synchronized(&request)
    }

    fn perform_in_process_action(
        &mut self,
        device: Device,
        request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError> {
        let provider = self
            .in_process_providers
            .get(device.as_str())
            .ok_or_else(|| {
                MobileCaptureError::ActionFailed(format!(
                    "no staged in-process host for {}",
                    device.as_str()
                ))
            })?;
        provider.perform_action(request)
    }

    fn round_trip_action_request_json(
        &mut self,
        request: &InProcessActionRequest,
    ) -> Result<(Value, InProcessActionRequest), MobileCaptureError> {
        let wire = request.to_json_value();
        let parsed = InProcessActionRequest::from_json_value(&wire)?;
        Ok((wire, parsed))
    }

    fn round_trip_action_receipt_json(
        &mut self,
        receipt: &InProcessActionReceipt,
    ) -> Result<(Value, InProcessActionReceipt), MobileCaptureError> {
        let wire = receipt.to_json_value();
        let parsed = InProcessActionReceipt::from_json_value(&wire)?;
        Ok((wire, parsed))
    }

    fn perform_external_adapter_action(
        &mut self,
        kind: ExternalAdapterKind,
        target_id: &str,
        request: &InProcessActionRequest,
    ) -> Result<InProcessActionReceipt, MobileCaptureError> {
        let dummy_tree = MobileControlTree {
            device: kind.device_kind(),
            window: "action-window".to_owned(),
            scale_factor: 2.0,
            nodes: Vec::new(),
            focus_order: Vec::new(),
        };
        let bridge = Box::new(StagedExternalBridge {
            tree: dummy_tree,
            png_bytes: Vec::new(),
            width: 1,
            height: 1,
        });
        let provider =
            ExternalAdapterProvider::new(kind, target_id, &self.external_registry, bridge)?;
        provider.perform_action(request)
    }

    fn validate_visual_assertion(
        &mut self,
        frame: &SynchronizedMobileFrame,
    ) -> Result<(), MobileCaptureError> {
        frame.validate_for_visual_assertion()
    }

    fn open_live_stream(
        &mut self,
        config: LiveStreamConfig,
    ) -> Result<BoundedFrameRing, MobileCaptureError> {
        BoundedFrameRing::new(config)
    }

    fn push_live_packet(
        &mut self,
        ring: &mut BoundedFrameRing,
        packet: LiveFramePacket,
    ) -> Result<(), MobileCaptureError> {
        ring.push(packet)
    }

    fn opt_in_external_adapter(&mut self, kind: ExternalAdapterKind) -> ExternalAdapterSpec {
        self.external_registry.opt_in_kind(kind);
        self.external_registry
            .get(kind)
            .cloned()
            .unwrap_or_else(|| kind.default_spec())
    }

    fn capture_with_external_adapter(
        &mut self,
        kind: ExternalAdapterKind,
        target_id: &str,
        tree: MobileControlTree,
        png_bytes: Vec<u8>,
        width: u32,
        height: u32,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError> {
        let bridge = Box::new(StagedExternalBridge {
            tree,
            png_bytes,
            width,
            height,
        });
        let mut provider =
            ExternalAdapterProvider::new(kind, target_id, &self.external_registry, bridge)?;
        let request = MobileCaptureRequest::visual_assertion(target_id);
        provider.capture_synchronized(&request)
    }

    fn start_external_live_stream(
        &mut self,
        kind: ExternalAdapterKind,
        target_id: &str,
        config: LiveStreamConfig,
    ) -> Result<BoundedFrameRing, MobileCaptureError> {
        let dummy_tree = MobileControlTree {
            device: kind.device_kind(),
            window: "stream-window".to_owned(),
            scale_factor: 2.0,
            nodes: Vec::new(),
            focus_order: Vec::new(),
        };
        let bridge = Box::new(StagedExternalBridge {
            tree: dummy_tree,
            png_bytes: Vec::new(),
            width: 1,
            height: 1,
        });
        let mut provider =
            ExternalAdapterProvider::new(kind, target_id, &self.external_registry, bridge)?;
        provider.start_live_stream(config)
    }

    fn stage_json_in_process_host(
        &mut self,
        device: Device,
        staged: StagedHostFrame,
        config: InProcessCaptureConfig,
    ) {
        let host = Mutex::new(FakeJsonMobileHost::new(device, staged));
        let bridge = JsonInProcessBridge::new(move |command_json| {
            let mut guard = host.lock().map_err(|_| MobileCaptureError::CaptureFailed {
                reason: "fake JSON mobile host lock poisoned".to_owned(),
            })?;
            guard.dispatch_command_json(command_json)
        })
        .with_config(config);
        let provider = InProcessMobileProvider::new(device, Box::new(bridge)).with_config(config);
        self.in_process_providers.insert(device.as_str(), provider);
    }

    fn capture_control_tree_in_process(
        &mut self,
        device: Device,
        window: &str,
    ) -> Result<MobileControlTree, MobileCaptureError> {
        let provider = self
            .in_process_providers
            .get(device.as_str())
            .ok_or_else(|| MobileCaptureError::CaptureFailed {
                reason: format!("no staged in-process host for {}", device.as_str()),
            })?;
        provider.capture_control_tree(window)
    }

    fn capture_lossless_png_in_process(
        &mut self,
        device: Device,
        window: &str,
    ) -> Result<Vec<u8>, MobileCaptureError> {
        let provider = self
            .in_process_providers
            .get(device.as_str())
            .ok_or_else(|| MobileCaptureError::CaptureFailed {
                reason: format!("no staged in-process host for {}", device.as_str()),
            })?;
        provider.capture_lossless_png(window)
    }

    fn start_remote_live_stream_in_process(
        &mut self,
        device: Device,
        window: &str,
        config: LiveStreamConfig,
    ) -> Result<LiveStreamStatus, MobileCaptureError> {
        let provider = self
            .in_process_providers
            .get(device.as_str())
            .ok_or_else(|| MobileCaptureError::CaptureFailed {
                reason: format!("no staged in-process host for {}", device.as_str()),
            })?;
        provider.start_remote_live_stream(window, config)
    }

    fn drain_remote_live_stream_in_process(
        &mut self,
        device: Device,
    ) -> Result<LiveStreamBatch, MobileCaptureError> {
        let provider = self
            .in_process_providers
            .get(device.as_str())
            .ok_or_else(|| MobileCaptureError::CaptureFailed {
                reason: format!("no staged in-process host for {}", device.as_str()),
            })?;
        provider.drain_remote_live_stream()
    }

    fn stop_remote_live_stream_in_process(
        &mut self,
        device: Device,
    ) -> Result<LiveStreamStatus, MobileCaptureError> {
        let provider = self
            .in_process_providers
            .get(device.as_str())
            .ok_or_else(|| MobileCaptureError::CaptureFailed {
                reason: format!("no staged in-process host for {}", device.as_str()),
            })?;
        provider.stop_remote_live_stream()
    }

    fn round_trip_in_process_command_json(
        &mut self,
        command: &InProcessCommand,
    ) -> Result<(Value, InProcessCommand), MobileCaptureError> {
        let wire = command.to_json_value();
        let parsed = InProcessCommand::from_json_value(&wire)?;
        Ok((wire, parsed))
    }
}
