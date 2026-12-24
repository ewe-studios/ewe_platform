//! Contract and live browser tests for CSP-safe `SnapshotDom` extraction and live DOM probe.

use foundation_browser::{
    parse_snapshot_dom, BrowserError, Rect, SnapshotDomLimits, NATIVES_STASH_JS, SNAPSHOT_PROBE_JS,
};
use serde_json::json;

#[test]
fn snapshot_dom_limits_defaults_and_builders() {
    let defaults = SnapshotDomLimits::default();
    assert_eq!(defaults.max_elements, 30_000);
    assert_eq!(defaults.max_bytes, 48 * 1024 * 1024);
    assert_eq!(defaults.max_shadow_depth, 8);
    assert!(defaults.validate().is_ok());

    let custom = SnapshotDomLimits::new()
        .with_max_elements(250)
        .with_max_bytes(512 * 1024)
        .with_max_shadow_depth(3);
    assert_eq!(custom.max_elements, 250);
    assert_eq!(custom.max_bytes, 512 * 1024);
    assert_eq!(custom.max_shadow_depth, 3);
    assert!(custom.validate().is_ok());

    let zero_elements = SnapshotDomLimits::new().with_max_elements(0);
    assert!(matches!(
        zero_elements.validate(),
        Err(BrowserError::Protocol { .. })
    ));

    let zero_bytes = SnapshotDomLimits::new().with_max_bytes(0);
    assert!(matches!(
        zero_bytes.validate(),
        Err(BrowserError::Protocol { .. })
    ));
}

#[test]
fn embedded_scripts_obey_csp_and_stash_invariants() {
    for (name, script) in [
        ("NATIVES_STASH_JS", NATIVES_STASH_JS),
        ("SNAPSHOT_PROBE_JS", SNAPSHOT_PROBE_JS),
    ] {
        let lower = script.to_ascii_lowercase();
        assert!(
            !lower.contains("webassembly"),
            "{name} must never reference WebAssembly"
        );
        assert!(!lower.contains("wasm"), "{name} must never reference wasm");
        assert!(
            !lower.contains("setbypasscsp"),
            "{name} must never reference setBypassCSP"
        );
    }

    for required in [
        "__eweNatives",
        "Map:",
        "Set:",
        "WeakMap:",
        "Array:",
        "Object:",
        "JSON:",
        "Promise:",
        "getComputedStyle:",
    ] {
        assert!(
            NATIVES_STASH_JS.contains(required),
            "NATIVES_STASH_JS must capture {required}"
        );
    }

    for required in [
        "__eweSnapshot",
        "__eweProbe",
        "__eweNatives",
        "hitTest",
        "linkedStylesheetText",
        "lastWordRects",
    ] {
        assert!(
            SNAPSHOT_PROBE_JS.contains(required),
            "SNAPSHOT_PROBE_JS must define {required}"
        );
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "contract test checks one complete snapshot payload end to end"
)]
fn parse_snapshot_dom_resolves_interned_styles_and_shadow_metadata() {
    let payload = json!({
        "v": 1,
        "hostname": "example.test",
        "quirks": false,
        "innerWidth": 1280.0,
        "innerHeight": 800.0,
        "scrollX": 0.0,
        "scrollY": 16.0,
        "linkedCss": ".card { color: rgb(10, 20, 30); }",
        "prettyWrap": true,
        "styleProps": ["display", "color", "fontSize"],
        "pseudoProps": ["content", "color"],
        "strings": [
            "block",
            "rgb(10, 20, 30)",
            "16px",
            "inline-block",
            "\"*\"",
            "rgb(120, 120, 120)"
        ],
        "els": [
            {
                "t": "HTML",
                "c": [2],
                "s": [0, 1, 2],
                "r": [0.0, 0.0, 1280.0, 800.0],
                "m": [1280.0, 800.0, 0.0, 1280.0, 0.0, 1280.0, 800.0, 800.0],
                "v": 1
            },
            {
                "t": "BODY",
                "p": 1,
                "c": [3],
                "s": [0, 1, 2],
                "r": [0.0, 0.0, 1280.0, 600.0],
                "v": 1
            },
            {
                "t": "DIV",
                "p": 2,
                "c": ["Hello ", 4],
                "a": [["id", "host-card"], ["class", "card"]],
                "s": [0, 1, 2],
                "b": [4, 1],
                "ph": 5,
                "r": [24.0, 40.0, 320.0, 120.0],
                "m": [320.0, 120.0, 1.0, 320.0, 0.0, 322.0, 122.0, 120.0],
                "v": 1,
                "d": [24.0, 40.0, 48.0, 18.0],
                "dl": [[24.0, 40.0, 48.0, 18.0]],
                "st": ["hover"],
                "an": ["opacity"]
            },
            {
                "t": "SPAN",
                "p": 3,
                "sh": 3,
                "sd": 1,
                "as": 3,
                "c": ["Shadow leaf"],
                "s": [3, 1, 2],
                "r": [30.0, 60.0, 90.0, 20.0],
                "v": 1
            }
        ],
        "documentElement": 1,
        "body": 2,
        "bodyInnerText": "Hello Shadow leaf",
        "hits": [
            { "x": 40.0, "y": 50.0, "top": 3, "stack": [3, 2, 1], "top_tag": "DIV", "top_author_id": "host-card" }
        ],
        "droppedShadowTrees": 0,
        "truncated": false,
        "elapsedMs": 3.25
    });

    let raw_json = serde_json::to_string(&payload).expect("serialize payload");
    let dom =
        parse_snapshot_dom(&raw_json, &SnapshotDomLimits::default()).expect("parse valid snapshot");

    assert!(!dom.truncated);
    assert_eq!(dom.truncation_reason, None);
    assert_eq!(dom.version, 1);
    assert_eq!(dom.hostname, "example.test");
    assert_eq!(dom.document_element_id, Some(1));
    assert_eq!(dom.body_id, Some(2));
    assert_eq!(dom.elements.len(), 4);
    assert_eq!(dom.stats.element_count, 4);
    assert_eq!(dom.stats.byte_count, raw_json.len());
    assert_eq!(dom.stats.dropped_shadow_trees, 0);

    let host = &dom.elements[2];
    assert_eq!(host.id, 3);
    assert_eq!(host.tag, "DIV");
    assert_eq!(host.parent_id, Some(2));
    assert_eq!(host.own_text, "Hello ");
    assert_eq!(host.child_ids, vec![4]);
    assert_eq!(
        host.styles.get("display").map(String::as_str),
        Some("block")
    );
    assert_eq!(
        host.styles.get("color").map(String::as_str),
        Some("rgb(10, 20, 30)")
    );
    assert_eq!(
        host.styles.get("fontSize").map(String::as_str),
        Some("16px")
    );
    assert_eq!(
        host.before_styles
            .as_ref()
            .and_then(|m| m.get("content"))
            .map(String::as_str),
        Some("\"*\"")
    );
    assert_eq!(
        host.placeholder_color.as_deref(),
        Some("rgb(120, 120, 120)")
    );
    assert_eq!(
        host.direct_text_rect,
        Some(Rect {
            x: 24.0,
            y: 40.0,
            width: 48.0,
            height: 18.0,
        })
    );
    assert_eq!(host.direct_text_rects.len(), 1);
    assert_eq!(host.states, vec!["hover"]);
    assert_eq!(host.animated_properties, vec!["opacity"]);

    let shadow_leaf = &dom.elements[3];
    assert_eq!(shadow_leaf.id, 4);
    assert_eq!(shadow_leaf.shadow_host_id, Some(3));
    assert_eq!(shadow_leaf.shadow_depth, 1);
    assert_eq!(shadow_leaf.assigned_slot_id, Some(3));
    assert_eq!(
        shadow_leaf.styles.get("display").map(String::as_str),
        Some("inline-block")
    );

    assert_eq!(dom.hits.len(), 1);
    assert_eq!(dom.hits[0].top, 3);
    assert_eq!(dom.hits[0].top_author_id.as_deref(), Some("host-card"));
}

#[test]
fn parse_snapshot_dom_reports_truncation_and_enforces_caps() {
    // 1. In-page error payload returns BrowserError::Protocol.
    let err_payload = json!({ "error": "page has more than 10 elements" }).to_string();
    let err = parse_snapshot_dom(&err_payload, &SnapshotDomLimits::default())
        .expect_err("error payload must return Err");
    assert!(matches!(err, BrowserError::Protocol { .. }));

    // 2. Byte cap exceeded returns an explicit error.
    let base_payload = json!({
        "v": 1,
        "styleProps": ["display"],
        "pseudoProps": [],
        "strings": ["block"],
        "els": [
            { "t": "HTML", "s": [0] },
            { "t": "BODY", "p": 1, "s": [0] },
            { "t": "DIV", "p": 2, "sh": 2, "sd": 2, "s": [0] }
        ]
    })
    .to_string();
    let byte_err = parse_snapshot_dom(&base_payload, &SnapshotDomLimits::new().with_max_bytes(16))
        .expect_err("oversized snapshot must fail");
    assert!(matches!(byte_err, BrowserError::Protocol { .. }));

    // 3. Element cap sets truncated = true explicitly (never silently truncates).
    let elem_limited = parse_snapshot_dom(
        &base_payload,
        &SnapshotDomLimits::new().with_max_elements(2),
    )
    .expect("parse with element cap");
    assert!(elem_limited.truncated);
    assert!(elem_limited.truncation_reason.is_some());
    assert_eq!(elem_limited.elements.len(), 2);

    // 4. Shadow depth cap drops deeper shadow nodes and sets truncated = true.
    let depth_limited = parse_snapshot_dom(
        &base_payload,
        &SnapshotDomLimits::new().with_max_shadow_depth(1),
    )
    .expect("parse with shadow depth cap");
    assert!(depth_limited.truncated);
    assert!(depth_limited.truncation_reason.is_some());
    assert_eq!(depth_limited.elements.len(), 2);
    assert_eq!(depth_limited.stats.dropped_shadow_trees, 1);

    // 5. Out-of-bounds interned style index fails with BrowserError::Protocol.
    let bad_index_payload = json!({
        "v": 1,
        "styleProps": ["display"],
        "pseudoProps": [],
        "strings": ["block"],
        "els": [{ "t": "DIV", "s": [99] }]
    })
    .to_string();
    let idx_err = parse_snapshot_dom(&bad_index_payload, &SnapshotDomLimits::default())
        .expect_err("out-of-bounds style index must error");
    assert!(matches!(idx_err, BrowserError::Protocol { .. }));
}

#[cfg(feature = "browser-tests")]
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "live Chromium test verifies CSP, overwritten globals, shadow DOM, and live probe in one page session"
)]
fn live_chromium_csp_safe_snapshot_and_probe_with_overwritten_globals() {
    use foundation_browser::{BrowserDriver, LaunchConfig};
    use foundation_context::Ctx;

    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!foundation_browser::web::is_headful())
            .ctx(Ctx::host()),
    )
    .expect("launch Chromium");
    let page = driver.new_page().expect("attach a page");
    page.set_viewport(800, 600).expect("set viewport");

    let html = concat!(
        "data:text/html,",
        "<!doctype html><html><head>",
        "<meta http-equiv='Content-Security-Policy' content=\"script-src 'none'\">",
        "<style>",
        "body{margin:0;font-family:sans-serif;}",
        "%23prose{color:rgb(12, 34, 56);font-size:18px;width:240px;margin:12px;}",
        "%23stage{position:relative;width:220px;height:100px;margin:12px;}",
        "%23under-box{position:absolute;inset:0;background:rgb(200, 200, 200);}",
        "%23top-btn{position:absolute;left:20px;top:20px;width:160px;height:48px;z-index:2;}",
        "</style></head><body>",
        "<script>window.__inlineBlockedCheck = 'ran';</script>",
        "<p id='prose'>Readable design verification prose with final words.</p>",
        "<div id='stage'><div id='under-box'></div><button id='top-btn'>Action</button></div>",
        "<div id='shadow-host'></div>",
        "</body></html>"
    );
    page.goto(html).expect("navigate to strict-CSP fixture");

    // Verify CSP blocked inline page script and was never bypassed.
    assert!(
        page.eval("typeof window.__inlineBlockedCheck === 'undefined'")
            .expect("check inline script was blocked")
            .as_bool()
            .unwrap_or(false),
        "strict CSP script-src 'none' must remain active"
    );

    // Attach an open shadow root and overwrite shared globals after page load.
    page.eval(
        "(() => {\
            const host = document.getElementById('shadow-host');\
            const sr = host.attachShadow({ mode: 'open' });\
            const span = document.createElement('span');\
            span.id = 'shadow-child';\
            span.textContent = 'Shadow Content';\
            sr.appendChild(span);\
            window.Map = function BrokenMap() { throw new Error('Map overwritten'); };\
            Array.from = function brokenFrom() { throw new Error('Array.from overwritten'); };\
        })()",
    )
    .expect("attach open shadow root and overwrite globals");

    let snapshot = page
        .capture_snapshot_dom(&SnapshotDomLimits::default())
        .expect("capture SnapshotDom despite strict CSP and overwritten globals");

    assert!(!snapshot.truncated);
    assert!(snapshot.document_element_id.is_some());
    assert!(snapshot.body_id.is_some());
    assert_ne!(snapshot.strings.len(), 0);

    let prose = snapshot
        .elements
        .iter()
        .find(|el| el.attributes.iter().any(|(k, v)| k == "id" && v == "prose"))
        .expect("prose paragraph element");
    assert_eq!(prose.tag, "P");
    assert_eq!(
        prose.styles.get("color").map(String::as_str),
        Some("rgb(12, 34, 56)")
    );
    assert_eq!(
        prose.styles.get("fontSize").map(String::as_str),
        Some("18px")
    );
    assert!(prose.rect.is_some_and(|r| !r.is_empty()));
    assert!(prose.direct_text_rect.is_some_and(|r| !r.is_empty()));
    assert_ne!(prose.direct_text_rects.len(), 0);
    assert_eq!(prose.last_word_rects.len(), 2);

    let shadow_host = snapshot
        .elements
        .iter()
        .find(|el| {
            el.attributes
                .iter()
                .any(|(k, v)| k == "id" && v == "shadow-host")
        })
        .expect("shadow host element");
    let shadow_child = snapshot
        .elements
        .iter()
        .find(|el| {
            el.attributes
                .iter()
                .any(|(k, v)| k == "id" && v == "shadow-child")
        })
        .expect("open shadow DOM child element");
    assert_eq!(shadow_child.shadow_host_id, Some(shadow_host.id));
    assert_eq!(shadow_child.shadow_depth, 1);
    assert!(
        shadow_child.id > shadow_host.id,
        "open shadow elements must appear after light DOM elements"
    );

    let top_btn = snapshot
        .elements
        .iter()
        .find(|el| {
            el.attributes
                .iter()
                .any(|(k, v)| k == "id" && v == "top-btn")
        })
        .expect("top button element");
    let btn_rect = top_btn.rect.expect("top button rect");
    let (cx, cy) = btn_rect.center();

    let hit = page
        .probe_hit_test(cx, cy)
        .expect("run live hit test at top button center");
    assert_eq!(hit.top, top_btn.id);
    assert_eq!(hit.top_author_id.as_deref(), Some("top-btn"));
    assert!(hit.stack.contains(&top_btn.id));

    let word_rects = page
        .probe_last_word_rects(prose.id)
        .expect("query last word rects through live probe");
    assert_eq!(word_rects.element_id, prose.id);
    assert_eq!(word_rects.rects.len(), 2);
}
