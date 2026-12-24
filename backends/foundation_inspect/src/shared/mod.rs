//! Facts, rule settings, and findings shared by native and WebAssembly callers.

mod aphoristic_cadence;
mod em_dash_overuse;
mod geometry;
mod marketing_buzzword;
mod motion;
mod paint;
mod repeated_container_text;
mod skipped_heading;
mod theater_slop_phrase;
mod tokens;
mod typography;

pub use geometry::{
    ident_words, is_accent_color, BoxRect, ClippedAxes, GeometryObservation, HeroEyebrowCandidate,
    HitOcclusionProbe, IconTileCandidate, KickerCandidate, NestedCardCandidate,
    NumberedLabelCandidate, OccluderKind, OcclusionShape, OpeningColumn, OpeningSection,
    PaddingProbe, PaddingProbeKind, PageViewportOverflow, PopoverClipTrap, PopoverPosition,
    ProseEdgeSpan, ScrollerCard, ScrollerTrack, SideFlags, SideValues, SpacingSampleSet,
    TextSpillPath, TextSpillSample,
};
pub use motion::{
    ad_tech_vendor, bounce_names_only_pulse, decode_react_invariant, image_source_is_missing,
    is_cursor_glyph, is_round_dot_radius, media_play_interrupted, names_image_source,
    parse_cubic_beziers, react_recoverable_hydration_error, CaretCandidate, HiddenRootScrollProbe,
    ImageSourceCandidate, KeyframeBehaviorSummary, MarqueeLoopCandidate, MotionObservation,
    MotionSample, PageScriptErrorEvent, RevealVisibilityTally, SAFE_TAGS,
};
pub use paint::{
    channel_spread, color_to_hex, composite_color_over, contrast_ratio, family_names_heavy_face,
    hue_degrees, lightness_saturation, parse_css_color, ratio_label, relative_luminance,
    rgb_to_oklch_lc, AiPaletteElement, AiPaletteObservation, BorderAccentBox, ClipContourSample,
    GradientTextDecl, GridBackgroundBlock, HairlineHaloCard, HairlineHaloRow,
    HardOffsetShadowSample, InlineSvgScene, PaintObservation, RadialHaloSample,
    RadialSpotlightSample, RadialStopSample, RasterBuriedForm, RasterLayerSample,
    RepeatingGradientSample, RgbaColor, RootCreamSample, ShadowElementSample, ShadowLayerSample,
    ShadowProperty, StripeDeclaration, StripeForm, TextContrastSample,
};
pub use tokens::{
    build_design_system_record, design_system_start_dir, extract_radius_tokens, find_design_root,
    is_monorepo_root, load_design_system, monorepo_owns_path, normalize_font_name,
    parse_design_color, parse_frontmatter, parse_yaml_subset, primary_font, resolve_design_md_path,
    resolve_design_sidecar_path, resolve_length_px, split_font_stack, AllowedColor,
    AllowedFontSize, AllowedRadius, ColorTokenSample, DesignMdLocation, DesignRootLocation,
    DesignSystemObservation, DesignSystemRecord, FontSizeTokenSample, FontTokenSample,
    RadiusTokenSample, GENERIC_FONTS,
};
pub use typography::{
    is_brand_font_on_own_domain, is_cjk_char, is_cjk_text, is_word_space_free_script,
    overused_font_name, primary_font_from_stack, resolve_serif, CasingSample,
    DisplayHeadlineRecord, FinePrintTier, FontFaceStatus, FontStackObservation, FontStackSummary,
    HeadingGapSample, JustificationSample, LeadingExemption, LeadingSample, MicroTextSample,
    ProseLineBoxSample, RenderedFontFace, RoleSizeSample, TrackingSample, TypographyObservation,
    UiTextRole, WrappingBalanceSample, WrappingTargetKind, CSS_GENERIC_FONTS,
    GENERIC_SERIF_SKIP_FONTS, KNOWN_SERIF_FONTS, OVERUSED_FONTS, OVERUSED_SYSTEM_FACES,
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The snapshot version understood by the current rule core.
pub const SNAPSHOT_VERSION: u32 = 1;

/// One heading in the order supplied by an observation adapter.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Heading {
    /// The element identity in the capture.
    pub identity: String,
    /// The document outline level.
    pub level: u8,
    /// The raw heading text.
    pub text: String,
    /// The nearest footer identity when the heading is in a footer.
    pub footer: Option<String>,
    /// The zero-based byte offset in the source document, when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_offset: Option<usize>,
    /// The one-based line number in the source document, when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

/// A collection limit that leaves the list separator count incomplete.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SeparatorLimit {
    /// The collector stops before it scans every list item.
    ListItems,
    /// The collector stops before it reads every element in a list term search.
    TermElements,
    /// The collector skips deeper elements in a list term search.
    TermDepth,
}

/// Measured body copy for prose and punctuation checks.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct BodyCopy {
    /// Raw body text after surface-specific non-prose exclusions.
    pub text: String,
    /// The number of observed list separators. The count can be partial.
    pub separator_count: u32,
    /// Limits that prevented a complete count. An empty list means the count is complete.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub separator_limits: Vec<SeparatorLimit>,
    /// Reason why body text capture stopped early, when truncated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated_reason: Option<String>,
}

/// One descendant text spot observed inside a card-like container.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DescendantTextSpot {
    /// Cleaned direct inline text of the descendant element.
    pub text: String,
    /// Normalized structural path from the container down to this descendant.
    pub signature: String,
    /// Whether the descendant is visible at capture time.
    #[serde(default = "default_true")]
    pub visible: bool,
    /// Whether the descendant sits inside a skipped landmark or control region.
    #[serde(default)]
    pub under_skip_region: bool,
    /// Whether the descendant class list matches an icon class pattern.
    #[serde(default)]
    pub is_icon: bool,
}

/// One candidate card-like container and its owned descendant text spots.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct TextContainer {
    /// Lowercase element tag name.
    pub tag: String,
    /// Short selector label reported in findings.
    pub selector: String,
    /// Whether the container satisfies card-like style criteria.
    pub is_card_like: bool,
    /// Whether the container is visible at capture time.
    #[serde(default = "default_true")]
    pub visible: bool,
    /// Whether the container sits inside a skipped landmark or control region.
    #[serde(default)]
    pub under_skip_region: bool,
    /// Total element descendants inside this container.
    pub descendant_count: u32,
    /// One-based source line number, when static source capture supplies it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Owned descendant text spots inside this container in document order.
    #[serde(default)]
    pub spots: Vec<DescendantTextSpot>,
}

/// Container tree observations for repeated-container-text evaluation.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct ContainerObservation {
    /// Candidate containers in document order.
    #[serde(default)]
    pub containers: Vec<TextContainer>,
    /// Reason why container tree capture stopped early, when truncated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated_reason: Option<String>,
}

/// The observations collected for one application state.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Snapshot {
    /// The data contract version.
    pub version: u32,
    /// The source that supplies the evidence.
    pub surface: String,
    /// The application state or file that the caller checks.
    pub target: String,
    /// The live document or window identity, when the source supplies it.
    pub document: Option<String>,
    /// The complete heading sequence, when the adapter supplies it.
    pub headings: Option<Vec<Heading>>,
    /// The body copy, when the adapter supplies it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_copy: Option<BodyCopy>,
    /// The container tree, when the adapter supplies it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub containers: Option<ContainerObservation>,
    /// Typography and rendered line-box observations, when the adapter supplies them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typography: Option<Box<TypographyObservation>>,
    /// Geometry, spacing, overflow, and hit-occlusion observations, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geometry: Option<Box<GeometryObservation>>,
    /// Paint, border, shadow, background, and visible contrast observations, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paint: Option<Box<PaintObservation>>,
    /// Motion, asset loading, runtime error, and rest visibility observations, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<Box<MotionObservation>>,
    /// Design system record and sampled token declarations, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design_system: Option<Box<DesignSystemObservation>>,
    /// Limits or evidence gaps reported by the adapter.
    #[serde(default)]
    pub notes: Vec<String>,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            version: SNAPSHOT_VERSION,
            surface: String::new(),
            target: String::new(),
            document: None,
            headings: None,
            body_copy: None,
            containers: None,
            typography: None,
            geometry: None,
            paint: None,
            motion: None,
            design_system: None,
            notes: Vec::new(),
        }
    }
}

/// Caller settings for rule evaluation.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct RuleSettings {
    /// Maximum heading excerpt length in Unicode Transformation Format (UTF) 16 code units.
    pub heading_text_limit_utf16: u32,
    /// The minimum adjusted em-dash count.
    pub em_dash_floor: u32,
    /// The maximum number of text code units per counted em dash.
    pub em_dash_chars_per_dash: u32,
    /// The minimum matched buzzword phrase count to report a finding.
    pub buzzword_min_count: u32,
    /// Context window before and after a buzzword match in UTF-16 code units.
    pub buzzword_sample_context_utf16: u32,
    /// The minimum aphoristic construction count to report a finding.
    pub aphoristic_min_count: u32,
    /// Maximum aphoristic sample length in UTF-16 code units.
    pub aphoristic_sample_limit_utf16: u32,
    /// The minimum identical text occurrences inside one container to report a finding.
    pub repeated_text_min_occurrences: u32,
    /// The minimum distinct structural signatures inside one container to report a finding.
    pub repeated_text_min_signatures: u32,
    /// Minimum descendant text length in UTF-16 code units for repeated-container-text.
    pub repeated_text_min_len_utf16: u32,
    /// Maximum descendant text length in UTF-16 code units for repeated-container-text.
    pub repeated_text_max_len_utf16: u32,
    /// Maximum descendants allowed inside a candidate card container.
    pub repeated_text_max_descendants: u32,
    /// Maximum text prefix length in UTF-16 code units for repeated-container-text messages.
    pub repeated_text_snippet_limit_utf16: u32,
    /// Minimum qualifying text elements required before browser `overused-font` triggers.
    pub overused_font_min_elements: u32,
    /// Minimum character or letter share required before browser `overused-font` triggers.
    pub overused_font_min_char_share: f64,
    /// Minimum settled roles required to evaluate `flat-type-hierarchy`.
    pub type_hierarchy_min_roles: u32,
    /// Smallest allowed largest adjacent size ratio for `flat-type-hierarchy`.
    pub type_hierarchy_min_step_ratio: f64,
    /// Share below the top count that causes a non-`h1` heading role to drop on near-tie.
    pub type_role_near_tie: f64,
    /// Font weight gap above body weight that separates headings by weight.
    pub type_hierarchy_weight_step: f64,
    /// Share of headings that must satisfy `type_hierarchy_weight_step` for advisory demotion.
    pub type_hierarchy_weight_share: f64,
    /// Minimum font size in pixels included in the `flat-type-hierarchy` ladder.
    pub type_hierarchy_min_font_px: f64,
    /// Exclusive upper font size bound in pixels for the `flat-type-hierarchy` ladder.
    pub type_hierarchy_max_font_px: f64,
    /// Minimum font size in pixels for `italic-serif-display`.
    pub italic_serif_min_font_px: f64,
    /// Minimum font size in pixels for `oversized-h1`.
    pub oversized_h1_min_font_px: f64,
    /// Minimum UTF-16 character count for `oversized-h1`.
    pub oversized_h1_min_chars: u32,
    /// Minimum viewport height ratio for browser `oversized-h1` dominance.
    pub oversized_h1_min_viewport_height_ratio: f64,
    /// Minimum viewport area ratio for browser `oversized-h1` dominance.
    pub oversized_h1_min_viewport_area_ratio: f64,
    /// Minimum body text size floor in pixels for `tiny-text`.
    pub tiny_text_floor_px: f64,
    /// Exclusive minimum direct text length in UTF-16 units for `tiny-text`.
    pub tiny_text_min_own_chars: u32,
    /// Exclusive minimum total text length in UTF-16 units for `tiny-text`.
    pub tiny_text_min_total_chars: u32,
    /// Functional interface text floor in pixels for `undersized-ui-text`.
    pub ui_text_floor_px: f64,
    /// Non-interactive smallprint floor in pixels for `undersized-ui-text`.
    pub smallprint_text_floor_px: f64,
    /// Floor tolerance in pixels for `undersized-ui-text` thousandth-pixel comparison.
    pub ui_text_floor_tolerance_px: f64,
    /// Minimum direct text length in UTF-16 units for `undersized-ui-text`.
    pub ui_text_min_own_chars: u32,
    /// Maximum direct text length in UTF-16 units qualifying as short-own UI text.
    pub ui_text_short_own_max_chars: u32,
    /// Font size in pixels where display tracking threshold starts.
    pub tracking_display_font_px: f64,
    /// Strict lower bound in `em` for body-scale `extreme-negative-tracking`.
    pub crushed_tracking_em: f64,
    /// Strict lower bound in `em` for display-scale `extreme-negative-tracking`.
    pub crushed_tracking_em_display: f64,
    /// Exclusive minimum total text length in UTF-16 units for tracking rules.
    pub tracking_min_total_chars: u32,
    /// Strict upper bound in `em` for `wide-tracking`.
    pub wide_tracking_em: f64,
    /// Minimum rounded line-height ratio for `tight-leading`.
    pub tight_leading_min_ratio: f64,
    /// Exclusive upper font size bound in pixels for `tight-leading`.
    pub leading_display_type_px: f64,
    /// Exclusive minimum text length in UTF-16 units for `tight-leading`.
    pub leading_min_text_chars: u32,
    /// Minimum direct UTF-16 character count for `all-caps-body`.
    pub all_caps_min_chars: u32,
    /// Exclusive minimum direct text length in UTF-16 units for `all-caps-body`.
    pub all_caps_min_direct_chars: u32,
    /// Maximum estimated characters per line considered narrow for `justified-text`.
    pub justify_narrow_chars_per_line: f64,
    /// Estimated average character width in `em` for `justified-text`.
    pub justify_avg_char_width_em: f64,
    /// Default maximum target characters per line for `line-length`.
    pub line_length_max: f64,
    /// Overage in characters added to `line_length_max` before a line counts as long.
    pub line_length_overage: f64,
    /// Minimum long rendered lines required to flag `line-length`.
    pub line_length_min_long_lines: u32,
    /// Minimum qualifying headings on a page before `heading-rhythm` reports.
    pub heading_rhythm_min_violations: u32,
    /// Minimum below gap in pixels for `heading-rhythm` candidates.
    pub heading_rhythm_min_below_px: f64,
    /// Maximum below gap in pixels for `heading-rhythm` candidates.
    pub heading_rhythm_max_below_px: f64,
    /// Minimum pixel deficit between below and above gaps for crowded `heading-rhythm`.
    pub heading_rhythm_min_deficit_px: f64,
    /// Ratio threshold for crowded `heading-rhythm` (`above < below * ratio`).
    pub heading_rhythm_crowded_ratio: f64,
    /// Pixel slack for even-gap `heading-rhythm` under running prose.
    pub heading_rhythm_even_slack_px: f64,
    /// Minimum heading text length in UTF-16 units for `heading-rhythm`.
    pub heading_rhythm_min_text_chars: u32,
    /// Maximum last-line fill ratio of widest line for `straggler`.
    pub straggler_max_fill: f64,
    /// Minimum widest-line character count for `straggler`.
    pub straggler_min_column_chars: f64,
    /// Maximum lines balanced by `text-wrap: balance` before `straggler` still evaluates.
    pub straggler_balance_max_lines: u32,
    /// Minimum word count for `straggler` and `unbalanced-heading`.
    pub wrapping_min_words: u32,
    /// Maximum line count evaluated by `unbalanced-heading`.
    pub unbalanced_heading_max_lines: u32,
    /// Minimum tail-to-previous-line ratio for `unbalanced-heading`.
    pub unbalanced_heading_min_tail_ratio: f64,
    /// Minimum widest-line character count for single-face `unbalanced-heading`.
    pub unbalanced_heading_min_column_chars: f64,
    /// Minimum inner card width in pixels (px) for browser `nested-cards`.
    pub nested_cards_min_width_px: f64,
    /// Minimum inner card height in px for browser `nested-cards`.
    pub nested_cards_min_height_px: f64,
    /// Minimum text length in UTF-16 code units for `nested-cards`.
    pub nested_cards_min_text_chars: u32,
    /// Minimum painted edge count for a bordered card in `nested-cards`.
    pub nested_cards_min_edge_sides: u8,
    /// Minimum RGB channel delta from surface for `nested-cards` fill difference.
    pub nested_cards_min_fill_channel_delta: f64,
    /// Minimum RGB channel delta from surface for `nested-cards` border edge visibility.
    pub nested_cards_min_edge_channel_delta: f64,
    /// Minimum paint alpha floor used by `icon-tile-stack` and card shadow checks.
    pub faint_paint_alpha: f64,
    /// Minimum width and height in px for `icon-tile-stack`.
    pub icon_tile_min_px: f64,
    /// Maximum width and height in px for `icon-tile-stack`.
    pub icon_tile_max_px: f64,
    /// Minimum width-to-height ratio for `icon-tile-stack`.
    pub icon_tile_min_ratio: f64,
    /// Maximum width-to-height ratio for `icon-tile-stack`.
    pub icon_tile_max_ratio: f64,
    /// Maximum bottom overlap in px below heading top for browser `icon-tile-stack`.
    pub icon_tile_max_bottom_overlap_px: f64,
    /// Maximum wrapper climb levels for `icon-tile-stack`.
    pub icon_tile_max_climb_levels: u32,
    /// Maximum pixel gap between climbed tile and heading for `icon-tile-stack`.
    pub icon_tile_climbed_max_gap_px: f64,
    /// Maximum icon-to-tile width ratio before treating the icon as a full picture.
    pub icon_tile_max_icon_width_ratio: f64,
    /// Minimum `h1` font size in px for `hero-eyebrow-chip`.
    pub hero_eyebrow_min_heading_px: f64,
    /// Maximum label font size in px for `hero-eyebrow-chip`.
    pub hero_eyebrow_max_label_px: f64,
    /// Minimum label length in UTF-16 code units for `hero-eyebrow-chip`.
    pub hero_eyebrow_min_label_chars: u32,
    /// Maximum label length in UTF-16 code units for `hero-eyebrow-chip`.
    pub hero_eyebrow_max_label_chars: u32,
    /// Fixed tracking floor in px for `hero-eyebrow-chip`.
    pub hero_eyebrow_tracking_px: f64,
    /// Em tracking floor for `hero-eyebrow-chip`.
    pub hero_eyebrow_tracking_em: f64,
    /// Minimum numeric weight for `accent-bold` in `hero-eyebrow-chip`.
    pub hero_eyebrow_bold_weight: f64,
    /// Shared heading-ratio multiplier for label size ceilings.
    pub label_heading_size_ratio: f64,
    /// Shared absolute label size ceiling in px.
    pub label_max_px: f64,
    /// Minimum heading font size in px for `kicker-above-heading`.
    pub kicker_min_heading_px: f64,
    /// Base label size ceiling in px for `kicker-above-heading`.
    pub kicker_base_max_px: f64,
    /// Minimum label length in UTF-16 code units for `kicker-above-heading`.
    pub kicker_min_label_chars: u32,
    /// Maximum label length in UTF-16 code units for `kicker-above-heading`.
    pub kicker_max_label_chars: u32,
    /// Minimum letter spacing in em for `kicker-above-heading`.
    pub kicker_tracking_em: f64,
    /// Base label size ceiling in px for `numbered-section-labels`.
    pub numbered_label_base_max_px: f64,
    /// Minimum heading-to-label font size ratio for `numbered-section-labels`.
    pub numbered_label_min_heading_ratio: f64,
    /// Maximum parsed numeric index for `numbered-section-labels`.
    pub numbered_label_max_index: u32,
    /// Maximum label length in UTF-16 code units for `numbered-section-labels`.
    pub numbered_label_max_chars: u32,
    /// Minimum numeric font weight for `numbered-section-labels` bold styling.
    pub numbered_label_min_weight: f64,
    /// Minimum letter spacing in px for `numbered-section-labels` tracking styling.
    pub numbered_label_min_tracking_px: f64,
    /// Minimum qualifying candidates on a page before `numbered-section-labels` advises.
    pub numbered_label_min_candidates: u32,
    /// Minimum distinct numeric indexes on a page before `numbered-section-labels` advises.
    pub numbered_label_min_distinct_indexes: u32,
    /// Minimum spacing sample count for `monotonous-spacing`.
    pub monotonous_spacing_min_samples: u32,
    /// Rounding grid step in px for `monotonous-spacing`.
    pub monotonous_spacing_round_grid_px: f64,
    /// Exclusive maximum dominant share before `monotonous-spacing` fails.
    pub monotonous_spacing_max_dominant_share: f64,
    /// Maximum distinct positive rounded values allowed when dominant share exceeds threshold.
    pub monotonous_spacing_max_distinct_positive: u32,
    /// Exclusive minimum own text length in UTF-16 units for measured `cramped-padding`.
    pub cramped_padding_measured_min_text_chars: u32,
    /// Minimum vertical inset floor in px for measured `cramped-padding`.
    pub cramped_padding_v_min_px: f64,
    /// Font-size ratio for vertical inset floor in measured `cramped-padding`.
    pub cramped_padding_v_font_ratio: f64,
    /// Minimum horizontal inset floor in px for measured `cramped-padding`.
    pub cramped_padding_h_min_px: f64,
    /// Font-size ratio for horizontal inset floor in measured `cramped-padding`.
    pub cramped_padding_h_font_ratio: f64,
    /// Maximum declared padding in px treated as unpadded in flush `cramped-padding`.
    pub cramped_padding_flush_pad_threshold_px: f64,
    /// Exclusive minimum child text length in UTF-16 units for flush `cramped-padding`.
    pub cramped_padding_flush_min_child_text_chars: u32,
    /// Maximum viewport width in px using the phone gutter floor in `body-text-viewport-edge`.
    pub body_text_phone_viewport_max_px: f64,
    /// Minimum edge gutter in px on phone viewports up to `body_text_phone_viewport_max_px`.
    pub body_text_gutter_phone_px: f64,
    /// Minimum edge gutter in px on viewports wider than `body_text_phone_viewport_max_px`.
    pub body_text_gutter_px: f64,
    /// Exclusive minimum text length in UTF-16 units for `body-text-viewport-edge`.
    pub body_text_min_chars: u32,
    /// Default viewport width in px when unmeasured in column checks.
    pub opening_column_default_viewport_width_px: f64,
    /// Default viewport height in px when unmeasured in column checks.
    pub opening_column_default_viewport_height_px: f64,
    /// Minimum opening section width ratio relative to viewport width.
    pub opening_column_min_section_width_ratio: f64,
    /// Exclusive maximum section top offset in viewport heights.
    pub opening_column_max_section_top_vh: f64,
    /// Minimum column width share of section width.
    pub opening_column_min_width_share: f64,
    /// Maximum column width share of section width.
    pub opening_column_max_width_share: f64,
    /// Minimum column bounding rect height in px.
    pub opening_column_min_rect_height_px: f64,
    /// Maximum top difference in viewport heights between paired opening columns.
    pub opening_column_max_top_delta_vh: f64,
    /// Exclusive tall column threshold in viewport heights for `first-viewport-column-overflow`.
    pub opening_column_tall_vh_ratio: f64,
    /// Inclusive short sibling threshold in viewport heights.
    pub opening_column_short_vh_ratio: f64,
    /// Minimum horizontal scroll overflow in px for `edge-flush-cards`.
    pub edge_flush_min_scroll_overflow_px: f64,
    /// Maximum rest `scrollLeft` in px for `edge-flush-cards`.
    pub edge_flush_max_rest_scroll_left_px: f64,
    /// Minimum opposite gutter in px required by `edge-flush-cards`.
    pub edge_flush_min_opposite_gutter_px: f64,
    /// Exclusive maximum flush gap in px for `edge-flush-cards`.
    pub edge_flush_max_gap_px: f64,
    /// Exclusive negative clip bound in px for `edge-flush-cards`.
    pub edge_flush_min_gap_px: f64,
    /// Minimum page gutter inset in px exempted by `edge-flush-cards`.
    pub edge_flush_page_gutter_min_px: f64,
    /// Maximum page gutter inset in px exempted by `edge-flush-cards`.
    pub edge_flush_page_gutter_max_px: f64,
    /// Minimum box or border occlusion probe ratio for `text-occlusion`.
    pub text_occlusion_min_box_share: f64,
    /// Minimum layered text or graphic occlusion probe ratio for `text-occlusion`.
    pub text_occlusion_min_text_share: f64,
    /// Exclusive minimum effective opacity for `text-occlusion` victims.
    pub text_occlusion_min_opacity: f64,
    /// Minimum blur radius in px treated as illegible in `text-occlusion`.
    pub text_occlusion_illegible_blur_px: f64,
    /// Minimum headline font size in px for headline overhang `text-occlusion`.
    pub text_occlusion_headline_min_font_px: f64,
    /// Minimum horizontal overlap width in px for headline overhang `text-occlusion`.
    pub text_occlusion_headline_min_overlap_px: f64,
    /// Minimum top plus bottom padding in px for inline leak `text-occlusion`.
    pub text_occlusion_leak_min_padding_px: f64,
    /// Minimum box height in line heights for inline leak `text-occlusion`.
    pub text_occlusion_leak_min_line_heights: f64,
    /// Minimum horizontal text spill in px for `text-overflow`.
    pub text_overflow_min_px: f64,
    /// Minimum spill in px past a painted box edge for `text-overflow`.
    pub text_overflow_painted_spill_min_px: f64,
    /// Font-size em multiplier for `text-overflow` border and harm distance.
    pub text_overflow_spill_meets_em: f64,
    /// Exclusive minimum escape distance in px for browser `clipped-overflow-container`.
    pub clipped_overflow_min_escape_px: f64,
    /// Maximum HSL saturation for gray ink in `gray-on-color`.
    pub gray_ink_max_saturation: f64,
    /// Exclusive minimum HSL lightness for gray ink in `gray-on-color`.
    pub gray_ink_min_lightness: f64,
    /// Exclusive maximum HSL lightness for gray ink in `gray-on-color`.
    pub gray_ink_max_lightness: f64,
    /// Base RGB channel spread floor for colored backgrounds in `gray-on-color`.
    pub gray_bg_min_spread: f64,
    /// Relative luminance below which the `gray-on-color` spread floor scales up.
    pub gray_bg_dark_luminance: f64,
    /// Pale-tint OKLCH lightness ceiling for `gray-on-color`.
    pub gray_bg_pale_lightness: f64,
    /// Pale-tint OKLCH chroma floor for `gray-on-color`.
    pub gray_bg_pale_chroma: f64,
    /// Minimum Tailwind gray shade treated as near-black neutral in `gray-on-color`.
    pub gray_class_near_black_shade: u32,
    /// WCAG AA contrast ratio bar for normal body text in `low-contrast`.
    pub wcag_normal_contrast: f64,
    /// WCAG AA contrast ratio bar for large text in `low-contrast`.
    pub wcag_large_contrast: f64,
    /// Minimum font size in px qualifying as WCAG large text (`18pt = 24px`).
    pub wcag_large_text_px: f64,
    /// Minimum font size in px qualifying as WCAG large bold text (`14pt = 18.67px`).
    pub wcag_large_bold_text_px: f64,
    /// Lower bound of the near-bar advisory band for 4.5:1 `low-contrast`.
    pub low_contrast_near_bar_normal: f64,
    /// Lower bound of the near-bar advisory band for 3.0:1 `low-contrast`.
    pub low_contrast_near_bar_large: f64,
    /// Minimum hue angle in degrees for purple tells in `ai-color-palette`.
    pub ai_palette_purple_hue_min: f64,
    /// Maximum hue angle in degrees for purple tells in `ai-color-palette`.
    pub ai_palette_purple_hue_max: f64,
    /// Minimum hue angle in degrees for cyan tells in `ai-color-palette`.
    pub ai_palette_cyan_hue_min: f64,
    /// Maximum hue angle in degrees for cyan tells in `ai-color-palette`.
    pub ai_palette_cyan_hue_max: f64,
    /// Minimum HSL saturation for cyan tells in `ai-color-palette`.
    pub ai_palette_cyan_min_saturation: f64,
    /// Minimum hue angle in degrees for declared design-system purple waivers.
    pub ai_palette_declared_purple_hue_min: f64,
    /// Maximum hue angle in degrees for declared design-system purple waivers.
    pub ai_palette_declared_purple_hue_max: f64,
    /// Minimum RGB spread for declared design-system purple waivers.
    pub ai_palette_declared_purple_min_spread: f64,
    /// Per-channel RGB tolerance for matching declared design-system colors.
    pub ai_palette_design_color_tolerance: f64,
    /// Minimum RGB spread for purple text and gradient stops in `ai-color-palette`.
    pub ai_palette_min_chroma: f64,
    /// Minimum font size in px for non-heading purple text in `ai-color-palette`.
    pub ai_palette_large_text_min_px: f64,
    /// Minimum HSL saturation for non-heading purple text in `ai-color-palette`.
    pub ai_palette_large_text_min_sat: f64,
    /// Minimum border-box side length in px for gradients in `ai-color-palette`.
    pub ai_palette_gradient_min_side_px: f64,
    /// Minimum border-box area in square px for gradients in `ai-color-palette`.
    pub ai_palette_gradient_min_area_px2: f64,
    /// Exclusive maximum ancestor-inclusive filter blur in px for `ai-color-palette`.
    pub ai_palette_gradient_max_blur_px: f64,
    /// Minimum effective alpha (`alpha * opacity`) for stops and neon ink in `ai-color-palette`.
    pub ai_palette_min_stop_alpha: f64,
    /// Minimum RGB spread for dark-ground neon ink in `ai-color-palette`.
    pub ai_palette_neon_min_chroma: f64,
    /// Minimum UTF-16 direct text length for neon ink in `ai-color-palette`.
    pub ai_palette_neon_min_text_chars: u32,
    /// Exclusive maximum relative luminance treated as a dark ground.
    pub dark_ground_max_luminance: f64,
    /// Minimum RGB channel floor for `cream-palette`.
    pub cream_min_channel: f64,
    /// Minimum warmth (`r - b`) for `cream-palette`.
    pub cream_min_warmth: f64,
    /// Maximum warmth (`r - b`) for `cream-palette`.
    pub cream_max_warmth: f64,
    /// Minimum warmth (`r - b`) for near-cream browser covering grounds.
    pub cream_near_min_warmth: f64,
    /// Minimum RGB channel spread for chromatic borders and glows.
    pub border_neutral_spread: f64,
    /// Minimum dominant border width in px for `side-tab` and `border-accent-on-rounded`.
    pub border_accent_min_width_px: f64,
    /// Minimum far-corner radius in px for rounded-away `side-tab` borders.
    pub side_accent_min_radius_px: f64,
    /// Minimum width in px for square `side-tab` borders and pseudo/inset stripes.
    pub side_tab_square_min_width_px: f64,
    /// Maximum width in px for `side-tab` stripe forms.
    pub side_tab_stripe_max_width_px: f64,
    /// Minimum width in px for table or ARIA row stripes in `side-tab`.
    pub row_stripe_min_width_px: f64,
    /// Maximum width in px for table or ARIA row stripes in `side-tab`.
    pub row_stripe_max_width_px: f64,
    /// Minimum OKLCH chroma for row stripes in `side-tab`.
    pub row_stripe_min_oklch_chroma: f64,
    /// Maximum container width in px skipped for inset and row stripes.
    pub stripe_min_container_width_px: f64,
    /// Minimum browser box width and height in px for border accent rules.
    pub border_browser_min_box_px: f64,
    /// Maximum aspect ratio treated as a circular box in border accent rules.
    pub circle_max_aspect: f64,
    /// Exclusive minimum shadow blur in px for `dark-glow`.
    pub glow_min_blur_px: f64,
    /// Minimum `blur * alpha * opacity` perceptibility floor for `dark-glow`.
    pub glow_min_strength_px: f64,
    /// Maximum lit-ring to element-area ratio for browser `dark-glow`.
    pub glow_max_area_ratio: f64,
    /// Minimum surface lift in RGB units for browser `dark-glow`.
    pub glow_min_lift: f64,
    /// Maximum HSL lightness for a dark shade shadow excluded from `dark-glow` lift.
    pub glow_shade_max_lightness: f64,
    /// Maximum hue distance in degrees for a shade shadow excluded from `dark-glow` lift.
    pub glow_shade_max_hue_distance: f64,
    /// Maximum border width in px for hairlines in `gpt-thin-border-wide-shadow`.
    pub gpt_hairline_max_px: f64,
    /// Minimum border alpha for hairlines in `gpt-thin-border-wide-shadow`.
    pub gpt_hairline_min_alpha: f64,
    /// Minimum hairline sides required per card in `gpt-thin-border-wide-shadow`.
    pub gpt_hairline_min_sides: u32,
    /// Minimum outer shadow alpha for halos in `gpt-thin-border-wide-shadow`.
    pub gpt_halo_min_alpha: f64,
    /// Minimum adjusted halo blur (`blur + min(spread, 0)`) in px for `gpt-thin-border-wide-shadow`.
    pub gpt_halo_min_blur_px: f64,
    /// Minimum comparable boxes in one row for `gpt-thin-border-wide-shadow`.
    pub gpt_border_shadow_min_row: u32,
    /// Maximum relative width/height difference for comparable cards in `gpt-thin-border-wide-shadow`.
    pub gpt_border_shadow_size_tolerance: f64,
    /// Minimum RGB channel delta for visible border or halo contrast in `gpt-thin-border-wide-shadow`.
    pub gpt_visible_edge_channel_delta: f64,
    /// Minimum absolute x or y offset in px for `hard-offset-shadow`.
    pub hard_offset_min_px: f64,
    /// Exclusive minimum effective alpha (`color_alpha * opacity`) for `hard-offset-shadow`.
    pub hard_offset_min_alpha: f64,
    /// Maximum absolute pixel stop position treated as a ring exclusion in `radial-halo`.
    pub radial_halo_max_ring_px: f64,
    /// Maximum far-end stop alpha for transparent fade in `radial-halo` and `radial-spotlight-glow`.
    pub radial_halo_max_far_alpha: f64,
    /// Minimum first-stop alpha for `radial-halo`.
    pub radial_halo_min_near_alpha: f64,
    /// Minimum first-stop RGB spread for `radial-halo`.
    pub radial_halo_min_spread: f64,
    /// Minimum box width in px for `radial-spotlight-glow`.
    pub radial_spotlight_min_width_px: f64,
    /// Minimum box height in px for `radial-spotlight-glow`.
    pub radial_spotlight_min_height_px: f64,
    /// Exclusive maximum colored-stop alpha for `radial-spotlight-glow`.
    pub radial_spotlight_max_center_alpha: f64,
    /// Minimum colored-stop RGB spread for `radial-spotlight-glow`.
    pub radial_spotlight_min_spread: f64,
    /// Minimum effective stop alpha for `radial-spotlight-glow`.
    pub radial_glow_min_effective_alpha: f64,
    /// Minimum composited contrast ratio over backdrop for `radial-spotlight-glow`.
    pub radial_glow_min_contrast: f64,
    /// Maximum pattern candidates offered to the browser stands gate.
    pub pattern_pick_max_candidates: u32,
    /// Minimum hairline layers required per block for `codex-grid-background`.
    pub codex_grid_min_hairlines: u32,
    /// Minimum primitive shapes required for `shape-assembled-illustration`.
    pub svg_min_primitives: u32,
    /// Minimum share of drawn shapes that must be primitives for `shape-assembled-illustration`.
    pub svg_primitive_share_min: f64,
    /// Minimum SVG width and height in px for `shape-assembled-illustration`.
    pub svg_min_dim_px: f64,
    /// Minimum distinct painted fill colors for `shape-assembled-illustration`.
    pub svg_min_fill_colors: u32,
    /// Maximum `<text>`/`<tspan>` nodes allowed for `shape-assembled-illustration`.
    pub svg_max_text_nodes: u32,
    /// Minimum comma-separated polygon vertices for `organic-clip-path`.
    pub organic_polygon_min_vertices: u32,
    /// Grid spacing in percent for off-grid polygon checks in `organic-clip-path`.
    pub organic_polygon_grid_step: f64,
    /// Distance tolerance from grid points in `organic-clip-path`.
    pub organic_polygon_grid_tolerance: f64,
    /// Minimum curve commands for `path()` in `organic-clip-path`.
    pub organic_path_min_curves: u32,
    /// Minimum stop alpha across a pre-url gradient wash in `buried-raster`.
    pub buried_raster_wash_min_alpha: f64,
    /// Exclusive upper element opacity bound for `buried-raster`.
    pub buried_raster_max_opacity: f64,
    /// Minimum allowed `y1`/`y2` control point for `bounce-easing` `cubic-bezier()`.
    pub bounce_bezier_y_min: f64,
    /// Maximum allowed `y1`/`y2` control point for `bounce-easing` `cubic-bezier()`.
    pub bounce_bezier_y_max: f64,
    /// Minimum box width and height in px for `pulsing-dot`.
    pub pulsing_dot_min_px: f64,
    /// Maximum box width and height in px for `pulsing-dot`.
    pub pulsing_dot_max_px: f64,
    /// Maximum longest-to-shortest side aspect ratio for `pulsing-dot`.
    pub pulsing_dot_max_aspect: f64,
    /// Minimum percentage border radius qualifying as round for `pulsing-dot`.
    pub pulsing_dot_min_radius_pct: f64,
    /// Minimum pixel border radius treated as a pill in `pulsing-dot`.
    pub pulsing_dot_pill_radius_px: f64,
    /// Minimum radius-to-shortest-side ratio qualifying as round in `pulsing-dot` and `blinking-cursor`.
    pub pulsing_dot_min_radius_ratio: f64,
    /// Maximum browser page top in px elevating `pulsing-dot` to error severity.
    pub pulsing_dot_hero_top_px: f64,
    /// Maximum browser page top in px scanned by `blinking-cursor`.
    pub cursor_first_viewport_px: f64,
    /// Maximum browser page top in px elevating `blinking-cursor` to warning severity.
    pub cursor_hero_top_px: f64,
    /// Minimum horizontal translation travel percentage for `marquee`.
    pub marquee_min_travel_pct: f64,
    /// Maximum scanned byte window for a static `<img>` start tag in `broken-image`.
    pub broken_image_max_tag_bytes: u32,
    /// Maximum unique load-time script errors collected by `script-error`.
    pub script_error_max_collected: u32,
    /// Maximum message length in characters before React invariant decoding in `script-error`.
    pub script_error_max_message_chars: u32,
    /// Maximum reported findings per classification bucket in `script-error`.
    pub script_error_class_cap: u32,
    /// Minimum counted UTF-16 characters before `content-hidden-at-rest` can fail.
    pub content_hidden_min_total_chars: u32,
    /// Minimum hidden UTF-16 characters before `content-hidden-at-rest` can fail.
    pub content_hidden_min_hidden_chars: u32,
    /// Exclusive hidden-to-total character share threshold for `content-hidden-at-rest`.
    pub content_hidden_max_share: f64,
    /// Maximum absolute RGB channel delta (of 255) for `design-system-color`.
    pub design_system_color_channel_tolerance: f64,
    /// Maximum absolute alpha delta for shadow colors in `design-system-color`.
    pub design_system_shadow_alpha_tolerance: f64,
    /// Maximum alpha treated as effectively transparent in `design-system-color`.
    pub design_system_color_min_alpha: f64,
    /// Maximum absolute pixel difference for `design-system-radius`.
    pub design_system_radius_tolerance_px: f64,
    /// Minimum pixel radius allowed as a pill when `DESIGN.md` declares a pill radius.
    pub design_system_pill_radius_px: f64,
    /// Maximum absolute pixel difference for `design-system-font-size`.
    pub design_system_font_size_tolerance_px: f64,
}

impl Default for RuleSettings {
    #[allow(
        clippy::too_many_lines,
        reason = "Flat configuration struct default initializes all rule thresholds"
    )]
    fn default() -> Self {
        Self {
            heading_text_limit_utf16: 60,
            em_dash_floor: 8,
            em_dash_chars_per_dash: 500,
            buzzword_min_count: 1,
            buzzword_sample_context_utf16: 12,
            aphoristic_min_count: 3,
            aphoristic_sample_limit_utf16: 80,
            repeated_text_min_occurrences: 3,
            repeated_text_min_signatures: 3,
            repeated_text_min_len_utf16: 4,
            repeated_text_max_len_utf16: 48,
            repeated_text_max_descendants: 250,
            repeated_text_snippet_limit_utf16: 40,
            overused_font_min_elements: 20,
            overused_font_min_char_share: 0.05,
            type_hierarchy_min_roles: 3,
            type_hierarchy_min_step_ratio: 1.25,
            type_role_near_tie: 0.25,
            type_hierarchy_weight_step: 200.0,
            type_hierarchy_weight_share: 0.8,
            type_hierarchy_min_font_px: 8.0,
            type_hierarchy_max_font_px: 200.0,
            italic_serif_min_font_px: 48.0,
            oversized_h1_min_font_px: 72.0,
            oversized_h1_min_chars: 40,
            oversized_h1_min_viewport_height_ratio: 0.28,
            oversized_h1_min_viewport_area_ratio: 0.25,
            tiny_text_floor_px: 12.0,
            tiny_text_min_own_chars: 10,
            tiny_text_min_total_chars: 20,
            ui_text_floor_px: 11.0,
            smallprint_text_floor_px: 10.0,
            ui_text_floor_tolerance_px: 0.1,
            ui_text_min_own_chars: 2,
            ui_text_short_own_max_chars: 20,
            tracking_display_font_px: 40.0,
            crushed_tracking_em: -0.07,
            crushed_tracking_em_display: -0.09,
            tracking_min_total_chars: 20,
            wide_tracking_em: 0.05,
            tight_leading_min_ratio: 1.3,
            leading_display_type_px: 24.0,
            leading_min_text_chars: 50,
            all_caps_min_chars: 80,
            all_caps_min_direct_chars: 10,
            justify_narrow_chars_per_line: 45.0,
            justify_avg_char_width_em: 0.5,
            line_length_max: 80.0,
            line_length_overage: 5.0,
            line_length_min_long_lines: 2,
            heading_rhythm_min_violations: 2,
            heading_rhythm_min_below_px: 6.0,
            heading_rhythm_max_below_px: 160.0,
            heading_rhythm_min_deficit_px: 12.0,
            heading_rhythm_crowded_ratio: 0.75,
            heading_rhythm_even_slack_px: 0.5,
            heading_rhythm_min_text_chars: 3,
            straggler_max_fill: 0.30,
            straggler_min_column_chars: 30.0,
            straggler_balance_max_lines: 6,
            wrapping_min_words: 3,
            unbalanced_heading_max_lines: 3,
            unbalanced_heading_min_tail_ratio: 0.35,
            unbalanced_heading_min_column_chars: 20.0,
            nested_cards_min_width_px: 50.0,
            nested_cards_min_height_px: 30.0,
            nested_cards_min_text_chars: 10,
            nested_cards_min_edge_sides: 3,
            nested_cards_min_fill_channel_delta: 3.0,
            nested_cards_min_edge_channel_delta: 8.0,
            faint_paint_alpha: 0.05,
            icon_tile_min_px: 32.0,
            icon_tile_max_px: 128.0,
            icon_tile_min_ratio: 0.7,
            icon_tile_max_ratio: 1.4,
            icon_tile_max_bottom_overlap_px: 4.0,
            icon_tile_max_climb_levels: 4,
            icon_tile_climbed_max_gap_px: 96.0,
            icon_tile_max_icon_width_ratio: 0.95,
            hero_eyebrow_min_heading_px: 48.0,
            hero_eyebrow_max_label_px: 14.0,
            hero_eyebrow_min_label_chars: 2,
            hero_eyebrow_max_label_chars: 60,
            hero_eyebrow_tracking_px: 1.6,
            hero_eyebrow_tracking_em: 0.08,
            hero_eyebrow_bold_weight: 700.0,
            label_heading_size_ratio: 0.45,
            label_max_px: 16.0,
            kicker_min_heading_px: 20.0,
            kicker_base_max_px: 14.0,
            kicker_min_label_chars: 2,
            kicker_max_label_chars: 34,
            kicker_tracking_em: 0.06,
            numbered_label_base_max_px: 13.0,
            numbered_label_min_heading_ratio: 1.3,
            numbered_label_max_index: 40,
            numbered_label_max_chars: 40,
            numbered_label_min_weight: 600.0,
            numbered_label_min_tracking_px: 0.5,
            numbered_label_min_candidates: 2,
            numbered_label_min_distinct_indexes: 2,
            monotonous_spacing_min_samples: 10,
            monotonous_spacing_round_grid_px: 4.0,
            monotonous_spacing_max_dominant_share: 0.6,
            monotonous_spacing_max_distinct_positive: 3,
            cramped_padding_measured_min_text_chars: 20,
            cramped_padding_v_min_px: 4.0,
            cramped_padding_v_font_ratio: 0.3,
            cramped_padding_h_min_px: 8.0,
            cramped_padding_h_font_ratio: 0.5,
            cramped_padding_flush_pad_threshold_px: 2.0,
            cramped_padding_flush_min_child_text_chars: 4,
            body_text_phone_viewport_max_px: 480.0,
            body_text_gutter_phone_px: 12.0,
            body_text_gutter_px: 16.0,
            body_text_min_chars: 40,
            opening_column_default_viewport_width_px: 1280.0,
            opening_column_default_viewport_height_px: 800.0,
            opening_column_min_section_width_ratio: 0.5,
            opening_column_max_section_top_vh: 0.9,
            opening_column_min_width_share: 0.25,
            opening_column_max_width_share: 0.9,
            opening_column_min_rect_height_px: 40.0,
            opening_column_max_top_delta_vh: 0.25,
            opening_column_tall_vh_ratio: 1.4,
            opening_column_short_vh_ratio: 1.0,
            edge_flush_min_scroll_overflow_px: 8.0,
            edge_flush_max_rest_scroll_left_px: 4.0,
            edge_flush_min_opposite_gutter_px: 6.0,
            edge_flush_max_gap_px: 8.0,
            edge_flush_min_gap_px: -24.0,
            edge_flush_page_gutter_min_px: 12.0,
            edge_flush_page_gutter_max_px: 48.0,
            text_occlusion_min_box_share: 0.3,
            text_occlusion_min_text_share: 0.45,
            text_occlusion_min_opacity: 0.02,
            text_occlusion_illegible_blur_px: 4.0,
            text_occlusion_headline_min_font_px: 40.0,
            text_occlusion_headline_min_overlap_px: 8.0,
            text_occlusion_leak_min_padding_px: 24.0,
            text_occlusion_leak_min_line_heights: 2.2,
            text_overflow_min_px: 16.0,
            text_overflow_painted_spill_min_px: 2.0,
            text_overflow_spill_meets_em: 0.25,
            clipped_overflow_min_escape_px: 2.0,
            gray_ink_max_saturation: 0.2,
            gray_ink_min_lightness: 0.3,
            gray_ink_max_lightness: 0.85,
            gray_bg_min_spread: 40.0,
            gray_bg_dark_luminance: 0.01,
            gray_bg_pale_lightness: 0.9,
            gray_bg_pale_chroma: 0.09,
            gray_class_near_black_shade: 700,
            wcag_normal_contrast: 4.5,
            wcag_large_contrast: 3.0,
            wcag_large_text_px: 18.0 * (96.0 / 72.0),
            wcag_large_bold_text_px: 14.0 * (96.0 / 72.0),
            low_contrast_near_bar_normal: 4.2,
            low_contrast_near_bar_large: 2.8,
            ai_palette_purple_hue_min: 260.0,
            ai_palette_purple_hue_max: 310.0,
            ai_palette_cyan_hue_min: 170.0,
            ai_palette_cyan_hue_max: 197.0,
            ai_palette_cyan_min_saturation: 0.4,
            ai_palette_declared_purple_hue_min: 250.0,
            ai_palette_declared_purple_hue_max: 320.0,
            ai_palette_declared_purple_min_spread: 30.0,
            ai_palette_design_color_tolerance: 6.0,
            ai_palette_min_chroma: 50.0,
            ai_palette_large_text_min_px: 20.0,
            ai_palette_large_text_min_sat: 0.3,
            ai_palette_gradient_min_side_px: 8.0,
            ai_palette_gradient_min_area_px2: 256.0,
            ai_palette_gradient_max_blur_px: 24.0,
            ai_palette_min_stop_alpha: 0.15,
            ai_palette_neon_min_chroma: 80.0,
            ai_palette_neon_min_text_chars: 2,
            dark_ground_max_luminance: 0.1,
            cream_min_channel: 209.0,
            cream_min_warmth: 6.0,
            cream_max_warmth: 48.0,
            cream_near_min_warmth: 2.0,
            border_neutral_spread: 30.0,
            border_accent_min_width_px: 2.0,
            side_accent_min_radius_px: 4.0,
            side_tab_square_min_width_px: 3.0,
            side_tab_stripe_max_width_px: 12.0,
            row_stripe_min_width_px: 2.0,
            row_stripe_max_width_px: 6.0,
            row_stripe_min_oklch_chroma: 0.07,
            stripe_min_container_width_px: 40.0,
            border_browser_min_box_px: 20.0,
            circle_max_aspect: 1.1,
            glow_min_blur_px: 4.0,
            glow_min_strength_px: 3.0,
            glow_max_area_ratio: 2.0,
            glow_min_lift: 20.0,
            glow_shade_max_lightness: 0.25,
            glow_shade_max_hue_distance: 50.0,
            gpt_hairline_max_px: 1.5,
            gpt_hairline_min_alpha: 0.28,
            gpt_hairline_min_sides: 2,
            gpt_halo_min_alpha: 0.12,
            gpt_halo_min_blur_px: 32.0,
            gpt_border_shadow_min_row: 3,
            gpt_border_shadow_size_tolerance: 0.25,
            gpt_visible_edge_channel_delta: 8.0,
            hard_offset_min_px: 4.0,
            hard_offset_min_alpha: 0.1,
            radial_halo_max_ring_px: 24.0,
            radial_halo_max_far_alpha: 0.05,
            radial_halo_min_near_alpha: 0.7,
            radial_halo_min_spread: 24.0,
            radial_spotlight_min_width_px: 240.0,
            radial_spotlight_min_height_px: 160.0,
            radial_spotlight_max_center_alpha: 0.45,
            radial_spotlight_min_spread: 24.0,
            radial_glow_min_effective_alpha: 0.14,
            radial_glow_min_contrast: 1.30,
            pattern_pick_max_candidates: 16,
            codex_grid_min_hairlines: 2,
            svg_min_primitives: 8,
            svg_primitive_share_min: 0.25,
            svg_min_dim_px: 200.0,
            svg_min_fill_colors: 3,
            svg_max_text_nodes: 2,
            organic_polygon_min_vertices: 10,
            organic_polygon_grid_step: 25.0,
            organic_polygon_grid_tolerance: 0.5,
            organic_path_min_curves: 3,
            buried_raster_wash_min_alpha: 0.9,
            buried_raster_max_opacity: 0.15,
            bounce_bezier_y_min: -0.1,
            bounce_bezier_y_max: 1.1,
            pulsing_dot_min_px: 2.0,
            pulsing_dot_max_px: 16.0,
            pulsing_dot_max_aspect: 1.5,
            pulsing_dot_min_radius_pct: 40.0,
            pulsing_dot_pill_radius_px: 999.0,
            pulsing_dot_min_radius_ratio: 0.4,
            pulsing_dot_hero_top_px: 900.0,
            cursor_first_viewport_px: 1200.0,
            cursor_hero_top_px: 900.0,
            marquee_min_travel_pct: 20.0,
            broken_image_max_tag_bytes: 8192,
            script_error_max_collected: 50,
            script_error_max_message_chars: 160,
            script_error_class_cap: 3,
            content_hidden_min_total_chars: 200,
            content_hidden_min_hidden_chars: 150,
            content_hidden_max_share: 0.3,
            design_system_color_channel_tolerance: 6.0,
            design_system_shadow_alpha_tolerance: 0.02,
            design_system_color_min_alpha: 0.05,
            design_system_radius_tolerance_px: 0.5,
            design_system_pill_radius_px: 99.0,
            design_system_font_size_tolerance_px: 0.5,
        }
    }
}

const fn default_true() -> bool {
    true
}

/// The result of a rule on one snapshot.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Pass,
    Fail,
    Advisory,
    Unknown,
    NotApplicable,
}

/// The effective severity of a rule or finding.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Advisory,
    Warning,
    Error,
}

/// One rule hit with the exact evidence used by the evaluator.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Finding {
    pub check: String,
    pub severity: Severity,
    pub message: String,
    pub selector: Option<String>,
    pub target_identity: String,
    pub file: Option<String>,
    pub line: u32,
    pub snippet: Option<String>,
    pub values: Value,
    pub advisory: bool,
}

/// Findings and evidence returned for one rule.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CheckResult {
    pub check: String,
    pub surface: String,
    pub target: String,
    pub status: Status,
    pub severity: Severity,
    pub findings: Vec<Finding>,
    pub inputs: Value,
    pub evidence: Value,
    pub notes: Vec<String>,
}

/// Evaluate a rule over recorded observations and explicit settings.
#[must_use]
pub fn evaluate(rule: &str, snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    if snapshot.version == SNAPSHOT_VERSION {
        match rule {
            skipped_heading::ID => return skipped_heading::evaluate(snapshot, settings),
            em_dash_overuse::ID => return em_dash_overuse::evaluate(snapshot, settings),
            marketing_buzzword::ID => return marketing_buzzword::evaluate(snapshot, settings),
            aphoristic_cadence::ID => return aphoristic_cadence::evaluate(snapshot, settings),
            theater_slop_phrase::ID => return theater_slop_phrase::evaluate(snapshot, settings),
            repeated_container_text::ID => {
                return repeated_container_text::evaluate(snapshot, settings);
            }
            typography::hierarchy::OVERUSED_FONT_ID => {
                return typography::hierarchy::evaluate_overused_font(snapshot, settings);
            }
            typography::hierarchy::FLAT_TYPE_HIERARCHY_ID => {
                return typography::hierarchy::evaluate_flat_type_hierarchy(snapshot, settings);
            }
            typography::hierarchy::ITALIC_SERIF_DISPLAY_ID => {
                return typography::hierarchy::evaluate_italic_serif_display(snapshot, settings);
            }
            typography::hierarchy::OVERSIZED_H1_ID => {
                return typography::hierarchy::evaluate_oversized_h1(snapshot, settings);
            }
            typography::hierarchy::TINY_TEXT_ID => {
                return typography::hierarchy::evaluate_tiny_text(snapshot, settings);
            }
            typography::hierarchy::UNDERSIZED_UI_TEXT_ID => {
                return typography::hierarchy::evaluate_undersized_ui_text(snapshot, settings);
            }
            typography::spacing::EXTREME_NEGATIVE_TRACKING_ID => {
                return typography::spacing::evaluate_extreme_negative_tracking(snapshot, settings);
            }
            typography::spacing::WIDE_TRACKING_ID => {
                return typography::spacing::evaluate_wide_tracking(snapshot, settings);
            }
            typography::spacing::TIGHT_LEADING_ID => {
                return typography::spacing::evaluate_tight_leading(snapshot, settings);
            }
            typography::spacing::ALL_CAPS_BODY_ID => {
                return typography::spacing::evaluate_all_caps_body(snapshot, settings);
            }
            typography::spacing::JUSTIFIED_TEXT_ID => {
                return typography::spacing::evaluate_justified_text(snapshot, settings);
            }
            typography::lines::LINE_LENGTH_ID => {
                return typography::lines::evaluate_line_length(snapshot, settings);
            }
            typography::lines::HEADING_RHYTHM_ID => {
                return typography::lines::evaluate_heading_rhythm(snapshot, settings);
            }
            typography::lines::STRAGGLER_ID => {
                return typography::lines::evaluate_straggler(snapshot, settings);
            }
            typography::lines::UNBALANCED_HEADING_ID => {
                return typography::lines::evaluate_unbalanced_heading(snapshot, settings);
            }
            _ => {
                if let Some(result) = geometry::evaluate_geometry_rule(rule, snapshot, settings) {
                    return result;
                }
                if let Some(result) = paint::evaluate_paint_rule(rule, snapshot, settings) {
                    return result;
                }
                if let Some(result) = motion::evaluate_motion_rule(rule, snapshot, settings) {
                    return result;
                }
                if let Some(result) = tokens::evaluate_token_rule(rule, snapshot, settings) {
                    return result;
                }
            }
        }
    }
    let mut result = CheckResult::new(
        rule,
        snapshot,
        Status::Unknown,
        Severity::Warning,
        json!({}),
    );
    result
        .notes
        .push("No evaluator supports this rule and snapshot version.".into());
    result
}

impl CheckResult {
    fn new(
        rule: &str,
        snapshot: &Snapshot,
        status: Status,
        severity: Severity,
        inputs: Value,
    ) -> Self {
        Self {
            check: rule.into(),
            surface: snapshot.surface.clone(),
            target: snapshot.target.clone(),
            status,
            severity,
            findings: Vec::new(),
            inputs,
            evidence: json!({"document": snapshot.document}),
            notes: snapshot.notes.clone(),
        }
    }
}

pub(crate) fn javascript_space(character: char) -> bool {
    matches!(
        character,
        '\u{0009}'..='\u{000d}'
            | '\u{0020}'
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

pub(crate) fn collapse_whitespace_trimmed(text: &str) -> String {
    text.split(javascript_space)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn utf16_slice(text: &str, start: usize, end: usize) -> String {
    let units = text
        .encode_utf16()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect::<Vec<_>>();
    String::from_utf16_lossy(&units)
}

pub(crate) fn utf16_prefix(text: &str, limit: usize) -> String {
    let units = text.encode_utf16().take(limit).collect::<Vec<_>>();
    String::from_utf16_lossy(&units)
}

fn native_window_surface(surface: &str) -> bool {
    matches!(surface, "gpui" | "android" | "ios")
}
