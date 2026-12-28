//! Domain-specific language (DSL) for Stories 04 to 10 catalog inspection scenarios.
//!
//! This module constructs domain inputs, invokes protocol operations, and owns
//! every business assertion with caller-location tracking.

use std::collections::BTreeMap;

use foundation_inspect::images::{
    crop, draw_bitmap_text, fill_rect, fingerprint_glyph_image, AlignMode, CompDiffConfig,
    CompVerdict, Dimensions, FontFingerprintConfig, FontIndex, FontIndexEntry, ImageLimits,
    PhaseGate, RgbaImage, SourcePixelMatchReport,
};
use foundation_inspect::shared::{
    BoxRect, CheckResult, ColorTokenSample, DesignSystemObservation, DesignSystemRecord,
    FontTokenSample, GeometryObservation, HardOffsetShadowSample, HitOcclusionProbe,
    ImageSourceCandidate, KeyframeBehaviorSummary, MicroTextSample, MotionObservation,
    MotionSample, NestedCardCandidate, OccluderKind, OcclusionShape, PageScriptErrorEvent,
    PaintObservation, RgbaColor, RuleSettings, Severity, Snapshot, Status, TextContrastSample,
    TypographyObservation, WrappingBalanceSample, WrappingTargetKind, SNAPSHOT_VERSION,
};

use crate::protocol::{
    CatalogInspectionProtocol, CompComparisonOutcome, DesignDiscoveryOutcome, FontRankingOutcome,
};

const ALL_62_CATALOG_RULES: [&str; 62] = [
    "ai-color-palette",
    "all-caps-body",
    "aphoristic-cadence",
    "blinking-cursor",
    "body-text-viewport-edge",
    "border-accent-on-rounded",
    "bounce-easing",
    "broken-image",
    "buried-raster",
    "clipped-overflow-container",
    "codex-grid-background",
    "content-hidden-at-rest",
    "cramped-padding",
    "cream-palette",
    "dark-glow",
    "design-system-color",
    "design-system-font",
    "design-system-font-size",
    "design-system-radius",
    "edge-flush-cards",
    "em-dash-overuse",
    "extreme-negative-tracking",
    "first-viewport-column-overflow",
    "flat-type-hierarchy",
    "gpt-thin-border-wide-shadow",
    "gradient-text",
    "gray-on-color",
    "hard-offset-shadow",
    "heading-rhythm",
    "hero-eyebrow-chip",
    "icon-tile-stack",
    "italic-serif-display",
    "justified-text",
    "kicker-above-heading",
    "line-length",
    "low-contrast",
    "marketing-buzzword",
    "marquee",
    "monotonous-spacing",
    "nested-cards",
    "numbered-section-labels",
    "organic-clip-path",
    "oversized-h1",
    "overused-font",
    "pulsing-dot",
    "radial-halo",
    "radial-spotlight-glow",
    "repeated-container-text",
    "repeating-stripes-gradient",
    "script-error",
    "shape-assembled-illustration",
    "side-tab",
    "skipped-heading",
    "straggler",
    "text-occlusion",
    "text-overflow",
    "theater-slop-phrase",
    "tight-leading",
    "tiny-text",
    "unbalanced-heading",
    "undersized-ui-text",
    "wide-tracking",
];

const UNSUPPORTED_RULE_NOTE: &str = "No evaluator supports this rule and snapshot version.";

const SAMPLE_DESIGN_MD: &str = r##"---
name: "Harbor Ledger"
description: "Calm operations console"
colors:
  primary: "#b8422e"
  neutral-bg: "#faf7f2"
typography:
  display:
    fontFamily: "Cormorant Garamond, Georgia, serif"
    fontSize: "32px"
  body:
    fontFamily: "Public Sans, system-ui, sans-serif"
    fontSize: "16px"
rounded:
  md: "8px"
---

# Overview
Harbor Ledger design tokens.
"##;

const SAMPLE_SIDECAR_JSON: &str = r##"{
  "schemaVersion": 2,
  "extensions": {
    "colorMeta": {
      "signal": {
        "canonical": "oklch(52% 0.16 36)",
        "tonalRamp": ["#2a0d08", "#4a1710"]
      }
    }
  }
}"##;

/// Shared step definitions and business assertions for Stories 04 to 10.
pub(crate) struct CatalogInspectionDsl<'a, D> {
    driver: &'a mut D,
    settings: RuleSettings,
    primary_snapshot: Option<Snapshot>,
    updated_snapshot: Option<Snapshot>,
    missing_snapshot: Option<Snapshot>,
    results: BTreeMap<String, CheckResult>,
    updated_results: BTreeMap<String, CheckResult>,
    replayed_results: BTreeMap<String, CheckResult>,
    missing_results: BTreeMap<String, CheckResult>,
    discovery: Option<DesignDiscoveryOutcome>,
    comp_image: Option<RgbaImage>,
    build_image: Option<RgbaImage>,
    reused_crop_image: Option<RgbaImage>,
    distinct_plate_image: Option<RgbaImage>,
    identical_comp_outcome: Option<CompComparisonOutcome>,
    altered_comp_outcome: Option<CompComparisonOutcome>,
    reused_crop_report: Option<SourcePixelMatchReport>,
    distinct_plate_report: Option<SourcePixelMatchReport>,
    font_specimen: Option<RgbaImage>,
    font_index: Option<FontIndex>,
    font_ranking: Option<FontRankingOutcome>,
    catalog_results: Vec<(String, CheckResult)>,
}

impl<'a, D: CatalogInspectionProtocol> CatalogInspectionDsl<'a, D> {
    /// Create a fresh DSL instance bound to one protocol driver.
    pub(crate) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            settings: RuleSettings::default(),
            primary_snapshot: None,
            updated_snapshot: None,
            missing_snapshot: None,
            results: BTreeMap::new(),
            updated_results: BTreeMap::new(),
            replayed_results: BTreeMap::new(),
            missing_results: BTreeMap::new(),
            discovery: None,
            comp_image: None,
            build_image: None,
            reused_crop_image: None,
            distinct_plate_image: None,
            identical_comp_outcome: None,
            altered_comp_outcome: None,
            reused_crop_report: None,
            distinct_plate_report: None,
            font_specimen: None,
            font_index: None,
            font_ranking: None,
            catalog_results: Vec::new(),
        }
    }

    // -------------------------------------------------------------------------
    // Story 04: Static HTML capture, text rules, live edit, and immutable replay
    // -------------------------------------------------------------------------

    /// Capture a static HTML document containing heading, buzzword, and repeated-card defects.
    #[track_caller]
    pub(crate) fn given_a_failing_static_html_document(&mut self) {
        let html = concat!(
            "<!DOCTYPE html>\n",
            "<html><body>\n",
            "<h1>Main &amp; Overview</h1>\n",
            "<h3>Skipped Detail &mdash; Section</h3>\n",
            "<p>Our team delivers a Seamless Experience with enterprise-grade speed.</p>\n",
            "<div class=\"card\" style=\"border: 1px solid #cbd5e1; border-radius: 12px;\">\n",
            "  <header><span>Learn more</span></header>\n",
            "  <p>Learn more</p>\n",
            "  <footer><a>Learn more</a></footer>\n",
            "</div>\n",
            "</body></html>\n",
        );
        let snapshot = self
            .driver
            .observe_static_html("landing.html", html)
            .expect("static HTML capture succeeds");
        let headings = snapshot
            .headings
            .as_ref()
            .expect("HTML headings must be captured");
        assert_eq!(headings.len(), 2, "must capture both headings");
        assert_eq!(
            headings[0].text, "Main & Overview",
            "must decode named HTML entities in headings"
        );
        assert_eq!(
            headings[1].source_offset,
            html.find("<h3>Skipped Detail"),
            "must record exact byte offset for skipped heading"
        );
        assert_eq!(
            headings[1].line,
            Some(4),
            "must record one-based source line for skipped heading"
        );
        self.primary_snapshot = Some(snapshot);
    }

    /// Evaluate the Story 04 source rules on the captured HTML snapshot.
    pub(crate) fn when_i_evaluate_the_story04_rules(&mut self) {
        let snapshot = self
            .primary_snapshot
            .clone()
            .expect("capture HTML snapshot first");
        for rule in [
            "skipped-heading",
            "marketing-buzzword",
            "repeated-container-text",
        ] {
            let result = self.driver.evaluate_rule(rule, &snapshot, &self.settings);
            self.results.insert(rule.into(), result);
        }
    }

    /// Verify that all three Story 04 rules report findings with source evidence.
    #[track_caller]
    pub(crate) fn then_story04_rules_report_heading_buzzword_and_repeated_text_findings(&self) {
        let skipped = self
            .results
            .get("skipped-heading")
            .expect("skipped-heading result");
        assert_eq!(skipped.status, Status::Fail);
        assert_eq!(skipped.findings.len(), 1);
        assert_eq!(skipped.findings[0].line, 4);

        let buzzword = self
            .results
            .get("marketing-buzzword")
            .expect("marketing-buzzword result");
        assert_eq!(buzzword.status, Status::Fail);
        assert_eq!(buzzword.findings.len(), 1);

        let repeated = self
            .results
            .get("repeated-container-text")
            .expect("repeated-container-text result");
        assert_eq!(repeated.status, Status::Fail);
        assert_eq!(repeated.findings.len(), 1);
    }

    /// Capture an edited HTML document that resolves every Story 04 defect, then replay the original.
    pub(crate) fn when_i_apply_a_clean_html_edit_and_replay_the_original_snapshot(&mut self) {
        let clean_html = concat!(
            "<!DOCTYPE html>\n",
            "<html><body>\n",
            "<h1>Main &amp; Overview</h1>\n",
            "<h2>Ordered Detail</h2>\n",
            "<p>Read the release notes and check the measured timings.</p>\n",
            "<div class=\"card\" style=\"border: 1px solid #cbd5e1; border-radius: 12px;\">\n",
            "  <header><span>Summary</span></header>\n",
            "  <p>Measured latency stays below twelve milliseconds.</p>\n",
            "  <footer><a>Open report</a></footer>\n",
            "</div>\n",
            "</body></html>\n",
        );
        let edited = self
            .driver
            .observe_static_html("landing.html", clean_html)
            .expect("edited HTML capture succeeds");
        let original = self
            .primary_snapshot
            .clone()
            .expect("capture original HTML snapshot first");

        for rule in [
            "skipped-heading",
            "marketing-buzzword",
            "repeated-container-text",
        ] {
            let edited_res = self.driver.evaluate_rule(rule, &edited, &self.settings);
            let replay_res = self.driver.replay_rule(rule, &original, &self.settings);
            self.updated_results.insert(rule.into(), edited_res);
            self.replayed_results.insert(rule.into(), replay_res);
        }
        self.updated_snapshot = Some(edited);
    }

    /// Verify that the edited snapshot clears all Story 04 findings while replay reproduces originals.
    #[track_caller]
    pub(crate) fn then_the_edit_clears_findings_and_replay_reproduces_originals(&self) {
        assert!(
            self.updated_snapshot.is_some(),
            "edited snapshot must be recorded"
        );
        for rule in [
            "skipped-heading",
            "marketing-buzzword",
            "repeated-container-text",
        ] {
            let edited = self
                .updated_results
                .get(rule)
                .expect("edited result present");
            assert_eq!(
                edited.status,
                Status::Pass,
                "edited HTML must pass `{rule}`"
            );
            assert!(edited.findings.is_empty(), "edited HTML clears `{rule}`");

            let initial = self.results.get(rule).expect("initial result present");
            let replayed = self
                .replayed_results
                .get(rule)
                .expect("replayed result present");
            assert_eq!(
                replayed, initial,
                "immutable replay must reproduce exact `{rule}` finding"
            );
        }
    }

    // -------------------------------------------------------------------------
    // Story 05: Typography and rendered line-box rules
    // -------------------------------------------------------------------------

    /// Build a typography snapshot containing sub-12px body text and a trailing straggler word.
    #[track_caller]
    pub(crate) fn given_a_typography_snapshot_with_tiny_text_and_straggler(&mut self) {
        let snapshot = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/article".into(),
            document: Some("doc-typo-fail".into()),
            typography: Some(Box::new(TypographyObservation {
                micro_text: Some(vec![MicroTextSample {
                    tag_name: "p".into(),
                    selector: Some("p.footnote".into()),
                    own_text_utf16_len: 30,
                    total_text_utf16_len: 30,
                    drawn_font_size_px: Some(11.5),
                    ..Default::default()
                }]),
                wrapping_balance: Some(vec![WrappingBalanceSample {
                    selector: Some("p.lead".into()),
                    target_kind: WrappingTargetKind::Prose,
                    line_widths_px: Some(vec![320.0, 310.0, 80.0]),
                    word_count: 18,
                    last_word: Some("alone.".into()),
                    text_wrap_value: "wrap".into(),
                    authored_breaks: false,
                    is_single_face: true,
                    is_cjk: false,
                    is_painted: true,
                    estimated_widest_chars: Some(42.0),
                    last_words_share_row: Some(false),
                }]),
                ..Default::default()
            })),
            ..Snapshot::default()
        };
        assert!(snapshot.typography.is_some(), "typography data must exist");
        self.primary_snapshot = Some(snapshot);
    }

    /// Build both a compliant typography snapshot and a snapshot with missing typography data.
    #[track_caller]
    pub(crate) fn given_compliant_and_missing_typography_snapshots(&mut self) {
        let compliant = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/clean-type".into(),
            document: Some("doc-typo-pass".into()),
            typography: Some(Box::new(TypographyObservation {
                micro_text: Some(vec![MicroTextSample {
                    tag_name: "p".into(),
                    selector: Some("p.body".into()),
                    own_text_utf16_len: 32,
                    total_text_utf16_len: 32,
                    drawn_font_size_px: Some(16.0),
                    ..Default::default()
                }]),
                wrapping_balance: Some(vec![WrappingBalanceSample {
                    selector: Some("p.body".into()),
                    target_kind: WrappingTargetKind::Prose,
                    line_widths_px: Some(vec![320.0, 310.0, 220.0]),
                    word_count: 18,
                    last_word: Some("balanced.".into()),
                    text_wrap_value: "pretty".into(),
                    authored_breaks: false,
                    is_single_face: true,
                    is_cjk: false,
                    is_painted: true,
                    estimated_widest_chars: Some(42.0),
                    last_words_share_row: Some(true),
                }]),
                ..Default::default()
            })),
            ..Snapshot::default()
        };
        let missing = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/no-type".into(),
            document: Some("doc-typo-missing".into()),
            typography: None,
            ..Snapshot::default()
        };
        assert!(compliant.typography.is_some());
        assert!(missing.typography.is_none());
        self.primary_snapshot = Some(compliant);
        self.missing_snapshot = Some(missing);
    }

    /// Evaluate `tiny-text` and `straggler` on the configured typography snapshot(s).
    pub(crate) fn when_i_evaluate_typography_rules(&mut self) {
        let primary = self
            .primary_snapshot
            .clone()
            .expect("configure primary typography snapshot");
        for rule in ["tiny-text", "straggler"] {
            let res = self.driver.evaluate_rule(rule, &primary, &self.settings);
            self.results.insert(rule.into(), res);
        }
        if let Some(missing) = self.missing_snapshot.clone() {
            for rule in ["tiny-text", "straggler"] {
                let res = self.driver.evaluate_rule(rule, &missing, &self.settings);
                self.missing_results.insert(rule.into(), res);
            }
        }
    }

    /// Verify that `tiny-text` fails and `straggler` advises on defective typography.
    #[track_caller]
    pub(crate) fn then_typography_flags_tiny_text_and_straggler(&self) {
        let tiny = self.results.get("tiny-text").expect("tiny-text result");
        assert_eq!(tiny.status, Status::Fail);
        assert_eq!(tiny.severity, Severity::Warning);
        assert_eq!(tiny.findings.len(), 1);

        let straggler = self.results.get("straggler").expect("straggler result");
        assert_eq!(straggler.status, Status::Advisory);
        assert_eq!(straggler.severity, Severity::Advisory);
        assert_eq!(straggler.findings.len(), 1);
    }

    /// Verify compliant typography passes and missing typography reports `Unknown`.
    #[track_caller]
    pub(crate) fn then_compliant_typography_passes_and_missing_reports_unknown(&self) {
        for rule in ["tiny-text", "straggler"] {
            let pass_res = self.results.get(rule).expect("compliant result");
            assert_eq!(
                pass_res.status,
                Status::Pass,
                "compliant type must pass `{rule}`"
            );
            assert_eq!(
                pass_res.findings.len(),
                0,
                "compliant type must emit zero findings for `{rule}`"
            );

            let unknown_res = self.missing_results.get(rule).expect("missing result");
            assert_eq!(
                unknown_res.status,
                Status::Unknown,
                "missing typography must report Unknown for `{rule}`"
            );
        }
    }

    // -------------------------------------------------------------------------
    // Story 06: Geometry, spacing, overflow, and hit-occlusion rules
    // -------------------------------------------------------------------------

    /// Build a geometry snapshot with a bordered inner card and occluded text.
    #[track_caller]
    pub(crate) fn given_a_geometry_snapshot_with_nested_cards_and_occlusion(&mut self) {
        let snapshot = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/layout".into(),
            document: Some("doc-geo-fail".into()),
            geometry: Some(Box::new(GeometryObservation {
                viewport_width_px: Some(1280.0),
                nested_cards: Some(vec![NestedCardCandidate {
                    tag_name: "div".into(),
                    selector: Some(".inner-card".into()),
                    bounds_px: Some(BoxRect {
                        x: 32.0,
                        y: 32.0,
                        width: 240.0,
                        height: 120.0,
                    }),
                    corner_radii_px: Some([12.0; 4]),
                    border_widths_px: [1.0; 4],
                    text_utf16_len: 28,
                    surface_rgba: Some([255, 255, 255, 255]),
                    text_sanity_ok: true,
                    border_channel_delta: Some(30.0),
                    has_card_like_ancestor: true,
                    ..Default::default()
                }]),
                occlusion_probes: Some(vec![HitOcclusionProbe {
                    shape_kind: OcclusionShape::Probe,
                    selector: Some(".covered-label".into()),
                    occluder_selector: Some(".sticky-banner".into()),
                    sample_total: 10,
                    occluded_count: 4,
                    occluder_kind: OccluderKind::Box,
                    text_utf16_len: 14,
                    visible_char_count: 14,
                    ..Default::default()
                }]),
                ..Default::default()
            })),
            ..Snapshot::default()
        };
        assert!(snapshot.geometry.is_some(), "geometry data must exist");
        self.primary_snapshot = Some(snapshot);
    }

    /// Build both a clean geometry snapshot and a snapshot without geometry observations.
    #[track_caller]
    pub(crate) fn given_clean_and_missing_geometry_snapshots(&mut self) {
        let clean = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/clean-layout".into(),
            document: Some("doc-geo-pass".into()),
            geometry: Some(Box::new(GeometryObservation {
                viewport_width_px: Some(1280.0),
                nested_cards: Some(vec![NestedCardCandidate {
                    tag_name: "div".into(),
                    selector: Some(".flat-group".into()),
                    bounds_px: Some(BoxRect {
                        x: 24.0,
                        y: 24.0,
                        width: 240.0,
                        height: 120.0,
                    }),
                    text_utf16_len: 24,
                    has_card_like_ancestor: false,
                    ..Default::default()
                }]),
                occlusion_probes: Some(vec![HitOcclusionProbe {
                    shape_kind: OcclusionShape::Probe,
                    selector: Some(".clear-label".into()),
                    sample_total: 10,
                    occluded_count: 0,
                    occluder_kind: OccluderKind::Box,
                    text_utf16_len: 14,
                    visible_char_count: 14,
                    ..Default::default()
                }]),
                ..Default::default()
            })),
            ..Snapshot::default()
        };
        let missing = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/no-geo".into(),
            document: Some("doc-geo-missing".into()),
            geometry: None,
            ..Snapshot::default()
        };
        assert!(clean.geometry.is_some());
        assert!(missing.geometry.is_none());
        self.primary_snapshot = Some(clean);
        self.missing_snapshot = Some(missing);
    }

    /// Evaluate `nested-cards` and `text-occlusion` on the configured geometry snapshot(s).
    pub(crate) fn when_i_evaluate_geometry_rules(&mut self) {
        let primary = self
            .primary_snapshot
            .clone()
            .expect("configure primary geometry snapshot");
        for rule in ["nested-cards", "text-occlusion"] {
            let res = self.driver.evaluate_rule(rule, &primary, &self.settings);
            self.results.insert(rule.into(), res);
        }
        if let Some(missing) = self.missing_snapshot.clone() {
            for rule in ["nested-cards", "text-occlusion"] {
                let res = self.driver.evaluate_rule(rule, &missing, &self.settings);
                self.missing_results.insert(rule.into(), res);
            }
        }
    }

    /// Verify that `nested-cards` and `text-occlusion` both fail on defective geometry.
    #[track_caller]
    pub(crate) fn then_geometry_flags_nested_cards_and_text_occlusion(&self) {
        let nested = self
            .results
            .get("nested-cards")
            .expect("nested-cards result");
        assert_eq!(nested.status, Status::Fail);
        assert_eq!(nested.severity, Severity::Warning);
        assert_eq!(nested.findings.len(), 1);

        let occlusion = self
            .results
            .get("text-occlusion")
            .expect("text-occlusion result");
        assert_eq!(occlusion.status, Status::Fail);
        assert_eq!(occlusion.findings.len(), 1);
    }

    /// Verify clean layout passes and absent geometry reports `Unknown`.
    #[track_caller]
    pub(crate) fn then_clean_geometry_passes_and_missing_reports_unknown(&self) {
        for rule in ["nested-cards", "text-occlusion"] {
            let pass_res = self.results.get(rule).expect("clean geometry result");
            assert_eq!(
                pass_res.status,
                Status::Pass,
                "clean layout must pass `{rule}`"
            );
            assert_eq!(
                pass_res.findings.len(),
                0,
                "compliant type must emit zero findings for `{rule}`"
            );

            let unknown_res = self
                .missing_results
                .get(rule)
                .expect("missing geometry result");
            assert_eq!(
                unknown_res.status,
                Status::Unknown,
                "absent geometry must report Unknown for `{rule}`"
            );
        }
    }

    // -------------------------------------------------------------------------
    // Story 07: Paint, border, shadow, and visible contrast rules
    // -------------------------------------------------------------------------

    /// Build a paint snapshot with low-contrast body text and a hard-offset shadow.
    #[track_caller]
    pub(crate) fn given_a_paint_snapshot_with_low_contrast_and_hard_shadow(&mut self) {
        let snapshot = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/paint".into(),
            document: Some("doc-paint-fail".into()),
            paint: Some(Box::new(PaintObservation {
                text_samples: Some(vec![TextContrastSample {
                    selector: Some("p.muted".into()),
                    text_color: Some(RgbaColor::rgb(175.0, 175.0, 175.0)),
                    effective_bg: Some(RgbaColor::rgb(255.0, 255.0, 255.0)),
                    font_size_px: Some(16.0),
                    font_weight: 400.0,
                    ..Default::default()
                }]),
                hard_offset_shadows: Some(vec![HardOffsetShadowSample {
                    selector: Some(".card-brutal".into()),
                    box_shadow: "6px 6px 0 #111111".into(),
                    ..Default::default()
                }]),
                ..Default::default()
            })),
            ..Snapshot::default()
        };
        assert!(snapshot.paint.is_some(), "paint data must exist");
        self.primary_snapshot = Some(snapshot);
    }

    /// Build a Web Content Accessibility Guidelines (WCAG) compliant paint snapshot and a missing one.
    #[track_caller]
    pub(crate) fn given_wcag_compliant_and_missing_paint_snapshots(&mut self) {
        let compliant = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/paint-clean".into(),
            document: Some("doc-paint-pass".into()),
            paint: Some(Box::new(PaintObservation {
                text_samples: Some(vec![TextContrastSample {
                    selector: Some("p.ink".into()),
                    text_color: Some(RgbaColor::rgb(20.0, 24.0, 30.0)),
                    effective_bg: Some(RgbaColor::rgb(255.0, 255.0, 255.0)),
                    font_size_px: Some(16.0),
                    font_weight: 400.0,
                    ..Default::default()
                }]),
                hard_offset_shadows: Some(vec![HardOffsetShadowSample {
                    selector: Some(".card-soft".into()),
                    box_shadow: "0 4px 16px rgba(15, 23, 42, 0.12)".into(),
                    ..Default::default()
                }]),
                ..Default::default()
            })),
            ..Snapshot::default()
        };
        let missing = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/no-paint".into(),
            document: Some("doc-paint-missing".into()),
            paint: None,
            ..Snapshot::default()
        };
        assert!(compliant.paint.is_some());
        assert!(missing.paint.is_none());
        self.primary_snapshot = Some(compliant);
        self.missing_snapshot = Some(missing);
    }

    /// Evaluate `low-contrast` and `hard-offset-shadow` on the configured paint snapshot(s).
    pub(crate) fn when_i_evaluate_paint_rules(&mut self) {
        let primary = self
            .primary_snapshot
            .clone()
            .expect("configure primary paint snapshot");
        for rule in ["low-contrast", "hard-offset-shadow"] {
            let res = self.driver.evaluate_rule(rule, &primary, &self.settings);
            self.results.insert(rule.into(), res);
        }
        if let Some(missing) = self.missing_snapshot.clone() {
            for rule in ["low-contrast", "hard-offset-shadow"] {
                let res = self.driver.evaluate_rule(rule, &missing, &self.settings);
                self.missing_results.insert(rule.into(), res);
            }
        }
    }

    /// Verify that `low-contrast` fails and `hard-offset-shadow` advises.
    #[track_caller]
    pub(crate) fn then_paint_flags_low_contrast_and_hard_offset_shadow(&self) {
        let contrast = self
            .results
            .get("low-contrast")
            .expect("low-contrast result");
        assert_eq!(contrast.status, Status::Fail);
        assert_eq!(contrast.severity, Severity::Warning);
        assert_eq!(contrast.findings.len(), 1);

        let shadow = self
            .results
            .get("hard-offset-shadow")
            .expect("hard-offset-shadow result");
        assert_eq!(shadow.status, Status::Advisory);
        assert_eq!(shadow.severity, Severity::Advisory);
        assert_eq!(shadow.findings.len(), 1);
    }

    /// Verify compliant paint passes and missing paint data reports `Unknown`.
    #[track_caller]
    pub(crate) fn then_wcag_paint_passes_and_missing_reports_unknown(&self) {
        for rule in ["low-contrast", "hard-offset-shadow"] {
            let pass_res = self.results.get(rule).expect("compliant paint result");
            assert_eq!(
                pass_res.status,
                Status::Pass,
                "compliant paint must pass `{rule}`"
            );
            assert_eq!(
                pass_res.findings.len(),
                0,
                "compliant type must emit zero findings for `{rule}`"
            );

            let unknown_res = self
                .missing_results
                .get(rule)
                .expect("missing paint result");
            assert_eq!(
                unknown_res.status,
                Status::Unknown,
                "missing paint must report Unknown for `{rule}`"
            );
        }
    }

    // -------------------------------------------------------------------------
    // Story 08: Motion, broken image on browser, and runtime script errors
    // -------------------------------------------------------------------------

    /// Build a browser motion snapshot with bounce easing, an empty image source, and a script error.
    #[track_caller]
    pub(crate) fn given_a_browser_snapshot_with_motion_and_runtime_defects(&mut self) {
        let snapshot = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/runtime".into(),
            document: Some("doc-motion-fail".into()),
            motion: Some(Box::new(MotionObservation {
                keyframes: vec![KeyframeBehaviorSummary {
                    name: "hero-bounce".into(),
                    readable: true,
                    only_pulses: false,
                    ..Default::default()
                }],
                motion_samples: Some(vec![MotionSample {
                    selector: Some(".promo-card".into()),
                    tag_name: Some("div".into()),
                    animation_names: vec!["hero-bounce".into()],
                    ..Default::default()
                }]),
                image_candidates: Some(vec![ImageSourceCandidate {
                    selector: Some("img.banner".into()),
                    file_extension: ".html".into(),
                    raw_tag: Some("<img src=\"\" alt=\"Banner\">".into()),
                    line: 18,
                    ..Default::default()
                }]),
                script_errors: Some(vec![PageScriptErrorEvent {
                    message: "Uncaught ReferenceError: bootApp is not defined".into(),
                    source: Some("at init, https://example.com/app.js:12:4".into()),
                }]),
                ..Default::default()
            })),
            ..Snapshot::default()
        };
        assert_eq!(snapshot.surface, "browser");
        assert!(snapshot.motion.is_some());
        self.primary_snapshot = Some(snapshot);
    }

    /// Build a clean browser motion and runtime snapshot with valid assets and zero errors.
    #[track_caller]
    pub(crate) fn given_a_clean_browser_runtime_snapshot(&mut self) {
        let snapshot = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/runtime-clean".into(),
            document: Some("doc-motion-pass".into()),
            motion: Some(Box::new(MotionObservation {
                motion_samples: Some(vec![MotionSample {
                    selector: Some(".promo-card".into()),
                    tag_name: Some("div".into()),
                    timing_functions: vec!["cubic-bezier(0.2, 0.0, 0.4, 1.0)".into()],
                    ..Default::default()
                }]),
                image_candidates: Some(vec![ImageSourceCandidate {
                    selector: Some("img.banner".into()),
                    file_extension: ".html".into(),
                    raw_tag: Some("<img src=\"/images/banner.webp\" alt=\"Banner\">".into()),
                    line: 18,
                    ..Default::default()
                }]),
                script_errors: Some(Vec::new()),
                ..Default::default()
            })),
            ..Snapshot::default()
        };
        assert_eq!(snapshot.surface, "browser");
        assert!(snapshot.motion.is_some());
        self.primary_snapshot = Some(snapshot);
    }

    /// Evaluate `bounce-easing`, `broken-image`, and `script-error` on the browser snapshot.
    pub(crate) fn when_i_evaluate_motion_and_runtime_rules(&mut self) {
        let primary = self
            .primary_snapshot
            .clone()
            .expect("configure browser motion snapshot");
        for rule in ["bounce-easing", "broken-image", "script-error"] {
            let res = self.driver.evaluate_rule(rule, &primary, &self.settings);
            self.results.insert(rule.into(), res);
        }
    }

    /// Verify that `bounce-easing` advises, `broken-image` fails on browser, and `script-error` fails.
    #[track_caller]
    pub(crate) fn then_motion_and_runtime_defects_are_flagged_on_browser(&self) {
        let bounce = self
            .results
            .get("bounce-easing")
            .expect("bounce-easing result");
        assert_eq!(bounce.status, Status::Advisory);
        assert_eq!(bounce.findings.len(), 1);

        let broken = self
            .results
            .get("broken-image")
            .expect("broken-image result");
        assert_eq!(
            broken.status,
            Status::Fail,
            "broken-image must evaluate on the browser surface instead of NotApplicable"
        );
        assert_eq!(broken.severity, Severity::Warning);
        assert_eq!(broken.findings.len(), 1);

        let script = self
            .results
            .get("script-error")
            .expect("script-error result");
        assert_eq!(script.status, Status::Fail);
        assert_eq!(script.severity, Severity::Error);
        assert_eq!(script.findings.len(), 1);
    }

    /// Verify that clean browser runtime state passes all three Story 08 checks.
    #[track_caller]
    pub(crate) fn then_clean_browser_runtime_passes_all_checks(&self) {
        for rule in ["bounce-easing", "broken-image", "script-error"] {
            let res = self.results.get(rule).expect("clean runtime result");
            assert_eq!(
                res.status,
                Status::Pass,
                "clean browser runtime must pass `{rule}`"
            );
            assert_eq!(
                res.findings.len(),
                0,
                "clean browser runtime must emit zero findings for `{rule}`"
            );
        }
    }

    // -------------------------------------------------------------------------
    // Story 09: Design system discovery and token drift rules
    // -------------------------------------------------------------------------

    /// Discover a workspace containing `docs/DESIGN.md` and a root `design.json` sidecar.
    #[track_caller]
    pub(crate) fn given_a_workspace_with_design_md_and_sidecar(&mut self) {
        let outcome = self
            .driver
            .discover_design_system(Some(SAMPLE_DESIGN_MD), Some(SAMPLE_SIDECAR_JSON));
        let record = outcome
            .record
            .as_ref()
            .expect("upward discovery must load DESIGN.md and sidecar");
        assert!(record.has_fonts, "record must declare fonts");
        assert!(record.has_colors, "record must declare colors");
        assert!(
            record
                .sidecar_path
                .as_deref()
                .is_some_and(|path| path.to_ascii_lowercase().ends_with("design.json")),
            "record must attach design.json sidecar"
        );
        self.discovery = Some(outcome);
    }

    /// Discover a workspace with no `DESIGN.md` file present.
    #[track_caller]
    pub(crate) fn given_a_workspace_without_design_md(&mut self) {
        let outcome = self.driver.discover_design_system(None, None);
        assert!(
            outcome.record.is_none(),
            "workspace without DESIGN.md must yield no record"
        );
        self.discovery = Some(outcome);
    }

    /// Evaluate off-system and within-tolerance font and color tokens against the discovered record.
    pub(crate) fn when_i_evaluate_drifted_and_compliant_design_tokens(&mut self) {
        let discovery = self
            .discovery
            .as_ref()
            .expect("discover design system first");
        let record: DesignSystemRecord = discovery
            .record
            .clone()
            .expect("design record must be loaded");

        let drifted = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "server".into(),
            target: discovery.target_path.clone(),
            design_system: Some(Box::new(DesignSystemObservation {
                record: Some(record.clone()),
                font_samples: Some(vec![FontTokenSample {
                    font_family: "\"Inter\", sans-serif".into(),
                    context: "font-family".into(),
                    line: 10,
                    ..Default::default()
                }]),
                color_samples: Some(vec![ColorTokenSample {
                    color: "#00ff88".into(),
                    context: "background-color".into(),
                    line: 11,
                    ..Default::default()
                }]),
                ..Default::default()
            })),
            ..Snapshot::default()
        };

        // Primary token is #b8422e (184, 66, 46); #bb4531 (187, 69, 49) stays within delta 6.
        let compliant = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "server".into(),
            target: discovery.target_path.clone(),
            design_system: Some(Box::new(DesignSystemObservation {
                record: Some(record),
                font_samples: Some(vec![FontTokenSample {
                    font_family: "\"Public Sans\", system-ui, sans-serif".into(),
                    context: "font-family".into(),
                    line: 20,
                    ..Default::default()
                }]),
                color_samples: Some(vec![ColorTokenSample {
                    color: "#bb4531".into(),
                    context: "background-color".into(),
                    line: 21,
                    ..Default::default()
                }]),
                ..Default::default()
            })),
            ..Snapshot::default()
        };

        for rule in ["design-system-font", "design-system-color"] {
            let drift_res = self.driver.evaluate_rule(rule, &drifted, &self.settings);
            let clean_res = self.driver.evaluate_rule(rule, &compliant, &self.settings);
            self.results.insert(rule.into(), drift_res);
            self.updated_results.insert(rule.into(), clean_res);
        }
    }

    /// Evaluate token rules when no `DESIGN.md` record exists.
    pub(crate) fn when_i_evaluate_token_rules_without_a_design_record(&mut self) {
        let discovery = self
            .discovery
            .as_ref()
            .expect("discover design system first");
        let absent = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "server".into(),
            target: discovery.target_path.clone(),
            design_system: Some(Box::new(DesignSystemObservation::default())),
            ..Snapshot::default()
        };
        for rule in [
            "design-system-font",
            "design-system-color",
            "design-system-font-size",
            "design-system-radius",
        ] {
            let res = self.driver.evaluate_rule(rule, &absent, &self.settings);
            self.results.insert(rule.into(), res);
        }
    }

    /// Verify that off-system tokens report drift and within-tolerance tokens pass.
    #[track_caller]
    pub(crate) fn then_drifted_tokens_are_flagged_and_in_tolerance_tokens_pass(&self) {
        for rule in ["design-system-font", "design-system-color"] {
            let drift = self.results.get(rule).expect("drift result");
            assert_ne!(
                drift.status,
                Status::Pass,
                "off-system token must not pass `{rule}`"
            );
            assert!(
                !drift.findings.is_empty(),
                "off-system token must emit finding for `{rule}`"
            );

            let clean = self.updated_results.get(rule).expect("in-tolerance result");
            assert_eq!(
                clean.status,
                Status::Pass,
                "within-tolerance token must pass `{rule}`"
            );
            assert_eq!(
                clean.findings.len(),
                0,
                "within-tolerance token must emit zero findings for `{rule}`"
            );
        }
    }

    /// Verify that all four token rules report `NotApplicable` when no `DESIGN.md` exists.
    #[track_caller]
    pub(crate) fn then_token_rules_report_not_applicable(&self) {
        for rule in [
            "design-system-font",
            "design-system-color",
            "design-system-font-size",
            "design-system-radius",
        ] {
            let res = self.results.get(rule).expect("absent token result");
            assert_eq!(
                res.status,
                Status::NotApplicable,
                "absent DESIGN.md must report NotApplicable for `{rule}`"
            );
        }
    }

    // -------------------------------------------------------------------------
    // Story 10: Raster comp-diff, reused comp crop detection, and font ranking
    // -------------------------------------------------------------------------

    /// Build a textured design composition and an altered build image.
    #[track_caller]
    pub(crate) fn given_a_design_composition_and_altered_build_image(&mut self) {
        let comp = build_textured_scene(160, 120);
        let mut altered = comp.clone();
        fill_rect(&mut altered, 0, 0, 160, 120, [20, 210, 120, 255]);
        assert_eq!(comp.dimensions(), altered.dimensions());
        self.comp_image = Some(comp);
        self.build_image = Some(altered);
    }

    /// Compare both the identical build and the altered build against the design composition.
    pub(crate) fn when_i_compare_identical_and_altered_builds(&mut self) {
        let comp = self.comp_image.clone().expect("build comp image first");
        let altered = self.build_image.clone().expect("build altered image first");
        let cfg = CompDiffConfig::for_phase(PhaseGate::Hero).with_align(AlignMode::Top);

        let identical_outcome =
            self.driver
                .compare_comp_and_build("build/identical.png", &comp, &comp, &cfg, false);
        let altered_outcome =
            self.driver
                .compare_comp_and_build("build/altered.png", &comp, &altered, &cfg, true);

        self.identical_comp_outcome = Some(identical_outcome);
        self.altered_comp_outcome = Some(altered_outcome);
    }

    /// Verify identical images score `1.0` and altered builds fail with heatmap and side-by-side images.
    #[track_caller]
    pub(crate) fn then_identical_scores_one_and_altered_fails_with_visual_evidence(&self) {
        let same = self
            .identical_comp_outcome
            .as_ref()
            .expect("identical comparison outcome");
        assert_eq!(same.diff.status, Status::Pass);
        assert_eq!(same.diff.verdict, Some(CompVerdict::Match));
        let metrics = same
            .diff
            .images
            .as_ref()
            .expect("identical metrics present");
        assert!(
            (metrics.overall - 1.0).abs() < 1e-4,
            "identical images must score 1.0, got {}",
            metrics.overall
        );

        let altered = self
            .altered_comp_outcome
            .as_ref()
            .expect("altered comparison outcome");
        assert_eq!(altered.diff.status, Status::Fail);
        assert_eq!(altered.diff.severity, Severity::Error);
        assert!(
            !altered.diff.findings.is_empty(),
            "altered build must emit comp-diff findings"
        );
        let heatmap = altered
            .heatmap
            .as_ref()
            .expect("heatmap evidence must be rendered");
        assert_eq!(
            heatmap.dimensions(),
            Dimensions {
                width: 160,
                height: 120
            }
        );
        let sbs = altered
            .side_by_side
            .as_ref()
            .expect("side-by-side evidence must be rendered");
        assert!(sbs.width > 320 && sbs.height > 120);
    }

    /// Build a reused sub-crop from the composition and an independently drawn plate.
    #[track_caller]
    pub(crate) fn given_a_reused_comp_crop_and_a_distinct_plate(&mut self) {
        let lim = ImageLimits::default();
        let comp = build_textured_scene(160, 120);
        let reused = crop(&comp, 20, 36, 80, 48, &lim).expect("crop sub-region from comp");
        let mut distinct =
            RgbaImage::solid(80, 48, [30, 60, 120, 255], &lim).expect("create distinct plate");
        for y in (4..44).step_by(6) {
            fill_rect(&mut distinct, 6, y, 68, 3, [230, 190, 40, 255]);
        }
        assert_eq!(reused.dimensions(), distinct.dimensions());
        self.comp_image = Some(comp);
        self.reused_crop_image = Some(reused);
        self.distinct_plate_image = Some(distinct);
    }

    /// Check both candidate plates against the composition with `source-pixels`.
    pub(crate) fn when_i_check_plates_for_reused_source_pixels(&mut self) {
        let comp = self.comp_image.clone().expect("comp image");
        let reused = self.reused_crop_image.clone().expect("reused crop");
        let distinct = self.distinct_plate_image.clone().expect("distinct plate");

        let reused_report = self
            .driver
            .check_reused_comp_crop(&comp, &reused)
            .expect("check reused crop");
        let distinct_report = self
            .driver
            .check_reused_comp_crop(&comp, &distinct)
            .expect("check distinct plate");
        self.reused_crop_report = Some(reused_report);
        self.distinct_plate_report = Some(distinct_report);
    }

    /// Verify that the reused crop triggers detection while the distinct plate stays clear.
    #[track_caller]
    pub(crate) fn then_reused_crop_is_detected_and_distinct_plate_stays_clear(&self) {
        let reused = self
            .reused_crop_report
            .as_ref()
            .expect("reused crop report");
        assert!(
            reused.is_reused_crop,
            "cropped pixels from comp must trigger source-pixels detection"
        );
        assert!(reused.matched_region.is_some());

        let distinct = self
            .distinct_plate_report
            .as_ref()
            .expect("distinct plate report");
        assert!(
            !distinct.is_reused_crop,
            "distinct plate must not trigger source-pixels detection"
        );
    }

    /// Render a lettering specimen and construct an index with matching and perturbed families.
    #[track_caller]
    pub(crate) fn given_a_lettering_specimen_and_candidate_font_index(&mut self) {
        let lim = ImageLimits::default();
        let mut specimen =
            RgbaImage::solid(420, 80, [250, 250, 250, 255], &lim).expect("create specimen");
        draw_bitmap_text(&mut specimen, "EFILTZEFILTZ", 20, 24, [18, 22, 28, 255], 4);

        let reference = fingerprint_glyph_image(&specimen, &FontFingerprintConfig::default())
            .expect("fingerprint specimen")
            .expect("specimen must produce a fingerprint");

        let mut perturbed = reference.features.clone();
        for slot in perturbed.iter_mut().flatten() {
            *slot *= 1.35;
        }

        let mut exact_buckets = BTreeMap::new();
        exact_buckets.insert("48c".to_string(), reference.features.clone());

        let mut far_buckets = BTreeMap::new();
        far_buckets.insert("48c".to_string(), perturbed);

        let index = FontIndex {
            schema: 2,
            sizes: vec!["48".into(), "14".into(), "48c".into()],
            entries: vec![
                FontIndexEntry {
                    family: "Wide Display".into(),
                    weight: 700,
                    category: "sans".into(),
                    variable: false,
                    buckets: far_buckets,
                },
                FontIndexEntry {
                    family: "Specimen Sans".into(),
                    weight: 500,
                    category: "sans".into(),
                    variable: true,
                    buckets: exact_buckets,
                },
            ],
        };
        assert_eq!(index.entries.len(), 2);
        self.font_specimen = Some(specimen);
        self.font_index = Some(index);
    }

    /// Fingerprint the lettering specimen and rank candidate font families.
    pub(crate) fn when_i_rank_font_fingerprints(&mut self) {
        let specimen = self.font_specimen.clone().expect("font specimen");
        let index = self.font_index.clone().expect("font index");
        let outcome = self
            .driver
            .fingerprint_and_rank_fonts(&specimen, &index)
            .expect("rank font fingerprints");
        self.font_ranking = Some(outcome);
    }

    /// Verify that the matching font family ranks first with near-zero distance.
    #[track_caller]
    pub(crate) fn then_the_matching_font_family_ranks_first(&self) {
        let outcome = self.font_ranking.as_ref().expect("font ranking outcome");
        assert!(outcome.fingerprint.is_some());
        assert_eq!(outcome.ranked.len(), 2);
        assert_eq!(outcome.ranked[0].family, "Specimen Sans");
        assert!(
            outcome.ranked[0].distance < 0.001,
            "exact match distance must stay below 0.001, got {}",
            outcome.ranked[0].distance
        );
        assert_eq!(outcome.ranked[1].family, "Wide Display");
        assert!(outcome.ranked[1].distance > outcome.ranked[0].distance);
    }

    // -------------------------------------------------------------------------
    // Catalog law: All 62 catalog rules are recognized
    // -------------------------------------------------------------------------

    /// Prepare a browser snapshot for verifying all 62 catalog rule identifiers.
    #[track_caller]
    pub(crate) fn given_a_versioned_browser_snapshot_for_catalog_verification(&mut self) {
        let snapshot = Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".into(),
            target: "https://example.com/catalog".into(),
            ..Snapshot::default()
        };
        assert_eq!(snapshot.version, SNAPSHOT_VERSION);
        self.primary_snapshot = Some(snapshot);
    }

    /// Evaluate every rule identifier in the 62-rule catalog.
    pub(crate) fn when_i_evaluate_all_62_catalog_rule_identifiers(&mut self) {
        let snapshot = self
            .primary_snapshot
            .clone()
            .expect("catalog verification snapshot");
        self.catalog_results.clear();
        for rule in ALL_62_CATALOG_RULES {
            let res = self.driver.evaluate_rule(rule, &snapshot, &self.settings);
            self.catalog_results.push((rule.into(), res));
        }
    }

    /// Verify that all 62 catalog rules are wired with zero unsupported-rule errors.
    #[track_caller]
    pub(crate) fn then_every_catalog_rule_is_recognized_without_unsupported_errors(&self) {
        assert_eq!(
            self.catalog_results.len(),
            62,
            "catalog must contain exactly 62 rule identifiers"
        );
        for (rule, result) in &self.catalog_results {
            assert!(
                !result
                    .notes
                    .iter()
                    .any(|note| note == UNSUPPORTED_RULE_NOTE),
                "catalog rule `{rule}` returned unsupported-rule note"
            );
        }
    }
}

fn build_textured_scene(width: u32, height: u32) -> RgbaImage {
    let lim = ImageLimits::default();
    let mut img =
        RgbaImage::solid(width, height, [242, 238, 230, 255], &lim).expect("create textured scene");
    fill_rect(&mut img, 0, 0, width, height / 5, [15, 34, 66, 255]);
    let card_x = i32::try_from(width / 8).expect("card_x fits i32");
    let card_y = i32::try_from(height / 3).expect("card_y fits i32");
    let card_w = width / 2;
    let card_h = height / 3;
    fill_rect(&mut img, card_x, card_y, card_w, card_h, [184, 66, 46, 255]);
    for step in (0..card_w).step_by(8) {
        let step_i32 = i32::try_from(step).expect("step fits i32");
        fill_rect(
            &mut img,
            card_x + step_i32,
            card_y + 4,
            3,
            card_h.saturating_sub(8),
            [248, 240, 224, 255],
        );
    }
    let footer_y = i32::try_from(height * 4 / 5).expect("footer_y fits i32");
    fill_rect(
        &mut img,
        0,
        footer_y,
        width,
        height - (height * 4 / 5),
        [28, 32, 38, 255],
    );
    img
}
