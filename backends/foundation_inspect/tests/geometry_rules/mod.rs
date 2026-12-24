//! Tests for Story 06 geometry, spacing, overflow, and hit-occlusion rules.
#![allow(
    clippy::assert_is_empty,
    reason = "Test assertions check empty collections directly"
)]

use foundation_inspect::shared::{
    evaluate, BoxRect, ClippedAxes, GeometryObservation, HeroEyebrowCandidate, HitOcclusionProbe,
    IconTileCandidate, KickerCandidate, NestedCardCandidate, NumberedLabelCandidate, OccluderKind,
    OcclusionShape, OpeningColumn, OpeningSection, PaddingProbe, PaddingProbeKind,
    PageViewportOverflow, PopoverClipTrap, PopoverPosition, ProseEdgeSpan, RuleSettings,
    ScrollerCard, ScrollerTrack, Severity, SideFlags, SideValues, Snapshot, SpacingSampleSet,
    Status, TextSpillPath, TextSpillSample, SNAPSHOT_VERSION,
};

fn geo_snapshot(surface: &str, geometry: Option<GeometryObservation>) -> Snapshot {
    Snapshot {
        version: SNAPSHOT_VERSION,
        surface: surface.into(),
        target: "https://example.com/".into(),
        document: Some("doc-1".into()),
        headings: None,
        body_copy: None,
        containers: None,
        typography: None,
        geometry: geometry.map(Box::new),
        notes: Vec::new(),
        ..Snapshot::default()
    }
}

#[test]
fn snapshot_deserializes_legacy_json_without_geometry_field() {
    let raw = r#"{
        "version": 1,
        "surface": "html",
        "target": "legacy.html",
        "document": null,
        "headings": [],
        "notes": []
    }"#;
    let parsed: Snapshot = serde_json::from_str(raw).expect("deserialize legacy snapshot");
    assert!(parsed.geometry.is_none());
}

// ---------------------------------------------------------------------------
// 1. nested-cards
// ---------------------------------------------------------------------------

#[test]
fn nested_cards_flags_bordered_inner_card_and_downgrades_mockups() {
    let nested = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            nested_cards: Some(vec![NestedCardCandidate {
                tag_name: "div".into(),
                selector: Some(".inner".into()),
                bounds_px: Some(BoxRect {
                    x: 40.0,
                    y: 40.0,
                    width: 220.0,
                    height: 120.0,
                }),
                corner_radii_px: Some([12.0; 4]),
                border_widths_px: [1.0; 4],
                text_utf16_len: 24,
                surface_rgba: Some([255, 255, 255, 255]),
                text_sanity_ok: true,
                border_channel_delta: Some(28.0),
                has_card_like_ancestor: true,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("nested-cards", &nested, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].message, "Card inside card");
    assert!(!res.findings[0].advisory);

    let mockup = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            nested_cards: Some(vec![NestedCardCandidate {
                tag_name: "div".into(),
                selector: Some(".mockup-inner".into()),
                bounds_px: Some(BoxRect {
                    x: 10.0,
                    y: 10.0,
                    width: 180.0,
                    height: 90.0,
                }),
                corner_radii_px: Some([8.0; 4]),
                shadow_count: 1,
                text_utf16_len: 16,
                has_background_fill: true,
                fill_channel_delta: Some(12.0),
                surface_rgba: Some([255, 255, 255, 255]),
                text_sanity_ok: true,
                has_card_like_ancestor: true,
                in_drawn_mockup: true,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let mockup_res = evaluate("nested-cards", &mockup, &RuleSettings::default());
    assert_eq!(mockup_res.status, Status::Advisory);
    assert_eq!(mockup_res.severity, Severity::Advisory);
    assert!(mockup_res.findings[0].advisory);
}

#[test]
fn nested_cards_respects_boundaries_exemptions_and_missing_evidence() {
    // Borderless/shadowless fill box passes; outer page frame passes; below 50px passes.
    let clear = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            nested_cards: Some(vec![
                NestedCardCandidate {
                    tag_name: "div".into(),
                    bounds_px: Some(BoxRect {
                        x: 0.0,
                        y: 0.0,
                        width: 200.0,
                        height: 100.0,
                    }),
                    corner_radii_px: Some([8.0; 4]),
                    text_utf16_len: 20,
                    has_background_fill: true,
                    fill_channel_delta: Some(15.0),
                    surface_rgba: Some([255, 255, 255, 255]),
                    text_sanity_ok: true,
                    has_card_like_ancestor: true,
                    ..Default::default()
                },
                NestedCardCandidate {
                    tag_name: "div".into(),
                    bounds_px: Some(BoxRect {
                        x: 0.0,
                        y: 0.0,
                        width: 200.0,
                        height: 100.0,
                    }),
                    border_widths_px: [1.0; 4],
                    text_utf16_len: 20,
                    has_card_like_ancestor: true,
                    ancestor_is_page_frame: true,
                    ..Default::default()
                },
                NestedCardCandidate {
                    tag_name: "div".into(),
                    bounds_px: Some(BoxRect {
                        x: 0.0,
                        y: 0.0,
                        width: 49.0,
                        height: 30.0,
                    }),
                    border_widths_px: [1.0; 4],
                    corner_radii_px: Some([8.0; 4]),
                    text_utf16_len: 20,
                    has_card_like_ancestor: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("nested-cards", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    // Server returns Unknown; native returns NotApplicable; browser missing bounds returns Unknown.
    assert_eq!(
        evaluate(
            "nested-cards",
            &geo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "nested-cards",
            &geo_snapshot("gpui", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    let missing_bounds = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            nested_cards: Some(vec![NestedCardCandidate {
                tag_name: "div".into(),
                bounds_px: None,
                border_widths_px: [1.0; 4],
                text_utf16_len: 20,
                has_card_like_ancestor: true,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("nested-cards", &missing_bounds, &RuleSettings::default()).status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 2. icon-tile-stack
// ---------------------------------------------------------------------------

#[test]
fn icon_tile_stack_flags_rounded_tile_and_passes_circular_avatar() {
    let flagged = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            icon_tiles: Some(vec![IconTileCandidate {
                heading_tag: "h3".into(),
                heading_text: "Lightning Fast".into(),
                heading_rect_px: Some(BoxRect {
                    x: 20.0,
                    y: 110.0,
                    width: 240.0,
                    height: 32.0,
                }),
                sibling_tag: Some("div".into()),
                sibling_rect_px: Some(BoxRect {
                    x: 20.0,
                    y: 20.0,
                    width: 80.0,
                    height: 80.0,
                }),
                sibling_bg_alpha: 1.0,
                sibling_border_radius_px: 20.0,
                has_icon_child: true,
                icon_child_width_px: Some(40.0),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("icon-tile-stack", &flagged, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings[0].values["tileWidthPx"], 80.0);
    assert_eq!(res.findings[0].values["tileHeightPx"], 80.0);

    // Circular 64x64 avatar with 32px radius (50%) passes.
    let circle = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            icon_tiles: Some(vec![IconTileCandidate {
                heading_tag: "h3".into(),
                heading_text: "Sarah Chen".into(),
                heading_rect_px: Some(BoxRect {
                    x: 20.0,
                    y: 100.0,
                    width: 200.0,
                    height: 28.0,
                }),
                sibling_tag: Some("div".into()),
                sibling_rect_px: Some(BoxRect {
                    x: 20.0,
                    y: 20.0,
                    width: 64.0,
                    height: 64.0,
                }),
                sibling_bg_alpha: 1.0,
                sibling_border_radius_px: 32.0,
                has_icon_child: true,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("icon-tile-stack", &circle, &RuleSettings::default()).status,
        Status::Pass
    );
}

#[test]
fn icon_tile_stack_enforces_size_ratio_proximity_and_surface_rules() {
    let cases = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            icon_tiles: Some(vec![
                // 31x31 below 32px floor -> pass.
                IconTileCandidate {
                    heading_tag: "h3".into(),
                    heading_text: "Too small".into(),
                    heading_rect_px: Some(BoxRect {
                        x: 0.0,
                        y: 40.0,
                        width: 200.0,
                        height: 24.0,
                    }),
                    sibling_tag: Some("div".into()),
                    sibling_rect_px: Some(BoxRect {
                        x: 0.0,
                        y: 0.0,
                        width: 31.0,
                        height: 31.0,
                    }),
                    sibling_bg_alpha: 0.1,
                    sibling_border_radius_px: 8.0,
                    has_icon_child: true,
                    ..Default::default()
                },
                // 64x64 extending 5px below heading top -> pass.
                IconTileCandidate {
                    heading_tag: "h3".into(),
                    heading_text: "Beside heading".into(),
                    heading_rect_px: Some(BoxRect {
                        x: 80.0,
                        y: 20.0,
                        width: 200.0,
                        height: 32.0,
                    }),
                    sibling_tag: Some("div".into()),
                    sibling_rect_px: Some(BoxRect {
                        x: 0.0,
                        y: -39.0,
                        width: 64.0,
                        height: 64.0,
                    }),
                    sibling_bg_alpha: 0.1,
                    sibling_border_radius_px: 12.0,
                    has_icon_child: true,
                    ..Default::default()
                },
                // Exact 32x32 boundary -> fail.
                IconTileCandidate {
                    heading_tag: "h3".into(),
                    heading_text: "Exact floor".into(),
                    heading_rect_px: Some(BoxRect {
                        x: 0.0,
                        y: 40.0,
                        width: 200.0,
                        height: 24.0,
                    }),
                    sibling_tag: Some("div".into()),
                    sibling_rect_px: Some(BoxRect {
                        x: 0.0,
                        y: 0.0,
                        width: 32.0,
                        height: 32.0,
                    }),
                    sibling_bg_alpha: 0.05,
                    sibling_border_radius_px: 8.0,
                    has_icon_child: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("icon-tile-stack", &cases, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["headingText"], "Exact floor");

    assert_eq!(
        evaluate(
            "icon-tile-stack",
            &geo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "icon-tile-stack",
            &geo_snapshot("android", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 3. hero-eyebrow-chip
// ---------------------------------------------------------------------------

#[test]
fn hero_eyebrow_chip_reports_priority_order_and_passes_exemptions() {
    let flagged = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            hero_eyebrows: Some(vec![
                HeroEyebrowCandidate {
                    heading_tag: "h1".into(),
                    heading_text: "Eyebrow Above Hero".into(),
                    heading_font_size_px: Some(48.0),
                    sibling_tag: Some("div".into()),
                    sibling_text: "AI-NATIVE WORKFLOWS".into(),
                    sibling_text_transform: "uppercase".into(),
                    sibling_font_size_px: Some(12.0),
                    sibling_letter_spacing_px: Some(1.8),
                    sibling_font_weight: 700.0,
                    sibling_color: "#2563eb".into(),
                    sibling_has_accent_dash_pseudo: true,
                    ..Default::default()
                },
                HeroEyebrowCandidate {
                    heading_tag: "h1".into(),
                    heading_text: "Accent Bold Hero".into(),
                    heading_font_size_px: Some(56.0),
                    sibling_tag: Some("span".into()),
                    sibling_text: "New release".into(),
                    sibling_font_size_px: Some(14.0),
                    sibling_letter_spacing_px: Some(0.0),
                    sibling_font_weight: 700.0,
                    sibling_color: "oklch(0.62 0.18 250)".into(),
                    ..Default::default()
                },
                HeroEyebrowCandidate {
                    heading_tag: "h1".into(),
                    heading_text: "Dash Prefix Hero".into(),
                    heading_font_size_px: Some(64.0),
                    sibling_tag: Some("span".into()),
                    sibling_text: "Overview".into(),
                    sibling_font_size_px: Some(13.0),
                    sibling_letter_spacing_px: Some(0.0),
                    sibling_font_weight: 500.0,
                    sibling_has_accent_dash_pseudo: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("hero-eyebrow-chip", &flagged, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 3);
    assert_eq!(res.findings[0].values["style"], "tracked-caps");
    assert_eq!(res.findings[1].values["style"], "accent-bold");
    assert_eq!(res.findings[2].values["style"], "dash-prefix");
}

#[test]
fn hero_eyebrow_chip_passes_exemptions_and_handles_missing_evidence() {
    // Untracked, dated year 2026, and 47px heading all pass.
    let clear = geo_snapshot(
        "html",
        Some(GeometryObservation {
            hero_eyebrows: Some(vec![
                HeroEyebrowCandidate {
                    heading_tag: "h1".into(),
                    heading_text: "Hero".into(),
                    heading_font_size_px: Some(48.0),
                    sibling_tag: Some("div".into()),
                    sibling_text: "NO TRACKING".into(),
                    sibling_text_transform: "uppercase".into(),
                    sibling_font_size_px: Some(12.0),
                    sibling_letter_spacing_px: Some(0.5),
                    ..Default::default()
                },
                HeroEyebrowCandidate {
                    heading_tag: "h1".into(),
                    heading_text: "Hero".into(),
                    heading_font_size_px: Some(64.0),
                    sibling_tag: Some("div".into()),
                    sibling_text: "RELEASED 2026".into(),
                    sibling_text_transform: "uppercase".into(),
                    sibling_font_size_px: Some(12.0),
                    sibling_letter_spacing_px: Some(1.8),
                    ..Default::default()
                },
                HeroEyebrowCandidate {
                    heading_tag: "h1".into(),
                    heading_text: "Sub-display".into(),
                    heading_font_size_px: Some(47.0),
                    sibling_tag: Some("div".into()),
                    sibling_text: "TRACKED".into(),
                    sibling_text_transform: "uppercase".into(),
                    sibling_font_size_px: Some(12.0),
                    sibling_letter_spacing_px: Some(2.0),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("hero-eyebrow-chip", &clear, &RuleSettings::default()).status,
        Status::Pass
    );
    assert_eq!(
        evaluate(
            "hero-eyebrow-chip",
            &geo_snapshot("ios", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "hero-eyebrow-chip",
            &geo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 4. kicker-above-heading
// ---------------------------------------------------------------------------

#[test]
fn kicker_above_heading_flags_tracked_kicker_and_honors_handoff_and_exclusions() {
    let flagged = geo_snapshot(
        "html",
        Some(GeometryObservation {
            kickers: Some(vec![KickerCandidate {
                heading_tag: "h2".into(),
                heading_level: 2,
                heading_text: "Everything you need".into(),
                heading_font_size_px: Some(28.0),
                kicker_tag: "p".into(),
                kicker_text: "Features".into(),
                kicker_text_transform: "uppercase".into(),
                kicker_font_size_px: Some(12.0),
                kicker_letter_spacing_px: Some(0.96),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("kicker-above-heading", &flagged, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["kickerText"], "Features");

    // 16px oversized label, skip container, card context, and hero handoff all pass.
    let clear = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            kickers: Some(vec![
                KickerCandidate {
                    heading_tag: "h2".into(),
                    heading_level: 2,
                    heading_text: "Oversized label".into(),
                    heading_font_size_px: Some(28.0),
                    kicker_tag: "p".into(),
                    kicker_text: "FEATURES".into(),
                    kicker_font_size_px: Some(16.0),
                    kicker_letter_spacing_px: Some(2.0),
                    ..Default::default()
                },
                KickerCandidate {
                    heading_tag: "h2".into(),
                    heading_level: 2,
                    heading_text: "Skipped nav".into(),
                    heading_font_size_px: Some(28.0),
                    kicker_tag: "p".into(),
                    kicker_text: "MENU".into(),
                    kicker_font_size_px: Some(12.0),
                    kicker_letter_spacing_px: Some(1.2),
                    in_skip_container: true,
                    ..Default::default()
                },
                KickerCandidate {
                    heading_tag: "h3".into(),
                    heading_level: 3,
                    heading_text: "Card title".into(),
                    heading_font_size_px: Some(24.0),
                    kicker_tag: "span".into(),
                    kicker_text: "CATEGORY".into(),
                    kicker_font_size_px: Some(11.0),
                    kicker_letter_spacing_px: Some(1.0),
                    in_kicker_card_context: true,
                    ..Default::default()
                },
                KickerCandidate {
                    heading_tag: "h1".into(),
                    heading_level: 1,
                    heading_text: "Hero title".into(),
                    heading_font_size_px: Some(64.0),
                    kicker_tag: "div".into(),
                    kicker_text: "INTRODUCING".into(),
                    kicker_text_transform: "uppercase".into(),
                    kicker_font_size_px: Some(12.0),
                    kicker_letter_spacing_px: Some(1.8),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("kicker-above-heading", &clear, &RuleSettings::default()).status,
        Status::Pass
    );
    assert_eq!(
        evaluate(
            "kicker-above-heading",
            &geo_snapshot("gpui", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "kicker-above-heading",
            &geo_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 5. numbered-section-labels
// ---------------------------------------------------------------------------

#[test]
fn numbered_section_labels_advises_on_two_distinct_and_drops_duplicates_or_ranks() {
    let advised = geo_snapshot(
        "html",
        Some(GeometryObservation {
            numbered_labels: Some(vec![
                NumberedLabelCandidate {
                    heading_tag: "h2".into(),
                    heading_text: "Pricing".into(),
                    heading_font_size_px: Some(28.0),
                    label_tag: "span".into(),
                    label_text: "01".into(),
                    label_font_size_px: Some(11.0),
                    label_font_family: "monospace".into(),
                    label_font_weight: 700.0,
                    ..Default::default()
                },
                NumberedLabelCandidate {
                    heading_tag: "h2".into(),
                    heading_text: "Teams".into(),
                    heading_font_size_px: Some(28.0),
                    label_tag: "span".into(),
                    label_text: "02".into(),
                    label_font_size_px: Some(11.0),
                    label_font_family: "monospace".into(),
                    label_font_weight: 700.0,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate(
        "numbered-section-labels",
        &advised,
        &RuleSettings::default(),
    );
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 2);
}

#[test]
fn numbered_section_labels_drops_duplicates_ranks_and_inapplicable_surfaces() {
    // Duplicate index ("01", "01") passes.
    let duplicate = geo_snapshot(
        "html",
        Some(GeometryObservation {
            numbered_labels: Some(vec![
                NumberedLabelCandidate {
                    heading_tag: "h2".into(),
                    heading_text: "One".into(),
                    heading_font_size_px: Some(28.0),
                    label_tag: "span".into(),
                    label_text: "01".into(),
                    label_font_size_px: Some(11.0),
                    label_font_weight: 700.0,
                    ..Default::default()
                },
                NumberedLabelCandidate {
                    heading_tag: "h2".into(),
                    heading_text: "Two".into(),
                    heading_font_size_px: Some(28.0),
                    label_tag: "span".into(),
                    label_text: "01".into(),
                    label_font_size_px: Some(11.0),
                    label_font_weight: 700.0,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "numbered-section-labels",
            &duplicate,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );
}

#[test]
fn numbered_section_labels_drops_capped_ranked_and_inapplicable_surfaces() {
    // Index 41 above cap 40 is dropped; uniform #N Connect list is dropped.
    let capped_and_ranked = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            numbered_labels: Some(vec![
                NumberedLabelCandidate {
                    heading_tag: "h2".into(),
                    heading_text: "Valid".into(),
                    heading_font_size_px: Some(28.0),
                    label_tag: "span".into(),
                    label_text: "01".into(),
                    label_font_size_px: Some(11.0),
                    label_font_weight: 700.0,
                    ..Default::default()
                },
                NumberedLabelCandidate {
                    heading_tag: "h2".into(),
                    heading_text: "Over cap".into(),
                    heading_font_size_px: Some(28.0),
                    label_tag: "span".into(),
                    label_text: "41".into(),
                    label_font_size_px: Some(11.0),
                    label_font_weight: 700.0,
                    ..Default::default()
                },
                NumberedLabelCandidate {
                    heading_tag: "h3".into(),
                    heading_text: "First connect".into(),
                    heading_font_size_px: Some(24.0),
                    label_tag: "span".into(),
                    label_text: "#1 Connect".into(),
                    label_font_size_px: Some(11.0),
                    label_font_weight: 700.0,
                    ..Default::default()
                },
                NumberedLabelCandidate {
                    heading_tag: "h3".into(),
                    heading_text: "Second connect".into(),
                    heading_font_size_px: Some(24.0),
                    label_tag: "span".into(),
                    label_text: "#2 Connect".into(),
                    label_font_size_px: Some(11.0),
                    label_font_weight: 700.0,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "numbered-section-labels",
            &capped_and_ranked,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );
    assert_eq!(
        evaluate(
            "numbered-section-labels",
            &geo_snapshot("ios", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 6. monotonous-spacing
// ---------------------------------------------------------------------------

#[test]
fn monotonous_spacing_enforces_sample_floor_dominance_variety_and_zero_reset() {
    let repeated = geo_snapshot(
        "html",
        Some(GeometryObservation {
            spacing_samples: Some(SpacingSampleSet {
                target_path: "src/page.css".into(),
                samples_px: vec![16.0; 10],
                snippet: Some("padding: 16px;".into()),
            }),
            ..Default::default()
        }),
    );
    let res = evaluate("monotonous-spacing", &repeated, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.severity, Severity::Warning);
    assert_eq!(res.findings[0].values["percent"], 100.0);

    // 70% dominance across 3 distinct positive values fails.
    let seventy_pct = geo_snapshot(
        "server",
        Some(GeometryObservation {
            spacing_samples: Some(SpacingSampleSet {
                target_path: "app.css".into(),
                samples_px: vec![16.0, 16.0, 16.0, 16.0, 16.0, 16.0, 16.0, 8.0, 24.0, 8.0],
                snippet: None,
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("monotonous-spacing", &seventy_pct, &RuleSettings::default()).status,
        Status::Fail
    );

    // 9 samples (below 10), exact 60%, 4 distinct positive values, and zero resets all pass.
    let nine = geo_snapshot(
        "html",
        Some(GeometryObservation {
            spacing_samples: Some(SpacingSampleSet {
                target_path: "a.css".into(),
                samples_px: vec![16.0; 9],
                snippet: None,
            }),
            ..Default::default()
        }),
    );
    let sixty_pct = geo_snapshot(
        "html",
        Some(GeometryObservation {
            spacing_samples: Some(SpacingSampleSet {
                target_path: "b.css".into(),
                samples_px: vec![16.0, 16.0, 16.0, 16.0, 16.0, 16.0, 8.0, 12.0, 24.0, 32.0],
                snippet: None,
            }),
            ..Default::default()
        }),
    );
    let zero_resets = geo_snapshot(
        "html",
        Some(GeometryObservation {
            spacing_samples: Some(SpacingSampleSet {
                target_path: "reset.css".into(),
                samples_px: vec![0.0; 12],
                snippet: None,
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("monotonous-spacing", &nine, &RuleSettings::default()).status,
        Status::Pass
    );
    assert_eq!(
        evaluate("monotonous-spacing", &sixty_pct, &RuleSettings::default()).status,
        Status::Pass
    );
    assert_eq!(
        evaluate("monotonous-spacing", &zero_resets, &RuleSettings::default()).status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "monotonous-spacing",
            &geo_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "monotonous-spacing",
            &geo_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 7. cramped-padding
// ---------------------------------------------------------------------------

#[test]
fn cramped_padding_flags_measured_and_flush_and_downgrades_mockups() {
    let measured = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(1280.0),
            padding_probes: Some(vec![PaddingProbe {
                shape_kind: PaddingProbeKind::Measured,
                selector: Some(".chip".into()),
                font_size_px: Some(16.0),
                box_width_px: 140.0,
                box_height_px: 40.0,
                own_text_utf16_len: 28,
                declared_padding_px: SideValues {
                    top: 8.0,
                    right: 2.0,
                    bottom: 8.0,
                    left: 2.0,
                },
                measured_inset_px: Some(SideValues {
                    top: 7.0,
                    right: 3.0,
                    bottom: 7.0,
                    left: 3.0,
                }),
                visible_background_sides: SideFlags::uniform(true),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("cramped-padding", &measured, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings[0].values["shape"], "measured");
    assert_eq!(res.findings[0].values["insetPx"], 3.0);

    // Static HTML flush wrapper + drawn mockup advisory.
    let flush_mockup = geo_snapshot(
        "html",
        Some(GeometryObservation {
            padding_probes: Some(vec![PaddingProbe {
                shape_kind: PaddingProbeKind::Flush,
                selector: Some(".panel".into()),
                child_text_utf16_len: 12,
                declared_padding_px: SideValues::uniform(0.0),
                visible_borders: SideFlags::uniform(true),
                visible_background_sides: SideFlags::uniform(true),
                in_drawn_mockup: true,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let flush_res = evaluate("cramped-padding", &flush_mockup, &RuleSettings::default());
    assert_eq!(flush_res.status, Status::Advisory);
    assert_eq!(flush_res.severity, Severity::Advisory);
    assert!(flush_res.findings[0].advisory);
}

#[test]
fn cramped_padding_passes_adequate_insets_and_handles_missing_evidence() {
    let clear = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(1280.0),
            padding_probes: Some(vec![
                PaddingProbe {
                    shape_kind: PaddingProbeKind::Measured,
                    font_size_px: Some(16.0),
                    box_width_px: 160.0,
                    box_height_px: 48.0,
                    own_text_utf16_len: 28,
                    declared_padding_px: SideValues {
                        top: 5.0,
                        right: 8.0,
                        bottom: 5.0,
                        left: 8.0,
                    },
                    measured_inset_px: Some(SideValues {
                        top: 4.8,
                        right: 8.0,
                        bottom: 4.8,
                        left: 8.0,
                    }),
                    visible_background_sides: SideFlags::uniform(true),
                    ..Default::default()
                },
                PaddingProbe {
                    shape_kind: PaddingProbeKind::Flush,
                    box_width_px: 200.0,
                    box_height_px: 80.0,
                    child_text_utf16_len: 12,
                    declared_padding_px: SideValues::uniform(0.0),
                    visible_borders: SideFlags::uniform(true),
                    insulated_sides: SideFlags::uniform(true),
                    text_flush_sides: Some(SideFlags::uniform(true)),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("cramped-padding", &clear, &RuleSettings::default()).status,
        Status::Pass
    );

    assert_eq!(
        evaluate(
            "cramped-padding",
            &geo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "cramped-padding",
            &geo_snapshot("gpui", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );

    let missing_insets = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            padding_probes: Some(vec![PaddingProbe {
                shape_kind: PaddingProbeKind::Measured,
                font_size_px: Some(16.0),
                box_width_px: 160.0,
                box_height_px: 48.0,
                own_text_utf16_len: 28,
                measured_inset_px: None,
                visible_background_sides: SideFlags::uniform(true),
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("cramped-padding", &missing_insets, &RuleSettings::default()).status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 8. body-text-viewport-edge
// ---------------------------------------------------------------------------

#[test]
fn body_text_viewport_edge_enforces_desktop_and_phone_floors() {
    let flush = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(1280.0),
            prose_edges: Some(vec![ProseEdgeSpan {
                tag_name: "p".into(),
                text: "A long paragraph with no horizontal padding and no container.".into(),
                box_width_px: 1280.0,
                span_left_px: 0.0,
                span_right_px: 1260.0,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("body-text-viewport-edge", &flush, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings[0].values["leftPx"], 0.0);
    assert_eq!(res.findings[0].values["floorPx"], 16.0);

    // 480px phone allows 12px gutter; 11px fails.
    let phone_ok = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(480.0),
            prose_edges: Some(vec![ProseEdgeSpan {
                tag_name: "p".into(),
                text: "A long paragraph on a narrow phone viewport with 12px gutters.".into(),
                box_width_px: 456.0,
                span_left_px: 12.0,
                span_right_px: 468.0,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let phone_fail = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(480.0),
            prose_edges: Some(vec![ProseEdgeSpan {
                tag_name: "p".into(),
                text: "A long paragraph on a narrow phone viewport with 11px gutters.".into(),
                box_width_px: 458.0,
                span_left_px: 11.0,
                span_right_px: 468.0,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let desktop_edge_fail = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(481.0),
            prose_edges: Some(vec![ProseEdgeSpan {
                tag_name: "p".into(),
                text: "A long paragraph at 481px width requires 16px horizontal gutters.".into(),
                box_width_px: 450.0,
                span_left_px: 15.0,
                span_right_px: 460.0,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "body-text-viewport-edge",
            &phone_ok,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );
    assert_eq!(
        evaluate(
            "body-text-viewport-edge",
            &phone_fail,
            &RuleSettings::default()
        )
        .status,
        Status::Fail
    );
    assert_eq!(
        evaluate(
            "body-text-viewport-edge",
            &desktop_edge_fail,
            &RuleSettings::default()
        )
        .status,
        Status::Fail
    );
}

#[test]
fn body_text_viewport_edge_reports_page_overflow_and_missing_width() {
    // Page-wide overflow triggers a finding; static/server/native return NotApplicable; missing width returns Unknown.
    let page_overflow = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(1280.0),
            prose_edges: Some(vec![]),
            page_overflow: Some(PageViewportOverflow {
                element_name: "p.wide".into(),
                overflow_px: 24.0,
                is_cut_off: false,
            }),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "body-text-viewport-edge",
            &page_overflow,
            &RuleSettings::default()
        )
        .status,
        Status::Fail
    );
    assert_eq!(
        evaluate(
            "body-text-viewport-edge",
            &geo_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    let missing_vw = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: None,
            prose_edges: Some(vec![]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "body-text-viewport-edge",
            &missing_vw,
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 9. first-viewport-column-overflow
// ---------------------------------------------------------------------------

#[test]
fn first_viewport_column_overflow_enforces_ratio_boundaries_and_missing_rects() {
    let unbalanced = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(1280.0),
            viewport_height_px: Some(800.0),
            opening_sections: Some(vec![OpeningSection {
                selector: Some(".flag".into()),
                display: "grid".into(),
                rect_px: Some(BoxRect {
                    x: 0.0,
                    y: 0.0,
                    width: 1200.0,
                    height: 1520.0,
                }),
                columns: vec![
                    OpeningColumn {
                        display: "block".into(),
                        rect_px: Some(BoxRect {
                            x: 0.0,
                            y: 0.0,
                            width: 580.0,
                            height: 480.0,
                        }),
                        visible_content_height_px: Some(480.0),
                        ..Default::default()
                    },
                    OpeningColumn {
                        display: "block".into(),
                        rect_px: Some(BoxRect {
                            x: 620.0,
                            y: 0.0,
                            width: 580.0,
                            height: 1520.0,
                        }),
                        visible_content_height_px: Some(1520.0),
                        ..Default::default()
                    },
                ],
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate(
        "first-viewport-column-overflow",
        &unbalanced,
        &RuleSettings::default(),
    );
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings[0].values["tallPercent"], 190.0);
    assert_eq!(res.findings[0].values["shortPercent"], 60.0);
}

#[test]
fn first_viewport_column_overflow_passes_boundaries_and_handles_missing_rects() {
    // Exact 1.4*vh (1120px on 800px) and stacked overlapping columns both pass.
    let boundary_and_stacked = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(1280.0),
            viewport_height_px: Some(800.0),
            opening_sections: Some(vec![
                OpeningSection {
                    selector: Some(".boundary".into()),
                    display: "grid".into(),
                    rect_px: Some(BoxRect {
                        x: 0.0,
                        y: 0.0,
                        width: 1200.0,
                        height: 1120.0,
                    }),
                    columns: vec![
                        OpeningColumn {
                            display: "block".into(),
                            rect_px: Some(BoxRect {
                                x: 0.0,
                                y: 0.0,
                                width: 580.0,
                                height: 480.0,
                            }),
                            visible_content_height_px: Some(480.0),
                            ..Default::default()
                        },
                        OpeningColumn {
                            display: "block".into(),
                            rect_px: Some(BoxRect {
                                x: 620.0,
                                y: 0.0,
                                width: 580.0,
                                height: 1120.0,
                            }),
                            visible_content_height_px: Some(1120.0),
                            ..Default::default()
                        },
                    ],
                },
                OpeningSection {
                    selector: Some(".stacked".into()),
                    display: "flex".into(),
                    rect_px: Some(BoxRect {
                        x: 0.0,
                        y: 0.0,
                        width: 1000.0,
                        height: 1400.0,
                    }),
                    columns: vec![
                        OpeningColumn {
                            display: "block".into(),
                            rect_px: Some(BoxRect {
                                x: 0.0,
                                y: 0.0,
                                width: 500.0,
                                height: 200.0,
                            }),
                            visible_content_height_px: Some(200.0),
                            ..Default::default()
                        },
                        OpeningColumn {
                            display: "block".into(),
                            rect_px: Some(BoxRect {
                                x: 0.0,
                                y: 0.0,
                                width: 500.0,
                                height: 1400.0,
                            }),
                            visible_content_height_px: Some(1400.0),
                            ..Default::default()
                        },
                    ],
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "first-viewport-column-overflow",
            &boundary_and_stacked,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );
}

#[test]
fn first_viewport_column_overflow_handles_missing_rects_and_inapplicable_surfaces() {
    // Partial browser snapshot missing column rect returns Unknown; HTML returns NotApplicable.
    let missing_col_rect = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(1280.0),
            viewport_height_px: Some(800.0),
            opening_sections: Some(vec![OpeningSection {
                selector: Some(".missing-rect".into()),
                display: "grid".into(),
                rect_px: Some(BoxRect {
                    x: 0.0,
                    y: 0.0,
                    width: 1200.0,
                    height: 1520.0,
                }),
                columns: vec![OpeningColumn {
                    display: "block".into(),
                    rect_px: None,
                    visible_content_height_px: None,
                    ..Default::default()
                }],
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "first-viewport-column-overflow",
            &missing_col_rect,
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "first-viewport-column-overflow",
            &geo_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 10. edge-flush-cards
// ---------------------------------------------------------------------------

#[test]
fn edge_flush_cards_flags_flush_row_and_passes_boundaries_and_exclusions() {
    let flush = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_height_px: Some(800.0),
            scrollers: Some(vec![ScrollerTrack {
                selector: Some(".track".into()),
                overflow_x: "auto".into(),
                client_width_px: 360.0,
                scroll_width_px: 420.0,
                scroll_left_px: 0.0,
                rect_px: BoxRect {
                    x: 0.0,
                    y: 100.0,
                    width: 360.0,
                    height: 160.0,
                },
                cards: vec![
                    ScrollerCard {
                        selector: Some(".card-1".into()),
                        rect_px: BoxRect {
                            x: 6.0,
                            y: 110.0,
                            width: 146.0,
                            height: 100.0,
                        },
                        bg_alpha: 1.0,
                        ..Default::default()
                    },
                    ScrollerCard {
                        selector: Some(".card-2".into()),
                        rect_px: BoxRect {
                            x: 160.0,
                            y: 110.0,
                            width: 200.0,
                            height: 100.0,
                        },
                        bg_alpha: 1.0,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    let res = evaluate("edge-flush-cards", &flush, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings[0].values["edge"], "right");
    assert_eq!(res.findings[0].values["gapPx"], 0.0);
}

#[test]
fn edge_flush_cards_passes_boundaries_exclusions_and_missing_evidence() {
    // Exact 8px gap, already scrolled past 4px, table-cell cards, and 24px page gutter all pass.
    let clear = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_height_px: Some(800.0),
            scrollers: Some(vec![
                ScrollerTrack {
                    overflow_x: "auto".into(),
                    client_width_px: 360.0,
                    scroll_width_px: 420.0,
                    scroll_left_px: 0.0,
                    rect_px: BoxRect {
                        x: 0.0,
                        y: 100.0,
                        width: 360.0,
                        height: 160.0,
                    },
                    cards: vec![
                        ScrollerCard {
                            rect_px: BoxRect {
                                x: 8.0,
                                y: 110.0,
                                width: 150.0,
                                height: 100.0,
                            },
                            bg_alpha: 1.0,
                            ..Default::default()
                        },
                        ScrollerCard {
                            rect_px: BoxRect {
                                x: 170.0,
                                y: 110.0,
                                width: 182.0,
                                height: 100.0,
                            },
                            bg_alpha: 1.0,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                ScrollerTrack {
                    overflow_x: "scroll".into(),
                    client_width_px: 360.0,
                    scroll_width_px: 420.0,
                    scroll_left_px: 5.0,
                    rect_px: BoxRect {
                        x: 0.0,
                        y: 100.0,
                        width: 360.0,
                        height: 160.0,
                    },
                    cards: vec![ScrollerCard {
                        rect_px: BoxRect {
                            x: 160.0,
                            y: 110.0,
                            width: 200.0,
                            height: 100.0,
                        },
                        bg_alpha: 1.0,
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("edge-flush-cards", &clear, &RuleSettings::default()).status,
        Status::Pass
    );
}

#[test]
fn edge_flush_cards_handles_page_gutter_table_cells_and_missing_evidence() {
    let page_gutter_and_table = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_height_px: Some(800.0),
            scrollers: Some(vec![ScrollerTrack {
                overflow_x: "auto".into(),
                client_width_px: 360.0,
                scroll_width_px: 420.0,
                scroll_left_px: 0.0,
                right_page_inset_px: 24.0,
                rect_px: BoxRect {
                    x: 0.0,
                    y: 100.0,
                    width: 360.0,
                    height: 160.0,
                },
                cards: vec![
                    ScrollerCard {
                        tag_name: "td".into(),
                        display: "table-cell".into(),
                        rect_px: BoxRect {
                            x: 6.0,
                            y: 110.0,
                            width: 150.0,
                            height: 100.0,
                        },
                        bg_alpha: 1.0,
                        ..Default::default()
                    },
                    ScrollerCard {
                        rect_px: BoxRect {
                            x: 160.0,
                            y: 110.0,
                            width: 200.0,
                            height: 100.0,
                        },
                        bg_alpha: 1.0,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "edge-flush-cards",
            &page_gutter_and_table,
            &RuleSettings::default()
        )
        .status,
        Status::Pass
    );
    assert_eq!(
        evaluate(
            "edge-flush-cards",
            &geo_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
    assert_eq!(
        evaluate(
            "edge-flush-cards",
            &geo_snapshot("browser", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
}

// ---------------------------------------------------------------------------
// 11. text-occlusion
// ---------------------------------------------------------------------------

#[test]
fn text_occlusion_covers_all_three_shapes_mockup_advisory_and_exemptions() {
    let shapes = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            viewport_width_px: Some(1280.0),
            occlusion_probes: Some(vec![
                HitOcclusionProbe {
                    shape_kind: OcclusionShape::Probe,
                    selector: Some(".victim".into()),
                    occluder_selector: Some(".card-cover".into()),
                    sample_total: 10,
                    occluded_count: 3,
                    occluder_kind: OccluderKind::Box,
                    text_utf16_len: 12,
                    visible_char_count: 10,
                    ..Default::default()
                },
                HitOcclusionProbe {
                    shape_kind: OcclusionShape::Probe,
                    selector: Some(".layered".into()),
                    sample_total: 20,
                    occluded_count: 9,
                    occluder_kind: OccluderKind::Text,
                    text_utf16_len: 12,
                    visible_char_count: 10,
                    is_layered: true,
                    ..Default::default()
                },
                HitOcclusionProbe {
                    shape_kind: OcclusionShape::HeadlineOverhang,
                    selector: Some("h1.hero".into()),
                    text_utf16_len: 12,
                    visible_char_count: 10,
                    font_size_px: 48.0,
                    line_height_px: 52.0,
                    overhang_px: Some(24.0),
                    intersection_height_px: 30.0,
                    text_width_px: 300.0,
                    text_center_outside_card_x: true,
                    card_bg_alpha: 0.9,
                    card_has_border_or_shadow: true,
                    card_width_px: 320.0,
                    card_height_px: 200.0,
                    ..Default::default()
                },
                HitOcclusionProbe {
                    shape_kind: OcclusionShape::InlineLeak,
                    selector: Some("span.pill".into()),
                    text_utf16_len: 10,
                    visible_char_count: 10,
                    line_height_px: 16.0,
                    is_inline: true,
                    card_bg_alpha: 0.9,
                    vertical_padding_px: 24.0,
                    rect_width_px: 80.0,
                    rect_height_px: 44.0,
                    overlaps_sibling_gt_4px: true,
                    overhang_px: Some(12.0),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("text-occlusion", &shapes, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 4);
}

#[test]
fn text_occlusion_downgrades_mockups_and_handles_exemptions_and_missing_evidence() {
    // Mockup downgrade + opacity/blur/curtain exemptions.
    let mockup = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            occlusion_probes: Some(vec![
                HitOcclusionProbe {
                    shape_kind: OcclusionShape::Probe,
                    sample_total: 10,
                    occluded_count: 5,
                    occluder_kind: OccluderKind::Box,
                    text_utf16_len: 12,
                    visible_char_count: 10,
                    in_drawn_mockup: true,
                    ..Default::default()
                },
                HitOcclusionProbe {
                    shape_kind: OcclusionShape::Probe,
                    sample_total: 10,
                    occluded_count: 8,
                    occluder_kind: OccluderKind::Box,
                    text_utf16_len: 12,
                    visible_char_count: 10,
                    effective_opacity: 0.02,
                    ..Default::default()
                },
                HitOcclusionProbe {
                    shape_kind: OcclusionShape::Probe,
                    sample_total: 10,
                    occluded_count: 8,
                    occluder_kind: OccluderKind::Box,
                    text_utf16_len: 12,
                    visible_char_count: 10,
                    max_blur_px: 4.0,
                    ..Default::default()
                },
                HitOcclusionProbe {
                    shape_kind: OcclusionShape::Probe,
                    sample_total: 10,
                    occluded_count: 8,
                    occluder_kind: OccluderKind::Box,
                    text_utf16_len: 12,
                    visible_char_count: 10,
                    exempted_occluder: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let mockup_res = evaluate("text-occlusion", &mockup, &RuleSettings::default());
    assert_eq!(mockup_res.status, Status::Advisory);
    assert_eq!(mockup_res.findings.len(), 1);

    let missing_denom = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            occlusion_probes: Some(vec![HitOcclusionProbe {
                shape_kind: OcclusionShape::Probe,
                sample_total: 0,
                occluded_count: 0,
                occluder_kind: OccluderKind::Box,
                text_utf16_len: 12,
                visible_char_count: 10,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate("text-occlusion", &missing_denom, &RuleSettings::default()).status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "text-occlusion",
            &geo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 12. text-overflow
// ---------------------------------------------------------------------------

#[test]
fn text_overflow_flags_harmful_spills_and_passes_free_space_ellipsis_and_code_clips() {
    let spills = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            text_spills: Some(vec![
                // 24px clipped scroll spill -> fail.
                TextSpillSample {
                    selector: Some(".stat".into()),
                    path_kind: TextSpillPath::Scroll,
                    spill_px: 24.0,
                    client_width_px: 92.0,
                    font_size_px: 36.0,
                    harms_by_clip: true,
                    ..Default::default()
                },
                // 16px neighbor spill -> fail.
                TextSpillSample {
                    selector: Some(".label".into()),
                    path_kind: TextSpillPath::PaintedBox,
                    spill_px: 16.0,
                    past_border_px: 4.0,
                    client_width_px: 100.0,
                    font_size_px: 16.0,
                    harms_by_neighbor: true,
                    ..Default::default()
                },
                // 15px below 16px floor -> pass.
                TextSpillSample {
                    path_kind: TextSpillPath::Scroll,
                    spill_px: 15.0,
                    client_width_px: 100.0,
                    harms_by_clip: true,
                    ..Default::default()
                },
                // Intentional ellipsis -> pass.
                TextSpillSample {
                    path_kind: TextSpillPath::Scroll,
                    spill_px: 30.0,
                    client_width_px: 160.0,
                    truncates_by_design: true,
                    harms_by_clip: true,
                    ..Default::default()
                },
                // Free-space spill -> pass.
                TextSpillSample {
                    path_kind: TextSpillPath::Scroll,
                    spill_px: 24.0,
                    client_width_px: 160.0,
                    ..Default::default()
                },
                // Code block inside clipping container without neighbor/viewport harm -> pass.
                TextSpillSample {
                    tag_name: "code".into(),
                    path_kind: TextSpillPath::Scroll,
                    spill_px: 40.0,
                    client_width_px: 300.0,
                    is_code_text: true,
                    harms_by_clip: true,
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate("text-overflow", &spills, &RuleSettings::default());
    assert_eq!(res.status, Status::Fail);
    assert_eq!(res.findings.len(), 2);

    assert_eq!(
        evaluate(
            "text-overflow",
            &geo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "text-overflow",
            &geo_snapshot("html", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}

// ---------------------------------------------------------------------------
// 13. clipped-overflow-container
// ---------------------------------------------------------------------------

#[test]
fn clipped_overflow_container_advises_on_trapped_popovers_and_passes_exemptions() {
    let trapped = geo_snapshot(
        "browser",
        Some(GeometryObservation {
            popover_clips: Some(vec![
                PopoverClipTrap {
                    container_selector: Some(".box".into()),
                    child_selector: Some(".menu".into()),
                    clipped_axes: ClippedAxes::Both,
                    overflow_value: "hidden".into(),
                    child_position: PopoverPosition::Absolute,
                    is_popover_layer: true,
                    escape_px: Some(8.0),
                    inset_implies_escape: true,
                    ..Default::default()
                },
                // Exact 2.0px does not exceed 2.0px threshold -> pass.
                PopoverClipTrap {
                    container_selector: Some(".tight".into()),
                    child_selector: Some(".tip".into()),
                    escape_px: Some(2.0),
                    ..Default::default()
                },
                // Scrolling container -> pass.
                PopoverClipTrap {
                    container_selector: Some(".scroller".into()),
                    container_scrolls_any_axis: true,
                    escape_px: Some(12.0),
                    ..Default::default()
                },
                // Carousel viewport -> pass.
                PopoverClipTrap {
                    container_selector: Some(".carousel".into()),
                    container_ident: "carousel".into(),
                    escape_px: Some(12.0),
                    ..Default::default()
                },
                // Decorative badge without substantive content -> pass.
                PopoverClipTrap {
                    container_selector: Some(".card".into()),
                    child_ident: "badge".into(),
                    has_substantive_content: false,
                    escape_px: Some(12.0),
                    ..Default::default()
                },
                // Deferred to nearer clip -> pass.
                PopoverClipTrap {
                    container_selector: Some(".outer".into()),
                    deferred_to_nearer: true,
                    escape_px: Some(12.0),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }),
    );
    let res = evaluate(
        "clipped-overflow-container",
        &trapped,
        &RuleSettings::default(),
    );
    assert_eq!(res.status, Status::Advisory);
    assert_eq!(res.severity, Severity::Advisory);
    assert_eq!(res.findings.len(), 1);
    assert_eq!(res.findings[0].values["containerSelector"], ".box");

    // Static HTML inset fallback.
    let static_html = geo_snapshot(
        "html",
        Some(GeometryObservation {
            popover_clips: Some(vec![PopoverClipTrap {
                container_selector: Some(".box".into()),
                child_selector: Some("ul".into()),
                escape_px: None,
                inset_implies_escape: true,
                ..Default::default()
            }]),
            ..Default::default()
        }),
    );
    assert_eq!(
        evaluate(
            "clipped-overflow-container",
            &static_html,
            &RuleSettings::default()
        )
        .status,
        Status::Advisory
    );

    assert_eq!(
        evaluate(
            "clipped-overflow-container",
            &geo_snapshot("server", None),
            &RuleSettings::default()
        )
        .status,
        Status::Unknown
    );
    assert_eq!(
        evaluate(
            "clipped-overflow-container",
            &geo_snapshot("gpui", None),
            &RuleSettings::default()
        )
        .status,
        Status::NotApplicable
    );
}
