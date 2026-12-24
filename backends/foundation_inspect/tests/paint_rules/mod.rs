//! Tests for Story 07 paint, border, shadow, background, and visible contrast rules.
#![allow(
    clippy::assert_is_empty,
    clippy::too_many_lines,
    reason = "Integration test cases construct multi-scenario fixture snapshots inline"
)]

use foundation_inspect::shared::{
    evaluate, ratio_label, AiPaletteElement, AiPaletteObservation, BorderAccentBox, BoxRect,
    ClipContourSample, GradientTextDecl, GridBackgroundBlock, HairlineHaloCard, HairlineHaloRow,
    HardOffsetShadowSample, InlineSvgScene, PaintObservation, RadialHaloSample,
    RadialSpotlightSample, RadialStopSample, RasterBuriedForm, RasterLayerSample,
    RepeatingGradientSample, RgbaColor, RootCreamSample, RuleSettings, Severity,
    ShadowElementSample, ShadowLayerSample, ShadowProperty, Snapshot, Status, StripeDeclaration,
    StripeForm, TextContrastSample, SNAPSHOT_VERSION,
};

fn paint_snapshot(surface: &str, paint: Option<PaintObservation>) -> Snapshot {
    Snapshot {
        version: SNAPSHOT_VERSION,
        surface: surface.into(),
        target: "https://example.com/".into(),
        document: Some("doc-1".into()),
        headings: None,
        body_copy: None,
        containers: None,
        typography: None,
        geometry: None,
        paint: paint.map(Box::new),
        notes: Vec::new(),
        ..Snapshot::default()
    }
}

#[test]
fn snapshot_deserializes_legacy_json_without_paint_field() {
    let raw = r#"{
        "version": 1,
        "surface": "html",
        "target": "legacy.html",
        "document": null,
        "headings": [],
        "notes": []
    }"#;
    let parsed: Snapshot = serde_json::from_str(raw).expect("deserialize legacy snapshot");
    assert!(parsed.paint.is_none());
}

// ---------------------------------------------------------------------------
// 1. gray-on-color
// ---------------------------------------------------------------------------

#[test]
fn gray_on_color_flags_computed_and_class_pairs_and_passes_neutrals_and_states() {
    let failing = paint_snapshot(
        "browser",
        Some(PaintObservation {
            text_samples: Some(vec![
                TextContrastSample {
                    selector: Some("#flag-gray-on-navy".into()),
                    text_color: Some(RgbaColor::rgb(209.0, 213.0, 219.0)), // #d1d5db
                    effective_bg: Some(RgbaColor::rgb(30.0, 58.0, 138.0)), // #1e3a8a
                    ..Default::default()
                },
                TextContrastSample {
                    selector: Some("#flag-tw".into()),
                    class_list: Some("text-gray-400 bg-blue-600".into()),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("gray-on-color", &failing, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 2);
    assert_eq!(
        res.findings[0].snippet.as_deref(),
        Some("text #d1d5db on bg #1e3a8a")
    );
    assert_eq!(
        res.findings[1].snippet.as_deref(),
        Some("text-gray-400 on bg-blue-600")
    );

    // Near-white ink, near-black Tailwind gray-800, hover variant, and pale tint pass.
    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            text_samples: Some(vec![
                TextContrastSample {
                    selector: Some("#off-white".into()),
                    text_color: Some(RgbaColor::rgb(229.0, 231.0, 235.0)), // lightness ~0.91
                    effective_bg: Some(RgbaColor::rgb(30.0, 58.0, 138.0)),
                    ..Default::default()
                },
                TextContrastSample {
                    selector: Some("#near-black-tw".into()),
                    class_list: Some("text-gray-800 bg-yellow-400".into()),
                    ..Default::default()
                },
                TextContrastSample {
                    selector: Some("#hover-tw".into()),
                    class_list: Some("hover:text-gray-400 bg-blue-600".into()),
                    ..Default::default()
                },
                TextContrastSample {
                    selector: Some("#pale-tint".into()),
                    text_color: Some(RgbaColor::rgb(120.0, 120.0, 120.0)),
                    effective_bg: Some(RgbaColor::rgb(254.0, 243.0, 199.0)), // pale amber-100
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let clear_res = evaluate("gray-on-color", &clear, &RuleSettings::default());
    assert_eq!(clear_res.status, Status::Pass);
    assert!(clear_res.findings.is_empty());
}

#[test]
fn gray_on_color_returns_unknown_when_backdrop_unresolved_or_missing() {
    let unresolved = paint_snapshot(
        "browser",
        Some(PaintObservation {
            text_samples: Some(vec![TextContrastSample {
                selector: Some("p".into()),
                text_color: Some(RgbaColor::rgb(160.0, 160.0, 160.0)),
                effective_bg: None,
                effective_bg_stops: Vec::new(),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("gray-on-color", &unresolved, &RuleSettings::default());
    assert_eq!(res.status, Status::Unknown);
    assert!(!res.notes.is_empty());

    let missing = paint_snapshot("browser", None);
    let missing_res = evaluate("gray-on-color", &missing, &RuleSettings::default());
    assert_eq!(missing_res.status, Status::Unknown);
}

// ---------------------------------------------------------------------------
// 2. low-contrast
// ---------------------------------------------------------------------------

#[test]
fn low_contrast_flags_fail_advises_near_bar_and_scores_large_and_gradient_text() {
    // 2.32:1 (#a9a9a9 on #ffffff) fails with warning.
    let failing = paint_snapshot(
        "browser",
        Some(PaintObservation {
            text_samples: Some(vec![TextContrastSample {
                selector: Some("p.fail".into()),
                text_color: Some(RgbaColor::rgb(169.0, 169.0, 169.0)),
                effective_bg: Some(RgbaColor::rgb(255.0, 255.0, 255.0)),
                font_size_px: Some(16.0),
                font_weight: 400.0,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let fail_res = evaluate("low-contrast", &failing, &RuleSettings::default());
    assert_eq!(fail_res.status, Status::Fail);
    assert_eq!(fail_res.severity, Severity::Warning);
    assert!(!fail_res.findings[0].advisory);

    // Near-bar body copy (~4.3:1: #7a7a7a on #ffffff) returns advisory.
    let near_bar = paint_snapshot(
        "browser",
        Some(PaintObservation {
            text_samples: Some(vec![TextContrastSample {
                selector: Some("p.near".into()),
                text_color: Some(RgbaColor::rgb(122.0, 122.0, 122.0)),
                effective_bg: Some(RgbaColor::rgb(255.0, 255.0, 255.0)),
                font_size_px: Some(16.0),
                font_weight: 400.0,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let near_res = evaluate("low-contrast", &near_bar, &RuleSettings::default());
    assert_eq!(near_res.status, Status::Advisory);
    assert_eq!(near_res.severity, Severity::Advisory);
    assert!(near_res.findings[0].advisory);

    // Large 24px text or 18.67px bold text in 2.8..3.0 band returns advisory;
    // gradient-clipped text whose brightest stop clears 4.5:1 passes.
    let large_near = paint_snapshot(
        "browser",
        Some(PaintObservation {
            text_samples: Some(vec![TextContrastSample {
                selector: Some("h2.large".into()),
                text_color: Some(RgbaColor::rgb(152.0, 152.0, 152.0)), // ~2.9:1 on white
                effective_bg: Some(RgbaColor::rgb(255.0, 255.0, 255.0)),
                font_size_px: Some(24.0),
                font_weight: 400.0,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let large_res = evaluate("low-contrast", &large_near, &RuleSettings::default());
    assert_eq!(large_res.status, Status::Advisory);

    let gradient_pass = paint_snapshot(
        "browser",
        Some(PaintObservation {
            text_samples: Some(vec![TextContrastSample {
                selector: Some("h1.grad".into()),
                effective_bg: Some(RgbaColor::rgb(255.0, 255.0, 255.0)),
                font_size_px: Some(16.0),
                clips_gradient_to_text: true,
                gradient_text_stops: vec![
                    RgbaColor::rgb(200.0, 200.0, 200.0),
                    RgbaColor::rgb(17.0, 17.0, 17.0),
                ],
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let grad_res = evaluate("low-contrast", &gradient_pass, &RuleSettings::default());
    assert_eq!(grad_res.status, Status::Pass);

    // Failing ratio never rounds up to the passing bar.
    assert_ne!(ratio_label(4.499, 4.5), "4.5");
    assert_eq!(ratio_label(4.499, 4.5), "4.49");
}

#[test]
fn low_contrast_returns_unknown_for_unresolved_and_not_applicable_for_svg() {
    let unresolved = paint_snapshot(
        "browser",
        Some(PaintObservation {
            text_samples: Some(vec![TextContrastSample {
                text_color: Some(RgbaColor::rgb(120.0, 120.0, 120.0)),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("low-contrast", &unresolved, &RuleSettings::default()).status,
        Status::Unknown
    );

    let svg = paint_snapshot("svg", Some(PaintObservation::default()));
    let svg_res = evaluate("low-contrast", &svg, &RuleSettings::default());
    assert_eq!(svg_res.status, Status::NotApplicable);
    assert!(!svg_res.notes.is_empty());
}

// ---------------------------------------------------------------------------
// 3. ai-color-palette
// ---------------------------------------------------------------------------

#[test]
fn ai_color_palette_honors_design_waivers_and_two_hue_neon_holding() {
    let purple = RgbaColor::rgb(124.0, 58.0, 237.0); // #7c3aed
    let cyan = RgbaColor::rgb(34.0, 211.0, 238.0); // #22d3ee
    let dark_bg = RgbaColor::rgb(11.0, 13.0, 19.0);

    // Without design tokens: both purple and cyan gradients flag.
    let both = paint_snapshot(
        "browser",
        Some(PaintObservation {
            ai_palette: Some(AiPaletteObservation {
                design_system_colors: Vec::new(),
                elements: vec![
                    AiPaletteElement {
                        selector: Some(".purple-card".into()),
                        gradient_stops: vec![purple, RgbaColor::rgb(99.0, 102.0, 241.0)],
                        width_px: Some(200.0),
                        height_px: Some(120.0),
                        ..Default::default()
                    },
                    AiPaletteElement {
                        selector: Some(".cyan-card".into()),
                        gradient_stops: vec![cyan, RgbaColor::rgb(59.0, 130.0, 246.0)],
                        width_px: Some(200.0),
                        height_px: Some(120.0),
                        ..Default::default()
                    },
                ],
                style_text: None,
            }),
            ..Default::default()
        }),
    );
    let both_res = evaluate("ai-color-palette", &both, &RuleSettings::default());
    assert_eq!(both_res.status, Status::Fail);
    assert_eq!(both_res.findings.len(), 2);

    // With declared purple token within 6 RGB units: purple waived, cyan stays!
    let waived = paint_snapshot(
        "browser",
        Some(PaintObservation {
            ai_palette: Some(AiPaletteObservation {
                design_system_colors: vec![RgbaColor::rgb(120.0, 60.0, 235.0)],
                elements: both
                    .paint
                    .as_deref()
                    .and_then(|p| p.ai_palette.as_ref())
                    .map_or_default(|a| a.elements.clone()),
                style_text: None,
            }),
            ..Default::default()
        }),
    );
    let waived_res = evaluate("ai-color-palette", &waived, &RuleSettings::default());
    assert_eq!(waived_res.status, Status::Fail);
    assert_eq!(waived_res.findings.len(), 1);
    assert!(waived_res.findings[0]
        .snippet
        .as_deref()
        .is_some_and(|s| s.contains("Cyan")));

    // Single-hue cyan neon ink on dark ground is held back -> Pass.
    let single_hue = paint_snapshot(
        "browser",
        Some(PaintObservation {
            ai_palette: Some(AiPaletteObservation {
                elements: vec![AiPaletteElement {
                    selector: Some(".neon".into()),
                    tag_name: "span".into(),
                    direct_text_utf16_len: 8,
                    text_color: Some(cyan),
                    parent_bg: Some(dark_bg),
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("ai-color-palette", &single_hue, &RuleSettings::default()).status,
        Status::Pass
    );

    // Adding a purple heading releases the held cyan neon ink alongside the purple finding!
    let two_hue = paint_snapshot(
        "browser",
        Some(PaintObservation {
            ai_palette: Some(AiPaletteObservation {
                elements: vec![
                    AiPaletteElement {
                        selector: Some(".neon".into()),
                        tag_name: "span".into(),
                        direct_text_utf16_len: 8,
                        text_color: Some(cyan),
                        parent_bg: Some(dark_bg),
                        ..Default::default()
                    },
                    AiPaletteElement {
                        selector: Some("h1".into()),
                        tag_name: "h1".into(),
                        font_size_px: 36.0,
                        text_color: Some(purple),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    let two_res = evaluate("ai-color-palette", &two_hue, &RuleSettings::default());
    assert_eq!(two_res.status, Status::Fail);
    assert_eq!(two_res.findings.len(), 2);

    // Missing observations -> Unknown.
    assert_eq!(
        evaluate(
            "ai-color-palette",
            &paint_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 4. cream-palette
// ---------------------------------------------------------------------------

#[test]
fn cream_palette_flags_warm_root_drops_covered_ground_and_enforces_warmth_band() {
    let cream = RgbaColor::rgb(245.0, 239.0, 226.0); // min 226, warmth 19

    let exposed = paint_snapshot(
        "html",
        Some(PaintObservation {
            root_cream: Some(RootCreamSample {
                body_bg: Some(cream),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    let res = evaluate("cream-palette", &exposed, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(
        res.findings[0].snippet.as_deref(),
        Some("cream/beige page background rgb(245, 239, 226)")
    );

    // Covered by white ground on browser with no cream band -> Pass.
    let covered = paint_snapshot(
        "browser",
        Some(PaintObservation {
            root_cream: Some(RootCreamSample {
                body_bg: Some(cream),
                covering_ground: Some(RgbaColor::rgb(255.0, 255.0, 255.0)),
                cream_band_visible: false,
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("cream-palette", &covered, &RuleSettings::default()).status,
        Status::Pass
    );

    // Tailwind class form fails.
    let tw = paint_snapshot(
        "html",
        Some(PaintObservation {
            root_cream: Some(RootCreamSample {
                body_class: Some("bg-amber-50 text-stone-800".into()),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("cream-palette", &tw, &RuleSettings::default()).status,
        Status::Fail
    );

    // Cool off-white (r < b) and warmth == 5 pass.
    let cool = paint_snapshot(
        "html",
        Some(PaintObservation {
            root_cream: Some(RootCreamSample {
                body_bg: Some(RgbaColor::rgb(232.0, 237.0, 242.0)),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("cream-palette", &cool, &RuleSettings::default()).status,
        Status::Pass
    );

    let low_warmth = paint_snapshot(
        "html",
        Some(PaintObservation {
            root_cream: Some(RootCreamSample {
                body_bg: Some(RgbaColor::rgb(245.0, 242.0, 240.0)), // warmth 5 < 6
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("cream-palette", &low_warmth, &RuleSettings::default()).status,
        Status::Pass
    );

    // SVG -> NotApplicable; missing paint -> Unknown.
    assert_eq!(
        evaluate(
            "cream-palette",
            &paint_snapshot("svg", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "cream-palette",
            &paint_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 5. gradient-text
// ---------------------------------------------------------------------------

#[test]
fn gradient_text_flags_multicolor_and_tailwind_and_passes_single_color_and_partial_clip() {
    let failing = paint_snapshot(
        "browser",
        Some(PaintObservation {
            gradient_texts: Some(vec![
                GradientTextDecl {
                    selector: Some("#flag-ramp".into()),
                    background_clip: Some("text".into()),
                    background_image: Some("linear-gradient(90deg, #db2777, #7c3aed)".into()),
                    ..Default::default()
                },
                GradientTextDecl {
                    selector: Some("#flag-tw".into()),
                    class_list: Some("bg-clip-text bg-gradient-to-r from-pink-500".into()),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("gradient-text", &failing, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 2);

    // Single-color gradient fill and partial `text, border-box` clip both pass.
    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            gradient_texts: Some(vec![
                GradientTextDecl {
                    selector: Some("#one-color".into()),
                    background_clip: Some("text".into()),
                    background_image: Some(
                        "linear-gradient(rgb(14, 15, 18) 0%, rgb(14, 15, 18) 53%)".into(),
                    ),
                    ..Default::default()
                },
                GradientTextDecl {
                    selector: Some("#partial".into()),
                    background_clip: Some("text, border-box".into()),
                    background_image: Some("linear-gradient(90deg, #db2777, #7c3aed)".into()),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("gradient-text", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    // SVG -> NotApplicable; missing -> Unknown.
    assert_eq!(
        evaluate(
            "gradient-text",
            &paint_snapshot("svg", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "gradient-text",
            &paint_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 6. side-tab
// ---------------------------------------------------------------------------

#[test]
fn side_tab_flags_rounded_card_and_stripes_and_honors_exemptions() {
    let indigo = RgbaColor::rgb(99.0, 102.0, 241.0);
    let gray = RgbaColor::rgb(140.0, 145.0, 150.0); // spread 10 < 30

    let failing = paint_snapshot(
        "browser",
        Some(PaintObservation {
            border_boxes: Some(vec![BorderAccentBox {
                tag_name: "div".into(),
                selector: Some(".card".into()),
                widths_px: [0.0, 0.0, 0.0, 4.0],
                colors: [None, None, None, Some(indigo)],
                leading_radius_px: 12.0,
                corner_radii_px: Some([12.0; 4]),
                box_size_px: Some([280.0, 120.0]),
                ..Default::default()
            }]),
            stripe_declarations: vec![
                StripeDeclaration {
                    form: StripeForm::Pseudo,
                    side: "left".into(),
                    width_px: 4.0,
                    color: Some(indigo),
                    selector: Some(".card::before".into()),
                    ..Default::default()
                },
                StripeDeclaration {
                    form: StripeForm::RowStripe,
                    side: "left".into(),
                    width_px: 3.0,
                    color: Some(indigo),
                    selector: Some("tr.is-active".into()),
                    has_status_marker_or_stripe_only: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        }),
    );
    let res = evaluate("side-tab", &failing, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 3);

    // Square 2px callout, live status region, neutral gray, and far corners < 4px pass.
    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            border_boxes: Some(vec![
                BorderAccentBox {
                    tag_name: "div".into(),
                    widths_px: [0.0, 0.0, 0.0, 2.0],
                    colors: [None, None, None, Some(indigo)],
                    leading_radius_px: 0.0,
                    corner_radii_px: Some([0.0; 4]),
                    box_size_px: Some([280.0, 120.0]),
                    ..Default::default()
                },
                BorderAccentBox {
                    tag_name: "div".into(),
                    widths_px: [0.0, 0.0, 0.0, 4.0],
                    colors: [None, None, None, Some(indigo)],
                    leading_radius_px: 12.0,
                    corner_radii_px: Some([12.0; 4]),
                    box_size_px: Some([280.0, 120.0]),
                    status_context: true,
                    ..Default::default()
                },
                BorderAccentBox {
                    tag_name: "div".into(),
                    widths_px: [0.0, 0.0, 0.0, 4.0],
                    colors: [None, None, None, Some(gray)],
                    leading_radius_px: 12.0,
                    corner_radii_px: Some([12.0; 4]),
                    box_size_px: Some([280.0, 120.0]),
                    ..Default::default()
                },
                BorderAccentBox {
                    tag_name: "div".into(),
                    widths_px: [0.0, 0.0, 0.0, 4.0],
                    colors: [None, None, None, Some(indigo)],
                    leading_radius_px: 3.0,
                    corner_radii_px: Some([3.0; 4]),
                    box_size_px: Some([280.0, 120.0]),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("side-tab", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    // Native -> NotApplicable; missing -> Unknown.
    assert_eq!(
        evaluate(
            "side-tab",
            &paint_snapshot("native", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "side-tab",
            &paint_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 7. border-accent-on-rounded
// ---------------------------------------------------------------------------

#[test]
fn border_accent_on_rounded_flags_top_band_and_exempts_square_circle_and_status() {
    let coral = RgbaColor::rgb(235.0, 87.0, 71.0);
    let failing = paint_snapshot(
        "browser",
        Some(PaintObservation {
            border_boxes: Some(vec![BorderAccentBox {
                tag_name: "div".into(),
                selector: Some(".panel".into()),
                widths_px: [3.0, 0.0, 0.0, 0.0],
                colors: [Some(coral), None, None, None],
                leading_radius_px: 4.0,
                corner_radii_px: Some([4.0; 4]),
                box_size_px: Some([280.0, 160.0]),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate(
        "border-accent-on-rounded",
        &failing,
        &RuleSettings::default(),
    );
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 1);

    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            border_boxes: Some(vec![
                // Square panel passes.
                BorderAccentBox {
                    tag_name: "div".into(),
                    widths_px: [3.0, 0.0, 0.0, 0.0],
                    colors: [Some(coral), None, None, None],
                    leading_radius_px: 0.0,
                    box_size_px: Some([280.0, 160.0]),
                    ..Default::default()
                },
                // Live-region status panel passes.
                BorderAccentBox {
                    tag_name: "div".into(),
                    widths_px: [3.0, 0.0, 0.0, 0.0],
                    colors: [Some(coral), None, None, None],
                    leading_radius_px: 8.0,
                    status_context: true,
                    box_size_px: Some([280.0, 160.0]),
                    ..Default::default()
                },
                // Circular spinner passes.
                BorderAccentBox {
                    tag_name: "div".into(),
                    widths_px: [3.0, 0.0, 0.0, 0.0],
                    colors: [Some(coral), None, None, None],
                    leading_radius_px: 32.0,
                    corner_radii_px: Some([32.0; 4]),
                    box_size_px: Some([64.0, 64.0]),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("border-accent-on-rounded", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "border-accent-on-rounded",
            &paint_snapshot("native", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "border-accent-on-rounded",
            &paint_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 8. dark-glow
// ---------------------------------------------------------------------------

#[test]
fn dark_glow_flags_zero_offset_and_dark_offset_and_enforces_scale_and_lift_gates() {
    let violet = RgbaColor::rgb(124.0, 106.0, 247.0);
    let cyan = RgbaColor::rgb(34.0, 211.0, 238.0);
    let dark = RgbaColor::rgb(11.0, 13.0, 19.0);
    let white = RgbaColor::rgb(255.0, 255.0, 255.0);

    let failing = paint_snapshot(
        "browser",
        Some(PaintObservation {
            shadow_samples: Some(vec![
                ShadowElementSample {
                    selector: Some(".zero-glow".into()),
                    property: ShadowProperty::BoxShadow,
                    layers: vec![ShadowLayerSample {
                        offset_x_px: 0.0,
                        offset_y_px: 0.0,
                        blur_px: 20.0,
                        spread_px: 0.0,
                        color: Some(violet),
                        ..Default::default()
                    }],
                    element_size_px: Some([180.0, 48.0]),
                    surface_color: Some(white),
                    ..Default::default()
                },
                ShadowElementSample {
                    selector: Some(".dark-offset".into()),
                    property: ShadowProperty::BoxShadow,
                    layers: vec![ShadowLayerSample {
                        offset_x_px: 4.0,
                        offset_y_px: 4.0,
                        blur_px: 20.0,
                        spread_px: 0.0,
                        color: Some(cyan),
                        ..Default::default()
                    }],
                    element_size_px: Some([180.0, 48.0]),
                    surface_color: Some(dark),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("dark-glow", &failing, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 2);

    // Light-ground offset shadow, neutral elevation, blur == 4px, oversized lit area, and dark shade pass.
    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            shadow_samples: Some(vec![
                ShadowElementSample {
                    layers: vec![ShadowLayerSample {
                        offset_x_px: 4.0,
                        offset_y_px: 4.0,
                        blur_px: 20.0,
                        color: Some(cyan),
                        ..Default::default()
                    }],
                    surface_color: Some(white),
                    ..Default::default()
                },
                ShadowElementSample {
                    layers: vec![ShadowLayerSample {
                        offset_x_px: 0.0,
                        offset_y_px: 0.0,
                        blur_px: 4.0, // <= 4.0 passes
                        color: Some(violet),
                        ..Default::default()
                    }],
                    surface_color: Some(dark),
                    ..Default::default()
                },
                ShadowElementSample {
                    layers: vec![ShadowLayerSample {
                        offset_x_px: 0.0,
                        offset_y_px: 0.0,
                        blur_px: 40.0, // lit ring > 2x 16x16 box area
                        color: Some(violet),
                        ..Default::default()
                    }],
                    element_size_px: Some([16.0, 16.0]),
                    surface_color: Some(dark),
                    ..Default::default()
                },
                // Dark shade shadow darker than saturated surface contributes 0 lift.
                ShadowElementSample {
                    layers: vec![ShadowLayerSample {
                        offset_x_px: 4.0,
                        offset_y_px: 6.0,
                        blur_px: 14.0,
                        color: Some(RgbaColor::rgb(10.0, 20.0, 60.0)),
                        ..Default::default()
                    }],
                    element_size_px: Some([180.0, 48.0]),
                    surface_color: Some(RgbaColor::rgb(20.0, 45.0, 110.0)),
                    surface_is_dark: Some(true),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("dark-glow", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "dark-glow",
            &paint_snapshot("svg", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "dark-glow",
            &paint_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 9. gpt-thin-border-wide-shadow
// ---------------------------------------------------------------------------

#[test]
fn gpt_thin_border_wide_shadow_advises_on_three_card_row_and_passes_smaller_or_mismatched() {
    let make_card = |w: f64, h: f64, border_w: f64, blur: f64, spread: f64| HairlineHaloCard {
        selector: Some(".card".into()),
        widths_px: [border_w; 4],
        colors: [Some(RgbaColor::rgba(200.0, 210.0, 220.0, 1.0)); 4],
        shadows: vec![ShadowLayerSample {
            offset_x_px: 0.0,
            offset_y_px: 8.0,
            blur_px: blur,
            spread_px: spread,
            color: Some(RgbaColor::rgba(0.0, 0.0, 0.0, 0.14)),
            ..Default::default()
        }],
        bounds_px: Some(BoxRect {
            x: 0.0,
            y: 0.0,
            width: w,
            height: h,
        }),
        surface_color: Some(RgbaColor::rgb(255.0, 255.0, 255.0)),
        ..Default::default()
    };

    let three_cards = paint_snapshot(
        "browser",
        Some(PaintObservation {
            hairline_halo_rows: Some(vec![HairlineHaloRow {
                cards: vec![
                    make_card(280.0, 180.0, 1.0, 40.0, 0.0),
                    make_card(280.0, 180.0, 1.0, 40.0, 0.0),
                    make_card(280.0, 180.0, 1.0, 40.0, 0.0),
                ],
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate(
        "gpt-thin-border-wide-shadow",
        &three_cards,
        &RuleSettings::default(),
    );
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 3);
    assert!(res.findings[0].advisory);

    // 2 cards, 2px border (>1.5), 31px blur (<32), negative spread pulling halo < 32, and >25% size diff pass.
    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            hairline_halo_rows: Some(vec![
                HairlineHaloRow {
                    cards: vec![
                        make_card(280.0, 180.0, 1.0, 40.0, 0.0),
                        make_card(280.0, 180.0, 1.0, 40.0, 0.0),
                    ],
                },
                HairlineHaloRow {
                    cards: vec![
                        make_card(280.0, 180.0, 2.0, 40.0, 0.0),
                        make_card(280.0, 180.0, 2.0, 40.0, 0.0),
                        make_card(280.0, 180.0, 2.0, 40.0, 0.0),
                    ],
                },
                HairlineHaloRow {
                    cards: vec![
                        make_card(280.0, 180.0, 1.0, 36.0, -6.0), // 36 - 6 = 30 < 32
                        make_card(280.0, 180.0, 1.0, 36.0, -6.0),
                        make_card(280.0, 180.0, 1.0, 36.0, -6.0),
                    ],
                },
                HairlineHaloRow {
                    cards: vec![
                        make_card(200.0, 180.0, 1.0, 40.0, 0.0),
                        make_card(300.0, 180.0, 1.0, 40.0, 0.0),
                        make_card(450.0, 180.0, 1.0, 40.0, 0.0),
                    ],
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "gpt-thin-border-wide-shadow",
            &clear,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );

    // Server -> Unknown; Native -> NotApplicable.
    assert_eq!(
        evaluate(
            "gpt-thin-border-wide-shadow",
            &paint_snapshot("server", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "gpt-thin-border-wide-shadow",
            &paint_snapshot("native", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 10. hard-offset-shadow
// ---------------------------------------------------------------------------

#[test]
fn hard_offset_shadow_advises_at_4px_and_rejects_malformed_inset_and_low_alpha() {
    let advisory = paint_snapshot(
        "html",
        Some(PaintObservation {
            hard_offset_shadows: Some(vec![HardOffsetShadowSample {
                selector: Some(".panel".into()),
                box_shadow: "4px 4px 0 #333".into(),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("hard-offset-shadow", &advisory, &RuleSettings::default());
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 1);

    // 3.99px offset, blurred shadow, malformed layer alongside valid 6px layer, inset, opacity 0.1, and ignored pass.
    let clear = paint_snapshot(
        "html",
        Some(PaintObservation {
            hard_offset_shadows: Some(vec![
                HardOffsetShadowSample {
                    box_shadow: "3.99px 3.99px 0 #333".into(),
                    ..Default::default()
                },
                HardOffsetShadowSample {
                    box_shadow: "0 4px 12px #333".into(),
                    ..Default::default()
                },
                HardOffsetShadowSample {
                    box_shadow: "6px 6px 0 #333, 4px 4px -2px #000".into(),
                    ..Default::default()
                },
                HardOffsetShadowSample {
                    box_shadow: "inset 6px 6px 0 #333".into(),
                    ..Default::default()
                },
                HardOffsetShadowSample {
                    box_shadow: "6px 6px 0 #333".into(),
                    opacity: 0.1,
                    ..Default::default()
                },
                HardOffsetShadowSample {
                    box_shadow: "6px 6px 0 #333".into(),
                    ignored: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("hard-offset-shadow", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    // Server -> Unknown; SVG -> NotApplicable.
    assert_eq!(
        evaluate(
            "hard-offset-shadow",
            &paint_snapshot("server", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "hard-offset-shadow",
            &paint_snapshot("svg", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 11. radial-halo
// ---------------------------------------------------------------------------

#[test]
fn radial_halo_flags_dark_page_halo_and_passes_light_opaque_ring_and_vignette() {
    let halo_color = RgbaColor::rgba(143.0, 216.0, 242.0, 0.85);
    let failing = paint_snapshot(
        "server",
        Some(PaintObservation {
            dark_page: Some(true),
            radial_halos: Some(vec![RadialHaloSample {
                selector: Some(".hero".into()),
                stops: vec![
                    RadialStopSample {
                        color: Some(halo_color),
                        ..Default::default()
                    },
                    RadialStopSample {
                        is_transparent: true,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("radial-halo", &failing, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 1);

    // Light page, opaque far end, 24px pixel ring stop, and dark vignette pass.
    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            dark_page: Some(true),
            radial_halos: Some(vec![
                RadialHaloSample {
                    dark_page: Some(false),
                    stops: vec![
                        RadialStopSample {
                            color: Some(halo_color),
                            ..Default::default()
                        },
                        RadialStopSample {
                            is_transparent: true,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                RadialHaloSample {
                    stops: vec![
                        RadialStopSample {
                            color: Some(halo_color),
                            ..Default::default()
                        },
                        RadialStopSample {
                            color: Some(RgbaColor::rgb(15.0, 23.0, 42.0)),
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                RadialHaloSample {
                    stops: vec![
                        RadialStopSample {
                            color: Some(halo_color),
                            px_position: Some(24.0),
                            ..Default::default()
                        },
                        RadialStopSample {
                            is_transparent: true,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                RadialHaloSample {
                    stops: vec![
                        RadialStopSample {
                            color: Some(RgbaColor::rgba(10.0, 60.0, 30.0, 0.9)),
                            ..Default::default()
                        },
                        RadialStopSample {
                            is_transparent: true,
                            ..Default::default()
                        },
                    ],
                    surface_colors: vec![RgbaColor::rgb(40.0, 120.0, 60.0)],
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("radial-halo", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    // Missing dark-page context -> Unknown; SVG -> NotApplicable.
    let unknown_dark = paint_snapshot(
        "html",
        Some(PaintObservation {
            dark_page: None,
            radial_halos: Some(vec![RadialHaloSample {
                stops: vec![
                    RadialStopSample {
                        color: Some(halo_color),
                        ..Default::default()
                    },
                    RadialStopSample {
                        is_transparent: true,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("radial-halo", &unknown_dark, &RuleSettings::default()).status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "radial-halo",
            &paint_snapshot("svg", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 12. radial-spotlight-glow
// ---------------------------------------------------------------------------

#[test]
fn radial_spotlight_glow_flags_bright_spotlight_and_enforces_size_alpha_and_media_gates() {
    let blue_stop = RgbaColor::rgba(80.0, 111.0, 255.0, 0.26);
    let dark_bg = RgbaColor::rgb(12.0, 14.0, 20.0);

    let failing = paint_snapshot(
        "browser",
        Some(PaintObservation {
            radial_spotlights: Some(vec![RadialSpotlightSample {
                selector: Some(".flag-hero-blue".into()),
                label: Some("Hero Spotlight Blue".into()),
                width_px: 360.0,
                height_px: 560.0,
                backdrop: Some(dark_bg),
                behind_text: true,
                stops: vec![
                    RadialStopSample {
                        color: Some(blue_stop),
                        ..Default::default()
                    },
                    RadialStopSample {
                        is_transparent: true,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("radial-spotlight-glow", &failing, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 1);

    // 239px width, 0.13 effective alpha, 0.45 center alpha, covering media reducing alpha < 0.14, and !behind_text pass.
    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            radial_spotlights: Some(vec![
                RadialSpotlightSample {
                    width_px: 239.0,
                    height_px: 560.0,
                    backdrop: Some(dark_bg),
                    behind_text: true,
                    stops: vec![
                        RadialStopSample {
                            color: Some(blue_stop),
                            ..Default::default()
                        },
                        RadialStopSample {
                            is_transparent: true,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                RadialSpotlightSample {
                    width_px: 360.0,
                    height_px: 560.0,
                    backdrop: Some(dark_bg),
                    behind_text: true,
                    stops: vec![
                        RadialStopSample {
                            color: Some(RgbaColor::rgba(80.0, 111.0, 255.0, 0.13)),
                            ..Default::default()
                        },
                        RadialStopSample {
                            is_transparent: true,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                RadialSpotlightSample {
                    width_px: 360.0,
                    height_px: 560.0,
                    backdrop: Some(dark_bg),
                    behind_text: true,
                    stops: vec![
                        RadialStopSample {
                            color: Some(RgbaColor::rgba(80.0, 111.0, 255.0, 0.45)),
                            ..Default::default()
                        },
                        RadialStopSample {
                            is_transparent: true,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                RadialSpotlightSample {
                    width_px: 360.0,
                    height_px: 560.0,
                    covering_media_share: 0.4, // 0.26 * 0.4 = 0.104 < 0.14
                    backdrop: Some(dark_bg),
                    behind_text: true,
                    stops: vec![
                        RadialStopSample {
                            color: Some(blue_stop),
                            ..Default::default()
                        },
                        RadialStopSample {
                            is_transparent: true,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                RadialSpotlightSample {
                    width_px: 360.0,
                    height_px: 560.0,
                    backdrop: Some(dark_bg),
                    behind_text: false,
                    stops: vec![
                        RadialStopSample {
                            color: Some(blue_stop),
                            ..Default::default()
                        },
                        RadialStopSample {
                            is_transparent: true,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("radial-spotlight-glow", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    // Unreadable backdrop -> Unknown; SVG -> NotApplicable.
    let unknown = paint_snapshot(
        "browser",
        Some(PaintObservation {
            radial_spotlights: Some(vec![RadialSpotlightSample {
                width_px: 360.0,
                height_px: 560.0,
                backdrop: None,
                backdrop_unreadable: true,
                behind_text: true,
                stops: vec![
                    RadialStopSample {
                        color: Some(blue_stop),
                        ..Default::default()
                    },
                    RadialStopSample {
                        is_transparent: true,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("radial-spotlight-glow", &unknown, &RuleSettings::default()).status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "radial-spotlight-glow",
            &paint_snapshot("svg", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 13. repeating-stripes-gradient
// ---------------------------------------------------------------------------

#[test]
fn repeating_stripes_gradient_advises_on_tiling_and_passes_single_pass_ramp() {
    let tiling = paint_snapshot(
        "server",
        Some(PaintObservation {
            repeating_gradients: Some(vec![RepeatingGradientSample {
                selector: Some(".stripes".into()),
                gradient: "repeating-linear-gradient(45deg, #000 0 10px, #fff 10px 20px)".into(),
                browser_stands: true,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate(
        "repeating-stripes-gradient",
        &tiling,
        &RuleSettings::default(),
    );
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 1);

    // Single-pass 0% to 100% ramp and non-standing browser candidate pass.
    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            repeating_gradients: Some(vec![
                RepeatingGradientSample {
                    gradient: "repeating-linear-gradient(#fff 0%, #ddd 100%)".into(),
                    browser_stands: true,
                    ..Default::default()
                },
                RepeatingGradientSample {
                    gradient: "repeating-linear-gradient(45deg, #000 0 10px, #fff 10px 20px)"
                        .into(),
                    browser_stands: false,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "repeating-stripes-gradient",
            &clear,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "repeating-stripes-gradient",
            &paint_snapshot("svg", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "repeating-stripes-gradient",
            &paint_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 14. codex-grid-background
// ---------------------------------------------------------------------------

#[test]
fn codex_grid_background_advises_on_two_hairlines_and_passes_single_rail() {
    let grid = paint_snapshot(
        "server",
        Some(PaintObservation {
            grid_blocks: Some(vec![GridBackgroundBlock {
                selector: Some(".grid-bg".into()),
                hairline_count: 2,
                has_pixel_cell: true,
                cell_px: Some(40.0),
                browser_stands: true,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("codex-grid-background", &grid, &RuleSettings::default());
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 1);

    let clear = paint_snapshot(
        "server",
        Some(PaintObservation {
            grid_blocks: Some(vec![
                GridBackgroundBlock {
                    hairline_count: 1,
                    has_pixel_cell: true,
                    ..Default::default()
                },
                GridBackgroundBlock {
                    hairline_count: 2,
                    has_pixel_cell: false,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("codex-grid-background", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "codex-grid-background",
            &paint_snapshot("native", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "codex-grid-background",
            &paint_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 15. shape-assembled-illustration
// ---------------------------------------------------------------------------

#[test]
fn shape_assembled_illustration_advises_on_primitive_scene_and_passes_icons_and_bars() {
    let scene = paint_snapshot(
        "html",
        Some(PaintObservation {
            svg_scenes: Some(vec![InlineSvgScene {
                width_px: Some(320.0),
                height_px: Some(240.0),
                primitive_count: 8,
                drawn_count: 8,
                distinct_fill_count: 5,
                text_node_count: 0,
                has_pattern: false,
                is_bar_series: false,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate(
        "shape-assembled-illustration",
        &scene,
        &RuleSettings::default(),
    );
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 1);

    let clear = paint_snapshot(
        "html",
        Some(PaintObservation {
            svg_scenes: Some(vec![
                // 24x24 icon passes.
                InlineSvgScene {
                    width_px: Some(24.0),
                    height_px: Some(24.0),
                    primitive_count: 8,
                    drawn_count: 8,
                    distinct_fill_count: 4,
                    ..Default::default()
                },
                // Bar-chart series passes.
                InlineSvgScene {
                    width_px: Some(320.0),
                    height_px: Some(240.0),
                    primitive_count: 10,
                    drawn_count: 10,
                    distinct_fill_count: 4,
                    is_bar_series: true,
                    ..Default::default()
                },
                // Pattern or >2 text nodes pass.
                InlineSvgScene {
                    width_px: Some(320.0),
                    height_px: Some(240.0),
                    primitive_count: 10,
                    drawn_count: 10,
                    distinct_fill_count: 4,
                    has_pattern: true,
                    ..Default::default()
                },
                InlineSvgScene {
                    width_px: Some(320.0),
                    height_px: Some(240.0),
                    primitive_count: 10,
                    drawn_count: 10,
                    distinct_fill_count: 4,
                    text_node_count: 3,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "shape-assembled-illustration",
            &clear,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );

    // Browser -> NotApplicable; missing -> Unknown.
    assert_eq!(
        evaluate(
            "shape-assembled-illustration",
            &paint_snapshot("browser", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "shape-assembled-illustration",
            &paint_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 16. organic-clip-path
// ---------------------------------------------------------------------------

#[test]
fn organic_clip_path_flags_blobs_and_waves_and_passes_geometric_exclusions() {
    let failing = paint_snapshot(
        "html",
        Some(PaintObservation {
            clip_paths: Some(vec![
                ClipContourSample {
                    selector: Some(".blob".into()),
                    clip_path: "polygon(0% 60%, 8% 42%, 18% 30%, 33% 22%, 51% 19%, 68% 24%, 82% 36%, 91% 51%, 94% 68%, 84% 82%, 68% 90%, 49% 94%, 30% 90%, 15% 79%)".into(),
                    ..Default::default()
                },
                ClipContourSample {
                    selector: Some(".wave".into()),
                    clip_path: "path('M 0 0 L 100 0 L 100 80 C 80 95 60 65 40 80 C 20 95 10 65 0 80 C 0 60 0 40 0 20 Z')".into(),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("organic-clip-path", &failing, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 2);

    // Hexagon, 12-point rectilinear notch, regular zigzag, rounded-rectangle path, and circle() pass.
    let clear = paint_snapshot(
        "html",
        Some(PaintObservation {
            clip_paths: Some(vec![
                ClipContourSample {
                    clip_path: "polygon(50% 0%, 100% 25%, 100% 75%, 50% 100%, 0% 75%, 0% 25%)"
                        .into(),
                    ..Default::default()
                },
                ClipContourSample {
                    clip_path: "polygon(8px 0px, 92px 0px, 92px 8px, 100px 8px, 100px 92px, 92px 92px, 92px 100px, 8px 100px, 8px 92px, 0px 92px, 0px 8px, 8px 8px)".into(),
                    ..Default::default()
                },
                ClipContourSample {
                    clip_path: "polygon(0% 0%, 96% 0%, 100% 10%, 96% 20%, 100% 30%, 96% 40%, 100% 50%, 96% 60%, 100% 70%, 96% 80%, 100% 90%, 96% 100%, 0% 100%)".into(),
                    ..Default::default()
                },
                ClipContourSample {
                    clip_path: "path('M 10 0 L 90 0 Q 100 0 100 10 L 100 90 Q 100 100 90 100 L 10 100 Q 0 100 0 90 L 0 10 Q 0 0 10 0 Z')".into(),
                    ..Default::default()
                },
                ClipContourSample {
                    clip_path: "circle(50%)".into(),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("organic-clip-path", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "organic-clip-path",
            &paint_snapshot("svg", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "organic-clip-path",
            &paint_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 17. buried-raster
// ---------------------------------------------------------------------------

#[test]
fn buried_raster_flags_opaque_wash_and_low_opacity_and_honors_waivers() {
    let failing = paint_snapshot(
        "browser",
        Some(PaintObservation {
            raster_layers: Some(vec![
                RasterLayerSample {
                    selector: Some(".hero".into()),
                    form: RasterBuriedForm::Wash,
                    pre_url_gradient_stop_alphas: vec![0.96, 0.96],
                    ..Default::default()
                },
                RasterLayerSample {
                    selector: Some("img.texture".into()),
                    form: RasterBuriedForm::Opacity,
                    element_opacity: Some(0.04),
                    is_img: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("buried-raster", &failing, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 2);

    // 0.5 tint, blend-mode waiver, SVG source, state layer, and opacity == 0.15 pass.
    let clear = paint_snapshot(
        "browser",
        Some(PaintObservation {
            raster_layers: Some(vec![
                RasterLayerSample {
                    form: RasterBuriedForm::Wash,
                    pre_url_gradient_stop_alphas: vec![0.5, 0.5],
                    ..Default::default()
                },
                RasterLayerSample {
                    form: RasterBuriedForm::Wash,
                    pre_url_gradient_stop_alphas: vec![0.96, 0.96],
                    blend_mode_waived: true,
                    ..Default::default()
                },
                RasterLayerSample {
                    form: RasterBuriedForm::Opacity,
                    element_opacity: Some(0.04),
                    is_img: true,
                    is_svg_source: true,
                    ..Default::default()
                },
                RasterLayerSample {
                    form: RasterBuriedForm::Opacity,
                    element_opacity: Some(0.04),
                    is_img: true,
                    is_state_layer: true,
                    ..Default::default()
                },
                RasterLayerSample {
                    form: RasterBuriedForm::Opacity,
                    element_opacity: Some(0.15),
                    is_img: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("buried-raster", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "buried-raster",
            &paint_snapshot("svg", Some(PaintObservation::default())),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "buried-raster",
            &paint_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}
