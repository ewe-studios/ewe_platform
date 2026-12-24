//! Domain-specific language (DSL) for Story 12 mobile capture and streaming scenarios.
//!
//! Constructs domain inputs, invokes protocol operations, and owns every business assertion.

use std::io::Cursor;

use foundation_inspect::window::Bounds;
use foundation_mobile::capture::{
    AccessibilityAuditDiagnostic, AccessibilityAuditSeverity, BoundedFrameRing, CaptureMode,
    ExternalAdapterKind, ExternalAdapterSpec, FrameEncoding, FramePurpose, InProcessCaptureConfig,
    LiveFramePacket, LiveStreamConfig, MobileCaptureError, StreamDropPolicy,
    SynchronizedMobileFrame,
};
use foundation_mobile::inspection::{
    Device, MobileActionKind, MobileControlNode, MobileControlTree,
};
use image::{ImageFormat, Rgb, RgbImage};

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
