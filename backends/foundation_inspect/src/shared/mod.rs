//! Facts, rule settings, and findings shared by native and WebAssembly callers.

mod aphoristic_cadence;
mod em_dash_overuse;
mod marketing_buzzword;
mod repeated_container_text;
mod skipped_heading;
mod theater_slop_phrase;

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
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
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
    /// Limits or evidence gaps reported by the adapter.
    #[serde(default)]
    pub notes: Vec<String>,
}

/// Caller settings for rule evaluation.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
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
}

impl Default for RuleSettings {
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
            _ => {}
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
