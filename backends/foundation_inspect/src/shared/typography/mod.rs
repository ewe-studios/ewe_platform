//! Shared typography and rendered line-box observations and rule evaluators.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

pub(super) mod hierarchy;
pub(super) mod lines;
pub(super) mod spacing;

use serde::{Deserialize, Serialize};

/// The 17 overused font faces checked by `overused-font`.
pub const OVERUSED_FONTS: &[&str] = &[
    "inter",
    "roboto",
    "open sans",
    "lato",
    "montserrat",
    "arial",
    "helvetica",
    "fraunces",
    "instrument sans",
    "instrument serif",
    "geist",
    "geist sans",
    "geist mono",
    "mona sans",
    "plus jakarta sans",
    "space grotesk",
    "recoleta",
];

/// Overused system faces that never qualify for the unloaded web-font exemption.
pub const OVERUSED_SYSTEM_FACES: &[&str] = &["arial", "helvetica", "roboto"];

/// Cascading Style Sheets (CSS) generic keywords skipped when selecting a primary font face.
pub const CSS_GENERIC_FONTS: &[&str] = &[
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "inherit",
    "initial",
    "unset",
    "revert",
];

/// Generic and platform keywords skipped during serif face resolution.
pub const GENERIC_SERIF_SKIP_FONTS: &[&str] = &[
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "inherit",
    "initial",
    "unset",
    "revert",
    "system-ui",
    "ui-serif",
    "ui-sans-serif",
    "ui-monospace",
    "ui-rounded",
    "-apple-system",
    "blinkmacsystemfont",
    "segoe ui",
];

/// The 34 known serif faces recognized by `italic-serif-display`.
pub const KNOWN_SERIF_FONTS: &[&str] = &[
    "fraunces",
    "recoleta",
    "newsreader",
    "playfair display",
    "playfair",
    "cormorant",
    "cormorant garamond",
    "garamond",
    "eb garamond",
    "tiempos",
    "tiempos headline",
    "tiempos text",
    "lora",
    "vollkorn",
    "spectral",
    "source serif pro",
    "source serif 4",
    "source serif",
    "ibm plex serif",
    "merriweather",
    "libre caslon",
    "libre baskerville",
    "baskerville",
    "georgia",
    "times new roman",
    "times",
    "dm serif display",
    "dm serif text",
    "instrument serif",
    "gt sectra",
    "ogg",
    "canela",
    "freight display",
    "freight text",
];

const GOOGLE_BRAND_DOMAINS: &[&str] = &[
    "google.com",
    "youtube.com",
    "android.com",
    "chromium.org",
    "chrome.com",
    "web.dev",
    "gstatic.com",
    "firebase.google.com",
];

const VERCEL_BRAND_DOMAINS: &[&str] = &["vercel.com", "nextjs.org", "v0.app"];

const GITHUB_BRAND_DOMAINS: &[&str] = &["github.com", "githubnext.com"];

const SCRIPT_SAMPLE_CHARS: usize = 256;

/// One declared font face entry reported by `document.fonts`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct FontFaceStatus {
    /// Declared font family name.
    pub family: String,
    /// Load status string, such as `loaded`, `loading`, `unloaded`, or `error`.
    pub status: String,
}

/// One measured font face entry indicating whether the browser drew it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct RenderedFontFace {
    /// Measured font family name.
    pub family: String,
    /// True when the browser rendered glyphs with this face.
    pub drawn: bool,
}

/// Observed usage for one primary font face or CSS font stack.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct FontStackObservation {
    /// Primary face name or full CSS `font-family` stack.
    pub font_family: String,
    /// Number of qualifying text elements that use this face.
    pub element_count: u32,
    /// Share of boxed text characters set in this face (`0.0..=1.0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boxed_char_share: Option<f64>,
    /// Share of page letters set in Latin by this face (`0.0..=1.0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latin_letter_share: Option<f64>,
    /// True when both font-face lists prove this web font never drew.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_proven_unloaded: Option<bool>,
    /// Optional source line number for static capture findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Optional source snippet for findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

/// Page-level font stack summary for `overused-font`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct FontStackSummary {
    /// Observed font stacks or primary faces on the page.
    pub faces: Vec<FontStackObservation>,
    /// Total qualifying text elements on the page.
    pub total_text_elements: u32,
    /// True when Chinese, Japanese, or Korean (CJK) letters exceed half of all letters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_is_mostly_cjk: Option<bool>,
    /// Optional `document.fonts` entries used to prove an unloaded web font.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_font_faces: Option<Vec<FontFaceStatus>>,
    /// Optional rendered face entries used to prove an unloaded web font.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendered_faces: Option<Vec<RenderedFontFace>>,
}

/// One element role size and weight sample for `flat-type-hierarchy`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct RoleSizeSample {
    /// Element role (`h1` through `h6`, or `body`).
    pub role: String,
    /// Font size in CSS pixels.
    pub font_size_px: f64,
    /// Optional numeric font weight (`100.0..=1000.0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_weight: Option<f64>,
}

/// One display headline record for `italic-serif-display` and `oversized-h1`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct DisplayHeadlineRecord {
    /// Heading tag (`h1` or `h2`).
    pub tag_name: String,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Computed or declared `font-style`.
    pub font_style: String,
    /// Optional raw CSS `font-family` stack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    /// Optional pre-resolved primary non-generic family name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_family: Option<String>,
    /// True when the font stack includes the generic `serif` keyword.
    pub stack_has_generic_serif: bool,
    /// Computed or resolved font size in CSS pixels.
    pub font_size_px: f64,
    /// Collapsed heading text for snippets and fallback length counts.
    pub text: String,
    /// Optional pre-counted text length in Unicode Transformation Format, 16-bit (UTF-16) units.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_utf16_len: Option<u32>,
    /// True when the heading starts at or below the viewport fold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub below_fold: Option<bool>,
    /// Ratio of heading box height to viewport height.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport_height_ratio: Option<f64>,
    /// Ratio of heading box area to viewport area.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport_area_ratio: Option<f64>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

/// Fine-print classification for body copy, micro-text, and line-length checks.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FinePrintTier {
    /// Normal content with default severity.
    #[default]
    None,
    /// Fine print that demotes warnings to advisory severity.
    Advisory,
    /// Legal or footnote block exempt from findings.
    Exempt,
}

/// Interface role classification for `undersized-ui-text`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UiTextRole {
    /// Interactive control text such as links, buttons, tabs, or form labels.
    Interactive,
    /// Page furniture such as navigation, table cells, captions, or footer metadata.
    Furniture,
    /// Text styled as a button box.
    ButtonBox,
    /// Short direct text run of at most 20 UTF-16 units.
    ShortOwn,
    /// Other non-functional text.
    #[default]
    Other,
}

/// One small-text sample for `tiny-text` and `undersized-ui-text`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct MicroTextSample {
    /// Lowercase element tag name.
    pub tag_name: String,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional trimmed direct text excerpt for findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Trimmed direct text length in UTF-16 units.
    pub own_text_utf16_len: u32,
    /// Trimmed subtree text length in UTF-16 units.
    pub total_text_utf16_len: u32,
    /// Computed or scaled drawn font size in CSS pixels (`None` when unscaled or unresolved).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drawn_font_size_px: Option<f64>,
    /// True when the sample is Scalable Vector Graphics (SVG) text needing viewBox scaling.
    pub is_svg_text: bool,
    /// Functional role classification for `undersized-ui-text`.
    pub role_kind: UiTextRole,
    /// Fine-print classification tier.
    pub smallprint_tier: FinePrintTier,
    /// True for a decorative micro-label or mockup frame element.
    pub is_micro_or_mock: bool,
    /// True for exempt tags or contexts (`sub`, `sup`, code, uppercase label, or hidden text).
    pub is_exempt_context: bool,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

/// One letter-spacing sample for `extreme-negative-tracking` and `wide-tracking`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent boolean flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct TrackingSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional text content used for snippets and CJK detection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Resolved or computed font size in CSS pixels.
    pub font_size_px: f64,
    /// Signed resolved letter spacing in CSS pixels (`None` for `normal` or unresolved).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letter_spacing_px: Option<f64>,
    /// True when a declared `letter-spacing` could not be resolved to pixels.
    pub letter_spacing_unresolved: bool,
    /// True when at least one trimmed direct text node exceeds 10 UTF-16 units.
    pub has_direct_text_gt_10: bool,
    /// Trimmed subtree text length in UTF-16 units.
    pub total_text_utf16_len: u32,
    /// True when the text is mostly CJK.
    pub is_mostly_cjk: bool,
    /// True for an exempt uppercase label or single-line control label.
    pub is_caps_or_control_label: bool,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

/// Active exemption for `tight-leading`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LeadingExemption {
    /// No exemption applies.
    #[default]
    None,
    /// Lead text at 20px or larger with ratio at least 1.15 on up to 3 lines.
    LeadText,
    /// Uppercase label with ratio at least 1.0 on up to 3 lines.
    Caps,
    /// Monospace preformatted code block.
    Code,
    /// Bold title at weight 600 or heavier on up to 2 lines or line-clamped.
    BoldTitle,
    /// Non-rendered or visually hidden element.
    Hidden,
}

/// One line-height sample for `tight-leading`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct LeadingSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// True for `h1` through `h6` or an element inside a heading role.
    pub is_heading: bool,
    /// True when the element has direct text longer than 10 UTF-16 units.
    #[serde(default = "default_true")]
    pub has_direct_text: bool,
    /// Resolved or computed font size in CSS pixels.
    pub font_size_px: f64,
    /// Effective line pitch in CSS pixels (`None` when relative line-height is unresolved).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_pitch_px: Option<f64>,
    /// Rendered or collapsed text length in UTF-16 units.
    pub total_text_utf16_len: u32,
    /// True when rendered box height wraps onto multiple lines (`None` on static surfaces).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wraps_multiline: Option<bool>,
    /// Active exemption category.
    pub exemption: LeadingExemption,
    /// True when fine-print context demotes warnings to advisory severity.
    pub is_fine_print: bool,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

impl Default for LeadingSample {
    fn default() -> Self {
        Self {
            selector: None,
            is_heading: false,
            has_direct_text: true,
            font_size_px: 0.0,
            line_pitch_px: None,
            total_text_utf16_len: 0,
            wraps_multiline: None,
            exemption: LeadingExemption::None,
            is_fine_print: false,
            line: None,
        }
    }
}

/// One text-transform casing sample for `all-caps-body`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct CasingSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// True for `h1` through `h6`.
    pub is_heading: bool,
    /// Computed or declared `text-transform`.
    pub text_transform: String,
    /// Collapsed trimmed direct text length in UTF-16 units.
    pub own_text_utf16_len: u32,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

/// One justified column sample for `justified-text`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct JustificationSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional direct text used for script checks and line-count estimation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// True when the element has direct text longer than 10 UTF-16 units.
    #[serde(default = "default_true")]
    pub has_direct_text: bool,
    /// Computed or declared `text-align`.
    pub text_align: String,
    /// Effective `hyphens` or `-webkit-hyphens` value.
    pub effective_hyphens: String,
    /// Resolved column width in CSS pixels (`None` when width is unresolved).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measure_px: Option<f64>,
    /// Resolved font size in CSS pixels.
    pub font_size_px: f64,
    /// True when the block renders on two or more lines (`None` on static surfaces).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renders_two_lines: Option<bool>,
    /// Optional direct text UTF-16 length used on static surfaces when `renders_two_lines` is absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own_text_utf16_len: Option<u32>,
    /// True for scripts that justify without word spaces (CJK, Thai, or Arabic).
    pub word_space_free_script: bool,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

impl Default for JustificationSample {
    fn default() -> Self {
        Self {
            selector: None,
            text: None,
            has_direct_text: true,
            text_align: String::new(),
            effective_hyphens: String::new(),
            measure_px: None,
            font_size_px: 0.0,
            renders_two_lines: None,
            own_text_utf16_len: None,
            word_space_free_script: false,
            line: None,
        }
    }
}

/// One rendered prose line-box sample for `line-length`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ProseLineBoxSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// True when the element qualifies as a reading block.
    pub is_reading_block: bool,
    /// Rendered block width in CSS pixels.
    pub box_width_px: f64,
    /// Rendered line widths in CSS pixels, excluding nested list boxes (`None` when unavailable).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own_line_widths_px: Option<Vec<f64>>,
    /// Rendered character count excluding nested list text.
    pub own_rendered_chars: u32,
    /// Optional per-page override for maximum characters per line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configured_line_max: Option<f64>,
    /// Fine-print classification tier.
    pub fine_print_tier: FinePrintTier,
}

/// One rendered heading vertical rhythm sample for `heading-rhythm`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct HeadingGapSample {
    /// Heading tag (`h2`, `h3`, or `h4`).
    pub heading_tag: String,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Collapsed heading text.
    pub trimmed_text: String,
    /// Gap from the previous block to the eyebrow-folded cluster top in CSS pixels.
    pub above_gap_px: f64,
    /// Gap from the heading bottom to the next block in CSS pixels.
    pub below_gap_px: f64,
    /// True when the block above ends in qualifying running prose.
    pub above_ends_in_prose: bool,
    /// True when the block above separates the heading (rule, frame, media, or heading).
    pub above_separates: bool,
    /// True when the heading sits inside a card shorter than 200 pixels.
    pub inside_small_card: bool,
}

/// Target element category for wrapping balance checks.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WrappingTargetKind {
    /// Heading element (`h1` through `h6`) evaluated by `unbalanced-heading`.
    Heading,
    /// Prose element (`p`, `li`, `dd`, `blockquote`, `figcaption`) evaluated by `straggler`.
    #[default]
    Prose,
}

/// One rendered wrapping balance sample for `straggler` and `unbalanced-heading`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent layout flags"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct WrappingBalanceSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Target category (`heading` or `prose`).
    pub target_kind: WrappingTargetKind,
    /// Stacked rendered line widths from top to bottom (`None` when unavailable).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_widths_px: Option<Vec<f64>>,
    /// Word count of the element text.
    pub word_count: u32,
    /// Optional trailing word reported in `straggler` findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_word: Option<String>,
    /// Computed `text-wrap-style` or `text-wrap` value.
    pub text_wrap_value: String,
    /// True when `<br>` or preformatted whitespace controls line breaks.
    pub authored_breaks: bool,
    /// True when all characters use one primary font face.
    #[serde(default = "default_true")]
    pub is_single_face: bool,
    /// True when the text classifies as CJK.
    pub is_cjk: bool,
    /// True when the text passes the paint visibility gate.
    #[serde(default = "default_true")]
    pub is_painted: bool,
    /// Estimated characters on the widest line (`None` when unavailable).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_widest_chars: Option<f64>,
    /// True when the last two word boxes overlap vertically (`None` when word rects are missing).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_words_share_row: Option<bool>,
}

impl Default for WrappingBalanceSample {
    fn default() -> Self {
        Self {
            selector: None,
            target_kind: WrappingTargetKind::Prose,
            line_widths_px: None,
            word_count: 0,
            last_word: None,
            text_wrap_value: String::new(),
            authored_breaks: false,
            is_single_face: true,
            is_cjk: false,
            is_painted: true,
            estimated_widest_chars: None,
            last_words_share_row: None,
        }
    }
}

/// Typography and rendered line-box observations collected for one snapshot.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct TypographyObservation {
    /// Optional page hostname used for brand-domain exemptions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// Font stack observations for `overused-font`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_stacks: Option<FontStackSummary>,
    /// Role size samples for `flat-type-hierarchy`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_sizes: Option<Vec<RoleSizeSample>>,
    /// Display headline records for `italic-serif-display` and `oversized-h1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_headlines: Option<Vec<DisplayHeadlineRecord>>,
    /// Micro-text samples for `tiny-text` and `undersized-ui-text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub micro_text: Option<Vec<MicroTextSample>>,
    /// Tracking samples for `extreme-negative-tracking` and `wide-tracking`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking: Option<Vec<TrackingSample>>,
    /// Leading samples for `tight-leading`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leading: Option<Vec<LeadingSample>>,
    /// Casing samples for `all-caps-body`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub casing: Option<Vec<CasingSample>>,
    /// Justified column samples for `justified-text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub justified: Option<Vec<JustificationSample>>,
    /// Rendered prose line-box samples for `line-length`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prose_line_boxes: Option<Vec<ProseLineBoxSample>>,
    /// Rendered heading rhythm gap samples for `heading-rhythm`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading_gaps: Option<Vec<HeadingGapSample>>,
    /// Rendered wrapping balance samples for `straggler` and `unbalanced-heading`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrapping_balance: Option<Vec<WrappingBalanceSample>>,
    /// Reason why typography capture stopped early or lacked required metrics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated_reason: Option<String>,
}

const fn default_true() -> bool {
    true
}

/// Round a floating-point value using JavaScript `Math.round` tie-to-positive-infinity semantics.
pub(super) fn js_round(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    (value + 0.5).floor()
}

/// Format a floating-point value concisely without trailing `.0`.
pub(super) fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "0".into();
    }
    let rounded = value.round();
    if (value - rounded).abs() < 1e-9 {
        let integer = if rounded == 0.0 { 0.0 } else { rounded };
        format!("{integer:.0}")
    } else {
        let mut text = format!("{value:.2}");
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
        text
    }
}

/// Strip one matching or leading/trailing ASCII quote pair from a font token.
pub(super) fn strip_font_quotes(raw: &str) -> &str {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    let is_quote = |byte: u8| byte == b'\'' || byte == b'"';
    let start = usize::from(!bytes.is_empty() && is_quote(bytes[0]));
    let end = if bytes.len() > start && is_quote(bytes[bytes.len() - 1]) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    &trimmed[start..end]
}

/// Collapse spaces, hyphens, and underscores for canonical font name matching.
pub(super) fn squash_font_name(face: &str) -> String {
    face.to_ascii_lowercase()
        .chars()
        .filter(|character| !matches!(character, ' ' | '-' | '_'))
        .collect()
}

/// Match a face against the 17 overused fonts and return its canonical name.
#[must_use]
pub fn overused_font_name(face: &str) -> Option<&'static str> {
    let key = squash_font_name(strip_font_quotes(face));
    if key.is_empty() {
        return None;
    }
    OVERUSED_FONTS
        .iter()
        .copied()
        .find(|candidate| squash_font_name(candidate) == key)
}

/// Extract the first non-generic primary font family from a CSS font stack.
#[must_use]
pub fn primary_font_from_stack(font_family: &str) -> Option<String> {
    let primary = font_family
        .split(',')
        .map(|token| strip_font_quotes(token).to_ascii_lowercase())
        .find(|token| !token.is_empty() && !CSS_GENERIC_FONTS.contains(&token.as_str()))?;
    Some(overused_font_name(&primary).map_or(primary, str::to_string))
}

/// Return true when a deny-list face belongs to the current page hostname.
#[must_use]
pub fn is_brand_font_on_own_domain(font: &str, hostname: Option<&str>) -> bool {
    let Some(host) = hostname else {
        return false;
    };
    let normalized_host = host
        .trim()
        .trim_end_matches('.')
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if normalized_host.is_empty() {
        return false;
    }
    let domains: &[&str] = match font {
        "roboto" => GOOGLE_BRAND_DOMAINS,
        "geist" | "geist sans" | "geist mono" => VERCEL_BRAND_DOMAINS,
        "mona sans" => GITHUB_BRAND_DOMAINS,
        _ => return false,
    };
    domains.iter().any(|domain| {
        normalized_host == *domain || normalized_host.ends_with(&format!(".{domain}"))
    })
}

/// Resolve whether a CSS font stack names a serif face and return its primary family.
#[must_use]
pub fn resolve_serif(font_family: &str) -> (Option<String>, bool) {
    if font_family.trim().is_empty() {
        return (None, false);
    }
    let tokens: Vec<String> = font_family
        .split(',')
        .map(|token| strip_font_quotes(token).to_ascii_lowercase())
        .collect();
    let Some(primary) = tokens
        .iter()
        .find(|token| !token.is_empty() && !GENERIC_SERIF_SKIP_FONTS.contains(&token.as_str()))
        .cloned()
    else {
        return (None, false);
    };
    let is_serif = KNOWN_SERIF_FONTS.contains(&primary.as_str())
        || tokens.iter().any(|token| token == "serif");
    (Some(primary), is_serif)
}

/// Return true when a character falls in a Chinese, Japanese, or Korean (CJK) Unicode range.
#[must_use]
pub fn is_cjk_char(character: char) -> bool {
    matches!(
        character as u32,
        0x1100..=0x11FF
            | 0x3040..=0x30FF
            | 0x3130..=0x318F
            | 0x31F0..=0x31FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA960..=0xA97F
            | 0xAC00..=0xD7FF
            | 0xF900..=0xFAFF
            | 0xFF66..=0xFF9F
            | 0x20000..=0x3FFFF
    )
}

/// Return true when the first 256 characters of `text` are mostly CJK.
#[must_use]
pub fn is_cjk_text(text: &str) -> bool {
    let mut cjk = 0usize;
    let mut scripted = 0usize;
    for character in text.chars().take(SCRIPT_SAMPLE_CHARS) {
        if is_cjk_char(character) {
            cjk += 1;
            scripted += 1;
        } else if character.is_alphabetic() {
            scripted += 1;
        }
    }
    cjk > 0 && cjk * 2 >= scripted
}

/// Return true when `text` is mostly CJK, Thai, or Arabic script that justifies without word spaces.
#[must_use]
pub fn is_word_space_free_script(text: &str) -> bool {
    let mut exempt = 0usize;
    let mut scripted = 0usize;
    for character in text.chars().take(SCRIPT_SAMPLE_CHARS) {
        let code = character as u32;
        let is_thai = (0x0E00..=0x0E7F).contains(&code);
        let is_arabic = matches!(
            code,
            0x0600..=0x06FF
                | 0x0750..=0x077F
                | 0x08A0..=0x08FF
                | 0xFB50..=0xFDFF
                | 0xFE70..=0xFEFF
        );
        if is_cjk_char(character) || is_thai || is_arabic {
            exempt += 1;
            scripted += 1;
        } else if character.is_alphabetic() {
            scripted += 1;
        }
    }
    exempt > 0 && exempt * 2 >= scripted
}
