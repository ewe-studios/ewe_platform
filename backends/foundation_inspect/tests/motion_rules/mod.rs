//! Integration tests for Story 08 motion, load state, rest visibility, and runtime error rules.
#![allow(
    clippy::assert_is_empty,
    clippy::too_many_lines,
    reason = "Integration test cases construct multi-scenario fixture snapshots inline"
)]

use foundation_inspect::shared::{
    ad_tech_vendor, decode_react_invariant, evaluate, image_source_is_missing, is_cursor_glyph,
    is_round_dot_radius, names_image_source, parse_cubic_beziers, CaretCandidate,
    ImageSourceCandidate, KeyframeBehaviorSummary, MarqueeLoopCandidate, MotionObservation,
    MotionSample, PageScriptErrorEvent, RevealVisibilityTally, RuleSettings, Severity, Snapshot,
    Status, SNAPSHOT_VERSION,
};

fn motion_snapshot(surface: &str, motion: Option<MotionObservation>) -> Snapshot {
    Snapshot {
        version: SNAPSHOT_VERSION,
        surface: surface.into(),
        target: "https://example.com/".into(),
        document: Some("doc-motion-1".into()),
        motion: motion.map(Box::new),
        ..Snapshot::default()
    }
}

#[test]
fn snapshot_deserializes_legacy_json_without_motion_field() {
    let raw = r#"{
        "version": 1,
        "surface": "html",
        "target": "legacy.html",
        "document": null,
        "headings": [],
        "notes": []
    }"#;
    let parsed: Snapshot = serde_json::from_str(raw).expect("deserialize legacy snapshot");
    assert!(parsed.motion.is_none());
}

// ---------------------------------------------------------------------------
// 1. bounce-easing
// ---------------------------------------------------------------------------

#[test]
fn bounce_easing_flags_name_tailwind_and_out_of_range_bezier_and_exempts_pulse() {
    let snapshot = motion_snapshot(
        "browser",
        Some(MotionObservation {
            keyframes: vec![
                KeyframeBehaviorSummary {
                    name: "loader-bounceDelay".into(),
                    readable: true,
                    only_pulses: true,
                    ..Default::default()
                },
                KeyframeBehaviorSummary {
                    name: "cross-origin-spring".into(),
                    readable: false,
                    only_pulses: true,
                    ..Default::default()
                },
                KeyframeBehaviorSummary {
                    name: "fixture-bounce".into(),
                    readable: true,
                    only_pulses: false,
                    ..Default::default()
                },
            ],
            motion_samples: Some(vec![
                // Translating bounce -> advisory.
                MotionSample {
                    selector: Some(".flag-ball".into()),
                    tag_name: Some("div".into()),
                    animation_names: vec!["fixture-bounce".into()],
                    ..Default::default()
                },
                // Cross-origin unreadable keyframes cannot be exempted -> advisory.
                MotionSample {
                    selector: Some(".flag-cross-origin".into()),
                    tag_name: Some("div".into()),
                    animation_names: vec!["cross-origin-spring".into()],
                    ..Default::default()
                },
                // Tailwind animate-bounce -> advisory.
                MotionSample {
                    selector: Some(".flag-tw".into()),
                    tag_name: Some("div".into()),
                    class_list: "p-4 animate-bounce".into(),
                    ..Default::default()
                },
                // Out-of-range cubic-bezier y1 = 1.4 -> advisory.
                MotionSample {
                    selector: Some(".flag-bezier".into()),
                    tag_name: Some("div".into()),
                    timing_functions: vec!["cubic-bezier(.2, 1.4, .4, 1)".into()],
                    ..Default::default()
                },
                // Pulse-only bounce-named animation -> exempted (passes).
                MotionSample {
                    selector: Some(".pass-loader".into()),
                    tag_name: Some("div".into()),
                    animation_names: vec!["loader-bounceDelay".into()],
                    ..Default::default()
                },
                // Safe tag (button) -> skipped.
                MotionSample {
                    selector: Some("button.cta".into()),
                    tag_name: Some("button".into()),
                    animation_names: vec!["fixture-bounce".into()],
                    ..Default::default()
                },
                // Boundary cubic-bezier (-0.1 and 1.1 inclusive) -> passes.
                MotionSample {
                    selector: Some(".pass-boundary".into()),
                    tag_name: Some("div".into()),
                    timing_functions: vec!["cubic-bezier(0.2, -0.1, 0.4, 1.1)".into()],
                    ..Default::default()
                },
                // Unread custom property bezier -> skipped.
                MotionSample {
                    selector: Some(".pass-var".into()),
                    tag_name: Some("div".into()),
                    timing_functions: vec!["cubic-bezier(0.2, 1.5, 0.4, 1)".into()],
                    unread_custom_property_bezier: true,
                    ..Default::default()
                },
                // Unpainted browser box -> skipped.
                MotionSample {
                    selector: Some(".pass-unpainted".into()),
                    tag_name: Some("div".into()),
                    animation_names: vec!["fixture-bounce".into()],
                    painted_box: false,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("bounce-easing", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 4);
    assert!(res.findings.iter().all(|f| f.advisory));
    assert_eq!(
        parse_cubic_beziers("cubic-bezier(0.2, 1.4, 0.4, 1)").len(),
        1
    );
}

#[test]
fn bounce_easing_returns_unknown_when_missing_and_not_applicable_on_native() {
    let missing = motion_snapshot("html", None);
    assert_eq!(
        evaluate("bounce-easing", &missing, &RuleSettings::default()).status,
        Status::Unknown
    );
    let native = motion_snapshot("ios", Some(MotionObservation::default()));
    assert_eq!(
        evaluate("bounce-easing", &native, &RuleSettings::default()).status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 2. pulsing-dot
// ---------------------------------------------------------------------------

#[test]
fn pulsing_dot_flags_css_and_tailwind_dots_upgrades_hero_to_error_and_filters_non_dots() {
    let snapshot = motion_snapshot(
        "browser",
        Some(MotionObservation {
            keyframes: vec![
                KeyframeBehaviorSummary {
                    name: "pulse".into(),
                    readable: true,
                    pulses: true,
                    ..Default::default()
                },
                KeyframeBehaviorSummary {
                    name: "spin".into(),
                    readable: true,
                    pulses: false,
                    ..Default::default()
                },
            ],
            motion_samples: Some(vec![
                // Landmark dot -> error severity.
                MotionSample {
                    selector: Some(".rec-mark".into()),
                    animation_names: vec!["pulse".into()],
                    iteration_counts: vec!["infinite".into()],
                    width_px: Some(10.0),
                    height_px: Some(10.0),
                    border_radius_raw: Some("50%".into()),
                    page_top_px: Some(1200.0),
                    in_landmark: true,
                    ..Default::default()
                },
                // First-viewport (<= 900 px) dot -> error severity.
                MotionSample {
                    selector: Some(".hero-dot".into()),
                    animation_names: vec!["pulse".into()],
                    iteration_counts: vec!["infinite".into()],
                    width_px: Some(6.0),
                    height_px: Some(6.0),
                    border_radius_raw: Some("999px".into()),
                    page_top_px: Some(900.0),
                    ..Default::default()
                },
                // Body dot below 900 px -> warning severity.
                MotionSample {
                    selector: Some(".body-dot".into()),
                    animation_names: vec!["pulse".into()],
                    iteration_counts: vec!["infinite".into()],
                    width_px: Some(8.0),
                    height_px: Some(8.0),
                    border_radius_raw: Some("50%".into()),
                    page_top_px: Some(901.0),
                    ..Default::default()
                },
                // Tailwind tiny dot below fold -> warning severity.
                MotionSample {
                    selector: Some(".tw-dot".into()),
                    class_list: "animate-ping w-2 h-2 rounded-full bg-emerald-500".into(),
                    page_top_px: Some(1100.0),
                    ..Default::default()
                },
                // Spinner -> passes (keyframe does not pulse).
                MotionSample {
                    selector: Some(".spinner".into()),
                    animation_names: vec!["spin".into()],
                    iteration_counts: vec!["infinite".into()],
                    width_px: Some(14.0),
                    height_px: Some(14.0),
                    border_radius_raw: Some("50%".into()),
                    ..Default::default()
                },
                // Large breathing card (> 16 px) -> passes.
                MotionSample {
                    selector: Some(".card".into()),
                    animation_names: vec!["pulse".into()],
                    iteration_counts: vec!["infinite".into()],
                    width_px: Some(240.0),
                    height_px: Some(120.0),
                    border_radius_raw: Some("50%".into()),
                    ..Default::default()
                },
                // Elongated waveform bar (3x6 -> aspect 2.0 > 1.5) -> passes.
                MotionSample {
                    selector: Some(".bar".into()),
                    animation_names: vec!["pulse".into()],
                    iteration_counts: vec!["infinite".into()],
                    width_px: Some(3.0),
                    height_px: Some(6.0),
                    border_radius_raw: Some("50%".into()),
                    ..Default::default()
                },
                // Finite 3-iteration pulse -> passes.
                MotionSample {
                    selector: Some(".finite".into()),
                    animation_names: vec!["pulse".into()],
                    iteration_counts: vec!["3".into()],
                    width_px: Some(8.0),
                    height_px: Some(8.0),
                    border_radius_raw: Some("50%".into()),
                    ..Default::default()
                },
                // Reduced-motion block -> stripped / skipped.
                MotionSample {
                    selector: Some(".reduced".into()),
                    animation_names: vec!["pulse".into()],
                    iteration_counts: vec!["infinite".into()],
                    width_px: Some(8.0),
                    height_px: Some(8.0),
                    border_radius_raw: Some("50%".into()),
                    from_reduced_motion: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("pulsing-dot", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Error);
    assert_eq!(res.findings.len(), 4);
    assert_eq!(res.findings[0].severity, Severity::Error);
    assert_eq!(res.findings[1].severity, Severity::Error);
    assert_eq!(res.findings[2].severity, Severity::Warning);
    assert_eq!(res.findings[3].severity, Severity::Warning);
    assert!(is_round_dot_radius(
        "40%",
        8.0,
        8.0,
        &RuleSettings::default()
    ));
    assert!(!is_round_dot_radius(
        "39%",
        8.0,
        8.0,
        &RuleSettings::default()
    ));
}

// ---------------------------------------------------------------------------
// 3. blinking-cursor
// ---------------------------------------------------------------------------

#[test]
fn blinking_cursor_flags_hero_warning_and_lower_advisory_and_exempts_editable_below_fold_round() {
    let snapshot = motion_snapshot(
        "browser",
        Some(MotionObservation {
            keyframes: vec![KeyframeBehaviorSummary {
                name: "neutral-toggle".into(),
                readable: true,
                toggles_visibility: true,
                ..Default::default()
            }],
            caret_candidates: Some(vec![
                // Hero block cursor -> warning.
                CaretCandidate {
                    selector: Some(".flag-block".into()),
                    tag_name: "span".into(),
                    animation_names: vec!["blink-anim".into()],
                    iteration_counts: vec!["infinite".into()],
                    has_fill_or_border: true,
                    box_width_px: 10.0,
                    box_height_px: 18.0,
                    border_radius_px: 0.0,
                    page_top_px: 240.0,
                    in_hero_region: true,
                    ..Default::default()
                },
                // Lower first-viewport (1050 px <= 1200 px) glyph cursor via toggle keyframe -> advisory.
                CaretCandidate {
                    selector: Some(".flag-glyph".into()),
                    tag_name: "span".into(),
                    animation_names: vec!["neutral-toggle".into()],
                    iteration_counts: vec!["infinite".into()],
                    glyph_text: "▌".into(),
                    box_width_px: 8.0,
                    box_height_px: 16.0,
                    page_top_px: 1050.0,
                    in_hero_region: false,
                    ..Default::default()
                },
                // Editable context -> passes.
                CaretCandidate {
                    selector: Some(".pass-editable".into()),
                    tag_name: "span".into(),
                    animation_names: vec!["blink-anim".into()],
                    iteration_counts: vec!["infinite".into()],
                    editable_context: true,
                    has_fill_or_border: true,
                    box_width_px: 10.0,
                    box_height_px: 18.0,
                    page_top_px: 100.0,
                    ..Default::default()
                },
                // Below 1200 px -> passes.
                CaretCandidate {
                    selector: Some(".pass-below".into()),
                    tag_name: "span".into(),
                    animation_names: vec!["blink-anim".into()],
                    iteration_counts: vec!["infinite".into()],
                    has_fill_or_border: true,
                    box_width_px: 10.0,
                    box_height_px: 18.0,
                    page_top_px: 1201.0,
                    ..Default::default()
                },
                // Round dot (radius >= 0.4 * min) -> passes.
                CaretCandidate {
                    selector: Some(".pass-round".into()),
                    tag_name: "span".into(),
                    animation_names: vec!["blink-anim".into()],
                    iteration_counts: vec!["infinite".into()],
                    has_fill_or_border: true,
                    box_width_px: 8.0,
                    box_height_px: 8.0,
                    border_radius_px: 4.0,
                    page_top_px: 100.0,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("blinking-cursor", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 2);
    assert_eq!(res.findings[0].severity, Severity::Warning);
    assert!(!res.findings[0].advisory);
    assert_eq!(res.findings[1].severity, Severity::Advisory);
    assert!(res.findings[1].advisory);
    assert!(is_cursor_glyph("▌"));
    assert!(!is_cursor_glyph("ab"));
}

#[test]
fn blinking_cursor_surface_contracts_unknown_on_static_and_not_applicable_on_native() {
    let static_html = motion_snapshot("html", Some(MotionObservation::default()));
    let static_res = evaluate("blinking-cursor", &static_html, &RuleSettings::default());
    assert_eq!(static_res.status, Status::Unknown);
    assert!(static_res.notes.iter().any(|n| n.contains("live browser")));

    let native = motion_snapshot("ios", Some(MotionObservation::default()));
    let native_res = evaluate("blinking-cursor", &native, &RuleSettings::default());
    assert_eq!(native_res.status, Status::NotApplicable);
    assert!(native_res.notes.iter().any(|n| n.contains("Native")));
}

// ---------------------------------------------------------------------------
// 4. marquee
// ---------------------------------------------------------------------------

#[test]
fn marquee_flags_tags_and_contentful_loops_and_drops_browser_ornaments() {
    let candidates = vec![
        MarqueeLoopCandidate {
            selector: "marquee".into(),
            is_marquee_tag: true,
            ..Default::default()
        },
        MarqueeLoopCandidate {
            selector: ".flag-words".into(),
            animation_name: Some("crawl".into()),
            travel_pct: Some(50.0),
            carries_content: Some(true),
            ..Default::default()
        },
        // Contentless ornament: kept on static html, dropped on browser.
        MarqueeLoopCandidate {
            selector: ".pass-wave".into(),
            animation_name: Some("wave".into()),
            travel_pct: Some(50.0),
            carries_content: Some(false),
            ..Default::default()
        },
        // Below 20% threshold -> passes.
        MarqueeLoopCandidate {
            selector: ".slow-drift".into(),
            animation_name: Some("drift".into()),
            travel_pct: Some(19.9),
            carries_content: Some(true),
            ..Default::default()
        },
        // Single percentage paired with scale/opacity -> ignored.
        MarqueeLoopCandidate {
            selector: ".fade-slide".into(),
            animation_name: Some("fade".into()),
            travel_pct: Some(30.0),
            carries_content: Some(true),
            single_pct_with_scale_or_opacity: true,
            ..Default::default()
        },
    ];

    let browser = motion_snapshot(
        "browser",
        Some(MotionObservation {
            marquee_candidates: Some(candidates.clone()),
            ..Default::default()
        }),
    );
    let browser_res = evaluate("marquee", &browser, &RuleSettings::default());
    assert_eq!(browser_res.status, Status::Fail);
    assert_eq!(browser_res.severity, Severity::Warning);
    assert_eq!(browser_res.findings.len(), 2);

    let html = motion_snapshot(
        "html",
        Some(MotionObservation {
            marquee_candidates: Some(candidates),
            ..Default::default()
        }),
    );
    let html_res = evaluate("marquee", &html, &RuleSettings::default());
    assert_eq!(html_res.status, Status::Fail);
    assert_eq!(html_res.findings.len(), 3);
}

// ---------------------------------------------------------------------------
// 5. broken-image
// ---------------------------------------------------------------------------

#[test]
fn broken_image_flags_missing_empty_hash_and_honors_alternates_and_dynamic_bindings() {
    assert!(names_image_source("src"));
    assert!(names_image_source("data-src"));
    assert!(names_image_source("[attr.src]"));
    assert!(names_image_source("ngSrc"));
    assert!(!image_source_is_missing(
        "<img {src} alt=\"a\">",
        ".svelte",
        8192
    ));
    assert!(!image_source_is_missing("<img {...props} />", ".tsx", 8192));
    assert!(!image_source_is_missing(
        "<img :src=\"photo\" />",
        ".vue",
        8192
    ));
    assert!(image_source_is_missing(
        "<img src=\"#\" alt=\"x\">",
        ".html",
        8192
    ));

    let snapshot = motion_snapshot(
        "html",
        Some(MotionObservation {
            image_candidates: Some(vec![
                ImageSourceCandidate {
                    file_extension: ".html".into(),
                    raw_tag: Some("<img alt=\"Product\">".into()),
                    line: 10,
                    ..Default::default()
                },
                ImageSourceCandidate {
                    file_extension: ".html".into(),
                    raw_tag: Some("<img src=\"\">".into()),
                    line: 11,
                    ..Default::default()
                },
                ImageSourceCandidate {
                    file_extension: ".html".into(),
                    raw_tag: Some("<img src=\"#\">".into()),
                    line: 12,
                    ..Default::default()
                },
                ImageSourceCandidate {
                    file_extension: ".html".into(),
                    raw_tag: Some("<img srcset=\"a.png 1x\" alt=\"ok\">".into()),
                    line: 13,
                    ..Default::default()
                },
                ImageSourceCandidate {
                    file_extension: ".svelte".into(),
                    raw_tag: Some("<img {src} alt=\"bound\">".into()),
                    line: 14,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("broken-image", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 3);
    assert_eq!(
        res.findings[0].snippet.as_deref(),
        Some("<img> with no src attribute")
    );
    assert_eq!(res.findings[0].values["missing"], true);
    assert_eq!(res.findings[1].snippet.as_deref(), Some("<img src=\"\">"));
    assert_eq!(res.findings[2].snippet.as_deref(), Some("<img src=\"#\">"));
    assert!(res.notes.iter().any(|n| n.contains("404")));

    let browser_missing = motion_snapshot("browser", Some(MotionObservation::default()));
    assert_eq!(
        evaluate("broken-image", &browser_missing, &RuleSettings::default()).status,
        Status::Unknown
    );

    let browser_failing = motion_snapshot(
        "browser",
        Some(MotionObservation {
            image_candidates: Some(vec![
                ImageSourceCandidate {
                    selector: Some("img.hero".into()),
                    file_extension: ".html".into(),
                    raw_tag: Some("<img src=\"\" alt=\"Hero\">".into()),
                    line: 20,
                    ..Default::default()
                },
                ImageSourceCandidate {
                    selector: Some("img.logo".into()),
                    file_extension: ".html".into(),
                    raw_tag: Some("<img src=\"/logo.svg\" alt=\"Logo\">".into()),
                    line: 21,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let browser_res = evaluate("broken-image", &browser_failing, &RuleSettings::default());
    assert_eq!(browser_res.status, Status::Fail);
    assert_eq!(browser_res.severity, Severity::Warning);
    assert_eq!(browser_res.findings.len(), 1);
    assert_eq!(
        browser_res.findings[0].selector.as_deref(),
        Some("img.hero")
    );

    let native = motion_snapshot("ios", Some(MotionObservation::default()));
    assert_eq!(
        evaluate("broken-image", &native, &RuleSettings::default()).status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 6. script-error
// ---------------------------------------------------------------------------

#[test]
fn script_error_decodes_react_classifies_in_order_dedups_and_caps_each_class_at_three() {
    assert_eq!(
        decode_react_invariant("Minified React error #418; visit https://react.dev/errors/418"),
        "Minified React error #418: Hydration failed because the initial UI does not match what was rendered on the server."
    );
    assert_eq!(
        ad_tech_vendor(
            "err",
            Some("at init, https://cdn.googletagmanager.com/gtm.js:1:1")
        ),
        Some("Google Tag Manager")
    );
    assert_eq!(
        ad_tech_vendor("adsbygoogle.push failed", None),
        Some("Google Ads")
    );

    let snapshot = motion_snapshot(
        "browser",
        Some(MotionObservation {
            script_errors: Some(vec![
                // 4 ad-tech errors (capped at 3).
                PageScriptErrorEvent {
                    message: "Uncaught Error: ad 1".into(),
                    source: Some("at a, https://connect.facebook.net/en_US/fbevents.js:1:1".into()),
                },
                PageScriptErrorEvent {
                    message: "Uncaught Error: ad 2".into(),
                    source: Some("at b, https://www.googletagmanager.com/gtm.js:1:1".into()),
                },
                PageScriptErrorEvent {
                    message: "Uncaught Error: ad 3".into(),
                    source: Some("at c, https://cdn.example.com/prebid.min.js:1:1".into()),
                },
                PageScriptErrorEvent {
                    message: "Uncaught Error: ad 4".into(),
                    source: Some("at d, https://securepubads.g.doubleclick.net/tag.js:1:1".into()),
                },
                // Recoverable React hydration + interrupted play (advisory).
                PageScriptErrorEvent {
                    message: "Uncaught Error: Minified React error #418; visit https://react.dev".into(),
                    source: Some("at hydrate, https://app.example.com/main.js:10:2".into()),
                },
                PageScriptErrorEvent {
                    message: "Uncaught (in promise) AbortError: The play() request was interrupted by a call to pause().".into(),
                    source: None,
                },
                // Duplicate promise/non-promise pair (deduplicated to 1).
                PageScriptErrorEvent {
                    message: "Uncaught ReferenceError: appBoot is not defined".into(),
                    source: Some("at eval, <anonymous>:3:1".into()),
                },
                PageScriptErrorEvent {
                    message: "Uncaught (in promise) ReferenceError: appBoot is not defined".into(),
                    source: Some("at eval, <anonymous>:3:1".into()),
                },
                // 3 more first-party errors (total 4 unique -> capped at 3).
                PageScriptErrorEvent {
                    message: "Uncaught TypeError: null read 2".into(),
                    source: None,
                },
                PageScriptErrorEvent {
                    message: "Uncaught TypeError: null read 3".into(),
                    source: None,
                },
                PageScriptErrorEvent {
                    message: "Uncaught TypeError: null read 4".into(),
                    source: None,
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("script-error", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Error);
    // 3 ad_tech + 2 hydration_or_media + 3 counted = 8 findings.
    assert_eq!(res.findings.len(), 8);
    assert_eq!(res.evidence["replayable"], false);
    assert!(res.findings[0]
        .snippet
        .as_deref()
        .is_some_and(|s| s.contains("(third-party: Meta Pixel)")));

    let static_res = evaluate(
        "script-error",
        &motion_snapshot("server", Some(MotionObservation::default())),
        &RuleSettings::default(),
    );
    assert_eq!(static_res.status, Status::Unknown);
}

// ---------------------------------------------------------------------------
// 7. content-hidden-at-rest
// ---------------------------------------------------------------------------

#[test]
fn content_hidden_at_rest_enforces_all_three_thresholds_and_surface_gates() {
    // Boundary: 300 total, 90 hidden (exactly 30.0%, not > 30%) -> Pass.
    let at_boundary = motion_snapshot(
        "browser",
        Some(MotionObservation {
            visibility_tally: Some(RevealVisibilityTally {
                total_chars: 300,
                hidden_chars: 90,
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "content-hidden-at-rest",
            &at_boundary,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );

    // Below 150 hidden chars (149 of 200 = 74.5%) -> Pass.
    let below_hidden_floor = motion_snapshot(
        "browser",
        Some(MotionObservation {
            visibility_tally: Some(RevealVisibilityTally {
                total_chars: 200,
                hidden_chars: 149,
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "content-hidden-at-rest",
            &below_hidden_floor,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );

    // Failing: 180 of 300 (60%) with sample and unstarted slider note -> Fail (Error).
    let failing = motion_snapshot(
        "browser",
        Some(MotionObservation {
            visibility_tally: Some(RevealVisibilityTally {
                total_chars: 300,
                hidden_chars: 180,
                excluded_chars: 45,
                unstarted_slider_chars: 80,
                hidden_samples: vec!["Sign up now and start reading".into()],
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    let res = evaluate("content-hidden-at-rest", &failing, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Error);
    assert_eq!(res.findings.len(), 1);
    assert!(res.findings[0].message.contains("60% of page text"));
    assert!(res.notes.iter().any(|n| n.contains("unstarted slider")));

    // Invalid tally (hidden > total) -> Unknown.
    let invalid = motion_snapshot(
        "browser",
        Some(MotionObservation {
            visibility_tally: Some(RevealVisibilityTally {
                total_chars: 120,
                hidden_chars: 180,
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("content-hidden-at-rest", &invalid, &RuleSettings::default()).status,
        Status::Unknown
    );

    // Non-browser surfaces -> NotApplicable.
    for surface in ["server", "html", "svg", "ios"] {
        assert_eq!(
            evaluate(
                "content-hidden-at-rest",
                &motion_snapshot(surface, Some(MotionObservation::default())),
                &RuleSettings::default()
            )
            .status,
            Status::NotApplicable
        );
    }
}
