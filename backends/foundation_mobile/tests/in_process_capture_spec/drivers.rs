//! Concrete Rust protocol driver for the Story 12 mobile capture specification.
//!
//! Translates protocol calls directly to `foundation_mobile::capture` APIs.
//! Contains zero business assertions.

use std::collections::BTreeMap;

use foundation_mobile::capture::{
    BoundedFrameRing, CaptureMode, ExternalAdapterBridge, ExternalAdapterKind,
    ExternalAdapterProvider, ExternalAdapterRegistry, ExternalAdapterSpec, FrameEncoding,
    InProcessCaptureBridge, InProcessCaptureConfig, InProcessMobileProvider, LiveFramePacket,
    LiveStreamConfig, MobileCaptureError, MobileCaptureProvider, MobileCaptureRequest,
    SynchronizedMobileFrame,
};
use foundation_mobile::inspection::{Device, MobileControlTree};

use crate::protocol::{MobileCaptureProtocol, StagedHostFrame};

struct StagedInProcessBridge {
    staged: StagedHostFrame,
}

impl InProcessCaptureBridge for StagedInProcessBridge {
    fn capture(
        &mut self,
        device: Device,
        revision: u64,
        _request: &MobileCaptureRequest,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError> {
        Ok(SynchronizedMobileFrame {
            device,
            window: self.staged.window.clone(),
            revision,
            control_tree: self.staged.tree.clone(),
            png_bytes: self.staged.png_bytes.clone(),
            width: self.staged.width,
            height: self.staged.height,
            scale_factor: self.staged.tree.scale_factor,
            encoding: FrameEncoding::LosslessPng,
            capture_mode: CaptureMode::InProcess,
            audit_diagnostics: self.staged.audits.clone(),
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

/// In-process Rust driver backed by `foundation_mobile::capture`.
#[derive(Default)]
pub(crate) struct RustMobileCaptureDriver {
    staged_hosts: BTreeMap<&'static str, StagedHostFrame>,
    external_registry: ExternalAdapterRegistry,
}

impl MobileCaptureProtocol for RustMobileCaptureDriver {
    fn stage_in_process_host(&mut self, device: Device, staged: StagedHostFrame) {
        self.staged_hosts.insert(device.as_str(), staged);
    }

    fn capture_in_process(
        &mut self,
        device: Device,
        target_id: &str,
        config: InProcessCaptureConfig,
    ) -> Result<SynchronizedMobileFrame, MobileCaptureError> {
        let staged = self
            .staged_hosts
            .get(device.as_str())
            .cloned()
            .ok_or_else(|| MobileCaptureError::CaptureFailed {
                reason: format!("no staged in-process host for {}", device.as_str()),
            })?;
        let mut provider =
            InProcessMobileProvider::new(device, Box::new(StagedInProcessBridge { staged }));
        let request = MobileCaptureRequest::visual_assertion(target_id).with_config(config);
        provider.capture_synchronized(&request)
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
}
