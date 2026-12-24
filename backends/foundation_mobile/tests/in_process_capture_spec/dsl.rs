//! Domain-specific language (DSL) for Story 12 mobile capture and streaming scenarios.
//!
//! Constructs domain inputs, invokes protocol operations, and owns every business assertion.

use std::io::Cursor;

use foundation_inspect::window::Bounds;
use foundation_mobile::capture::{
    AccessibilityAuditDiagnostic, AccessibilityAuditSeverity, BoundedFrameRing, CaptureMode,
    ExternalAdapterKind, ExternalAdapterSpec, FrameEncoding, FramePurpose, InProcessActionKind,
    InProcessActionReceipt, InProcessActionRequest, InProcessCaptureConfig, InProcessCommand,
    LiveFramePacket, LiveStreamBatch, LiveStreamConfig, LiveStreamStatus, MobileCaptureError,
    StreamDropPolicy, SynchronizedMobileFrame,
};
use foundation_mobile::inspection::{
    Device, MobileActionKind, MobileControlNode, MobileControlTree,
};
use image::{ImageFormat, Rgb, RgbImage};
use serde_json::Value;

use crate::protocol::{MobileCaptureProtocol, StagedHostFrame};

/// Domain-specific language wrapper over [`MobileCaptureProtocol`].
pub(crate) struct MobileCaptureDsl<'a, P> {
    driver: &'a mut P,
    ios_frame: Option<SynchronizedMobileFrame>,
    android_frame: Option<SynchronizedMobileFrame>,
    last_validation: Option<Result<(), MobileCaptureError>>,
    ring: Option<BoundedFrameRing>,
    last_push_error: Option<MobileCaptureError>,
    adapter_specs: Vec<ExternalAdapterSpec>,
    external_results: Vec<(
        ExternalAdapterKind,
        Result<SynchronizedMobileFrame, MobileCaptureError>,
    )>,
    external_stream_result: Option<Result<BoundedFrameRing, MobileCaptureError>>,
    ios_action_receipts: Vec<InProcessActionReceipt>,
    android_action_receipts: Vec<InProcessActionReceipt>,
    secret_input: String,
    before_frames: Vec<SynchronizedMobileFrame>,
    after_frames: Vec<SynchronizedMobileFrame>,
    staged_requests: Vec<InProcessActionRequest>,
    staged_receipts: Vec<InProcessActionReceipt>,
    round_tripped_requests: Vec<(Value, InProcessActionRequest)>,
    round_tripped_receipts: Vec<(Value, InProcessActionReceipt)>,
    empty_target_error: Option<MobileCaptureError>,
    missing_target_error: Option<MobileCaptureError>,
    missing_text_error: Option<MobileCaptureError>,
    external_action_error: Option<MobileCaptureError>,
    standalone_trees: Vec<MobileControlTree>,
    standalone_pngs: Vec<Vec<u8>>,
    stream_start_statuses: Vec<LiveStreamStatus>,
    stream_batches: Vec<LiveStreamBatch>,
    stream_stop_statuses: Vec<LiveStreamStatus>,
    invalid_png_error: Option<MobileCaptureError>,
    oversized_png_error: Option<MobileCaptureError>,
    staged_commands: Vec<InProcessCommand>,
    round_tripped_commands: Vec<(Value, InProcessCommand)>,
}

impl<'a, P: MobileCaptureProtocol> MobileCaptureDsl<'a, P> {
    pub(crate) fn new(driver: &'a mut P) -> Self {
        Self {
            driver,
            ios_frame: None,
            android_frame: None,
            last_validation: None,
            ring: None,
            last_push_error: None,
            adapter_specs: Vec::new(),
            external_results: Vec::new(),
            external_stream_result: None,
            ios_action_receipts: Vec::new(),
            android_action_receipts: Vec::new(),
            secret_input: String::new(),
            before_frames: Vec::new(),
            after_frames: Vec::new(),
            staged_requests: Vec::new(),
            staged_receipts: Vec::new(),
            round_tripped_requests: Vec::new(),
            round_tripped_receipts: Vec::new(),
            empty_target_error: None,
            missing_target_error: None,
            missing_text_error: None,
            external_action_error: None,
            standalone_trees: Vec::new(),
            standalone_pngs: Vec::new(),
            stream_start_statuses: Vec::new(),
            stream_batches: Vec::new(),
            stream_stop_statuses: Vec::new(),
            invalid_png_error: None,
            oversized_png_error: None,
            staged_commands: Vec::new(),
            round_tripped_commands: Vec::new(),
        }
    }

    pub(crate) fn given_running_ios_and_android_apps_with_password_fields(&mut self) {
        let ios_png = encode_solid_png(390, 844, [240, 244, 248]);
        let ios_tree = sample_tree_with_password(Device::Ios, "ios-login-scene", 3.0);
        self.driver.stage_in_process_host(
            Device::Ios,
            StagedHostFrame {
                window: "ios-login-scene".to_owned(),
                tree: ios_tree,
                png_bytes: ios_png,
                width: 390,
                height: 844,
                audits: Vec::new(),
            },
        );

        let android_png = encode_solid_png(1080, 2400, [245, 245, 245]);
        let android_tree = sample_tree_with_password(Device::Android, "LoginActivity", 2.75);
        self.driver.stage_in_process_host(
            Device::Android,
            StagedHostFrame {
                window: "LoginActivity".to_owned(),
                tree: android_tree,
                png_bytes: android_png,
                width: 1080,
                height: 2400,
                audits: Vec::new(),
            },
        );
    }

    #[track_caller]
    pub(crate) fn when_i_capture_synchronized_frames_in_process(&mut self) {
        let config = InProcessCaptureConfig::default();
        self.ios_frame = Some(
            self.driver
                .capture_in_process(Device::Ios, "ios-session-01", config)
                .expect("capture synchronized iOS frame"),
        );
        self.android_frame = Some(
            self.driver
                .capture_in_process(Device::Android, "android-session-01", config)
                .expect("capture synchronized Android frame"),
        );
    }

    #[track_caller]
    pub(crate) fn then_both_platforms_return_lossless_png_and_redacted_trees(&mut self) {
        let ios = self.ios_frame.as_ref().expect("iOS frame recorded");
        let android = self.android_frame.as_ref().expect("Android frame recorded");

        for frame in [ios, android] {
            assert_eq!(frame.capture_mode, CaptureMode::InProcess);
            assert_eq!(frame.encoding, FrameEncoding::LosslessPng);
            assert!(frame.png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
            assert_eq!(self.driver.validate_visual_assertion(frame), Ok(()));

            let password = frame
                .control_tree
                .nodes
                .iter()
                .find(|node| node.id == "password-input")
                .expect("password control exists");
            assert!(password.sensitive);
            assert!(password.redacted_value);
            assert_eq!(password.value, None);
        }
    }

    pub(crate) fn given_a_lossless_and_a_lossy_mobile_frame(&mut self) {
        let png = encode_solid_png(64, 64, [12, 34, 56]);
        let mut tree = sample_tree_with_password(Device::Ios, "ios-main", 2.0);
        tree.redact_sensitive();

        self.ios_frame = Some(SynchronizedMobileFrame {
            device: Device::Ios,
            window: "ios-main".to_owned(),
            revision: 1,
            control_tree: tree.clone(),
            png_bytes: png,
            width: 64,
            height: 64,
            scale_factor: 2.0,
            encoding: FrameEncoding::LosslessPng,
            capture_mode: CaptureMode::InProcess,
            audit_diagnostics: Vec::new(),
        });

        self.android_frame = Some(SynchronizedMobileFrame {
            device: Device::Android,
            window: "android-main".to_owned(),
            revision: 2,
            control_tree: MobileControlTree {
                device: Device::Android,
                window: "android-main".to_owned(),
                ..tree
            },
            png_bytes: vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10],
            width: 64,
            height: 64,
            scale_factor: 2.0,
            encoding: FrameEncoding::LossyObservationStream,
            capture_mode: CaptureMode::InProcess,
            audit_diagnostics: Vec::new(),
        });
    }

    #[track_caller]
    pub(crate) fn when_i_validate_frames_for_visual_assertions(&mut self) {
        let lossless = self.ios_frame.as_ref().expect("lossless frame staged");
        assert_eq!(self.driver.validate_visual_assertion(lossless), Ok(()));

        let lossy = self.android_frame.as_ref().expect("lossy frame staged");
        self.last_validation = Some(self.driver.validate_visual_assertion(lossy));
    }

    #[track_caller]
    pub(crate) fn then_lossless_png_is_accepted_and_lossy_stream_is_rejected(&mut self) {
        assert_eq!(
            self.last_validation,
            Some(Err(MobileCaptureError::LossyFrameRejectedForAssertion))
        );
    }

    #[track_caller]
    pub(crate) fn given_a_bounded_live_stream_ring(
        &mut self,
        max_buffered_frames: usize,
        max_frame_bytes: usize,
    ) {
        let config = LiveStreamConfig::default()
            .with_max_fps(10)
            .with_max_buffered_frames(max_buffered_frames)
            .with_max_frame_bytes(max_frame_bytes)
            .with_drop_policy(StreamDropPolicy::DropOldest);
        self.ring = Some(
            self.driver
                .open_live_stream(config)
                .expect("open bounded live stream ring"),
        );
    }

    #[track_caller]
    pub(crate) fn when_four_frames_and_one_oversized_frame_arrive(&mut self) {
        let ring = self.ring.as_mut().expect("ring opened");
        for seq in 0..4_u64 {
            let packet = LiveFramePacket {
                sequence: seq,
                timestamp_ms: seq * 100,
                width: 320,
                height: 640,
                encoding: FrameEncoding::LossyObservationStream,
                purpose: FramePurpose::LiveObservation,
                payload: vec![u8::try_from(seq).expect("seq fits u8"); 32],
            };
            assert!(!packet.is_assertion_eligible());
            assert_eq!(
                packet.reject_for_visual_assertion(),
                Err(MobileCaptureError::LossyFrameRejectedForAssertion)
            );
            self.driver
                .push_live_packet(ring, packet)
                .expect("push within-limit observation frame");
        }

        let oversized = LiveFramePacket {
            sequence: 4,
            timestamp_ms: 400,
            width: 320,
            height: 640,
            encoding: FrameEncoding::LossyObservationStream,
            purpose: FramePurpose::LiveObservation,
            payload: vec![0xAA; 128],
        };
        self.last_push_error = self.driver.push_live_packet(ring, oversized).err();
    }

    #[track_caller]
    pub(crate) fn then_ring_keeps_newest_frames_counts_drops_and_rejects_oversized(&mut self) {
        let ring = self.ring.as_mut().expect("ring opened");
        assert_eq!(ring.len(), 2);
        assert_eq!(ring.dropped_frames(), 2);
        assert_eq!(
            ring.pop().map(|packet| packet.sequence),
            Some(2),
            "oldest retained frame should be sequence 2"
        );
        assert_eq!(
            ring.pop().map(|packet| packet.sequence),
            Some(3),
            "newest retained frame should be sequence 3"
        );
        assert_eq!(
            self.last_push_error,
            Some(MobileCaptureError::FrameExceedsByteLimit {
                actual: 128,
                max: 64,
            })
        );
    }

    pub(crate) fn given_opted_in_external_mobile_adapters(&mut self) {
        for kind in [
            ExternalAdapterKind::IosSimctl,
            ExternalAdapterKind::AndroidDadbScreencap,
            ExternalAdapterKind::AndroidScrcpyServer,
        ] {
            let spec = self.driver.opt_in_external_adapter(kind);
            self.adapter_specs.push(spec);
        }
    }

    pub(crate) fn when_i_invoke_external_adapters_for_assertions_and_streaming(&mut self) {
        let png = encode_solid_png(16, 16, [20, 40, 60]);

        let mut ios_tree = sample_tree_with_password(Device::Ios, "sim-window", 2.0);
        ios_tree.redact_sensitive();
        let ios_result = self.driver.capture_with_external_adapter(
            ExternalAdapterKind::IosSimctl,
            "A1B2C3D4-E5F6-7890-ABCD-1234567890EF",
            ios_tree,
            png.clone(),
            16,
            16,
        );
        self.external_results
            .push((ExternalAdapterKind::IosSimctl, ios_result));

        let mut android_tree = sample_tree_with_password(Device::Android, "MainActivity", 2.0);
        android_tree.redact_sensitive();
        let dadb_result = self.driver.capture_with_external_adapter(
            ExternalAdapterKind::AndroidDadbScreencap,
            "emulator-5554",
            android_tree.clone(),
            png.clone(),
            16,
            16,
        );
        self.external_results
            .push((ExternalAdapterKind::AndroidDadbScreencap, dadb_result));

        let scrcpy_assertion = self.driver.capture_with_external_adapter(
            ExternalAdapterKind::AndroidScrcpyServer,
            "emulator-5554",
            android_tree,
            png,
            16,
            16,
        );
        self.external_results
            .push((ExternalAdapterKind::AndroidScrcpyServer, scrcpy_assertion));

        self.external_stream_result = Some(self.driver.start_external_live_stream(
            ExternalAdapterKind::AndroidScrcpyServer,
            "emulator-5554",
            LiveStreamConfig::default(),
        ));
    }

    #[track_caller]
    pub(crate) fn then_lossless_adapters_succeed_and_scrcpy_is_observation_only(&mut self) {
        let simctl = self
            .adapter_specs
            .iter()
            .find(|spec| spec.kind == ExternalAdapterKind::IosSimctl)
            .expect("IosSimctl spec");
        assert!(simctl.supports_lossless_png);
        assert!(!simctl.supports_live_stream);

        let dadb = self
            .adapter_specs
            .iter()
            .find(|spec| spec.kind == ExternalAdapterKind::AndroidDadbScreencap)
            .expect("AndroidDadbScreencap spec");
        assert!(dadb.supports_lossless_png);
        assert!(!dadb.supports_live_stream);

        let scrcpy = self
            .adapter_specs
            .iter()
            .find(|spec| spec.kind == ExternalAdapterKind::AndroidScrcpyServer)
            .expect("AndroidScrcpyServer spec");
        assert!(!scrcpy.supports_lossless_png);
        assert!(scrcpy.supports_live_stream);

        for (kind, result) in &self.external_results {
            match kind {
                ExternalAdapterKind::IosSimctl | ExternalAdapterKind::AndroidDadbScreencap => {
                    let frame = result
                        .as_ref()
                        .expect("lossless adapter should succeed for visual assertions");
                    assert_eq!(frame.capture_mode, CaptureMode::ExternalAdapter(*kind));
                    assert_eq!(frame.encoding, FrameEncoding::LosslessPng);
                }
                ExternalAdapterKind::AndroidScrcpyServer => {
                    assert_eq!(
                        result,
                        &Err(MobileCaptureError::LossyFrameRejectedForAssertion)
                    );
                }
                ExternalAdapterKind::IosXctestBridge | ExternalAdapterKind::IosPymobiledevice3 => {}
            }
        }

        assert!(
            self.external_stream_result
                .as_ref()
                .expect("scrcpy stream result")
                .is_ok(),
            "scrcpy-server should open a bounded live observation stream"
        );
    }

    pub(crate) fn given_ios_and_android_hosts_with_accessibility_audit_diagnostics(&mut self) {
        let ios_png = encode_solid_png(32, 32, [255, 255, 255]);
        let ios_tree = sample_tree_with_password(Device::Ios, "ios-audit-scene", 3.0);
        let ios_audits = vec![
            AccessibilityAuditDiagnostic::new(
                "hitRegion",
                AccessibilityAuditSeverity::Warning,
                Some("submit-btn".to_owned()),
                "Button hit region is smaller than 44 by 44 points",
            ),
            AccessibilityAuditDiagnostic::unavailable(
                "performAccessibilityAudit",
                "iOS 16 runtime does not provide performAccessibilityAudit",
            ),
        ];
        self.driver.stage_in_process_host(
            Device::Ios,
            StagedHostFrame {
                window: "ios-audit-scene".to_owned(),
                tree: ios_tree,
                png_bytes: ios_png,
                width: 32,
                height: 32,
                audits: ios_audits,
            },
        );

        let android_png = encode_solid_png(32, 32, [255, 255, 255]);
        let android_tree = sample_tree_with_password(Device::Android, "AuditActivity", 2.0);
        let android_audits = vec![AccessibilityAuditDiagnostic::new(
            "TouchTargetSizeCheck",
            AccessibilityAuditSeverity::Error,
            Some("submit-btn".to_owned()),
            "Touch target is smaller than 48 by 48 dp",
        )];
        self.driver.stage_in_process_host(
            Device::Android,
            StagedHostFrame {
                window: "AuditActivity".to_owned(),
                tree: android_tree,
                png_bytes: android_png,
                width: 32,
                height: 32,
                audits: android_audits,
            },
        );
    }

    #[track_caller]
    pub(crate) fn when_i_capture_with_accessibility_audit_enabled(&mut self) {
        let config = InProcessCaptureConfig::default().with_accessibility_audit(true);
        self.ios_frame = Some(
            self.driver
                .capture_in_process(Device::Ios, "ios-audit-01", config)
                .expect("capture iOS frame with audits"),
        );
        self.android_frame = Some(
            self.driver
                .capture_in_process(Device::Android, "android-audit-01", config)
                .expect("capture Android frame with audits"),
        );
    }

    #[track_caller]
    pub(crate) fn then_audit_diagnostics_attach_cleanly_and_control_trees_stay_valid(&mut self) {
        let ios = self.ios_frame.as_ref().expect("iOS frame");
        assert_eq!(ios.audit_diagnostics.len(), 2);
        assert_eq!(ios.audit_diagnostics[0].rule, "hitRegion");
        assert_eq!(
            ios.audit_diagnostics[1].severity,
            AccessibilityAuditSeverity::Unavailable
        );
        assert_eq!(ios.control_tree.nodes.len(), 3);
        assert_eq!(self.driver.validate_visual_assertion(ios), Ok(()));

        let android = self.android_frame.as_ref().expect("Android frame");
        assert_eq!(android.audit_diagnostics.len(), 1);
        assert_eq!(android.audit_diagnostics[0].rule, "TouchTargetSizeCheck");
        assert_eq!(
            android.audit_diagnostics[0].severity,
            AccessibilityAuditSeverity::Error
        );
        assert_eq!(android.control_tree.nodes.len(), 3);
        assert_eq!(self.driver.validate_visual_assertion(android), Ok(()));
    }

    pub(crate) fn given_interactive_ios_and_android_apps(&mut self) {
        "top-secret-password-99".clone_into(&mut self.secret_input);
        let ios_png = encode_solid_png(390, 844, [240, 244, 248]);
        let ios_tree = sample_interactive_tree(Device::Ios, "ios-login-scene", 3.0);
        self.driver.stage_in_process_host(
            Device::Ios,
            StagedHostFrame {
                window: "ios-login-scene".to_owned(),
                tree: ios_tree,
                png_bytes: ios_png,
                width: 390,
                height: 844,
                audits: Vec::new(),
            },
        );

        let android_png = encode_solid_png(1080, 2400, [245, 245, 245]);
        let android_tree = sample_interactive_tree(Device::Android, "LoginActivity", 2.75);
        self.driver.stage_in_process_host(
            Device::Android,
            StagedHostFrame {
                window: "LoginActivity".to_owned(),
                tree: android_tree,
                png_bytes: android_png,
                width: 1080,
                height: 2400,
                audits: Vec::new(),
            },
        );
    }

    #[track_caller]
    pub(crate) fn when_i_dispatch_click_type_text_and_toggle_actions_in_process(&mut self) {
        let requests = [
            InProcessActionRequest::type_text("password-input", self.secret_input.clone()),
            InProcessActionRequest::toggle("remember-toggle"),
            InProcessActionRequest::click("submit-btn"),
        ];

        assert!(
            !format!("{:?}", requests[0]).contains(&self.secret_input),
            "InProcessActionRequest Debug must redact typed text"
        );

        for request in &requests {
            let ios_receipt = self
                .driver
                .perform_in_process_action(Device::Ios, request)
                .expect("dispatch iOS in-process action");
            self.ios_action_receipts.push(ios_receipt);

            let android_receipt = self
                .driver
                .perform_in_process_action(Device::Android, request)
                .expect("dispatch Android in-process action");
            self.android_action_receipts.push(android_receipt);
        }
    }

    #[track_caller]
    pub(crate) fn then_receipts_increment_revision_and_contain_no_secret_plaintext(&mut self) {
        for (device, receipts) in [
            (Device::Ios, &self.ios_action_receipts),
            (Device::Android, &self.android_action_receipts),
        ] {
            assert_eq!(receipts.len(), 3);
            let expected_actions = [
                InProcessActionKind::TypeText,
                InProcessActionKind::Toggle,
                InProcessActionKind::Click,
            ];
            let mut last_revision = 0_u64;
            for (receipt, expected_action) in receipts.iter().zip(expected_actions) {
                assert_eq!(receipt.device, device);
                assert_eq!(receipt.action, expected_action);
                assert!(receipt.applied);
                assert!(receipt.focus_preserved);
                assert_eq!(receipt.error, None);
                assert!(receipt.revision > last_revision);
                last_revision = receipt.revision;

                let debug_text = format!("{receipt:?}");
                assert!(
                    !debug_text.contains(&self.secret_input),
                    "action receipt Debug must never contain secret plaintext"
                );
                let wire_json = receipt.to_json_value().to_string();
                assert!(
                    !wire_json.contains(&self.secret_input),
                    "action receipt JSON must never contain secret plaintext"
                );
            }
        }
    }

    #[track_caller]
    pub(crate) fn when_i_capture_before_perform_actions_and_capture_after(&mut self) {
        let config = InProcessCaptureConfig::default();
        for (device, session_id) in [
            (Device::Ios, "ios-before-after"),
            (Device::Android, "android-before-after"),
        ] {
            let before = self
                .driver
                .capture_in_process(device, session_id, config)
                .expect("capture before frame");
            self.before_frames.push(before);

            let _ = self
                .driver
                .perform_in_process_action(
                    device,
                    &InProcessActionRequest::type_text("password-input", self.secret_input.clone()),
                )
                .expect("type password in process");
            let _ = self
                .driver
                .perform_in_process_action(
                    device,
                    &InProcessActionRequest::toggle("remember-toggle"),
                )
                .expect("toggle remember switch in process");
            let _ = self
                .driver
                .perform_in_process_action(device, &InProcessActionRequest::click("submit-btn"))
                .expect("click submit button in process");

            let after = self
                .driver
                .capture_in_process(device, session_id, config)
                .expect("capture after frame");
            self.after_frames.push(after);
        }
    }

    #[track_caller]
    pub(crate) fn then_after_capture_shows_updated_controls_with_password_redacted(&mut self) {
        assert_eq!(self.before_frames.len(), 2);
        assert_eq!(self.after_frames.len(), 2);

        for (before, after) in self.before_frames.iter().zip(&self.after_frames) {
            assert_eq!(before.device, after.device);
            assert!(after.revision > before.revision);
            assert_eq!(self.driver.validate_visual_assertion(after), Ok(()));

            let before_toggle = before
                .control_tree
                .nodes
                .iter()
                .find(|node| node.id == "remember-toggle")
                .expect("before remember toggle");
            assert_eq!(before_toggle.checked, Some(false));

            let after_toggle = after
                .control_tree
                .nodes
                .iter()
                .find(|node| node.id == "remember-toggle")
                .expect("after remember toggle");
            assert_eq!(after_toggle.checked, Some(true));

            let after_submit = after
                .control_tree
                .nodes
                .iter()
                .find(|node| node.id == "submit-btn")
                .expect("after submit button");
            assert_eq!(after_submit.selected, Some(true));

            let after_password = after
                .control_tree
                .nodes
                .iter()
                .find(|node| node.id == "password-input")
                .expect("after password input");
            assert!(after_password.sensitive);
            assert!(after_password.redacted_value);
            assert_eq!(after_password.value, None);
            assert!(
                !after
                    .control_tree
                    .to_json_value()
                    .to_string()
                    .contains(&self.secret_input),
                "after control tree JSON must keep password redacted"
            );
        }
    }

    pub(crate) fn given_sample_action_requests_and_receipts(&mut self) {
        self.staged_requests = vec![
            InProcessActionRequest::click("submit-btn"),
            InProcessActionRequest::type_text("email-input", "owner@example.com"),
            InProcessActionRequest::toggle("remember-toggle"),
            InProcessActionRequest::activate("submit-btn"),
            InProcessActionRequest::scroll("feed-list", 0.0, -240.5),
        ];
        self.staged_receipts = vec![
            InProcessActionReceipt {
                device: Device::Ios,
                target_id: "submit-btn".to_owned(),
                action: InProcessActionKind::Click,
                applied: true,
                revision: 4,
                focus_preserved: true,
                error: None,
            },
            InProcessActionReceipt {
                device: Device::Android,
                target_id: "feed-list".to_owned(),
                action: InProcessActionKind::Scroll,
                applied: false,
                revision: 5,
                focus_preserved: false,
                error: Some("container reached end of scroll range".to_owned()),
            },
        ];
    }

    #[track_caller]
    pub(crate) fn when_i_round_trip_action_requests_and_receipts_as_json(&mut self) {
        for request in &self.staged_requests {
            let pair = self
                .driver
                .round_trip_action_request_json(request)
                .expect("round-trip InProcessActionRequest JSON");
            self.round_tripped_requests.push(pair);
        }
        for receipt in &self.staged_receipts {
            let pair = self
                .driver
                .round_trip_action_receipt_json(receipt)
                .expect("round-trip InProcessActionReceipt JSON");
            self.round_tripped_receipts.push(pair);
        }
    }

    #[track_caller]
    pub(crate) fn then_wire_json_keys_and_values_match_exact_schema(&mut self) {
        assert_eq!(
            self.round_tripped_requests.len(),
            self.staged_requests.len()
        );
        let expected_wire_actions = ["click", "type-text", "toggle", "activate", "scroll"];
        for ((original, (wire, parsed)), expected_action) in self
            .staged_requests
            .iter()
            .zip(&self.round_tripped_requests)
            .zip(expected_wire_actions)
        {
            assert_eq!(parsed, original);
            let obj = wire.as_object().expect("request wire JSON object");
            assert_eq!(
                obj.get("target_id").and_then(Value::as_str),
                Some(original.target_id.as_str())
            );
            assert_eq!(
                obj.get("action").and_then(Value::as_str),
                Some(expected_action)
            );
            if let Some(text) = &original.text {
                assert_eq!(obj.get("text").and_then(Value::as_str), Some(text.as_str()));
            }
            if let Some(dx) = original.scroll_dx {
                assert_eq!(obj.get("scroll_dx").and_then(Value::as_f64), Some(dx));
            }
            if let Some(dy) = original.scroll_dy {
                assert_eq!(obj.get("scroll_dy").and_then(Value::as_f64), Some(dy));
            }
        }

        assert_eq!(
            self.round_tripped_receipts.len(),
            self.staged_receipts.len()
        );
        for (original, (wire, parsed)) in self
            .staged_receipts
            .iter()
            .zip(&self.round_tripped_receipts)
        {
            assert_eq!(parsed, original);
            let obj = wire.as_object().expect("receipt wire JSON object");
            assert_eq!(
                obj.get("device").and_then(Value::as_str),
                Some(original.device.as_str())
            );
            assert_eq!(
                obj.get("target_id").and_then(Value::as_str),
                Some(original.target_id.as_str())
            );
            assert_eq!(
                obj.get("action").and_then(Value::as_str),
                Some(original.action.as_str())
            );
            assert_eq!(
                obj.get("applied").and_then(Value::as_bool),
                Some(original.applied)
            );
            assert_eq!(
                obj.get("revision").and_then(Value::as_u64),
                Some(original.revision)
            );
            assert_eq!(
                obj.get("focus_preserved").and_then(Value::as_bool),
                Some(original.focus_preserved)
            );
            assert_eq!(
                obj.get("error").and_then(Value::as_str),
                original.error.as_deref()
            );
        }
    }

    pub(crate) fn when_i_dispatch_invalid_and_missing_action_requests(&mut self) {
        self.empty_target_error = self
            .driver
            .perform_in_process_action(Device::Ios, &InProcessActionRequest::click("   "))
            .err();
        self.missing_target_error = self
            .driver
            .perform_in_process_action(
                Device::Android,
                &InProcessActionRequest::click("missing-control"),
            )
            .err();
        self.missing_text_error = self
            .driver
            .perform_in_process_action(
                Device::Ios,
                &InProcessActionRequest {
                    target_id: "password-input".to_owned(),
                    action: InProcessActionKind::TypeText,
                    text: None,
                    scroll_dx: None,
                    scroll_dy: None,
                },
            )
            .err();

        let _ = self
            .driver
            .opt_in_external_adapter(ExternalAdapterKind::IosSimctl);
        self.external_action_error = self
            .driver
            .perform_external_adapter_action(
                ExternalAdapterKind::IosSimctl,
                "A1B2C3D4-E5F6-7890-ABCD-1234567890EF",
                &InProcessActionRequest::click("submit-btn"),
            )
            .err();
    }

    #[track_caller]
    pub(crate) fn then_typed_mobile_capture_errors_are_returned(&mut self) {
        assert!(matches!(
            self.empty_target_error,
            Some(MobileCaptureError::InvalidTargetId { .. })
        ));
        assert_eq!(
            self.missing_target_error,
            Some(MobileCaptureError::ActionTargetNotFound(
                "missing-control".to_owned()
            ))
        );
        assert!(matches!(
            self.missing_text_error,
            Some(MobileCaptureError::ActionFailed(_))
        ));
        assert_eq!(
            self.external_action_error,
            Some(MobileCaptureError::ActionUnsupported)
        );
    }

    pub(crate) fn given_json_in_process_ios_and_android_hosts(&mut self) {
        "json-bridge-secret-42".clone_into(&mut self.secret_input);
        let config = InProcessCaptureConfig::default();

        let ios_png = encode_solid_png(64, 64, [10, 20, 30]);
        let ios_tree = sample_interactive_tree(Device::Ios, "ios-json-scene", 3.0);
        let ios_audits = vec![AccessibilityAuditDiagnostic::new(
            "hitRegion",
            AccessibilityAuditSeverity::Warning,
            Some("submit-btn".to_owned()),
            "Button hit region is smaller than 44 by 44 points",
        )];
        self.driver.stage_json_in_process_host(
            Device::Ios,
            StagedHostFrame {
                window: "ios-json-scene".to_owned(),
                tree: ios_tree,
                png_bytes: ios_png,
                width: 64,
                height: 64,
                audits: ios_audits,
            },
            config,
        );

        let android_png = encode_solid_png(64, 64, [30, 40, 50]);
        let android_tree = sample_interactive_tree(Device::Android, "JsonMainActivity", 2.0);
        let android_audits = vec![AccessibilityAuditDiagnostic::new(
            "TouchTargetSizeCheck",
            AccessibilityAuditSeverity::Error,
            Some("submit-btn".to_owned()),
            "Touch target is smaller than 48 by 48 dp",
        )];
        self.driver.stage_json_in_process_host(
            Device::Android,
            StagedHostFrame {
                window: "JsonMainActivity".to_owned(),
                tree: android_tree,
                png_bytes: android_png,
                width: 64,
                height: 64,
                audits: android_audits,
            },
            config,
        );
    }

    #[track_caller]
    pub(crate) fn when_i_exercise_all_seven_capabilities_through_json_bridge(&mut self) {
        let sync_config = InProcessCaptureConfig::default().with_accessibility_audit(true);
        let stream_config = LiveStreamConfig::default()
            .with_max_fps(10)
            .with_max_buffered_frames(2)
            .with_max_frame_bytes(1024);

        for (device, window) in [
            (Device::Ios, "ios-json-scene"),
            (Device::Android, "JsonMainActivity"),
        ] {
            let tree = self
                .driver
                .capture_control_tree_in_process(device, window)
                .expect("capture control tree over JSON bridge");
            self.standalone_trees.push(tree);

            let png = self
                .driver
                .capture_lossless_png_in_process(device, window)
                .expect("capture lossless PNG over JSON bridge");
            self.standalone_pngs.push(png);

            let before = self
                .driver
                .capture_in_process(device, window, sync_config)
                .expect("capture synchronized before frame over JSON bridge");
            self.before_frames.push(before);

            let type_receipt = self
                .driver
                .perform_in_process_action(
                    device,
                    &InProcessActionRequest::type_text("password-input", self.secret_input.clone()),
                )
                .expect("dispatch type-text over JSON bridge");
            let toggle_receipt = self
                .driver
                .perform_in_process_action(
                    device,
                    &InProcessActionRequest::toggle("remember-toggle"),
                )
                .expect("dispatch toggle over JSON bridge");
            let click_receipt = self
                .driver
                .perform_in_process_action(device, &InProcessActionRequest::click("submit-btn"))
                .expect("dispatch click over JSON bridge");
            match device {
                Device::Ios => {
                    self.ios_action_receipts
                        .extend([type_receipt, toggle_receipt, click_receipt]);
                }
                Device::Android => {
                    self.android_action_receipts.extend([
                        type_receipt,
                        toggle_receipt,
                        click_receipt,
                    ]);
                }
            }

            let after = self
                .driver
                .capture_in_process(device, window, sync_config)
                .expect("capture synchronized after frame over JSON bridge");
            self.after_frames.push(after);

            let started = self
                .driver
                .start_remote_live_stream_in_process(device, window, stream_config)
                .expect("start remote live stream over JSON bridge");
            self.stream_start_statuses.push(started);

            let batch = self
                .driver
                .drain_remote_live_stream_in_process(device)
                .expect("drain remote live stream over JSON bridge");
            self.stream_batches.push(batch);

            let stopped = self
                .driver
                .stop_remote_live_stream_in_process(device)
                .expect("stop remote live stream over JSON bridge");
            self.stream_stop_statuses.push(stopped);
        }
    }

    #[track_caller]
    pub(crate) fn then_all_seven_capabilities_succeed_with_invariants_enforced(&mut self) {
        assert_eq!(self.standalone_trees.len(), 2);
        for tree in &self.standalone_trees {
            let password = tree
                .nodes
                .iter()
                .find(|node| node.id == "password-input")
                .expect("password node");
            assert!(password.sensitive);
            assert!(password.redacted_value);
            assert_eq!(password.value, None);
        }

        assert_eq!(self.standalone_pngs.len(), 2);
        for png in &self.standalone_pngs {
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        }

        self.then_receipts_increment_revision_and_contain_no_secret_plaintext();
        self.then_after_capture_shows_updated_controls_with_password_redacted();

        for after in &self.after_frames {
            assert_eq!(after.audit_diagnostics.len(), 1);
        }

        assert_eq!(self.stream_start_statuses.len(), 2);
        assert_eq!(self.stream_batches.len(), 2);
        assert_eq!(self.stream_stop_statuses.len(), 2);
        for ((started, batch), stopped) in self
            .stream_start_statuses
            .iter()
            .zip(&self.stream_batches)
            .zip(&self.stream_stop_statuses)
        {
            assert!(started.running);
            assert_eq!(started.dropped_frames, 0);

            assert!(batch.running);
            assert_eq!(batch.dropped_frames, 2);
            assert_eq!(batch.frames.len(), 2);
            for packet in &batch.frames {
                assert!(!packet.is_assertion_eligible());
                assert_eq!(packet.purpose, FramePurpose::LiveObservation);
                assert_eq!(packet.encoding, FrameEncoding::LossyObservationStream);
                assert_eq!(
                    packet.reject_for_visual_assertion(),
                    Err(MobileCaptureError::LossyFrameRejectedForAssertion)
                );
            }

            assert!(!stopped.running);
            assert_eq!(stopped.dropped_frames, 2);
        }
    }

    pub(crate) fn given_json_hosts_with_invalid_and_oversized_png_payloads(&mut self) {
        let ios_tree = sample_tree_with_password(Device::Ios, "bad-png-scene", 2.0);
        self.driver.stage_json_in_process_host(
            Device::Ios,
            StagedHostFrame {
                window: "bad-png-scene".to_owned(),
                tree: ios_tree,
                png_bytes: vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10],
                width: 32,
                height: 32,
                audits: Vec::new(),
            },
            InProcessCaptureConfig::default(),
        );

        let android_tree = sample_tree_with_password(Device::Android, "OversizedActivity", 2.0);
        let valid_png = encode_solid_png(64, 64, [120, 130, 140]);
        self.driver.stage_json_in_process_host(
            Device::Android,
            StagedHostFrame {
                window: "OversizedActivity".to_owned(),
                tree: android_tree,
                png_bytes: valid_png,
                width: 64,
                height: 64,
                audits: Vec::new(),
            },
            InProcessCaptureConfig::default().with_max_png_bytes(32),
        );
    }

    pub(crate) fn when_i_capture_invalid_and_oversized_lossless_pngs(&mut self) {
        self.invalid_png_error = self
            .driver
            .capture_lossless_png_in_process(Device::Ios, "bad-png-scene")
            .err();
        self.oversized_png_error = self
            .driver
            .capture_lossless_png_in_process(Device::Android, "OversizedActivity")
            .err();
    }

    #[track_caller]
    pub(crate) fn then_invalid_and_oversized_pngs_are_rejected(&mut self) {
        assert!(matches!(
            self.invalid_png_error,
            Some(MobileCaptureError::InvalidPngHeader { .. })
        ));
        assert!(matches!(
            self.oversized_png_error,
            Some(MobileCaptureError::FrameExceedsByteLimit { max: 32, .. })
        ));
    }

    pub(crate) fn given_all_seven_in_process_wire_commands(&mut self) {
        self.staged_commands = vec![
            InProcessCommand::CaptureControlTree {
                window: "MainWindow".to_owned(),
            },
            InProcessCommand::CaptureLosslessPng {
                window: "MainWindow".to_owned(),
            },
            InProcessCommand::CaptureSynchronizedFrame {
                window: "MainWindow".to_owned(),
                revision: 7,
                include_accessibility_audit: true,
            },
            InProcessCommand::PerformAction {
                revision: 8,
                request: InProcessActionRequest::type_text("email-input", "owner@example.com"),
            },
            InProcessCommand::StartLiveStream {
                window: "MainWindow".to_owned(),
                max_fps: 10,
                max_buffered_frames: 2,
                max_frame_bytes: 2_097_152,
            },
            InProcessCommand::DrainLiveStream,
            InProcessCommand::StopLiveStream,
        ];
    }

    #[track_caller]
    pub(crate) fn when_i_round_trip_all_in_process_commands_as_json(&mut self) {
        for command in &self.staged_commands {
            let pair = self
                .driver
                .round_trip_in_process_command_json(command)
                .expect("round-trip InProcessCommand JSON");
            self.round_tripped_commands.push(pair);
        }
    }

    #[track_caller]
    pub(crate) fn then_in_process_command_wire_json_matches_swift_and_kotlin_schema(&mut self) {
        assert_eq!(
            self.round_tripped_commands.len(),
            self.staged_commands.len()
        );
        let expected_names = [
            "capture-control-tree",
            "capture-lossless-png",
            "capture-synchronized-frame",
            "perform-action",
            "start-live-stream",
            "drain-live-stream",
            "stop-live-stream",
        ];
        for ((original, (wire, parsed)), expected_name) in self
            .staged_commands
            .iter()
            .zip(&self.round_tripped_commands)
            .zip(expected_names)
        {
            assert_eq!(parsed, original);
            let obj = wire.as_object().expect("command JSON object");
            assert_eq!(
                obj.get("command").and_then(Value::as_str),
                Some(expected_name)
            );
        }
    }
}

fn encode_solid_png(width: u32, height: u32, color: [u8; 3]) -> Vec<u8> {
    let mut img = RgbImage::new(width, height);
    for pixel in img.pixels_mut() {
        *pixel = Rgb(color);
    }
    let mut bytes = Vec::new();
    img.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("encode lossless PNG");
    bytes
}

fn sample_tree_with_password(device: Device, window: &str, scale_factor: f64) -> MobileControlTree {
    MobileControlTree {
        device,
        window: window.to_owned(),
        scale_factor,
        nodes: vec![
            MobileControlNode {
                id: "root".to_owned(),
                parent_id: None,
                author_id: Some("login-screen".to_owned()),
                accessible_label: Some("Sign In".to_owned()),
                role: "window".to_owned(),
                enabled: Some(true),
                selected: None,
                checked: None,
                expanded: None,
                focused: None,
                hidden: false,
                sensitive: false,
                value: None,
                redacted_value: false,
                bounds: Some(Bounds {
                    x: 0.0,
                    y: 0.0,
                    width: 390.0,
                    height: 844.0,
                }),
                supported_actions: Vec::new(),
            },
            MobileControlNode {
                id: "password-input".to_owned(),
                parent_id: Some("root".to_owned()),
                author_id: Some("password-field".to_owned()),
                accessible_label: Some("Password".to_owned()),
                role: "secure-text-field".to_owned(),
                enabled: Some(true),
                selected: None,
                checked: None,
                expanded: None,
                focused: Some(true),
                hidden: false,
                sensitive: true,
                value: Some("super-secret-password".to_owned()),
                redacted_value: false,
                bounds: Some(Bounds {
                    x: 24.0,
                    y: 200.0,
                    width: 342.0,
                    height: 48.0,
                }),
                supported_actions: vec![MobileActionKind::TypeText],
            },
            MobileControlNode {
                id: "submit-btn".to_owned(),
                parent_id: Some("root".to_owned()),
                author_id: Some("submit-button".to_owned()),
                accessible_label: Some("Continue".to_owned()),
                role: "button".to_owned(),
                enabled: Some(true),
                selected: None,
                checked: None,
                expanded: None,
                focused: None,
                hidden: false,
                sensitive: false,
                value: None,
                redacted_value: false,
                bounds: Some(Bounds {
                    x: 24.0,
                    y: 268.0,
                    width: 342.0,
                    height: 44.0,
                }),
                supported_actions: vec![MobileActionKind::Click, MobileActionKind::Activate],
            },
        ],
        focus_order: vec!["password-input".to_owned(), "submit-btn".to_owned()],
    }
}

fn sample_interactive_tree(device: Device, window: &str, scale_factor: f64) -> MobileControlTree {
    let mut tree = sample_tree_with_password(device, window, scale_factor);
    tree.nodes.push(MobileControlNode {
        id: "remember-toggle".to_owned(),
        parent_id: Some("root".to_owned()),
        author_id: Some("remember-me-switch".to_owned()),
        accessible_label: Some("Remember Me".to_owned()),
        role: "switch".to_owned(),
        enabled: Some(true),
        selected: None,
        checked: Some(false),
        expanded: None,
        focused: None,
        hidden: false,
        sensitive: false,
        value: None,
        redacted_value: false,
        bounds: Some(Bounds {
            x: 24.0,
            y: 256.0,
            width: 52.0,
            height: 32.0,
        }),
        supported_actions: vec![MobileActionKind::Toggle],
    });
    if let Some(submit) = tree.nodes.iter_mut().find(|node| node.id == "submit-btn") {
        submit.selected = Some(false);
    }
    tree.focus_order.push("remember-toggle".to_owned());
    tree
}
