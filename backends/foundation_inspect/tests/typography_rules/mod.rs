//! Tests for Story 05 typography and rendered line-box rules.
#![allow(
    clippy::assert_is_empty,
    reason = "Test assertions check empty collections directly"
)]

use foundation_inspect::shared::{
    evaluate, CasingSample, DisplayHeadlineRecord, FinePrintTier, FontFaceStatus,
    FontStackObservation, FontStackSummary, HeadingGapSample, JustificationSample,
    LeadingExemption, LeadingSample, MicroTextSample, ProseLineBoxSample, RenderedFontFace,
    RoleSizeSample, RuleSettings, Severity, Snapshot, Status, TrackingSample,
    TypographyObservation, UiTextRole, WrappingBalanceSample, WrappingTargetKind, SNAPSHOT_VERSION,
};

fn typo_snapshot(surface: &str, typography: Option<TypographyObservation>) -> Snapshot {
    Snapshot {
        version: SNAPSHOT_VERSION,
        surface: surface.into(),
        target: "https://example.com/".into(),
        document: Some("doc-1".into()),
        headings: None,
        body_copy: None,
        containers: None,
        typography: typography.map(Box::new),
        geometry: None,
        paint: None,
        notes: Vec::new(),
    }
}

#[test]
fn snapshot_deserializes_legacy_json_without_typography_field() {
    let raw = r#"{
        "version": 1,
        "surface": "html",
        "target": "legacy.html",
        "document": null,
        "headings": [],
        "notes": []
    }"#;
    let parsed: Snapshot = serde_json::from_str(raw).expect("deserialize legacy snapshot");
    assert!(parsed.typography.is_none());
}

// ---------------------------------------------------------------------------
// 1. overused-font
// ---------------------------------------------------------------------------

#[test]
fn overused_font_flags_dominant_loaded_face() {
    let flagged = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            hostname: Some("example.com".into()),
            font_stacks: Some(FontStackSummary {
                faces: vec![
                    FontStackObservation {
                        font_family: "'Inter', sans-serif".into(),
                        element_count: 20,
                        boxed_char_share: Some(0.60),
                        latin_letter_share: None,
                        face_proven_unloaded: Some(false),
                        ..Default::default()
                    },
                    FontStackObservation {
                        font_family: "Georgia, serif".into(),
                        element_count: 5,
                        boxed_char_share: Some(0.40),
                        ..Default::default()
                    },
                ],
                total_text_elements: 25,
                page_is_mostly_cjk: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    let res = evaluate("overused-font", &flagged, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["primaryFont"], "inter");
}

#[test]
fn overused_font_passes_exemptions() {
    // Tie stands down.
    let tied = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            font_stacks: Some(FontStackSummary {
                faces: vec![
                    FontStackObservation {
                        font_family: "Inter, sans-serif".into(),
                        element_count: 10,
                        boxed_char_share: Some(0.50),
                        ..Default::default()
                    },
                    FontStackObservation {
                        font_family: "Georgia, serif".into(),
                        element_count: 10,
                        boxed_char_share: Some(0.50),
                        ..Default::default()
                    },
                ],
                total_text_elements: 20,
                page_is_mostly_cjk: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("overused-font", &tied, &RuleSettings::default()).status,
        Status::Pass
    );

    // Brand domain exemption: Roboto on google.com passes.
    let brand = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            hostname: Some("docs.google.com".into()),
            font_stacks: Some(FontStackSummary {
                faces: vec![FontStackObservation {
                    font_family: "Roboto, sans-serif".into(),
                    element_count: 25,
                    boxed_char_share: Some(0.90),
                    ..Default::default()
                }],
                total_text_elements: 25,
                page_is_mostly_cjk: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("overused-font", &brand, &RuleSettings::default()).status,
        Status::Pass
    );

    // Low character share (< 5%) passes.
    let low_share = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            font_stacks: Some(FontStackSummary {
                faces: vec![FontStackObservation {
                    font_family: "Inter".into(),
                    element_count: 20,
                    boxed_char_share: Some(0.049),
                    ..Default::default()
                }],
                total_text_elements: 20,
                page_is_mostly_cjk: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("overused-font", &low_share, &RuleSettings::default()).status,
        Status::Pass
    );

    // Proven unloaded web font via face lists stands down.
    let unloaded = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            font_stacks: Some(FontStackSummary {
                faces: vec![FontStackObservation {
                    font_family: "GeistSans, sans-serif".into(),
                    element_count: 24,
                    boxed_char_share: Some(0.80),
                    ..Default::default()
                }],
                total_text_elements: 24,
                page_is_mostly_cjk: Some(false),
                document_font_faces: Some(vec![FontFaceStatus {
                    family: "Geist Sans".into(),
                    status: "error".into(),
                }]),
                rendered_faces: Some(vec![RenderedFontFace {
                    family: "GeistSans".into(),
                    drawn: false,
                }]),
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("overused-font", &unloaded, &RuleSettings::default()).status,
        Status::Pass
    );
}

#[test]
fn overused_font_boundary_missing_evidence_and_inapplicable_surface() {
    // Boundary: 19 text elements passes on browser.
    let nineteen = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            font_stacks: Some(FontStackSummary {
                faces: vec![FontStackObservation {
                    font_family: "Inter".into(),
                    element_count: 19,
                    boxed_char_share: Some(1.0),
                    ..Default::default()
                }],
                total_text_elements: 19,
                page_is_mostly_cjk: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("overused-font", &nineteen, &RuleSettings::default()).status,
        Status::Pass
    );

    // Missing observations -> Unknown.
    let missing = typo_snapshot("browser", None);
    assert_eq!(
        evaluate("overused-font", &missing, &RuleSettings::default()).status,
        Status::Unknown
    );

    // SVG surface -> NotApplicable.
    let svg = typo_snapshot("svg", None);
    assert_eq!(
        evaluate("overused-font", &svg, &RuleSettings::default()).status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 2. flat-type-hierarchy
// ---------------------------------------------------------------------------

#[test]
fn flat_type_hierarchy_flags_flat_ladder_passes_boundary_and_advises_on_weight() {
    let flat = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            role_sizes: Some(vec![
                RoleSizeSample {
                    role: "body".into(),
                    font_size_px: 16.0,
                    font_weight: Some(400.0),
                },
                RoleSizeSample {
                    role: "h2".into(),
                    font_size_px: 16.0,
                    font_weight: Some(400.0),
                },
                RoleSizeSample {
                    role: "h1".into(),
                    font_size_px: 18.0,
                    font_weight: Some(400.0),
                },
            ]),
            ..Default::default()
        }),
    );
    let flat_res = evaluate("flat-type-hierarchy", &flat, &RuleSettings::default());
    assert_eq!(flat_res.status, Status::Fail);
    assert_eq!(flat_res.severity, Severity::Warning);
    assert_eq!(flat_res.findings[0].values["largestStep"], 1.13);

    // Boundary: 16 -> 20 -> 25 has adjacent ratio 1.25 -> Pass.
    let boundary = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            role_sizes: Some(vec![
                RoleSizeSample {
                    role: "body".into(),
                    font_size_px: 16.0,
                    font_weight: Some(400.0),
                },
                RoleSizeSample {
                    role: "h2".into(),
                    font_size_px: 20.0,
                    font_weight: Some(600.0),
                },
                RoleSizeSample {
                    role: "h1".into(),
                    font_size_px: 25.0,
                    font_weight: Some(700.0),
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("flat-type-hierarchy", &boundary, &RuleSettings::default()).status,
        Status::Pass
    );

    // Weight separation (>= 200 on >= 80% of headings) -> Advisory.
    let weight_sep = typo_snapshot(
        "html",
        Some(TypographyObservation {
            role_sizes: Some(vec![
                RoleSizeSample {
                    role: "body".into(),
                    font_size_px: 16.0,
                    font_weight: Some(400.0),
                },
                RoleSizeSample {
                    role: "h2".into(),
                    font_size_px: 16.0,
                    font_weight: Some(600.0),
                },
                RoleSizeSample {
                    role: "h1".into(),
                    font_size_px: 18.0,
                    font_weight: Some(600.0),
                },
            ]),
            ..Default::default()
        }),
    );
    let adv_res = evaluate("flat-type-hierarchy", &weight_sep, &RuleSettings::default());
    assert_eq!(adv_res.status, Status::Advisory);
    assert_eq!(adv_res.severity, Severity::Advisory);
    assert!(adv_res.findings[0].advisory);
}

#[test]
fn flat_type_hierarchy_unknown_on_server_and_not_applicable_on_svg() {
    let server = typo_snapshot("server", None);
    assert_eq!(
        evaluate("flat-type-hierarchy", &server, &RuleSettings::default()).status,
        Status::Unknown
    );

    let missing = typo_snapshot("browser", Some(TypographyObservation::default()));
    assert_eq!(
        evaluate("flat-type-hierarchy", &missing, &RuleSettings::default()).status,
        Status::Unknown
    );

    let svg = typo_snapshot("svg", None);
    assert_eq!(
        evaluate("flat-type-hierarchy", &svg, &RuleSettings::default()).status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 3. italic-serif-display
// ---------------------------------------------------------------------------

#[test]
fn italic_serif_display_flags_48px_and_passes_47px_or_roman() {
    let flagged = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            display_headlines: Some(vec![DisplayHeadlineRecord {
                tag_name: "h1".into(),
                selector: Some("h1.hero".into()),
                font_style: "italic".into(),
                font_family: Some("'Fraunces', Georgia, serif".into()),
                font_size_px: 48.0,
                text: "Build faster with clarity".into(),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("italic-serif-display", &flagged, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings[0].values["primary"], "fraunces");
    assert_eq!(res.findings[0].values["fontSizePx"], 48.0);

    // Boundary 47px italic serif and 88px normal serif pass.
    let clear = typo_snapshot(
        "html",
        Some(TypographyObservation {
            display_headlines: Some(vec![
                DisplayHeadlineRecord {
                    tag_name: "h1".into(),
                    font_style: "italic".into(),
                    font_family: Some("'Fraunces', Georgia, serif".into()),
                    font_size_px: 47.0,
                    text: "Below threshold".into(),
                    ..Default::default()
                },
                DisplayHeadlineRecord {
                    tag_name: "h1".into(),
                    font_style: "normal".into(),
                    font_family: Some("'Fraunces', Georgia, serif".into()),
                    font_size_px: 88.0,
                    text: "Roman serif display".into(),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("italic-serif-display", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "italic-serif-display",
            &typo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "italic-serif-display",
            &typo_snapshot("svg", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 4. oversized-h1
// ---------------------------------------------------------------------------

#[test]
fn oversized_h1_flags_dominant_72px_40_char_and_passes_boundaries() {
    let flagged = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            display_headlines: Some(vec![DisplayHeadlineRecord {
                tag_name: "h1".into(),
                font_size_px: 72.0,
                text: "A headline that has exactly forty chars!".into(),
                text_utf16_len: Some(40),
                below_fold: Some(false),
                viewport_height_ratio: Some(0.28),
                viewport_area_ratio: Some(0.20),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("oversized-h1", &flagged, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings[0].values["characters"], 40);

    // Boundaries: 39 chars, 71px, below fold, or non-dominant viewport all pass.
    let clear = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            display_headlines: Some(vec![
                DisplayHeadlineRecord {
                    tag_name: "h1".into(),
                    font_size_px: 72.0,
                    text_utf16_len: Some(39),
                    below_fold: Some(false),
                    viewport_height_ratio: Some(0.35),
                    ..Default::default()
                },
                DisplayHeadlineRecord {
                    tag_name: "h1".into(),
                    font_size_px: 71.0,
                    text_utf16_len: Some(50),
                    below_fold: Some(false),
                    viewport_height_ratio: Some(0.35),
                    ..Default::default()
                },
                DisplayHeadlineRecord {
                    tag_name: "h1".into(),
                    font_size_px: 96.0,
                    text_utf16_len: Some(50),
                    below_fold: Some(true),
                    viewport_height_ratio: Some(0.35),
                    ..Default::default()
                },
                DisplayHeadlineRecord {
                    tag_name: "h1".into(),
                    font_size_px: 96.0,
                    text_utf16_len: Some(50),
                    below_fold: Some(false),
                    viewport_height_ratio: Some(0.20),
                    viewport_area_ratio: Some(0.20),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("oversized-h1", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "oversized-h1",
            &typo_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "oversized-h1",
            &typo_snapshot("svg", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 5. tiny-text
// ---------------------------------------------------------------------------

#[test]
fn tiny_text_flags_below_12px_passes_boundary_and_reports_unknown_for_unscaled_svg() {
    let flagged = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            micro_text: Some(vec![
                MicroTextSample {
                    tag_name: "p".into(),
                    selector: Some("p.small".into()),
                    own_text_utf16_len: 30,
                    total_text_utf16_len: 30,
                    drawn_font_size_px: Some(11.9),
                    ..Default::default()
                },
                MicroTextSample {
                    tag_name: "p".into(),
                    own_text_utf16_len: 30,
                    total_text_utf16_len: 30,
                    drawn_font_size_px: Some(12.0),
                    ..Default::default()
                },
                MicroTextSample {
                    tag_name: "p".into(),
                    own_text_utf16_len: 25,
                    total_text_utf16_len: 25,
                    drawn_font_size_px: Some(10.0),
                    is_exempt_context: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("tiny-text", &flagged, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["fontSizePx"], 11.9);

    // Static HTML containing unscaled SVG text -> Unknown.
    let unscaled_svg = typo_snapshot(
        "html",
        Some(TypographyObservation {
            micro_text: Some(vec![MicroTextSample {
                tag_name: "text".into(),
                own_text_utf16_len: 25,
                total_text_utf16_len: 25,
                drawn_font_size_px: None,
                is_svg_text: true,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let unknown_res = evaluate("tiny-text", &unscaled_svg, &RuleSettings::default());
    assert_eq!(unknown_res.status, Status::Unknown);
    assert!(unknown_res
        .notes
        .iter()
        .any(|note| note.contains("viewBox")));

    assert_eq!(
        evaluate(
            "tiny-text",
            &typo_snapshot("svg", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 6. undersized-ui-text
// ---------------------------------------------------------------------------

#[test]
fn undersized_ui_text_enforces_11px_functional_and_10px_smallprint_with_tolerance() {
    let snapshot = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            micro_text: Some(vec![
                // 10.9px interactive nav link -> Fail (11.0 - 10.9 = 0.1 >= 0.1).
                MicroTextSample {
                    tag_name: "a".into(),
                    selector: Some("nav a".into()),
                    text: Some("Docs".into()),
                    own_text_utf16_len: 4,
                    total_text_utf16_len: 4,
                    drawn_font_size_px: Some(10.9),
                    role_kind: UiTextRole::Interactive,
                    ..Default::default()
                },
                // 9.9px non-interactive footer legal note -> Fail (10.0 - 9.9 = 0.1 >= 0.1).
                MicroTextSample {
                    tag_name: "p".into(),
                    selector: Some("footer p.legal".into()),
                    text: Some("Copyright 2026".into()),
                    own_text_utf16_len: 14,
                    total_text_utf16_len: 14,
                    drawn_font_size_px: Some(9.9),
                    role_kind: UiTextRole::Furniture,
                    smallprint_tier: FinePrintTier::Advisory,
                    ..Default::default()
                },
                // 10.0px non-interactive footer legal note -> Pass.
                MicroTextSample {
                    tag_name: "p".into(),
                    own_text_utf16_len: 14,
                    total_text_utf16_len: 14,
                    drawn_font_size_px: Some(10.0),
                    role_kind: UiTextRole::Furniture,
                    smallprint_tier: FinePrintTier::Advisory,
                    ..Default::default()
                },
                // 10.95px interactive link -> Pass within 0.1px tolerance.
                MicroTextSample {
                    tag_name: "a".into(),
                    own_text_utf16_len: 4,
                    total_text_utf16_len: 4,
                    drawn_font_size_px: Some(10.95),
                    role_kind: UiTextRole::Interactive,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("undersized-ui-text", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 2);
    assert_eq!(res.findings[0].values["floorPx"], 11.0);
    assert_eq!(res.findings[1].values["floorPx"], 10.0);

    assert_eq!(
        evaluate(
            "undersized-ui-text",
            &typo_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "undersized-ui-text",
            &typo_snapshot("svg", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 7. extreme-negative-tracking
// ---------------------------------------------------------------------------

#[test]
fn extreme_negative_tracking_checks_body_display_boundaries_and_cjk() {
    let snapshot = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            tracking: Some(vec![
                // -0.08em at 16px -> Fail.
                TrackingSample {
                    selector: Some("p.crushed".into()),
                    text: Some("Crushed paragraph copy with one 汉 character.".into()),
                    font_size_px: 16.0,
                    letter_spacing_px: Some(-1.28),
                    has_direct_text_gt_10: true,
                    total_text_utf16_len: 45,
                    ..Default::default()
                },
                // -0.07em at 16px -> Pass (strict less-than).
                TrackingSample {
                    text: Some("Exact reading boundary paragraph copy.".into()),
                    font_size_px: 16.0,
                    letter_spacing_px: Some(-1.12),
                    has_direct_text_gt_10: true,
                    total_text_utf16_len: 38,
                    ..Default::default()
                },
                // -0.08em at 40px -> Pass (display limit is -0.09em).
                TrackingSample {
                    text: Some("Display headline tightened optically.".into()),
                    font_size_px: 40.0,
                    letter_spacing_px: Some(-3.2),
                    has_direct_text_gt_10: true,
                    total_text_utf16_len: 37,
                    ..Default::default()
                },
                // Mostly CJK at -0.10em -> Pass.
                TrackingSample {
                    text: Some("赓续长征精神奋进复兴征程全面推进高质量发展".into()),
                    font_size_px: 18.0,
                    letter_spacing_px: Some(-1.8),
                    has_direct_text_gt_10: true,
                    total_text_utf16_len: 21,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate(
        "extreme-negative-tracking",
        &snapshot,
        &RuleSettings::default(),
    );
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["trackingEm"], -0.08);
    assert_eq!(res.findings[0].values["limitEm"], -0.07);

    // Unresolved tracking -> Unknown.
    let unresolved = typo_snapshot(
        "html",
        Some(TypographyObservation {
            tracking: Some(vec![TrackingSample {
                font_size_px: 16.0,
                letter_spacing_px: None,
                letter_spacing_unresolved: true,
                has_direct_text_gt_10: true,
                total_text_utf16_len: 30,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "extreme-negative-tracking",
            &unresolved,
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );

    // Server regex surface -> NotApplicable.
    assert_eq!(
        evaluate(
            "extreme-negative-tracking",
            &typo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 8. wide-tracking
// ---------------------------------------------------------------------------

#[test]
fn wide_tracking_flags_above_0_05em_and_exempts_boundary_and_caps_labels() {
    let snapshot = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            tracking: Some(vec![
                // 0.06em body copy -> Fail.
                TrackingSample {
                    selector: Some("p.wide".into()),
                    text: Some("Lowercase body paragraph tracked too wide.".into()),
                    font_size_px: 16.0,
                    letter_spacing_px: Some(0.96),
                    has_direct_text_gt_10: true,
                    total_text_utf16_len: 42,
                    ..Default::default()
                },
                // 0.05em boundary -> Pass.
                TrackingSample {
                    text: Some("Lowercase body paragraph at the exact boundary.".into()),
                    font_size_px: 16.0,
                    letter_spacing_px: Some(0.8),
                    has_direct_text_gt_10: true,
                    total_text_utf16_len: 47,
                    ..Default::default()
                },
                // 0.18em uppercase eyebrow -> Pass.
                TrackingSample {
                    text: Some("FALL 2026 TECHNOLOGY PREVIEW".into()),
                    font_size_px: 12.0,
                    letter_spacing_px: Some(2.16),
                    has_direct_text_gt_10: true,
                    total_text_utf16_len: 28,
                    is_caps_or_control_label: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("wide-tracking", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["trackingEm"], 0.06);

    assert_eq!(
        evaluate(
            "wide-tracking",
            &typo_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "wide-tracking",
            &typo_snapshot("svg", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 9. tight-leading
// ---------------------------------------------------------------------------

#[test]
fn tight_leading_rounds_to_two_decimals_and_applies_exemptions() {
    let snapshot = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            leading: Some(vec![
                // 1.294 rounds to 1.29 < 1.3 -> Fail.
                LeadingSample {
                    selector: Some("p.tight".into()),
                    is_heading: false,
                    has_direct_text: true,
                    font_size_px: 16.0,
                    line_pitch_px: Some(16.0 * 1.294),
                    total_text_utf16_len: 90,
                    wraps_multiline: Some(true),
                    exemption: LeadingExemption::None,
                    is_fine_print: false,
                    line: None,
                },
                // 1.296 rounds to 1.30 >= 1.3 -> Pass.
                LeadingSample {
                    selector: None,
                    is_heading: false,
                    has_direct_text: true,
                    font_size_px: 16.0,
                    line_pitch_px: Some(16.0 * 1.296),
                    total_text_utf16_len: 90,
                    wraps_multiline: Some(true),
                    exemption: LeadingExemption::None,
                    is_fine_print: false,
                    line: None,
                },
                // Bold title exemption -> Pass.
                LeadingSample {
                    selector: None,
                    is_heading: false,
                    has_direct_text: true,
                    font_size_px: 18.0,
                    line_pitch_px: Some(18.0 * 1.15),
                    total_text_utf16_len: 75,
                    wraps_multiline: Some(true),
                    exemption: LeadingExemption::BoldTitle,
                    is_fine_print: false,
                    line: None,
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("tight-leading", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].message, "line-height 1.29x (need >=1.3)");

    // Unresolved line-height -> Unknown.
    let unresolved = typo_snapshot(
        "html",
        Some(TypographyObservation {
            leading: Some(vec![LeadingSample {
                selector: None,
                is_heading: false,
                has_direct_text: true,
                font_size_px: 16.0,
                line_pitch_px: None,
                total_text_utf16_len: 80,
                wraps_multiline: None,
                exemption: LeadingExemption::None,
                is_fine_print: false,
                line: None,
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("tight-leading", &unresolved, &RuleSettings::default()).status,
        Status::Unknown
    );

    assert_eq!(
        evaluate(
            "tight-leading",
            &typo_snapshot("svg", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 10. all-caps-body
// ---------------------------------------------------------------------------

#[test]
fn all_caps_body_flags_80_chars_and_passes_79_chars_or_heading() {
    let snapshot = typo_snapshot(
        "html",
        Some(TypographyObservation {
            casing: Some(vec![
                CasingSample {
                    selector: Some("p.caps".into()),
                    is_heading: false,
                    text_transform: "uppercase".into(),
                    own_text_utf16_len: 80,
                    line: Some(12),
                },
                CasingSample {
                    is_heading: false,
                    text_transform: "uppercase".into(),
                    own_text_utf16_len: 79,
                    ..Default::default()
                },
                CasingSample {
                    is_heading: true,
                    text_transform: "uppercase".into(),
                    own_text_utf16_len: 80,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("all-caps-body", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["characters"], 80);
    assert_eq!(res.findings[0].line, 12);

    assert_eq!(
        evaluate(
            "all-caps-body",
            &typo_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "all-caps-body",
            &typo_snapshot("svg", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 11. justified-text
// ---------------------------------------------------------------------------

#[test]
fn justified_text_flags_45_chars_and_passes_wide_hyphenated_single_line_or_arabic() {
    let snapshot = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            justified: Some(vec![
                // 360px / (16 * 0.5) = 45.0 chars/line -> Fail.
                JustificationSample {
                    selector: Some("p.narrow".into()),
                    has_direct_text: true,
                    text_align: "justify".into(),
                    effective_hyphens: "none".into(),
                    measure_px: Some(360.0),
                    font_size_px: 16.0,
                    renders_two_lines: Some(true),
                    word_space_free_script: false,
                    ..Default::default()
                },
                // 368px / (16 * 0.5) = 46.0 chars/line -> Pass.
                JustificationSample {
                    has_direct_text: true,
                    text_align: "justify".into(),
                    effective_hyphens: "none".into(),
                    measure_px: Some(368.0),
                    font_size_px: 16.0,
                    renders_two_lines: Some(true),
                    ..Default::default()
                },
                // hyphens: auto -> Pass.
                JustificationSample {
                    has_direct_text: true,
                    text_align: "justify".into(),
                    effective_hyphens: "auto".into(),
                    measure_px: Some(256.0),
                    font_size_px: 16.0,
                    renders_two_lines: Some(true),
                    ..Default::default()
                },
                // Single line -> Pass.
                JustificationSample {
                    has_direct_text: true,
                    text_align: "justify".into(),
                    effective_hyphens: "none".into(),
                    measure_px: Some(256.0),
                    font_size_px: 16.0,
                    renders_two_lines: Some(false),
                    ..Default::default()
                },
                // Arabic script -> Pass.
                JustificationSample {
                    has_direct_text: true,
                    text: Some("هذه فقرة عربية لا تعتمد على مسافات الكلمات للتبرير".into()),
                    text_align: "justify".into(),
                    effective_hyphens: "none".into(),
                    measure_px: Some(256.0),
                    font_size_px: 16.0,
                    renders_two_lines: Some(true),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("justified-text", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["charsPerLine"], 45.0);

    // Unresolved percentage width -> Unknown.
    let unresolved = typo_snapshot(
        "server",
        Some(TypographyObservation {
            justified: Some(vec![JustificationSample {
                has_direct_text: true,
                text_align: "justify".into(),
                effective_hyphens: "none".into(),
                measure_px: None,
                font_size_px: 16.0,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("justified-text", &unresolved, &RuleSettings::default()).status,
        Status::Unknown
    );

    assert_eq!(
        evaluate(
            "justified-text",
            &typo_snapshot("svg", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 12. line-length
// ---------------------------------------------------------------------------

#[test]
fn line_length_flags_two_long_lines_respects_fine_print_and_returns_unknown_without_layout() {
    let snapshot = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            prose_line_boxes: Some(vec![
                // 2 of 3 lines > 85 chars -> Fail.
                ProseLineBoxSample {
                    selector: Some("p.wide".into()),
                    is_reading_block: true,
                    box_width_px: 1180.0,
                    own_line_widths_px: Some(vec![1150.0, 1140.0, 420.0]),
                    own_rendered_chars: 240,
                    configured_line_max: Some(80.0),
                    fine_print_tier: FinePrintTier::None,
                },
                // 1 long line + short tail -> Pass.
                ProseLineBoxSample {
                    selector: None,
                    is_reading_block: true,
                    box_width_px: 1180.0,
                    own_line_widths_px: Some(vec![1150.0, 200.0]),
                    own_rendered_chars: 110,
                    configured_line_max: Some(80.0),
                    fine_print_tier: FinePrintTier::None,
                },
                // Exempt legal fine print -> Pass.
                ProseLineBoxSample {
                    selector: None,
                    is_reading_block: true,
                    box_width_px: 1180.0,
                    own_line_widths_px: Some(vec![1150.0, 1140.0, 420.0]),
                    own_rendered_chars: 240,
                    configured_line_max: Some(80.0),
                    fine_print_tier: FinePrintTier::Exempt,
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("line-length", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["longLines"], 2);
    assert_eq!(res.findings[0].values["renderedLines"], 3);

    // Advisory fine print only -> Status::Advisory.
    let advisory_only = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            prose_line_boxes: Some(vec![ProseLineBoxSample {
                selector: None,
                is_reading_block: true,
                box_width_px: 1180.0,
                own_line_widths_px: Some(vec![1150.0, 1140.0, 420.0]),
                own_rendered_chars: 240,
                configured_line_max: Some(80.0),
                fine_print_tier: FinePrintTier::Advisory,
            }]),
            ..Default::default()
        }),
    );
    let adv_res = evaluate("line-length", &advisory_only, &RuleSettings::default());
    assert_eq!(adv_res.status, Status::Advisory);
    assert_eq!(adv_res.severity, Severity::Advisory);

    // Non-layout surfaces and missing line widths -> Unknown.
    for surface in ["server", "html", "svg", "ios"] {
        assert_eq!(
            evaluate(
                "line-length",
                &typo_snapshot(surface, None),
                &RuleSettings::default()
            )
            .status,
            Status::Unknown
        );
    }
    let missing_widths = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            prose_line_boxes: Some(vec![ProseLineBoxSample {
                selector: None,
                is_reading_block: true,
                box_width_px: 1180.0,
                own_line_widths_px: None,
                own_rendered_chars: 240,
                configured_line_max: Some(80.0),
                fine_print_tier: FinePrintTier::None,
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("line-length", &missing_widths, &RuleSettings::default()).status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 13. heading-rhythm
// ---------------------------------------------------------------------------

#[test]
fn heading_rhythm_requires_two_violations_and_skips_cards_and_separators() {
    // Single crowded heading -> Pass.
    let one = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            heading_gaps: Some(vec![
                HeadingGapSample {
                    heading_tag: "h2".into(),
                    trimmed_text: "Pricing".into(),
                    above_gap_px: 8.0,
                    below_gap_px: 40.0,
                    ..Default::default()
                },
                // Inside small card -> skipped.
                HeadingGapSample {
                    heading_tag: "h3".into(),
                    trimmed_text: "Card Title".into(),
                    above_gap_px: 8.0,
                    below_gap_px: 40.0,
                    inside_small_card: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("heading-rhythm", &one, &RuleSettings::default()).status,
        Status::Pass
    );

    // Two qualifying headings (one crowded, one even under running prose) -> Fail.
    let two = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            heading_gaps: Some(vec![
                HeadingGapSample {
                    heading_tag: "h2".into(),
                    trimmed_text: "Pricing".into(),
                    above_gap_px: 8.0,
                    below_gap_px: 40.0,
                    ..Default::default()
                },
                HeadingGapSample {
                    heading_tag: "h2".into(),
                    trimmed_text: "Teams".into(),
                    above_gap_px: 24.5,
                    below_gap_px: 24.0,
                    above_ends_in_prose: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("heading-rhythm", &two, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 2);
    assert_eq!(res.findings[0].values["headingsOnPage"], 2);

    assert_eq!(
        evaluate(
            "heading-rhythm",
            &typo_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 14. straggler
// ---------------------------------------------------------------------------

#[test]
fn straggler_advises_at_30_percent_and_passes_two_words_or_pretty_wrap() {
    let snapshot = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            wrapping_balance: Some(vec![
                // Lone trailing word at exactly 30% of widest -> Advisory.
                WrappingBalanceSample {
                    selector: Some("p.copy".into()),
                    target_kind: WrappingTargetKind::Prose,
                    line_widths_px: Some(vec![300.0, 290.0, 90.0]),
                    word_count: 18,
                    last_word: Some("text.".into()),
                    text_wrap_value: "wrap".into(),
                    authored_breaks: false,
                    is_single_face: true,
                    is_cjk: false,
                    is_painted: true,
                    estimated_widest_chars: Some(40.0),
                    last_words_share_row: Some(false),
                },
                // Two words share last row -> Pass.
                WrappingBalanceSample {
                    target_kind: WrappingTargetKind::Prose,
                    line_widths_px: Some(vec![300.0, 290.0, 80.0]),
                    word_count: 18,
                    text_wrap_value: "wrap".into(),
                    estimated_widest_chars: Some(40.0),
                    last_words_share_row: Some(true),
                    ..Default::default()
                },
                // text-wrap: pretty -> Pass.
                WrappingBalanceSample {
                    target_kind: WrappingTargetKind::Prose,
                    line_widths_px: Some(vec![300.0, 290.0, 60.0]),
                    word_count: 18,
                    text_wrap_value: "pretty".into(),
                    estimated_widest_chars: Some(40.0),
                    last_words_share_row: Some(false),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("straggler", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 1);
    assert!(res.findings[0].advisory);
    assert_eq!(res.findings[0].values["word"], "text.");

    // Missing last-word rects -> Unknown.
    let missing_rects = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            wrapping_balance: Some(vec![WrappingBalanceSample {
                target_kind: WrappingTargetKind::Prose,
                line_widths_px: Some(vec![320.0, 310.0, 40.0]),
                word_count: 18,
                text_wrap_value: "wrap".into(),
                estimated_widest_chars: Some(40.0),
                last_words_share_row: None,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("straggler", &missing_rects, &RuleSettings::default()).status,
        Status::Unknown
    );

    assert_eq!(
        evaluate(
            "straggler",
            &typo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 15. unbalanced-heading
// ---------------------------------------------------------------------------

#[test]
fn unbalanced_heading_advises_below_35_percent_and_passes_boundaries() {
    let snapshot = typo_snapshot(
        "browser",
        Some(TypographyObservation {
            wrapping_balance: Some(vec![
                // 34% tail ratio on 2-line heading -> Advisory.
                WrappingBalanceSample {
                    selector: Some("h1.hero".into()),
                    target_kind: WrappingTargetKind::Heading,
                    line_widths_px: Some(vec![300.0, 102.0]),
                    word_count: 8,
                    text_wrap_value: "wrap".into(),
                    is_single_face: true,
                    is_painted: true,
                    estimated_widest_chars: Some(28.0),
                    ..Default::default()
                },
                // 35% boundary -> Pass.
                WrappingBalanceSample {
                    target_kind: WrappingTargetKind::Heading,
                    line_widths_px: Some(vec![300.0, 105.0]),
                    word_count: 8,
                    text_wrap_value: "wrap".into(),
                    estimated_widest_chars: Some(28.0),
                    ..Default::default()
                },
                // 4-line heading -> Pass.
                WrappingBalanceSample {
                    target_kind: WrappingTargetKind::Heading,
                    line_widths_px: Some(vec![300.0, 290.0, 280.0, 40.0]),
                    word_count: 16,
                    text_wrap_value: "wrap".into(),
                    estimated_widest_chars: Some(28.0),
                    ..Default::default()
                },
                // text-wrap: balance -> Pass.
                WrappingBalanceSample {
                    target_kind: WrappingTargetKind::Heading,
                    line_widths_px: Some(vec![300.0, 60.0]),
                    word_count: 8,
                    text_wrap_value: "balance".into(),
                    estimated_widest_chars: Some(28.0),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("unbalanced-heading", &snapshot, &RuleSettings::default());
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 1);
    assert!(res.findings[0].advisory);
    assert_eq!(res.findings[0].values["tailShare"], 0.34);

    assert_eq!(
        evaluate(
            "unbalanced-heading",
            &typo_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}
