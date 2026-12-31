//! Unit tests for Android UI hierarchy parsing, bounds math, input escaping, and configuration.

use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

use foundation_ui_native::inspect::visual::{
    encode_adb_input_text, parse_android_crash_summary, parse_android_dropbox,
    parse_android_exit_info, parse_pm_path_output, parse_sha256sum_output,
    parse_ui_automation_conflict_packages, validate_tap_bounds, AndroidBounds,
    AndroidShellTransport, AndroidUiConfig, AndroidUiDriver, AndroidUiHierarchy,
};

#[test]
fn android_ui_config_defaults_and_builders() {
    let config = AndroidUiConfig::default();
    assert_eq!(config.serial, None);
    assert_eq!(config.command_timeout, Duration::from_secs(15));
    assert_eq!(config.wait_timeout, Duration::from_secs(15));
    assert_eq!(config.poll_interval, Duration::from_millis(250));
    assert_eq!(config.settle_interval, Duration::from_millis(250));
    assert_eq!(config.settle_stable_dumps, 2);
    assert_eq!(config.max_scroll_steps, 10);
    assert_eq!(config.scroll_duration_ms, 300);
    assert_eq!(config.clear_text_max_deletes, 64);

    let custom = config
        .with_serial("emulator-5554")
        .with_command_timeout(Duration::from_secs(20))
        .with_wait_timeout(Duration::from_secs(10))
        .with_poll_interval(Duration::from_millis(100))
        .with_settle_interval(Duration::from_millis(150))
        .with_settle_stable_dumps(3)
        .with_max_scroll_steps(6)
        .with_scroll_duration_ms(200)
        .with_dump_remote_path("/data/local/tmp/custom.xml")
        .with_clear_text_max_deletes(32);

    assert_eq!(custom.serial.as_deref(), Some("emulator-5554"));
    assert_eq!(custom.command_timeout, Duration::from_secs(20));
    assert_eq!(custom.wait_timeout, Duration::from_secs(10));
    assert_eq!(custom.poll_interval, Duration::from_millis(100));
    assert_eq!(custom.settle_interval, Duration::from_millis(150));
    assert_eq!(custom.settle_stable_dumps, 3);
    assert_eq!(custom.max_scroll_steps, 6);
    assert_eq!(custom.scroll_duration_ms, 200);
    assert_eq!(custom.dump_remote_path, "/data/local/tmp/custom.xml");
    assert_eq!(custom.clear_text_max_deletes, 32);
}

#[test]
fn android_bounds_parse_and_geometry() {
    let bounds = AndroidBounds::parse("[173,727][908,853]").expect("parse valid bounds");
    assert_eq!(bounds.left, 173);
    assert_eq!(bounds.top, 727);
    assert_eq!(bounds.right, 908);
    assert_eq!(bounds.bottom, 853);
    assert_eq!(bounds.width(), 735);
    assert_eq!(bounds.height(), 126);
    assert!(bounds.is_visible());
    assert_eq!(bounds.center(), (540, 790));

    let crop = bounds.to_visual_crop().expect("convert to visual crop");
    assert_eq!(crop.x, 173);
    assert_eq!(crop.y, 727);
    assert_eq!(crop.width, 735);
    assert_eq!(crop.height, 126);

    let empty = AndroidBounds::parse("[10,20][10,20]").expect("parse empty bounds");
    assert!(!empty.is_visible());
    assert_eq!(empty.to_visual_crop(), None);

    assert!(AndroidBounds::parse("bad-bounds").is_err());
}

#[test]
fn android_bounds_overlaps_checks_positive_area_intersection() {
    let top_bar = AndroidBounds {
        left: 0,
        top: 63,
        right: 1080,
        bottom: 231,
    };
    let overlapping = AndroidBounds {
        left: 200,
        top: 100,
        right: 880,
        bottom: 200,
    };
    let touching_below = AndroidBounds {
        left: 48,
        top: 231,
        right: 1032,
        bottom: 360,
    };
    let separated_below = AndroidBounds {
        left: 48,
        top: 252,
        right: 1032,
        bottom: 380,
    };
    let empty = AndroidBounds {
        left: 200,
        top: 100,
        right: 200,
        bottom: 100,
    };

    assert!(top_bar.overlaps(&overlapping));
    assert!(overlapping.overlaps(&top_bar));
    assert!(!top_bar.overlaps(&touching_below));
    assert!(!top_bar.overlaps(&separated_below));
    assert!(!top_bar.overlaps(&empty));
    assert!(!empty.overlaps(&top_bar));
}

#[test]
fn android_hierarchy_parses_compose_nodes_entities_and_descendant_text() {
    let xml = r#"<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node index="0" text="" resource-id="android:id/content" class="android.widget.FrameLayout" package="io.ewe.examples.componentexplorer" content-desc="" checkable="false" checked="false" clickable="false" enabled="true" focusable="false" focused="false" scrollable="false" selected="false" bounds="[0,0][1080,2400]">
    <node index="0" text="" resource-id="combobox-default-trigger" class="android.view.View" package="io.ewe.examples.componentexplorer" content-desc="Choose &amp; filter" checkable="false" checked="false" clickable="true" enabled="true" focusable="true" focused="false" scrollable="false" selected="false" bounds="[173,727][908,853]">
      <node index="0" text="SvelteKit &lt;v2&gt;" resource-id="combobox-default-label" class="android.widget.TextView" package="io.ewe.examples.componentexplorer" content-desc="" checkable="false" checked="false" clickable="false" enabled="true" focusable="false" focused="false" scrollable="false" selected="false" bounds="[199,766][535,814]" />
    </node>
    <node index="1" text="Disabled Option" resource-id="io.ewe.examples.componentexplorer:id/combobox-groups-row-4" class="android.view.View" package="io.ewe.examples.componentexplorer" content-desc="" checkable="true" checked="true" clickable="false" enabled="false" focusable="false" focused="false" scrollable="false" selected="true" bounds="[85,1200][798,1280]" />
    <node index="2" text="Other App" resource-id="other-node" class="android.widget.TextView" package="com.android.systemui" content-desc="" checkable="false" checked="false" clickable="false" enabled="true" focusable="false" focused="false" scrollable="false" selected="false" bounds="[0,0][100,50]" />
  </node>
</hierarchy>"#;

    let hierarchy = AndroidUiHierarchy::parse_xml(xml, Some("io.ewe.examples.componentexplorer"))
        .expect("parse hierarchy");

    assert!(hierarchy.by_id("other-node").is_none());

    let trigger = hierarchy
        .by_id("combobox-default-trigger")
        .expect("find trigger by testTag");
    assert_eq!(trigger.text, "");
    assert_eq!(trigger.descendant_text, "SvelteKit <v2>");
    assert_eq!(trigger.effective_text(), "SvelteKit <v2>");
    assert_eq!(trigger.content_desc, "Choose & filter");
    assert!(trigger.clickable);
    assert!(!trigger.is_disabled());

    let label = hierarchy
        .by_id("combobox-default-label")
        .expect("find label");
    assert_eq!(label.text, "SvelteKit <v2>");

    let disabled_row = hierarchy
        .by_id("combobox-groups-row-4")
        .expect("find normalized package:id/ resource-id");
    assert!(disabled_row.is_disabled());
    assert!(disabled_row.checked);
    assert!(disabled_row.selected);
    assert!(disabled_row.checkable);

    assert_eq!(
        hierarchy.viewport_bounds(),
        Some(AndroidBounds {
            left: 0,
            top: 0,
            right: 1080,
            bottom: 2400,
        })
    );
}

#[test]
fn encode_adb_input_text_escapes_spaces_and_quotes() {
    assert_eq!(encode_adb_input_text("sVeLtE"), "'sVeLtE'");
    assert_eq!(encode_adb_input_text("Next js"), "'Next%sjs'");
    assert_eq!(encode_adb_input_text("O'Brien"), "'O'\"'\"'Brien'");
}

#[derive(Debug)]
struct MockAndroidTransport {
    responses: Mutex<VecDeque<Result<String, String>>>,
    commands: Mutex<Vec<String>>,
    png_bytes: Mutex<Vec<u8>>,
    healthy: Mutex<bool>,
    shutdown_count: AtomicUsize,
}

impl MockAndroidTransport {
    fn new(responses: Vec<Result<String, String>>) -> Self {
        Self {
            responses: Mutex::new(responses.into()),
            commands: Mutex::new(Vec::new()),
            png_bytes: Mutex::new(b"\x89PNG\r\n\x1a\nMOCK".to_vec()),
            healthy: Mutex::new(true),
            shutdown_count: AtomicUsize::new(0),
        }
    }

    fn commands(&self) -> Vec<String> {
        self.commands.lock().expect("lock commands").clone()
    }
}

impl AndroidShellTransport for MockAndroidTransport {
    fn shell_exec(&self, command: &str, _timeout: Duration) -> Result<String, String> {
        self.commands
            .lock()
            .expect("lock commands")
            .push(command.to_string());
        let mut queue = self.responses.lock().expect("lock responses");
        match queue.pop_front() {
            Some(result) => result,
            None => Ok(String::new()),
        }
    }

    fn exec_out(&self, _args: &[&str], _timeout: Duration) -> Result<Vec<u8>, String> {
        Ok(self.png_bytes.lock().expect("lock png").clone())
    }

    fn health_check(&self) -> bool {
        *self.healthy.lock().expect("lock healthy")
    }

    fn shutdown(&self) {
        self.shutdown_count.fetch_add(1, Ordering::Relaxed);
    }
}

fn sample_xml(node_id: &str, text: &str, bounds: &str) -> String {
    format!(
        r#"<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node index="0" text="" resource-id="android:id/content" class="android.widget.FrameLayout" package="io.ewe.test" content-desc="" checkable="false" checked="false" clickable="false" enabled="true" focusable="false" focused="false" scrollable="false" selected="false" bounds="[0,0][1080,2400]">
    <node index="0" text="{text}" resource-id="{node_id}" class="android.widget.TextView" package="io.ewe.test" content-desc="" checkable="false" checked="false" clickable="true" enabled="true" focusable="true" focused="false" scrollable="false" selected="false" bounds="{bounds}" />
  </node>
</hierarchy>"#
    )
}

#[test]
fn android_ui_config_speedup_defaults_and_builders() {
    let defaults = AndroidUiConfig::default();
    assert!(defaults.use_persistent_shell);
    assert_eq!(defaults.driver_endpoint, None);
    assert_eq!(defaults.health_check_timeout, Duration::from_secs(3));
    assert_eq!(defaults.poll_initial_interval, Duration::from_millis(50));
    assert_eq!(defaults.stuck_settle_cap, Duration::from_millis(1500));
    assert_eq!(defaults.diagnostic_id_limit, 24);
    assert_eq!(defaults.max_shell_output_bytes, 16 * 1024 * 1024);
    assert_eq!(defaults.shell_line_channel_capacity, 4096);
    assert_eq!(defaults.max_http_response_bytes, 16 * 1024 * 1024);
    assert_eq!(defaults.max_http_header_bytes, 16 * 1024);
    assert_eq!(defaults.max_http_error_bytes, 4 * 1024);

    let custom = defaults
        .with_persistent_shell(false)
        .with_driver_endpoint("http://127.0.0.1:6791")
        .with_health_check_timeout(Duration::from_secs(5))
        .with_poll_initial_interval(Duration::from_millis(20))
        .with_stuck_settle_cap(Duration::from_millis(800))
        .with_diagnostic_id_limit(12)
        .with_max_shell_output_bytes(4 * 1024 * 1024)
        .with_shell_line_channel_capacity(512)
        .with_max_http_response_bytes(2 * 1024 * 1024)
        .with_max_http_header_bytes(8 * 1024)
        .with_max_http_error_bytes(1024);
    assert!(!custom.use_persistent_shell);
    assert_eq!(
        custom.driver_endpoint.as_deref(),
        Some("http://127.0.0.1:6791")
    );
    assert_eq!(custom.health_check_timeout, Duration::from_secs(5));
    assert_eq!(custom.poll_initial_interval, Duration::from_millis(20));
    assert_eq!(custom.stuck_settle_cap, Duration::from_millis(800));
    assert_eq!(custom.diagnostic_id_limit, 12);
    assert_eq!(custom.max_shell_output_bytes, 4 * 1024 * 1024);
    assert_eq!(custom.shell_line_channel_capacity, 512);
    assert_eq!(custom.max_http_response_bytes, 2 * 1024 * 1024);
    assert_eq!(custom.max_http_header_bytes, 8 * 1024);
    assert_eq!(custom.max_http_error_bytes, 1024);
}

#[test]
fn android_dump_hierarchy_uses_single_compound_shell_command() {
    let xml = sample_xml("primary-btn", "Save", "[100,200][400,300]");
    let transport = Arc::new(MockAndroidTransport::new(vec![Ok(xml)]));
    let driver = AndroidUiDriver::with_transport(AndroidUiConfig::default(), transport.clone());

    let hierarchy = driver
        .dump_hierarchy(Some("io.ewe.test"))
        .expect("dump hierarchy");
    assert!(hierarchy.by_id("primary-btn").is_some());

    let commands = transport.commands();
    assert_eq!(commands.len(), 1, "dump must run in one shell round-trip");
    assert!(commands[0].contains("uiautomator dump"));
    assert!(commands[0].contains("cat "));
}

#[test]
fn android_scroll_until_visible_stops_early_when_hierarchy_stops_changing() {
    let static_xml = sample_xml("visible-only", "Header", "[0,0][1080,200]");
    // Provide enough responses for initial dump + 1 down swipe + 1 down dump (same) + 1 up swipe + 1 up dump (same).
    let responses = vec![
        Ok(static_xml.clone()), // initial dump
        Ok(String::new()),      // swipe down
        Ok(static_xml.clone()), // dump after swipe down (unchanged -> stop down!)
        Ok(String::new()),      // swipe up
        Ok(static_xml),         // dump after swipe up (unchanged -> stop up!)
    ];
    let transport = Arc::new(MockAndroidTransport::new(responses));
    let config = AndroidUiConfig::default()
        .with_max_scroll_steps(8)
        .with_poll_interval(Duration::from_millis(1))
        .with_poll_initial_interval(Duration::from_millis(1));
    let driver = AndroidUiDriver::with_transport(config, transport.clone());

    let err = driver
        .scroll_until_visible(Some("io.ewe.test"), "missing-item")
        .expect_err("missing item should fail fast");
    assert!(err.contains("missing-item"), "error names target: {err}");
    assert!(
        err.contains("visible-only"),
        "error includes active hierarchy diagnostics: {err}"
    );
    // Must NOT have executed 16 swipes (8 down + 8 up); early termination keeps commands small.
    let swipe_count = transport
        .commands()
        .iter()
        .filter(|cmd| cmd.contains("input swipe"))
        .count();
    assert_eq!(
        swipe_count, 2,
        "early termination stops after 1 unchanged swipe per direction"
    );
}

#[test]
fn android_wait_for_element_reports_matched_and_missing_diagnostics() {
    let xml = sample_xml("status-label", "Loading", "[10,10][200,80]");
    let responses = (0..10).map(|_| Ok(xml.clone())).collect();
    let transport = Arc::new(MockAndroidTransport::new(responses));
    let config = AndroidUiConfig::default()
        .with_wait_timeout(Duration::from_millis(15))
        .with_poll_initial_interval(Duration::from_millis(5))
        .with_poll_interval(Duration::from_millis(10));
    let driver = AndroidUiDriver::with_transport(config, transport);

    let err = driver
        .wait_for_element(Some("io.ewe.test"), "status-label", |node| {
            node.effective_text() == "Ready"
        })
        .expect_err("predicate should time out");
    assert!(err.contains("status-label"), "error names target: {err}");
    assert!(err.contains("Loading"), "error shows observed text: {err}");
}

#[test]
fn android_wait_until_settled_caps_spinning_hierarchy() {
    let responses = (0..10)
        .map(|i| {
            Ok(sample_xml(
                "spinner",
                &format!("frame-{i}"),
                "[0,0][100,100]",
            ))
        })
        .collect();
    let transport = Arc::new(MockAndroidTransport::new(responses));
    let config = AndroidUiConfig::default()
        .with_wait_timeout(Duration::from_secs(10))
        .with_stuck_settle_cap(Duration::from_millis(20))
        .with_settle_interval(Duration::from_millis(5))
        .with_settle_stable_dumps(2);
    let driver = AndroidUiDriver::with_transport(config, transport);

    let hierarchy = driver
        .wait_until_settled(Some("io.ewe.test"))
        .expect("stuck cap returns latest hierarchy");
    assert!(hierarchy.by_id("spinner").is_some());
}

#[test]
fn android_session_health_and_shutdown_delegate_to_transport() {
    let transport = Arc::new(MockAndroidTransport::new(vec![]));
    let driver = AndroidUiDriver::with_transport(AndroidUiConfig::default(), transport.clone());
    assert!(driver.is_session_healthy());
    driver.shutdown_session();
    assert_eq!(transport.shutdown_count.load(Ordering::Relaxed), 1);
}

#[test]
fn android_driver_prefers_foundation_mobile_in_process_bridge_and_falls_back_to_shell() {
    use foundation_mobile::capture::{encode_base64, JsonInProcessBridge};

    let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89".to_vec();
    let png_b64 = encode_base64(&png);
    let clicks = Arc::new(AtomicUsize::new(0));
    let clicks_ref = Arc::clone(&clicks);
    let fail_tree = Arc::new(Mutex::new(false));
    let fail_tree_ref = Arc::clone(&fail_tree);

    let bridge = JsonInProcessBridge::new(move |command_json: &str| {
        if command_json.contains("\"capture-control-tree\"") {
            if *fail_tree_ref.lock().expect("lock fail flag") {
                return Ok(r#"{"ok":false,"error":"system dialog active"}"#.to_owned());
            }
            return Ok(r#"{
                "ok": true,
                "control_tree": {
                    "device": "android",
                    "window": "main",
                    "scale_factor": 2.0,
                    "nodes": [{
                        "id": "node-1",
                        "author_id": "save-button",
                        "accessible_label": "Save",
                        "role": "button",
                        "enabled": true,
                        "bounds": { "x": 100.0, "y": 200.0, "width": 300.0, "height": 80.0 },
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
                    "device": "android",
                    "target_id": "save-button",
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

    let fallback_xml = sample_xml("system-ok", "OK", "[20,20][200,80]");
    let transport = Arc::new(MockAndroidTransport::new(vec![Ok(fallback_xml)]));
    let driver = AndroidUiDriver::with_transport(AndroidUiConfig::default(), transport.clone())
        .with_in_process_bridge(Arc::new(Mutex::new(bridge)));

    // Primary path uses foundation_mobile in-process bridge with zero adb shell calls.
    let node = driver
        .tap_id(Some("io.ewe.test"), "save-button")
        .expect("tap via in-process bridge");
    assert_eq!(node.effective_text(), "Save");
    assert_eq!(clicks.load(Ordering::Relaxed), 1);
    assert!(
        transport.commands().is_empty(),
        "in-process path must not spawn adb shell"
    );

    let captured = driver
        .capture_screenshot()
        .expect("capture PNG via in-process bridge");
    assert_eq!(captured, png);

    // When the in-process bridge reports an error (for example a system dialog), fall back to adb shell.
    *fail_tree.lock().expect("lock fail flag") = true;
    let fallback = driver
        .dump_hierarchy(Some("io.ewe.test"))
        .expect("fallback hierarchy via shell");
    assert!(fallback.by_id("system-ok").is_some());
    assert_eq!(transport.commands().len(), 1);
}

#[test]
fn phase3_android_animation_scales_disable_and_restore_on_drop() {
    let transport = Arc::new(MockAndroidTransport::new(vec![
        Ok("1.0\n".to_owned()),
        Ok("0.5\n".to_owned()),
        Ok("1.5\n".to_owned()),
        Ok(String::new()),
        Ok(String::new()),
    ]));
    {
        let driver = AndroidUiDriver::with_transport(AndroidUiConfig::default(), transport.clone());
        assert!(driver.config().disable_animations);
        assert!(driver
            .disable_system_animations()
            .expect("disable animations"));
        // Dropping a cloned handle must NOT restore scales while the primary handle is active.
        let cloned = driver.clone();
        drop(cloned);
        assert_eq!(
            transport.commands().len(),
            4,
            "dropping a clone must not restore animation scales early"
        );
    }
    // Dropping the last driver handle must automatically restore the saved scales.
    let commands = transport.commands();
    assert_eq!(commands.len(), 5);
    assert_eq!(commands[0], "settings get global window_animation_scale");
    assert_eq!(
        commands[1],
        "settings get global transition_animation_scale"
    );
    assert_eq!(commands[2], "settings get global animator_duration_scale");
    assert!(commands[3].contains("window_animation_scale 0"));
    assert!(commands[3].contains("transition_animation_scale 0"));
    assert!(commands[3].contains("animator_duration_scale 0"));
    assert!(commands[4].contains("window_animation_scale 1.0"));
    assert!(commands[4].contains("transition_animation_scale 0.5"));
    assert!(commands[4].contains("animator_duration_scale 1.5"));

    // Opt-out disable_animations = false issues zero shell commands.
    let opt_out_transport = Arc::new(MockAndroidTransport::new(vec![]));
    {
        let driver = AndroidUiDriver::with_transport(
            AndroidUiConfig::default().with_disable_animations(false),
            opt_out_transport.clone(),
        );
        assert!(!driver
            .disable_system_animations()
            .expect("opt-out is no-op"));
    }
    assert!(
        opt_out_transport.commands().is_empty(),
        "disable_animations = false must send zero shell commands"
    );
}

#[test]
fn phase3_android_pre_tap_bounds_guard_rejects_zero_area_and_offscreen() {
    let viewport = AndroidBounds {
        left: 0,
        top: 0,
        right: 1080,
        bottom: 2400,
    };

    let zero_area = AndroidBounds {
        left: 100,
        top: 100,
        right: 100,
        bottom: 200,
    };
    let err_zero = validate_tap_bounds("collapsed-btn", zero_area, viewport)
        .expect_err("zero-area bounds must be rejected");
    assert!(err_zero.contains("zero-area"));

    let offscreen = AndroidBounds {
        left: 1200,
        top: 100,
        right: 1400,
        bottom: 200,
    };
    let err_off = validate_tap_bounds("offscreen-btn", offscreen, viewport)
        .expect_err("off-screen bounds must be rejected");
    assert!(err_off.contains("outside viewport"));

    let visible = AndroidBounds {
        left: 100,
        top: 200,
        right: 400,
        bottom: 300,
    };
    assert!(validate_tap_bounds("ok-btn", visible, viewport).is_ok());
}

#[test]
fn phase3_android_logcat_crash_and_anr_parser_and_timeout_diagnosis() {
    let fatal_log = "01-01 12:00:00.000 E AndroidRuntime: FATAL EXCEPTION: main\n\
        01-01 12:00:00.001 E AndroidRuntime: Process: io.ewe.explorer, PID: 4242\n\
        01-01 12:00:00.002 E AndroidRuntime: java.lang.IllegalStateException: boom\n";
    let fatal = parse_android_crash_summary(fatal_log, 6).expect("parse fatal exception");
    assert_eq!(fatal.kind, "FATAL EXCEPTION");
    assert_eq!(fatal.process.as_deref(), Some("io.ewe.explorer"));
    assert!(fatal
        .summary_lines
        .iter()
        .any(|line| line.contains("IllegalStateException")));

    let anr_log = "01-01 12:01:00.000 E ActivityManager: ANR in io.ewe.explorer (io.ewe.explorer/.MainActivity)\n\
        01-01 12:01:00.001 E ActivityManager: Reason: Input dispatching timed out\n";
    let anr = parse_android_crash_summary(anr_log, 6).expect("parse ANR");
    assert_eq!(anr.kind, "ANR");
    assert_eq!(anr.process.as_deref(), Some("io.ewe.explorer"));

    // Verify wait_for_element appends logcat crash diagnosis on timeout.
    let empty_xml = sample_xml("other-control", "Other", "[10,10][200,80]");
    let transport = Arc::new(MockAndroidTransport::new(vec![
        Ok(empty_xml),
        Ok(fatal_log.to_owned()),
    ]));
    let config = AndroidUiConfig::default()
        .with_wait_timeout(Duration::ZERO)
        .with_poll_initial_interval(Duration::from_millis(1))
        .with_poll_interval(Duration::from_millis(1));
    let driver = AndroidUiDriver::with_transport(config, transport);

    let err = driver
        .wait_for_id(Some("io.ewe.test"), "missing-after-crash")
        .expect_err("missing element must time out");
    assert!(
        err.contains("crash_detected=FATAL EXCEPTION"),
        "timeout error must include logcat crash diagnosis: {err}"
    );
    assert!(err.contains("io.ewe.explorer"));
}

#[test]
fn phase5_android_ui_automation_conflict_and_apk_sha256_skip() {
    let instr_out = "Instrumentation: ComponentInfo{io.other.uiautomator/androidx.test.runner.AndroidJUnitRunner}\n\
        target=io.ewe.explorer\n";
    let parsed = parse_ui_automation_conflict_packages(instr_out);
    assert_eq!(parsed, vec!["io.other.uiautomator", "io.ewe.explorer"]);

    let transport = Arc::new(MockAndroidTransport::new(vec![
        Ok(instr_out.to_owned()),
        Ok(String::new()),
    ]));
    let driver = AndroidUiDriver::with_transport(AndroidUiConfig::default(), transport.clone());
    let stopped = driver
        .check_ui_automation_conflict(Some("io.ewe.explorer"))
        .expect("check conflict");
    assert_eq!(stopped, vec!["io.other.uiautomator"]);
    assert_eq!(
        transport.commands(),
        vec![
            "cmd activity get-current-instrumentation",
            "am force-stop io.other.uiautomator"
        ]
    );

    let digest = "a".repeat(64);
    assert_eq!(
        parse_pm_path_output("package:/data/app/io.ewe.explorer/base.apk\n").as_deref(),
        Some("/data/app/io.ewe.explorer/base.apk")
    );
    assert_eq!(
        parse_sha256sum_output(&format!("{digest}  /data/app/io.ewe.explorer/base.apk\n"))
            .as_deref(),
        Some(digest.as_str())
    );

    let sha_transport = Arc::new(MockAndroidTransport::new(vec![
        Ok("package:/data/app/io.ewe.explorer/base.apk\n".to_owned()),
        Ok(format!("{digest}  /data/app/io.ewe.explorer/base.apk\n")),
    ]));
    let sha_driver = AndroidUiDriver::with_transport(AndroidUiConfig::default(), sha_transport);
    assert!(sha_driver
        .installed_apk_matches_sha256("io.ewe.explorer", &digest)
        .expect("sha match"));
}

#[test]
fn phase5_android_unrooted_dropbox_and_exit_info_parsers() {
    let dropbox = "2026-12-30 10:00:00 data_app_crash (text, 1234 bytes)\n\
        2026-12-30 10:01:00 unrelated_tag (text, 100 bytes)\n\
        2026-12-30 10:02:00 SYSTEM_TOMBSTONE (compressed text, 8192 bytes)\n\
        2026-12-30 10:03:00 data_app_anr (text, 2048 bytes)\n";
    let entries = parse_android_dropbox(dropbox, 8);
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].tag, "data_app_crash");
    assert_eq!(entries[1].tag, "SYSTEM_TOMBSTONE");
    assert_eq!(entries[2].tag, "data_app_anr");

    let exit_info = "ApplicationExitInfo #0:\n\
        timestamp=2026-12-30 pid=4242 realUid=10150 process=io.ewe.explorer reason=3 (LOW_MEMORY) subreason=0 (UNKNOWN)\n\
        timestamp=2026-12-30 pid=4243 realUid=10150 process=io.ewe.other reason=6 (ANR) subreason=10 (INPUT_DISPATCHING_TIMED_OUT)\n";
    let exits = parse_android_exit_info(exit_info, 8);
    assert_eq!(exits.len(), 2);
    assert_eq!(exits[0].pid, Some(4242));
    assert_eq!(exits[0].process, "io.ewe.explorer");
    assert!(exits[0].is_lmk);
    assert!(!exits[1].is_lmk);
}
