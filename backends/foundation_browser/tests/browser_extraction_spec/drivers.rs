//! Protocol drivers for the browser extraction and screenshot specification.
//!
//! `ContractExtractionDriver` runs without a browser binary by driving the
//! crate's parser, session manager, variant loop, and PNG decoder directly.
//! `LiveChromiumExtractionDriver` drives real headless Chromium pages when the
//! `browser-tests` feature is enabled. Neither driver makes business assertions.

use std::collections::BTreeMap;

use foundation_browser::{
    decode_png_dimensions, normalize_clip, parse_snapshot_dom, BrowserError, OffscreenEnvelope,
    OffscreenMessage, OffscreenSessionConfig, OffscreenSessionManager, OverlayConfig,
    OverlayFindingMarker, OverlayState, Rect, ScreenshotCapture, ScreenshotLimits, ScreenshotMode,
    SnapshotDom, SnapshotDomLimits, SnapshotElement, SnapshotStats, VariantLoop, NATIVES_STASH_JS,
    OVERLAY_DATA_ATTRIBUTE, OVERLAY_JS, SNAPSHOT_PROBE_JS,
};
use serde_json::json;

use crate::protocol::{
    BrowserExtractionProtocol, CspSnapshotObservation, HitTestObservation,
    OffscreenSessionObservation, OverlayObservation, ScreenshotSuiteObservation,
    TruncationObservation, VariantLoopObservation,
};

/// Build a synthetic 33-byte Portable Network Graphics (PNG) header for contract checks.
fn synthetic_png_header(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(33);
    bytes.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    bytes.extend_from_slice(&13_u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    bytes
}

/// Check that embedded scripts omit WebAssembly and CSP bypass calls.
fn embedded_scripts_are_csp_safe() -> bool {
    [NATIVES_STASH_JS, SNAPSHOT_PROBE_JS, OVERLAY_JS]
        .iter()
        .all(|script| {
            let lower = script.to_ascii_lowercase();
            !lower.contains("webassembly")
                && !lower.contains("wasm")
                && !lower.contains("setbypasscsp")
        })
}

/// Run the shared bounded offscreen session lifecycle and collect raw observations.
fn run_offscreen_session_protocol(
    config: &OffscreenSessionConfig,
    session_id: &str,
    tab_id: u64,
) -> OffscreenSessionObservation {
    let oversized_env = OffscreenEnvelope::new(
        session_id,
        tab_id,
        1,
        OffscreenMessage::ScanStart {
            snapshot_json: "x".repeat(config.max_payload_bytes + 128),
            config_json: "{}".to_owned(),
        },
    );
    let oversized_encode = oversized_env.to_bounded_json(config);
    let oversized_raw = " ".repeat(config.max_payload_bytes + 64);
    let oversized_decode = OffscreenEnvelope::from_bounded_json(&oversized_raw, config);

    let mut manager = match OffscreenSessionManager::new(*config) {
        Ok(manager) => manager,
        Err(err) => {
            return OffscreenSessionObservation {
                oversized_encode,
                oversized_decode,
                start_result: Err(err),
                owner_before_disconnect: None,
                park_result: Err(BrowserError::Protocol {
                    code: 0,
                    message: "manager initialization failed".into(),
                }),
                cleaned_sessions: Vec::new(),
                owner_after_disconnect: None,
                post_disconnect_state: None,
                post_disconnect_has_snapshot: None,
                post_disconnect_pending: None,
                post_disconnect_resume: Err(BrowserError::Protocol {
                    code: 0,
                    message: "manager initialization failed".into(),
                }),
            };
        }
    };

    let start_result = manager.start_session(session_id, tab_id);
    let owner_before_disconnect = manager.active_snapshot_owner().map(str::to_owned);
    let park_result = manager.park_request(session_id, 1);
    let cleaned_sessions = manager.disconnect_tab(tab_id);
    let owner_after_disconnect = manager.active_snapshot_owner().map(str::to_owned);
    let record = manager.session(session_id);
    let post_disconnect_state = record.map(|entry| entry.state);
    let post_disconnect_has_snapshot = record.map(|entry| entry.has_loaded_snapshot);
    let post_disconnect_pending = record.map(|entry| entry.pending_requests);
    let post_disconnect_resume = manager.resume_request(session_id, 2);

    OffscreenSessionObservation {
        oversized_encode,
        oversized_decode,
        start_result,
        owner_before_disconnect,
        park_result,
        cleaned_sessions,
        owner_after_disconnect,
        post_disconnect_state,
        post_disconnect_has_snapshot,
        post_disconnect_pending,
        post_disconnect_resume,
    }
}

/// Build a sample snapshot for deterministic variant loop comparisons.
fn sample_variant_snapshot(heading_text: &str, include_subtitle: bool) -> SnapshotDom {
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
            child_ids: if include_subtitle {
                vec![3, 4]
            } else {
                vec![3]
            },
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

    if include_subtitle {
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
        stats: SnapshotStats {
            element_count: if include_subtitle { 4 } else { 3 },
            byte_count: 256,
            elapsed_ms: 1.0,
            dropped_shadow_trees: 0,
        },
        truncated: false,
        truncation_reason: None,
    }
}

/// Run the shared variant loop lifecycle against a baseline snapshot and two variants.
fn run_variant_loop_protocol(
    baseline: SnapshotDom,
    variant_one: SnapshotDom,
    variant_two: SnapshotDom,
    expected_variants: usize,
) -> VariantLoopObservation {
    let original_baseline = baseline.clone();
    let mut loop_state = VariantLoop::new(baseline, expected_variants);
    let _ = loop_state.push_variant("variant-1", variant_one);
    let _ = loop_state.push_variant("variant-2", variant_two);
    let arrived_count = loop_state.arrived_count();
    let step_next_index = loop_state.step_next().map(|record| record.index);
    let out_of_range_select = loop_state
        .select(expected_variants)
        .map(|record| record.index);
    let active_index_after_reject = loop_state.active_index();
    let diff_first = loop_state.diff_against_baseline(1);
    let diff_second = loop_state.diff_against_baseline(2);
    let accepted_index = loop_state.accept(2).map(|record| record.index);
    let final_status = loop_state.status();
    let preserved_baseline = loop_state.baseline().clone();

    VariantLoopObservation {
        original_baseline,
        arrived_count,
        step_next_index,
        out_of_range_select,
        active_index_after_reject,
        diff_first,
        diff_second,
        accepted_index,
        final_status,
        preserved_baseline,
    }
}

/// Raw results from decoding corrupt PNG byte samples.
struct CorruptPngChecks {
    empty: Result<(u32, u32), BrowserError>,
    bad_signature: Result<(u32, u32), BrowserError>,
    zero_width: Result<(u32, u32), BrowserError>,
}

/// Evaluate corrupt PNG byte samples through `decode_png_dimensions`.
fn run_corrupt_png_checks() -> CorruptPngChecks {
    let empty = decode_png_dimensions(&[]);
    let mut bad_sig = synthetic_png_header(100, 80);
    bad_sig[0] = 0;
    let bad_signature = decode_png_dimensions(&bad_sig);
    let zero_w = synthetic_png_header(0, 80);
    let zero_width = decode_png_dimensions(&zero_w);
    CorruptPngChecks {
        empty,
        bad_signature,
        zero_width,
    }
}

/// Always-on contract driver that exercises crate types without a browser binary.
#[derive(Default)]
pub(crate) struct ContractExtractionDriver {
    strict_csp_prepared: bool,
}

impl ContractExtractionDriver {
    fn sample_csp_payload_json() -> String {
        json!({
            "v": 1,
            "hostname": "example.test",
            "quirks": false,
            "innerWidth": 800.0,
            "innerHeight": 600.0,
            "scrollX": 0.0,
            "scrollY": 0.0,
            "linkedCss": "",
            "prettyWrap": true,
            "styleProps": ["color", "fontSize"],
            "pseudoProps": [],
            "strings": ["rgb(12, 34, 56)", "18px"],
            "els": [
                {
                    "t": "HTML",
                    "c": [2],
                    "s": [0, 1],
                    "r": [0.0, 0.0, 800.0, 600.0],
                    "v": 1
                },
                {
                    "t": "BODY",
                    "p": 1,
                    "c": [3, 4, 5],
                    "s": [0, 1],
                    "r": [0.0, 0.0, 800.0, 600.0],
                    "v": 1
                },
                {
                    "t": "P",
                    "p": 2,
                    "c": ["Readable design verification prose with final words."],
                    "a": [["id", "prose"]],
                    "s": [0, 1],
                    "r": [12.0, 12.0, 240.0, 44.0],
                    "v": 1,
                    "d": [12.0, 12.0, 220.0, 20.0],
                    "dl": [[12.0, 12.0, 220.0, 20.0]],
                    "lw": [[120.0, 32.0, 40.0, 20.0], [164.0, 32.0, 46.0, 20.0]]
                },
                {
                    "t": "BUTTON",
                    "p": 2,
                    "c": ["Action"],
                    "a": [["id", "top-btn"]],
                    "s": [0, 1],
                    "r": [32.0, 80.0, 160.0, 48.0],
                    "v": 1
                },
                {
                    "t": "DIV",
                    "p": 2,
                    "c": [],
                    "a": [["id", "shadow-host"]],
                    "s": [0, 1],
                    "r": [12.0, 140.0, 200.0, 32.0],
                    "v": 1
                },
                {
                    "t": "SPAN",
                    "p": 5,
                    "sh": 5,
                    "sd": 1,
                    "c": ["Shadow Content"],
                    "a": [["id", "shadow-child"]],
                    "s": [0, 1],
                    "r": [12.0, 140.0, 110.0, 20.0],
                    "v": 1
                }
            ],
            "documentElement": 1,
            "body": 2,
            "bodyInnerText": "Readable design verification prose with final words. Action",
            "hits": [
                {
                    "x": 112.0,
                    "y": 104.0,
                    "top": 4,
                    "stack": [4, 2, 1],
                    "top_tag": "BUTTON",
                    "top_author_id": "top-btn"
                }
            ],
            "droppedShadowTrees": 0,
            "truncated": false,
            "elapsedMs": 1.2
        })
        .to_string()
    }
}

impl BrowserExtractionProtocol for ContractExtractionDriver {
    fn prepare_strict_csp_page(&mut self) {
        self.strict_csp_prepared = true;
    }

    fn capture_csp_safe_snapshot(&mut self) -> CspSnapshotObservation {
        let raw_json = Self::sample_csp_payload_json();
        let snapshot = parse_snapshot_dom(&raw_json, &SnapshotDomLimits::default());
        CspSnapshotObservation {
            inline_script_blocked: self.strict_csp_prepared,
            scripts_csp_safe: embedded_scripts_are_csp_safe(),
            globals_overwritten: self.strict_csp_prepared,
            snapshot,
        }
    }

    fn capture_with_truncation_caps(&mut self) -> TruncationObservation {
        let raw_json = Self::sample_csp_payload_json();
        let shadow_element_cap =
            parse_snapshot_dom(&raw_json, &SnapshotDomLimits::new().with_max_elements(5));
        let light_cap_payload = json!({ "error": "page has more than 1 elements" }).to_string();
        let light_element_cap = parse_snapshot_dom(
            &light_cap_payload,
            &SnapshotDomLimits::new().with_max_elements(1),
        );
        let byte_cap = parse_snapshot_dom(&raw_json, &SnapshotDomLimits::new().with_max_bytes(32));

        TruncationObservation {
            shadow_tree_truncation: shadow_element_cap,
            light_element_overflow: light_element_cap,
            serialized_byte_overflow: byte_cap,
        }
    }

    fn run_hit_test_probe(&mut self) -> HitTestObservation {
        let raw_json = Self::sample_csp_payload_json();
        let snapshot =
            parse_snapshot_dom(&raw_json, &SnapshotDomLimits::default()).unwrap_or_default();
        let before_element_count = snapshot.elements.len();
        let before_body_text = snapshot.body_inner_text.clone();
        let hit = snapshot
            .hits
            .first()
            .cloned()
            .ok_or_else(|| BrowserError::Protocol {
                code: 0,
                message: "missing contract hit-test sample".into(),
            });
        let after_snapshot =
            parse_snapshot_dom(&raw_json, &SnapshotDomLimits::default()).unwrap_or_default();

        HitTestObservation {
            before_element_count,
            before_body_text,
            target_element_id: 4,
            target_author_id: "top-btn".to_owned(),
            hit_result: hit,
            after_element_count: after_snapshot.elements.len(),
            after_body_text: after_snapshot.body_inner_text,
        }
    }

    fn exercise_presentation_overlay(
        &mut self,
        markers: &[OverlayFindingMarker],
        config: &OverlayConfig,
    ) -> OverlayObservation {
        let raw_json = Self::sample_csp_payload_json();
        let baseline_snapshot =
            parse_snapshot_dom(&raw_json, &SnapshotDomLimits::default()).unwrap_or_default();
        let valid = config.validate().is_ok();
        let mounted_state = OverlayState {
            visible: valid && config.visible,
            marker_count: if valid {
                markers.len().min(config.max_markers)
            } else {
                0
            },
            spotlight_target: config.spotlight_target.clone(),
        };
        let mounted_dom_nodes = if valid && SNAPSHOT_PROBE_JS.contains(OVERLAY_DATA_ATTRIBUTE) {
            (mounted_state.marker_count as u64) + 1
        } else {
            0
        };
        let snapshot_while_mounted =
            parse_snapshot_dom(&raw_json, &SnapshotDomLimits::default()).unwrap_or_default();
        let cleared_state = OverlayState {
            visible: false,
            marker_count: 0,
            spotlight_target: None,
        };

        OverlayObservation {
            baseline_snapshot,
            mounted_state,
            mounted_dom_nodes,
            snapshot_while_mounted,
            cleared_state,
            remaining_dom_nodes: 0,
        }
    }

    fn exercise_offscreen_session(
        &mut self,
        config: &OffscreenSessionConfig,
        session_id: &str,
        tab_id: u64,
    ) -> OffscreenSessionObservation {
        run_offscreen_session_protocol(config, session_id, tab_id)
    }

    fn exercise_variant_loop(&mut self, expected_variants: usize) -> VariantLoopObservation {
        let baseline = sample_variant_snapshot("Original Heading", false);
        let v1 = sample_variant_snapshot("Refined Heading", false);
        let v2 = sample_variant_snapshot("Refined Heading", true);
        run_variant_loop_protocol(baseline, v1, v2, expected_variants)
    }

    fn capture_screenshot_suite(
        &mut self,
        clip_rect: Rect,
        element_selector: &str,
        missing_selector: &str,
        limits: &ScreenshotLimits,
    ) -> ScreenshotSuiteObservation {
        let make_capture = |mode: ScreenshotMode,
                            width: u32,
                            height: u32,
                            clip: Option<Rect>,
                            tile_count: u32|
         -> Result<ScreenshotCapture, BrowserError> {
            limits.validate()?;
            let png_bytes = synthetic_png_header(width, height);
            let (decoded_w, decoded_h) = decode_png_dimensions(&png_bytes)?;
            limits.check_png(&png_bytes, decoded_w, decoded_h)?;
            Ok(ScreenshotCapture {
                mode,
                png_bytes,
                width: decoded_w,
                height: decoded_h,
                device_scale_factor: 1.0,
                clip,
                tile_count,
            })
        };

        let viewport = make_capture(ScreenshotMode::Viewport, 640, 400, None, 1);
        let normalized_clip = normalize_clip(clip_rect);
        let clip = normalized_clip.and_then(|norm| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "normalized clip extents are positive rounded CSS pixels"
            )]
            make_capture(
                ScreenshotMode::Clip(clip_rect),
                norm.width as u32,
                norm.height as u32,
                Some(norm),
                1,
            )
        });
        let full_page = make_capture(ScreenshotMode::FullPage, 640, 1_200, None, 1);
        let stitched = make_capture(ScreenshotMode::Stitched, 640, 400, None, 3);
        let element_clip = Rect {
            x: 40.0,
            y: 30.0,
            width: 200.0,
            height: 120.0,
        };
        let element = make_capture(
            ScreenshotMode::Element {
                selector: element_selector.to_owned(),
            },
            200,
            120,
            Some(element_clip),
            1,
        );
        let missing_element = Err(BrowserError::SelectorNotFound(missing_selector.to_owned()));
        let corrupt = run_corrupt_png_checks();

        ScreenshotSuiteObservation {
            viewport,
            clip,
            full_page,
            stitched,
            restored_scroll_y: 0.0,
            element,
            missing_element,
            corrupt_empty_decode: corrupt.empty,
            corrupt_signature_decode: corrupt.bad_signature,
            corrupt_zero_width_decode: corrupt.zero_width,
        }
    }
}

/// Live headless Chromium protocol driver active under `--features browser-tests`.
#[cfg(feature = "browser-tests")]
#[derive(Default)]
pub(crate) struct LiveChromiumExtractionDriver {
    browser: Option<foundation_browser::BrowserDriver<'static>>,
    strict_csp_prepared: bool,
}

#[cfg(feature = "browser-tests")]
impl LiveChromiumExtractionDriver {
    fn ensure_browser(&mut self) -> &foundation_browser::BrowserDriver<'static> {
        if self.browser.is_none() {
            let driver = foundation_browser::BrowserDriver::launch(
                foundation_browser::LaunchConfig::chromium()
                    .headless(!foundation_browser::web::is_headful())
                    .ctx(foundation_context::Ctx::host()),
            )
            .expect("launch headless Chromium for live extraction spec");
            self.browser = Some(driver);
        }
        self.browser.as_ref().expect("Chromium driver initialized")
    }

    fn load_csp_fixture_page(page: &foundation_browser::Page<'_>) -> (bool, bool) {
        let _ = page.set_viewport(800, 600);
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
        let _ = page.goto(html);
        let inline_script_blocked = page
            .eval("typeof window.__inlineBlockedCheck === 'undefined'")
            .ok()
            .and_then(|val| val.as_bool())
            .unwrap_or(false);
        let globals_overwritten = page
            .eval(
                "(() => {\
                    const host = document.getElementById('shadow-host');\
                    const sr = host.attachShadow({ mode: 'open' });\
                    const span = document.createElement('span');\
                    span.id = 'shadow-child';\
                    span.textContent = 'Shadow Content';\
                    sr.appendChild(span);\
                    window.Map = function BrokenMap() { throw new Error('Map overwritten'); };\
                    Array.from = function brokenFrom() { throw new Error('Array.from overwritten'); };\
                    return true;\
                })()",
            )
            .ok()
            .and_then(|val| val.as_bool())
            .unwrap_or(false);
        (inline_script_blocked, globals_overwritten)
    }
}

#[cfg(feature = "browser-tests")]
impl BrowserExtractionProtocol for LiveChromiumExtractionDriver {
    fn prepare_strict_csp_page(&mut self) {
        self.strict_csp_prepared = true;
    }

    fn capture_csp_safe_snapshot(&mut self) -> CspSnapshotObservation {
        let prepared = self.strict_csp_prepared;
        let page = self
            .ensure_browser()
            .new_page()
            .expect("attach Chromium page for CSP snapshot");
        let (inline_script_blocked, globals_overwritten) = if prepared {
            Self::load_csp_fixture_page(&page)
        } else {
            (false, false)
        };
        let snapshot = page.capture_snapshot_dom(&SnapshotDomLimits::default());
        CspSnapshotObservation {
            inline_script_blocked,
            scripts_csp_safe: embedded_scripts_are_csp_safe(),
            globals_overwritten,
            snapshot,
        }
    }

    fn capture_with_truncation_caps(&mut self) -> TruncationObservation {
        let page = self
            .ensure_browser()
            .new_page()
            .expect("attach Chromium page for truncation caps");
        let _ = Self::load_csp_fixture_page(&page);
        let baseline = page.capture_snapshot_dom(&SnapshotDomLimits::default());
        let light_count = baseline.as_ref().map_or(1, |dom| {
            dom.elements
                .iter()
                .filter(|el| el.shadow_depth == 0)
                .count()
        });

        let shadow_element_cap =
            page.capture_snapshot_dom(&SnapshotDomLimits::new().with_max_elements(light_count));
        let light_element_cap =
            page.capture_snapshot_dom(&SnapshotDomLimits::new().with_max_elements(1));
        let byte_cap = page.capture_snapshot_dom(&SnapshotDomLimits::new().with_max_bytes(32));

        TruncationObservation {
            shadow_tree_truncation: shadow_element_cap,
            light_element_overflow: light_element_cap,
            serialized_byte_overflow: byte_cap,
        }
    }

    fn run_hit_test_probe(&mut self) -> HitTestObservation {
        let page = self
            .ensure_browser()
            .new_page()
            .expect("attach Chromium page for hit-test probe");
        let _ = Self::load_csp_fixture_page(&page);
        let before = page
            .capture_snapshot_dom(&SnapshotDomLimits::default())
            .unwrap_or_default();
        let before_element_count = before.elements.len();
        let before_body_text = before.body_inner_text.clone();

        let top_btn = before.elements.iter().find(|el| {
            el.attributes
                .iter()
                .any(|(k, v)| k == "id" && v == "top-btn")
        });
        let (target_element_id, hit_result) = if let Some(btn) = top_btn {
            let (cx, cy) = btn.rect.as_ref().map_or((0.0, 0.0), Rect::center);
            (btn.id, page.probe_hit_test(cx, cy))
        } else {
            (
                0,
                Err(BrowserError::Protocol {
                    code: 0,
                    message: "top-btn missing from baseline snapshot".into(),
                }),
            )
        };

        let after = page
            .capture_snapshot_dom(&SnapshotDomLimits::default())
            .unwrap_or_default();

        HitTestObservation {
            before_element_count,
            before_body_text,
            target_element_id,
            target_author_id: "top-btn".to_owned(),
            hit_result,
            after_element_count: after.elements.len(),
            after_body_text: after.body_inner_text,
        }
    }

    fn exercise_presentation_overlay(
        &mut self,
        markers: &[OverlayFindingMarker],
        config: &OverlayConfig,
    ) -> OverlayObservation {
        let page = self
            .ensure_browser()
            .new_page()
            .expect("attach Chromium page for overlay isolation");
        let _ = page.set_viewport(960, 640);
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
        let _ = page.goto(html);

        let baseline_snapshot = page
            .capture_snapshot_dom(&SnapshotDomLimits::default())
            .unwrap_or_default();
        let mounted_state = page.set_overlay(markers, config).unwrap_or(OverlayState {
            visible: false,
            marker_count: 0,
            spotlight_target: None,
        });
        let mounted_dom_nodes = page
            .eval("document.querySelectorAll('[data-ewe-overlay=\"true\"]').length")
            .ok()
            .and_then(|val| val.as_u64())
            .unwrap_or(0);
        let snapshot_while_mounted = page
            .capture_snapshot_dom(&SnapshotDomLimits::default())
            .unwrap_or_default();
        let cleared_state = page.clear_overlay().unwrap_or(OverlayState {
            visible: true,
            marker_count: usize::MAX,
            spotlight_target: None,
        });
        let remaining_dom_nodes = page
            .eval("document.querySelectorAll('[data-ewe-overlay=\"true\"]').length")
            .ok()
            .and_then(|val| val.as_u64())
            .unwrap_or(u64::MAX);

        OverlayObservation {
            baseline_snapshot,
            mounted_state,
            mounted_dom_nodes,
            snapshot_while_mounted,
            cleared_state,
            remaining_dom_nodes,
        }
    }

    fn exercise_offscreen_session(
        &mut self,
        config: &OffscreenSessionConfig,
        session_id: &str,
        tab_id: u64,
    ) -> OffscreenSessionObservation {
        run_offscreen_session_protocol(config, session_id, tab_id)
    }

    fn exercise_variant_loop(&mut self, expected_variants: usize) -> VariantLoopObservation {
        let page = self
            .ensure_browser()
            .new_page()
            .expect("attach Chromium page for variant loop");
        let _ = page.set_viewport(800, 600);
        let html = concat!(
            "data:text/html,",
            "<!doctype html><html><head><style>",
            "body{margin:16px;font-family:sans-serif;}",
            "</style></head><body>",
            "<h1 id='hero-title'>Original Heading</h1>",
            "</body></html>"
        );
        let _ = page.goto(html);
        let baseline = page
            .capture_snapshot_dom(&SnapshotDomLimits::default())
            .unwrap_or_else(|_| sample_variant_snapshot("Original Heading", false));

        let _ = page.eval("document.getElementById('hero-title').textContent = 'Refined Heading';");
        let v1 = page
            .capture_snapshot_dom(&SnapshotDomLimits::default())
            .unwrap_or_else(|_| sample_variant_snapshot("Refined Heading", false));

        let _ = page.eval(
            "(() => {\
                const p = document.createElement('p');\
                p.id = 'hero-subtitle';\
                p.textContent = 'Supporting subtitle';\
                document.body.appendChild(p);\
            })()",
        );
        let v2 = page
            .capture_snapshot_dom(&SnapshotDomLimits::default())
            .unwrap_or_else(|_| sample_variant_snapshot("Refined Heading", true));

        run_variant_loop_protocol(baseline, v1, v2, expected_variants)
    }

    fn capture_screenshot_suite(
        &mut self,
        clip_rect: Rect,
        element_selector: &str,
        missing_selector: &str,
        limits: &ScreenshotLimits,
    ) -> ScreenshotSuiteObservation {
        let page = self
            .ensure_browser()
            .new_page()
            .expect("attach Chromium page for screenshots");
        let _ = page.set_viewport(640, 400);
        let html = concat!(
            "data:text/html,",
            "<!doctype html><html><head><style>",
            "html,body{margin:0;padding:0;width:640px;background:%23f4f4f6;}",
            "%23hero{margin-left:40px;margin-top:30px;width:200px;height:120px;background:%232255cc;}",
            "%23spacer{height:900px;background:linear-gradient(%23ffffff,%23ddeeff);}",
            "%23footer{height:150px;background:%23222222;color:%23ffffff;}",
            "</style></head><body>",
            "<div id='hero'>Hero</div>",
            "<div id='spacer'></div>",
            "<footer id='footer'>Footer</footer>",
            "</body></html>"
        );
        let _ = page.goto(html);

        let viewport = page.capture_screenshot_mode(&ScreenshotMode::Viewport, limits);
        let clip = page.capture_screenshot_mode(&ScreenshotMode::Clip(clip_rect), limits);
        let full_page = page.capture_screenshot_mode(&ScreenshotMode::FullPage, limits);
        let stitched = page.capture_screenshot_mode(&ScreenshotMode::Stitched, limits);
        let restored_scroll_y = page
            .eval("window.scrollY")
            .ok()
            .and_then(|val| val.as_f64())
            .unwrap_or(-1.0);
        let element = page.capture_screenshot_mode(
            &ScreenshotMode::Element {
                selector: element_selector.to_owned(),
            },
            limits,
        );
        let missing_element = page.capture_screenshot_mode(
            &ScreenshotMode::Element {
                selector: missing_selector.to_owned(),
            },
            limits,
        );
        let corrupt = run_corrupt_png_checks();

        ScreenshotSuiteObservation {
            viewport,
            clip,
            full_page,
            stitched,
            restored_scroll_y,
            element,
            missing_element,
            corrupt_empty_decode: corrupt.empty,
            corrupt_signature_decode: corrupt.bad_signature,
            corrupt_zero_width_decode: corrupt.zero_width,
        }
    }
}
