//! Phase 6 contract tests for hung-renderer detection, RAF waiters,
//! `Accessibility.getPartialAXTree` node-identity stability, and lazy-row `reach()`.

use std::time::Duration;

use foundation_browser::{
    build_reach_step_script, build_wait_for_visible_count_raf_script,
    build_wait_for_visible_raf_script, classify_timeout_or_hung_renderer, parse_partial_ax_node,
    parse_reach_step_response, verify_dom_node_identity_stable, AxStabilityConfig, BrowserError,
    ClippingAncestor, ReachConfig, ReachStepState, RpcEngineConfig,
};
use serde_json::json;

#[test]
fn rpc_engine_config_page_silent_after_defaults_and_builder() {
    let default_cfg = RpcEngineConfig::default();
    assert_eq!(default_cfg.page_silent_after(), Duration::from_secs(3));

    let custom = default_cfg.with_page_silent_after(Duration::from_millis(1_500));
    assert_eq!(custom.page_silent_after(), Duration::from_millis(1_500));
}

#[test]
fn classify_timeout_or_hung_renderer_separates_hung_from_alive_timeout() {
    let silent_after = Duration::from_secs(3);
    let original = Duration::from_secs(10);

    // Silent liveness probe -> HungRenderer.
    let probe_timeout = Err(BrowserError::Timeout {
        op: "Runtime.evaluate".into(),
        after_ms: 3_000,
    });
    let err = classify_timeout_or_hung_renderer(
        "wait_for_visible",
        &probe_timeout,
        silent_after,
        original,
    );
    assert!(
        matches!(
            err,
            BrowserError::HungRenderer {
                ref op,
                silent_for_ms: 3_000
            } if op == "wait_for_visible"
        ),
        "expected HungRenderer, got {err:?}"
    );

    // Alive renderer -> regular Timeout with original budget.
    let probe_ok = Ok(json!({ "result": { "value": 1 } }));
    let err =
        classify_timeout_or_hung_renderer("wait_for_visible", &probe_ok, silent_after, original);
    assert!(
        matches!(
            err,
            BrowserError::Timeout {
                ref op,
                after_ms: 10_000
            } if op == "wait_for_visible"
        ),
        "expected Timeout, got {err:?}"
    );

    // Closed connection -> ConnectionLost.
    let probe_closed = Err(BrowserError::ConnectionLost {
        reason: "socket closed".into(),
    });
    let err = classify_timeout_or_hung_renderer(
        "wait_for_visible",
        &probe_closed,
        silent_after,
        original,
    );
    assert!(
        matches!(err, BrowserError::ConnectionLost { ref reason } if reason == "socket closed"),
        "expected ConnectionLost, got {err:?}"
    );
}

#[test]
fn raf_visibility_waiter_scripts_poll_in_page_with_request_animation_frame() {
    let vis_script = build_wait_for_visible_raf_script("#submit-btn", 2_500);
    assert!(vis_script.contains("requestAnimationFrame(step)"));
    assert!(vis_script.contains("checkVisibility"));
    assert!(vis_script.contains("\"#submit-btn\""));
    assert!(vis_script.contains("2500"));

    let count_script = build_wait_for_visible_count_raf_script(".row-item", 5, 4_000);
    assert!(count_script.contains("requestAnimationFrame(step)"));
    assert!(count_script.contains("querySelectorAll(\".row-item\")"));
    assert!(count_script.contains("visible === 5"));
    assert!(count_script.contains("4000"));
}

#[test]
fn partial_ax_node_parser_and_dom_identity_stability_guard() {
    let cfg = AxStabilityConfig::new().with_max_stability_retries(3);
    assert_eq!(cfg.max_stability_retries, 3);
    assert_eq!(AxStabilityConfig::default().max_stability_retries, 2);

    // Stable mounted DOM node passes.
    verify_dom_node_identity_stable(42, Some(42), true).expect("stable node should pass");

    // Detached DOM node is rejected.
    let detached =
        verify_dom_node_identity_stable(42, Some(42), false).expect_err("detached node must fail");
    assert!(detached.to_string().contains("detached"));

    // Swapped DOM node identity is rejected.
    let swapped =
        verify_dom_node_identity_stable(42, Some(99), true).expect_err("swapped node must fail");
    assert!(swapped.to_string().contains("swapped"));

    // Missing DOM node after query is rejected.
    let missing =
        verify_dom_node_identity_stable(42, None, true).expect_err("missing node must fail");
    assert!(missing.to_string().contains("disappeared"));

    // Parse matching node from Accessibility.getPartialAXTree response.
    let ax_response = json!({
        "nodes": [
            {
                "nodeId": "ax-1",
                "backendDOMNodeId": 10,
                "role": { "type": "role", "value": "generic" },
                "name": { "type": "computedString", "value": "" },
                "ignored": true
            },
            {
                "nodeId": "ax-2",
                "backendDOMNodeId": 42,
                "role": { "type": "role", "value": "button" },
                "name": { "type": "computedString", "value": "Save changes" },
                "ignored": false
            }
        ]
    });
    let node = parse_partial_ax_node(&ax_response, 42).expect("parse partial AX node");
    assert_eq!(node.backend_dom_node_id, 42);
    assert_eq!(node.node_id, "ax-2");
    assert_eq!(node.role, "button");
    assert_eq!(node.accessible_name, "Save changes");
    assert!(!node.ignored);

    // Missing backendDOMNodeId returns Protocol error.
    let err = parse_partial_ax_node(&ax_response, 999).expect_err("missing backend id must fail");
    assert!(err.to_string().contains("999"));
}

#[test]
fn reach_config_script_and_overflow_clipping_guard() {
    let cfg = ReachConfig::new()
        .with_max_attempts(6)
        .with_scroll_step_px(400.0)
        .with_settle_delay(Duration::from_millis(25));
    assert_eq!(cfg.max_attempts, 6);
    assert!((cfg.scroll_step_px - 400.0).abs() < f64::EPSILON);
    assert_eq!(cfg.settle_delay, Duration::from_millis(25));

    let script = build_reach_step_script("tr[data-row='99']", cfg.scroll_step_px);
    assert!(script.contains("scrollIntoView"));
    assert!(script.contains("overflowX === 'hidden'"));
    assert!(script.contains("overflowY === 'hidden'"));
    assert!(script.contains("400"));

    assert_eq!(
        parse_reach_step_response("#row", &json!({ "status": "visible" })).unwrap(),
        ReachStepState::Visible
    );
    assert_eq!(
        parse_reach_step_response("#row", &json!({ "status": "scrolled" })).unwrap(),
        ReachStepState::Scrolled
    );
    assert_eq!(
        parse_reach_step_response("#row", &json!({ "status": "missing" })).unwrap(),
        ReachStepState::Missing
    );
    assert_eq!(
        parse_reach_step_response(
            "#row",
            &json!({
                "status": "clipped",
                "ancestor": {
                    "selector": "div#clip-box.panel",
                    "overflow_x": "visible",
                    "overflow_y": "hidden"
                }
            })
        )
        .unwrap(),
        ReachStepState::ClippedByAncestor(ClippingAncestor {
            selector: "div#clip-box.panel".into(),
            overflow_x: "visible".into(),
            overflow_y: "hidden".into(),
        })
    );
}
