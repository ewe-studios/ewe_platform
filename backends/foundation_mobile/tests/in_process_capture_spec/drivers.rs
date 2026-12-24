//! Concrete Rust protocol driver for the Story 12 mobile capture specification.
//!
//! Translates protocol calls directly to `foundation_mobile::capture` APIs.
//! Contains zero business assertions.

use std::{collections::BTreeMap, sync::Mutex};

use foundation_mobile::capture::{
    BoundedFrameRing, CaptureMode, ExternalAdapterBridge, ExternalAdapterKind,
    ExternalAdapterProvider, ExternalAdapterRegistry, ExternalAdapterSpec, FrameEncoding,
    InProcessActionKind, InProcessActionReceipt, InProcessActionRequest, InProcessCaptureBridge,
    InProcessCaptureConfig, InProcessMobileProvider, LiveFramePacket, LiveStreamConfig,
    MobileCaptureError, MobileCaptureProvider, MobileCaptureRequest, SynchronizedMobileFrame,
};
use foundation_mobile::inspection::{Device, MobileControlTree};
use serde_json::Value;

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
}
