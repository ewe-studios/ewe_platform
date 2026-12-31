//! Unit tests for `IosDriverConfig` and `IosCommand` wire encoding.

use std::{
    fs,
    io::{Read as _, Write as _},
    path::PathBuf,
    time::{Duration, Instant},
};

use foundation_ui_native::{
    infrastructure::testing::ios::{
        capture_stall_diagnostics, find_recent_ips_crash_summary, parse_ips_crash_report,
        patch_xctestrun_attachment_policy, prepare_xctestrun_for_session, BackboarddTouchWatch,
        IosCommand, IosCommandResponse, IosDriverConfig, IosFailureDiagnosticBundle,
        IosRelaunchConfig, IpsCrashSummary, Mailbox, MailboxConfig,
    },
    inspect::visual::VisualRenderMode,
    tasks::device::ios::Simulator,
};

#[test]
fn ios_driver_config_defaults_and_builders() {
    let defaults = IosDriverConfig::default();
    assert_eq!(defaults.udid, "booted");
    assert_eq!(defaults.developer_dir, None);
    assert_eq!(defaults.render_mode, VisualRenderMode::ServerRendered);
    assert_eq!(defaults.index_path, "/catalog/frame");
    assert_eq!(defaults.poll_interval, Duration::from_millis(100));
    assert_eq!(defaults.command_timeout, Duration::from_secs(15));
    assert_eq!(defaults.settle_timeout, Duration::from_secs(10));
    assert_eq!(defaults.settle_delay, Duration::from_millis(250));
    assert_eq!(defaults.launch_timeout, Duration::from_secs(30));
    assert_eq!(defaults.max_scroll_attempts, 6);
    assert_eq!(defaults.max_response_bytes, 1024 * 1024);
    assert_eq!(defaults.xcode_destination(), "platform=iOS Simulator");

    let custom = IosDriverConfig::default()
        .with_udid("3EB9B00E-CB1F-43CE-9112-87F089994590")
        .with_developer_dir("/Applications/Xcode.app/Contents/Developer")
        .with_render_mode(VisualRenderMode::OnDevice)
        .with_local_bundle_id("io.ewe.examples.componentexplorer.local")
        .with_poll_interval(Duration::from_millis(50))
        .with_command_timeout(Duration::from_secs(20))
        .with_settle_timeout(Duration::from_secs(12))
        .with_settle_delay(Duration::from_millis(150))
        .with_launch_timeout(Duration::from_secs(45))
        .with_max_scroll_attempts(8)
        .with_max_response_bytes(2 * 1024 * 1024)
        .with_derived_data_dir("/tmp/derived")
        .with_result_bundle_dir("/tmp/results")
        .with_screenshot_dir("/tmp/shots");

    assert_eq!(
        custom.xcode_destination(),
        "platform=iOS Simulator,id=3EB9B00E-CB1F-43CE-9112-87F089994590"
    );
    assert_eq!(custom.render_mode, VisualRenderMode::OnDevice);
    assert_eq!(
        custom.local_bundle_id.as_deref(),
        Some("io.ewe.examples.componentexplorer.local")
    );
    assert_eq!(custom.derived_data_dir, Some(PathBuf::from("/tmp/derived")));
    assert_eq!(custom.max_scroll_attempts, 8);
    assert_eq!(custom.max_response_bytes, 2 * 1024 * 1024);
}

#[test]
fn ios_command_encodes_wire_format_and_parses_response() {
    assert_eq!(IosCommand::Launch.encode(), "launch");
    assert_eq!(IosCommand::GoBack.encode(), "back");
    assert_eq!(
        IosCommand::OpenPanel {
            title: "Combobox".to_owned(),
        }
        .encode(),
        "open:Q29tYm9ib3g="
    );
    assert_eq!(
        IosCommand::Tap {
            id: "combobox-default-trigger".to_owned(),
        }
        .encode(),
        "tap:Y29tYm9ib3gtZGVmYXVsdC10cmlnZ2Vy"
    );
    assert_eq!(
        IosCommand::TypeText {
            id: "combobox-default-query".to_owned(),
            text: "sVeLtE".to_owned(),
        }
        .encode(),
        "type:Y29tYm9ib3gtZGVmYXVsdC1xdWVyeQ==:c1ZlTHRF"
    );
    assert_eq!(
        IosCommand::WaitSettled { delay_ms: 250 }.encode(),
        "settle:250"
    );

    let json = r#"{
        "ok": true,
        "error": null,
        "elements": [{
            "id": "combobox-default-label",
            "exists": true,
            "label": "SvelteKit",
            "value": null,
            "selected": false,
            "enabled": true,
            "hittable": true,
            "frame": { "x": 16.0, "y": 120.0, "width": 200.0, "height": 44.0 }
        }],
        "screenshotPath": null
    }"#;
    let parsed: IosCommandResponse = serde_json::from_str(json).expect("parse IosCommandResponse");
    assert!(parsed.ok);
    assert_eq!(parsed.elements.len(), 1);
    assert_eq!(parsed.elements[0].id, "combobox-default-label");
    assert_eq!(parsed.elements[0].label, "SvelteKit");
    assert!(parsed.elements[0].exists);
    assert!(parsed.elements[0].enabled);
}

#[test]
fn ios_driver_config_speedup_defaults_and_builders() {
    let defaults = IosDriverConfig::default();
    assert_eq!(defaults.poll_initial_interval, Duration::from_millis(25));
    assert_eq!(
        defaults.mailbox_long_poll_timeout,
        Duration::from_millis(250)
    );
    assert_eq!(defaults.settle_stable_polls, 2);
    assert_eq!(defaults.stuck_settle_cap, Duration::from_millis(1500));
    assert!(defaults.reuse_prebuilt_xctestrun);
    assert!(defaults.reuse_session);
    assert_eq!(defaults.diagnostic_id_limit, 24);
    assert_eq!(defaults.max_http_header_bytes, 16 * 1024);
    assert_eq!(defaults.max_http_error_bytes, 4 * 1024);

    let custom = defaults
        .with_poll_initial_interval(Duration::from_millis(10))
        .with_mailbox_long_poll_timeout(Duration::from_millis(400))
        .with_settle_stable_polls(3)
        .with_stuck_settle_cap(Duration::from_millis(900))
        .with_reuse_prebuilt_xctestrun(false)
        .with_reuse_session(false)
        .with_diagnostic_id_limit(16)
        .with_max_http_header_bytes(8 * 1024)
        .with_max_http_error_bytes(2048);

    assert_eq!(custom.poll_initial_interval, Duration::from_millis(10));
    assert_eq!(custom.mailbox_long_poll_timeout, Duration::from_millis(400));
    assert_eq!(custom.settle_stable_polls, 3);
    assert_eq!(custom.stuck_settle_cap, Duration::from_millis(900));
    assert!(!custom.reuse_prebuilt_xctestrun);
    assert!(!custom.reuse_session);
    assert_eq!(custom.diagnostic_id_limit, 16);
    assert_eq!(custom.max_http_header_bytes, 8 * 1024);
    assert_eq!(custom.max_http_error_bytes, 2048);
}

#[test]
fn ios_command_encodes_health_relaunch_and_dump_ids() {
    assert_eq!(IosCommand::Health.encode(), "health");
    assert_eq!(IosCommand::DumpIds.encode(), "dump_ids");

    let relaunch = IosRelaunchConfig {
        render_mode: VisualRenderMode::ServerRendered.slug().to_owned(),
        server_endpoint: Some("http://127.0.0.1:41234".to_owned()),
        index_path: "/catalog/frame".to_owned(),
        server_actions: vec!["activate_explorer_button".to_owned()],
        local_bundle_id: None,
        server_bundle_id: None,
    };
    let encoded = IosCommand::Relaunch(relaunch).encode();
    assert!(encoded.starts_with("relaunch:"));

    let json = r#"{
        "ok": true,
        "error": null,
        "elements": [],
        "screenshotPath": null,
        "visibleIds": ["panel-title", "story-size"]
    }"#;
    let parsed: IosCommandResponse = serde_json::from_str(json).expect("parse visibleIds");
    assert_eq!(parsed.visible_ids, vec!["panel-title", "story-size"]);
}

#[test]
fn simulator_finds_prebuilt_xctestrun_matching_scheme() {
    let temp = std::env::temp_dir().join(format!("ewe-ios-xctestrun-test-{}", std::process::id()));
    let products = temp.join("Build/Products");
    fs::create_dir_all(&products).expect("create products dir");
    let matching = products.join("component_explorer_iphonesimulator18.0-arm64.xctestrun");
    let other = products.join("other_scheme_iphonesimulator18.0-arm64.xctestrun");
    fs::write(&matching, b"plist").expect("write matching xctestrun");
    fs::write(&other, b"plist").expect("write other xctestrun");

    let found = Simulator::find_prebuilt_xctestrun(&temp, "component_explorer");
    assert_eq!(found, Some(matching));
    assert_eq!(Simulator::find_prebuilt_xctestrun(&temp, "missing"), None);

    let _ = fs::remove_dir_all(&temp);
}

#[test]
fn mailbox_long_poll_config_defaults_and_wakes_immediately() {
    let config = MailboxConfig::default();
    assert_eq!(config.long_poll_timeout, Duration::from_millis(250));
    let mailbox = Mailbox::<IosCommandResponse>::with_config(
        config.with_long_poll_timeout(Duration::from_millis(50)),
    );
    let url = mailbox.address();
    assert!(url.starts_with("http://127.0.0.1:"));

    // Enqueue a command before fetching /next so the response returns immediately without waiting.
    mailbox.enqueue_command_for_test("health");
    let started = Instant::now();
    let addr = url.trim_start_matches("http://").trim_end_matches('/');
    let mut stream = std::net::TcpStream::connect(addr).expect("connect mailbox");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("set read timeout");
    stream
        .write_all(b"GET /next HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .expect("write GET /next");
    let mut buf = [0u8; 512];
    let n = stream.read(&mut buf).expect("read response");
    let response = String::from_utf8_lossy(&buf[..n]);
    assert!(
        response.ends_with("health"),
        "unexpected reply: {response:?}"
    );
    assert!(
        started.elapsed() < Duration::from_millis(200),
        "queued command should wake immediately"
    );
}

#[test]
fn ios_acceptance_bridge_drives_foundation_mobile_in_process_bridge() {
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    };

    use foundation_core::valtron::block_on_future_scoped;
    use foundation_mobile::capture::{encode_base64, JsonInProcessBridge};
    use foundation_ui_native::infrastructure::testing::ios::IosAcceptanceBridge;

    let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89".to_vec();
    let png_b64 = encode_base64(&png);
    let clicks = Arc::new(AtomicUsize::new(0));
    let clicks_ref = Arc::clone(&clicks);

    let bridge = JsonInProcessBridge::new(move |command_json: &str| {
        if command_json.contains("\"capture-control-tree\"") {
            return Ok(r#"{
                "ok": true,
                "control_tree": {
                    "device": "ios",
                    "window": "main",
                    "scale_factor": 3.0,
                    "nodes": [{
                        "id": "btn-1",
                        "author_id": "primary-action",
                        "accessible_label": "Continue",
                        "role": "button",
                        "enabled": true,
                        "selected": false,
                        "bounds": { "x": 16.0, "y": 120.0, "width": 200.0, "height": 44.0 },
                        "supported_actions": ["click"]
                    }]
                }
            }"#
            .to_owned());
        }
        if command_json.contains("\"perform-action\"") {
            clicks_ref.fetch_add(1, Ordering::Relaxed);
            return Ok(r#"{
                "ok": true,
                "receipt": {
                    "device": "ios",
                    "target_id": "primary-action",
                    "action": "click",
                    "applied": true,
                    "revision": 1,
                    "focus_preserved": true
                }
            }"#
            .to_owned());
        }
        if command_json.contains("\"capture-lossless-png\"") {
            return Ok(format!(
                r#"{{"ok":true,"png_base64":"{png_b64}","width":1,"height":1,"encoding":"lossless-png"}}"#
            ));
        }
        Ok(r#"{"ok":false,"error":"unexpected command"}"#.to_owned())
    });

    let config = IosDriverConfig::default()
        .with_settle_timeout(Duration::from_millis(25))
        .with_poll_initial_interval(Duration::from_millis(5))
        .with_poll_interval(Duration::from_millis(10));
    let mut ios = IosAcceptanceBridge::with_in_process_bridge(config, Arc::new(Mutex::new(bridge)));

    block_on_future_scoped(async move {
        assert!(ios.health_check().await.expect("health check"));
        let state = ios
            .read_element("primary-action")
            .await
            .expect("read element");
        assert!(state.exists);
        assert!(state.hittable);
        assert_eq!(state.label, "Continue");

        ios.tap("primary-action").await.expect("in-process tap");
        assert_eq!(clicks.load(Ordering::Relaxed), 1);

        let ids = ios.dump_visible_ids().await.expect("dump visible ids");
        assert_eq!(ids, vec!["primary-action"]);

        let shot = ios
            .capture_screenshot("in-process")
            .await
            .expect("in-process png");
        assert_eq!(shot, png);

        let err = ios
            .wait_for_element("missing-id", "missing control", |s| s.exists)
            .await
            .expect_err("missing element should time out with diagnostics");
        let msg = err.to_string();
        assert!(
            msg.contains("primary-action"),
            "timeout error should include visible_ids: {msg}"
        );

        ios.finish().await.expect("finish in-process bridge");
    });
}

#[test]
fn phase3_xctestrun_keepnever_patching_and_opt_in_retention() {
    let default_cfg = IosDriverConfig::default();
    assert!(!default_cfg.keep_xcode_attachments);
    assert_eq!(
        default_cfg.diagnostic_capture_timeout,
        Duration::from_secs(10)
    );
    assert!(!default_cfg.record_video_on_failure);

    let sample_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
    <key>ExplorerUITests</key>
    <dict>
        <key>SystemAttachmentLifetime</key>
        <string>keepAlways</string>
        <key>TestHostPath</key>
        <string>__TESTROOT__/Explorer.app</string>
    </dict>
</dict>
</plist>"#;

    let patched = patch_xctestrun_attachment_policy(sample_xml, false);
    assert!(patched.contains("<key>PreferredScreenCaptureFormat</key>"));
    assert!(patched.contains("<string>screenshots</string>"));
    assert!(patched.contains("<key>SystemAttachmentLifetime</key>"));
    assert!(patched.contains("<key>UserAttachmentLifetime</key>"));
    assert!(patched.contains("<string>keepNever</string>"));
    assert!(!patched.contains("<string>keepAlways</string>"));

    let preserved = patch_xctestrun_attachment_policy(sample_xml, true);
    assert_eq!(preserved, sample_xml);

    let temp = tempfile::tempdir().expect("temp dir");
    let src = temp.path().join("Explorer.xctestrun");
    fs::write(&src, sample_xml).expect("write xctestrun");

    let keep_path = prepare_xctestrun_for_session(&src, true, 1024 * 1024).expect("keep path");
    assert_eq!(keep_path, src);

    let patched_path =
        prepare_xctestrun_for_session(&src, false, 1024 * 1024).expect("patched path");
    assert_ne!(patched_path, src);
    let patched_disk = fs::read_to_string(&patched_path).expect("read patched xctestrun");
    assert!(patched_disk.contains("<string>keepNever</string>"));

    let err = prepare_xctestrun_for_session(&src, false, 32)
        .expect_err("oversized xctestrun must fail bounded read");
    assert!(err.to_string().contains("exceeds maximum size"));
}

#[test]
fn prepare_xctestrun_and_find_prebuilt_are_idempotent_across_30_sessions() {
    let sample_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
    <key>ExplorerUITests</key>
    <dict>
        <key>SystemAttachmentLifetime</key>
        <string>keepAlways</string>
        <key>TestHostPath</key>
        <string>__TESTROOT__/Explorer.app</string>
    </dict>
</dict>
</plist>"#;

    let temp = tempfile::tempdir().expect("temp dir");
    let products = temp.path().join("Build/Products");
    fs::create_dir_all(&products).expect("create products dir");
    let original = products.join("component_explorer_iphonesimulator27.3-arm64.xctestrun");
    let expected_patched =
        products.join("component_explorer_iphonesimulator27.3-arm64.keepnever.xctestrun");
    fs::write(&original, sample_xml).expect("write original xctestrun");

    for _ in 0..30 {
        let found = Simulator::find_prebuilt_xctestrun(temp.path(), "component_explorer")
            .expect("find original xctestrun");
        assert_eq!(
            found, original,
            "find_prebuilt_xctestrun must ignore .keepnever.xctestrun files"
        );
        let patched =
            prepare_xctestrun_for_session(&found, false, 1024 * 1024).expect("patch xctestrun");
        assert_eq!(patched, expected_patched);

        let repatched = prepare_xctestrun_for_session(&patched, false, 1024 * 1024)
            .expect("repatch existing keepnever xctestrun");
        assert_eq!(
            repatched, expected_patched,
            "prepare_xctestrun_for_session must be idempotent"
        );
    }

    let xctestruns: Vec<PathBuf> = fs::read_dir(&products)
        .expect("read products dir")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("xctestrun"))
        .collect();
    assert_eq!(xctestruns.len(), 2);
}

#[test]
fn phase3_ips_crash_and_jetsam_parser() {
    let modern_crash = concat!(
        r#"{"app_name":"ComponentExplorer","bug_type":"309"}"#,
        "\n",
        r#"{"procName":"ComponentExplorer","exception":{"type":"EXC_BAD_ACCESS"},"termination":{"indicator":"SIGSEGV"}}"#
    );
    let parsed = parse_ips_crash_report(modern_crash).expect("parse modern ips");
    assert_eq!(parsed.process_name, "ComponentExplorer");
    assert_eq!(parsed.exception_type, "EXC_BAD_ACCESS");
    assert_eq!(parsed.termination_reason.as_deref(), Some("SIGSEGV"));
    assert!(!parsed.is_jetsam);
    assert!(parsed.summary_line.contains("EXC_BAD_ACCESS"));

    let modern_jetsam = concat!(
        r#"{"app_name":"ComponentExplorer","bug_type":"298"}"#,
        "\n",
        r#"{"procName":"ComponentExplorer","memorystatus":"JetsamEvent"}"#
    );
    let jetsam = parse_ips_crash_report(modern_jetsam).expect("parse jetsam ips");
    assert!(jetsam.is_jetsam);
    assert_eq!(jetsam.exception_type, "JetsamEvent");

    let legacy_text = "Process: ComponentExplorer [1234]\nException Type: EXC_CRASH (SIGABRT)\nTermination Reason: Namespace SIGNAL, Code 6\n";
    let legacy = parse_ips_crash_report(legacy_text).expect("parse legacy crash");
    assert_eq!(legacy.process_name, "ComponentExplorer");
    assert!(legacy.exception_type.contains("EXC_CRASH"));

    let temp = tempfile::tempdir().expect("temp dir");
    fs::write(temp.path().join("ComponentExplorer-2026.ips"), modern_crash).expect("write ips");
    let found = find_recent_ips_crash_summary(temp.path(), Some("ComponentExplorer"), 64 * 1024)
        .expect("find recent ips");
    assert_eq!(found.process_name, "ComponentExplorer");
}

#[test]
fn phase3_failure_diagnostic_bundle_format_and_write() {
    let temp = tempfile::tempdir().expect("temp dir");
    let bundle = IosFailureDiagnosticBundle {
        reason: "element save-button timed out".into(),
        screenshot_path: Some(temp.path().join("failure.png")),
        control_tree_path: Some(temp.path().join("control_tree.json")),
        visible_ids: vec!["nav-back".into(), "header-title".into()],
        crash_summary: Some(IpsCrashSummary {
            process_name: "ComponentExplorer".into(),
            exception_type: "JetsamEvent".into(),
            termination_reason: Some("per-process-limit".into()),
            is_jetsam: true,
            summary_line: "ComponentExplorer: JetsamEvent (per-process-limit)".into(),
        }),
        simulator_log_tail: vec!["sim log line 1".into(), "sim log line 2".into()],
        video_path: None,
    };

    let summary = bundle.format_summary();
    assert!(summary.contains("element save-button timed out"));
    assert!(summary.contains("JetsamEvent"));
    assert!(summary.contains("nav-back, header-title"));

    let json_path = bundle.write_to_dir(temp.path()).expect("write bundle");
    assert!(json_path.is_file());
    let tail_path = temp.path().join("diagnostic_tail.txt");
    assert!(tail_path.is_file());
    let tail_text = fs::read_to_string(tail_path).expect("read diagnostic tail");
    assert!(tail_text.contains("sim log line 1"));
}

#[test]
fn phase5_ios_backboardd_touch_watch_and_stall_diagnostics() {
    let sample_log = "2026-12-30 backboardd: normal touch began\n\
        2026-12-30 backboardd: ignoring event from unknown senderID 0x1234\n\
        2026-12-30 backboardd: digitizer did disappear unexpectedly [pathIndex=1]\n";
    let events = BackboarddTouchWatch::scan_log_slice(sample_log);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].pattern, "unknown senderID");
    assert_eq!(events[1].pattern, "digitizer did disappear [pathIndex]");
    assert!(BackboarddTouchWatch::has_dropped_touch(sample_log));
    assert!(!BackboarddTouchWatch::has_dropped_touch(
        "2026-12-30 backboardd: normal touch ended\n"
    ));

    // Verify bounded stall diagnostics captures process list under tiny byte cap without hanging.
    let cfg = IosDriverConfig::default()
        .with_stall_sample_seconds(1)
        .with_stall_diagnostics_timeout(Duration::from_secs(2))
        .with_stall_diagnostics_max_bytes(512);
    assert_eq!(cfg.stall_sample_seconds, 1);
    assert_eq!(cfg.stall_diagnostics_max_bytes, 512);

    let diag = capture_stall_diagnostics(
        u32::MAX, // non-existent PID exits sample immediately
        cfg.stall_sample_seconds,
        cfg.stall_diagnostics_timeout,
        cfg.stall_diagnostics_max_bytes,
    );
    assert_eq!(diag.pid, u32::MAX);
    assert!(diag.process_list.len() <= cfg.stall_diagnostics_max_bytes);
    assert!(diag.format_summary().contains("iOS stall diagnostics"));
}
