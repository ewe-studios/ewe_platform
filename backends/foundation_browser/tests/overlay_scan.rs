//! Contract and live browser tests for presentation overlay isolation,
//! offscreen session bounds, and immutable live variant loop comparisons.

use std::collections::BTreeMap;

use foundation_browser::{
    BrowserError, OffscreenEnvelope, OffscreenMessage, OffscreenSessionConfig,
    OffscreenSessionManager, OffscreenSessionState, OverlayConfig, OverlayFindingMarker, Rect,
    SnapshotDom, SnapshotElement, VariantLoop, VariantLoopStatus, OVERLAY_DATA_ATTRIBUTE,
    OVERLAY_JS, SNAPSHOT_PROBE_JS,
};

fn sample_snapshot(heading_text: &str, extra_element: bool) -> SnapshotDom {
    let mut elements = vec![
        SnapshotElement {
            id: 1,
            tag: "HTML".to_owned(),
            namespace: "http://www.w3.org/1999/xhtml".to_owned(),
            child_ids: vec![2],
            ..SnapshotElement::default()
        },
        SnapshotElement {
            id: 2,
            tag: "BODY".to_owned(),
            namespace: "http://www.w3.org/1999/xhtml".to_owned(),
            parent_id: Some(1),
            child_ids: if extra_element { vec![3, 4] } else { vec![3] },
            ..SnapshotElement::default()
        },
        SnapshotElement {
            id: 3,
            tag: "H1".to_owned(),
            namespace: "http://www.w3.org/1999/xhtml".to_owned(),
            parent_id: Some(2),
            own_text: heading_text.to_owned(),
            attributes: vec![("id".to_owned(), "hero-title".to_owned())],
            styles: BTreeMap::from([("color".to_owned(), "rgb(15, 23, 42)".to_owned())]),
            rect: Some(Rect {
                x: 16.0,
                y: 20.0,
                width: 320.0,
                height: 40.0,
            }),
            visible: Some(true),
            ..SnapshotElement::default()
        },
    ];
    if extra_element {
        elements.push(SnapshotElement {
            id: 4,
            tag: "P".to_owned(),
            namespace: "http://www.w3.org/1999/xhtml".to_owned(),
            parent_id: Some(2),
            own_text: "Supporting subtitle".to_owned(),
            attributes: vec![("id".to_owned(), "hero-subtitle".to_owned())],
            visible: Some(true),
            ..SnapshotElement::default()
        });
    }

    SnapshotDom {
        version: 1,
        hostname: "example.test".to_owned(),
        quirks: false,
        inner_width: 1280.0,
        inner_height: 800.0,
        scroll_x: 0.0,
        scroll_y: 0.0,
        document_element_id: Some(1),
        body_id: Some(2),
        body_inner_text: Some(heading_text.to_owned()),
        linked_css: String::new(),
        pretty_wrap: true,
        style_props: vec!["color".to_owned()],
        pseudo_props: Vec::new(),
        strings: vec!["rgb(15, 23, 42)".to_owned()],
        elements,
        hits: Vec::new(),
        stats: foundation_browser::SnapshotStats {
            element_count: if extra_element { 4 } else { 3 },
            byte_count: 256,
            elapsed_ms: 1.0,
            dropped_shadow_trees: 0,
        },
        truncated: false,
        truncation_reason: None,
    }
}

#[test]
fn overlay_config_validates_bounds_and_script_markers() {
    let defaults = OverlayConfig::default();
    assert_eq!(defaults.max_markers, 256);
    assert_eq!(defaults.max_label_length, 160);
    assert!(defaults.validate().is_ok());

    let custom = OverlayConfig::new()
        .with_max_markers(32)
        .with_max_label_length(80)
        .with_outline_inset_px(4.0)
        .with_spotlight_inset_px(6.0)
        .with_spotlight_radius_px(8.0)
        .with_base_z_index(120_000)
        .with_show_labels(true)
        .with_show_banner(true)
        .with_spotlight_target("hero-title")
        .with_visible(true);
    assert!(custom.validate().is_ok());
    assert_eq!(custom.spotlight_target.as_deref(), Some("hero-title"));

    let marker =
        OverlayFindingMarker::new("hero-title", "warning", "Skipped heading").with_bounds(Rect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 30.0,
        });
    assert_eq!(marker.target_id, "hero-title");
    assert_eq!(marker.severity, "warning");
    assert!(marker.bounds.is_some());

    assert!(matches!(
        OverlayConfig::new().with_max_markers(0).validate(),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        OverlayConfig::new().with_max_label_length(0).validate(),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        OverlayConfig::new().with_outline_inset_px(-1.0).validate(),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        OverlayConfig::new()
            .with_spotlight_radius_px(f64::NAN)
            .validate(),
        Err(BrowserError::Protocol { .. })
    ));

    let lower = OVERLAY_JS.to_ascii_lowercase();
    assert!(!lower.contains("webassembly"));
    assert!(!lower.contains("wasm"));
    assert!(!lower.contains("setbypasscsp"));

    for marker in [
        OVERLAY_DATA_ATTRIBUTE,
        "__eweOverlay",
        "ewe-overlay-outline",
        "ewe-overlay-label",
        "ewe-overlay-banner",
        "ewe-overlay-spotlight",
        "toggle",
        "remove",
    ] {
        assert!(
            OVERLAY_JS.contains(marker),
            "OVERLAY_JS must contain {marker}"
        );
    }

    assert!(
        SNAPSHOT_PROBE_JS.contains(OVERLAY_DATA_ATTRIBUTE),
        "SNAPSHOT_PROBE_JS must exclude {OVERLAY_DATA_ATTRIBUTE}"
    );
}

#[test]
fn offscreen_session_enforces_payload_bounds_pending_caps_and_cleanup() {
    let config = OffscreenSessionConfig::new()
        .with_max_payload_bytes(256)
        .with_max_pending_requests(2);
    assert!(config.validate().is_ok());
    assert!(matches!(
        OffscreenSessionConfig::new()
            .with_max_payload_bytes(0)
            .validate(),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        OffscreenSessionConfig::new()
            .with_max_pending_requests(0)
            .validate(),
        Err(BrowserError::Protocol { .. })
    ));

    let valid_env = OffscreenEnvelope::new(
        "sess-1",
        7,
        1,
        OffscreenMessage::AskHitTests {
            points: vec![(12.0, 24.0)],
        },
    );
    let encoded = valid_env
        .to_bounded_json(&config)
        .expect("serialize within byte limit");
    let decoded = OffscreenEnvelope::from_bounded_json(&encoded, &config)
        .expect("deserialize within byte limit");
    assert_eq!(decoded, valid_env);

    let oversized_env = OffscreenEnvelope::new(
        "sess-1",
        7,
        2,
        OffscreenMessage::ScanStart {
            snapshot_json: "x".repeat(400),
            config_json: "{}".to_owned(),
        },
    );
    assert!(matches!(
        oversized_env.to_bounded_json(&config),
        Err(BrowserError::Protocol { .. })
    ));
    assert!(matches!(
        OffscreenEnvelope::from_bounded_json(&" ".repeat(300), &config),
        Err(BrowserError::Protocol { .. })
    ));

    // Lifecycle: exclusivity, pending cap, supersession, and disconnect cleanup.
    let mut manager = OffscreenSessionManager::new(config).expect("create manager");
    assert!(!manager.start_session("sess-1", 7).expect("start sess-1"));
    assert_eq!(manager.active_snapshot_owner(), Some("sess-1"));

    // Concurrent session from another tab is rejected while snapshot slot is busy.
    assert!(matches!(
        manager.start_session("sess-2", 9),
        Err(BrowserError::Protocol { .. })
    ));

    manager.park_request("sess-1", 1).expect("park request 1");
    manager.park_request("sess-1", 2).expect("park request 2");
    assert!(matches!(
        manager.park_request("sess-1", 3),
        Err(BrowserError::Protocol { .. })
    ));

    // Superseding the same session clears parked work and restarts cleanly.
    assert!(manager
        .start_session("sess-1", 7)
        .expect("supersede sess-1"));
    assert_eq!(
        manager.session("sess-1").expect("record").state,
        OffscreenSessionState::Evaluating
    );
    assert_eq!(
        manager.session("sess-1").expect("record").pending_requests,
        0
    );

    // Disconnect cleans up loaded snapshot and rejects subsequent resumes.
    manager.park_request("sess-1", 1).expect("park before drop");
    let cleaned = manager.disconnect_tab(7);
    assert_eq!(cleaned, vec!["sess-1".to_owned()]);
    assert_eq!(manager.active_snapshot_owner(), None);
    let record = manager.session("sess-1").expect("disconnected record");
    assert_eq!(record.state, OffscreenSessionState::Disconnected);
    assert!(!record.has_loaded_snapshot);
    assert_eq!(record.pending_requests, 0);
    assert!(matches!(
        manager.resume_request("sess-1", 2),
        Err(BrowserError::Protocol { .. })
    ));
}

#[test]
fn variant_loop_preserves_immutable_snapshots_and_computes_deterministic_diffs() {
    let baseline = sample_snapshot("Original Heading", false);
    let baseline_copy = baseline.clone();
    let mut loop_state = VariantLoop::new(baseline, 3);

    assert_eq!(loop_state.arrived_count(), 0);
    assert_eq!(loop_state.active_index(), 0);
    assert_eq!(loop_state.status(), VariantLoopStatus::Open);

    let v1 = sample_snapshot("Refined Heading", false);
    let v2 = sample_snapshot("Refined Heading", true);

    assert_eq!(
        loop_state.push_variant("variant-1", v1).expect("push v1"),
        1
    );
    assert_eq!(
        loop_state.push_variant("variant-2", v2).expect("push v2"),
        2
    );
    assert_eq!(loop_state.arrived_count(), 2);

    // Valid stepping works; out-of-range jump to variant 3 fails without mutating active_index.
    assert_eq!(loop_state.step_next().expect("step to v1").index, 1);
    assert_eq!(loop_state.step_next().expect("step to v2").index, 2);
    assert!(matches!(
        loop_state.select(3),
        Err(BrowserError::Protocol { .. })
    ));
    assert_eq!(loop_state.active_index(), 2);
    assert_eq!(loop_state.step_prev().expect("step back to v1").index, 1);

    let diff_v1 = loop_state
        .diff_against_baseline(1)
        .expect("diff baseline vs v1");
    assert_eq!(diff_v1.added_element_ids, Vec::<u32>::new());
    assert_eq!(diff_v1.removed_element_ids, Vec::<u32>::new());
    assert_eq!(diff_v1.changed_element_ids, vec![3]);
    assert!(diff_v1.body_text_changed);

    let diff_v2 = loop_state
        .diff_against_baseline(2)
        .expect("diff baseline vs v2");
    assert_eq!(diff_v2.added_element_ids, vec![4]);
    assert_eq!(diff_v2.removed_element_ids, Vec::<u32>::new());
    assert_eq!(diff_v2.changed_element_ids, vec![3]);
    assert!(diff_v2.body_text_changed);

    // Accepting settles the loop while keeping the original baseline snapshot bit-for-bit intact.
    let accepted = loop_state.accept(2).expect("accept variant 2");
    assert_eq!(accepted.index, 2);
    assert_eq!(
        loop_state.status(),
        VariantLoopStatus::Accepted { variant_index: 2 }
    );
    assert_eq!(loop_state.baseline(), &baseline_copy);
    assert!(matches!(
        loop_state.push_variant("variant-3", sample_snapshot("Late", false)),
        Err(BrowserError::Protocol { .. })
    ));

    // Discarding another loop restores index 0 and keeps baseline unchanged.
    let mut discard_loop = VariantLoop::new(baseline_copy.clone(), 2);
    discard_loop
        .push_variant("variant-1", sample_snapshot("Temp", false))
        .expect("push temp variant");
    discard_loop.select(1).expect("select variant 1");
    let restored = discard_loop.discard();
    assert_eq!(restored.index, 0);
    assert_eq!(discard_loop.status(), VariantLoopStatus::Discarded);
    assert_eq!(discard_loop.baseline(), &baseline_copy);
}

#[cfg(feature = "browser-tests")]
#[test]
fn live_chromium_overlay_isolation_and_cleanup() {
    use foundation_browser::{BrowserDriver, LaunchConfig, SnapshotDomLimits};
    use foundation_context::Ctx;

    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!foundation_browser::web::is_headful())
            .ctx(Ctx::host()),
    )
    .expect("launch Chromium");
    let page = driver.new_page().expect("attach page");
    page.set_viewport(960, 640).expect("set viewport");

    let html = concat!(
        "data:text/html,",
        "<!doctype html><html><head><style>",
        "body{margin:24px;font-family:sans-serif;}",
        "%23hero-title{font-size:28px;color:rgb(20,30,40);margin:0 0 12px 0;}",
        "%23cta-btn{padding:10px 18px;font-size:16px;}",
        "</style></head><body>",
        "<h1 id='hero-title'>Design Verification Page</h1>",
        "<button id='cta-btn'>Continue</button>",
        "</body></html>"
    );
    page.goto(html).expect("navigate to fixture page");

    let baseline = page
        .capture_snapshot_dom(&SnapshotDomLimits::default())
        .expect("capture baseline snapshot before overlay");
    let baseline_count = baseline.elements.len();
    let baseline_body_text = baseline.body_inner_text.clone();

    let markers = vec![
        OverlayFindingMarker::new("hero-title", "warning", "SKIPPED HEADING MARKER"),
        OverlayFindingMarker::new("cta-btn", "advisory", "CONTRAST CHECK MARKER"),
        OverlayFindingMarker::new("page", "error", "PAGE BANNER MARKER"),
    ];
    let config = OverlayConfig::new()
        .with_show_labels(true)
        .with_show_banner(true)
        .with_spotlight_target("hero-title");

    let rendered = page
        .set_overlay(&markers, &config)
        .expect("render presentation overlay");
    assert!(rendered.visible);
    assert_eq!(rendered.marker_count, 3);
    assert_eq!(rendered.spotlight_target.as_deref(), Some("hero-title"));

    let overlay_node_count = page
        .eval("document.querySelectorAll('[data-ewe-overlay=\"true\"]').length")
        .expect("count overlay nodes")
        .as_u64()
        .unwrap_or(0);
    assert!(
        overlay_node_count >= 4,
        "expected outline, label, banner, style, and spotlight nodes, got {overlay_node_count}"
    );

    // Snapshot capture while overlay is mounted must exclude every overlay node.
    let while_mounted = page
        .capture_snapshot_dom(&SnapshotDomLimits::default())
        .expect("capture snapshot while overlay is mounted");
    assert_eq!(while_mounted.elements.len(), baseline_count);
    assert!(while_mounted.elements.iter().all(|el| {
        !el.attributes
            .iter()
            .any(|(k, v)| k == OVERLAY_DATA_ATTRIBUTE && v == "true")
    }));
    assert_eq!(while_mounted.body_inner_text, baseline_body_text);
    if let Some(body_text) = while_mounted.body_inner_text.as_deref() {
        assert!(!body_text.contains("SKIPPED HEADING MARKER"));
        assert!(!body_text.contains("PAGE BANNER MARKER"));
    }

    // Toggling off and back on preserves marker count while flipping visibility.
    let hidden_state: foundation_browser::OverlayState = serde_json::from_value(
        page.eval("window.__eweOverlay.toggle()")
            .expect("toggle overlay off"),
    )
    .expect("decode hidden overlay state");
    assert!(!hidden_state.visible);
    assert_eq!(hidden_state.marker_count, 3);

    let shown_state: foundation_browser::OverlayState = serde_json::from_value(
        page.eval("window.__eweOverlay.toggle()")
            .expect("toggle overlay on"),
    )
    .expect("decode shown overlay state");
    assert!(shown_state.visible);
    assert_eq!(shown_state.marker_count, 3);

    // Clearing the overlay removes every overlay node, style sheet, and spotlight cleanly.
    let cleared = page.clear_overlay().expect("clear presentation overlay");
    assert!(!cleared.visible);
    assert_eq!(cleared.marker_count, 0);
    assert_eq!(cleared.spotlight_target, None);

    let remaining_overlay_nodes = page
        .eval("document.querySelectorAll('[data-ewe-overlay=\"true\"]').length")
        .expect("count remaining overlay nodes")
        .as_u64()
        .unwrap_or(u64::MAX);
    assert_eq!(remaining_overlay_nodes, 0);
}
