//! Facts, rule settings, and findings shared by native and WebAssembly callers.

mod em_dash_overuse;
mod skipped_heading;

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

/// Measured body copy for punctuation checks.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct BodyCopy {
    /// Raw body text after surface-specific non-prose exclusions.
    pub text: String,
    /// The number of observed list separators. The count can be partial.
    pub separator_count: u32,
    /// Limits that prevented a complete count. An empty list means the count is complete.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub separator_limits: Vec<SeparatorLimit>,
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
}

impl Default for RuleSettings {
    fn default() -> Self {
        Self {
            heading_text_limit_utf16: 60,
            em_dash_floor: 8,
            em_dash_chars_per_dash: 500,
        }
    }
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

fn javascript_space(character: char) -> bool {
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

fn native_window_surface(surface: &str) -> bool {
    matches!(surface, "gpui" | "android" | "ios")
}
