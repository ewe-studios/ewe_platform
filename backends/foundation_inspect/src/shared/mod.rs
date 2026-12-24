//! Facts, rule settings, and findings shared by native and WebAssembly callers.

mod aphoristic_cadence;
mod em_dash_overuse;
mod geometry;
mod marketing_buzzword;
mod repeated_container_text;
mod skipped_heading;
mod theater_slop_phrase;
mod typography;

pub use geometry::{
    ident_words, is_accent_color, BoxRect, ClippedAxes, GeometryObservation, HeroEyebrowCandidate,
    HitOcclusionProbe, IconTileCandidate, KickerCandidate, NestedCardCandidate,
    NumberedLabelCandidate, OccluderKind, OcclusionShape, OpeningColumn, OpeningSection,
    PaddingProbe, PaddingProbeKind, PageViewportOverflow, PopoverClipTrap, PopoverPosition,
    ProseEdgeSpan, ScrollerCard, ScrollerTrack, SideFlags, SideValues, SpacingSampleSet,
    TextSpillPath, TextSpillSample,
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
    /// Limits or evidence gaps reported by the adapter.
    #[serde(default)]
    pub notes: Vec<String>,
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
