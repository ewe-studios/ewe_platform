//! Static image source, uncaught load script error, and rest visibility rules.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::shared::motion::{extract_motion_opt, extract_motion_slice, MotionSurfacePolicy};
use crate::shared::{utf16_prefix, CheckResult, Finding, RuleSettings, Severity, Snapshot, Status};

pub(crate) const BROKEN_IMAGE_ID: &str = "broken-image";
pub(crate) const SCRIPT_ERROR_ID: &str = "script-error";
pub(crate) const CONTENT_HIDDEN_AT_REST_ID: &str = "content-hidden-at-rest";

const REACT_RECOVERABLE_HYDRATION_ERRORS: &[u32] = &[418, 419, 422, 423, 425];

const REACT_INVARIANTS: &[(u32, &str)] = &[
    (31, "Objects are not valid as a React child."),
    (
        130,
        "Element type is invalid: expected a string (for built-in components) or a class/function (for composite components).",
    ),
    (185, "Maximum update depth exceeded."),
    (
        300,
        "Rendered fewer hooks than expected. This may be caused by an accidental early return statement.",
    ),
    (
        301,
        "Too many re-renders. React limits the number of renders to prevent an infinite loop.",
    ),
    (
        310,
        "Rendered more hooks than during the previous render.",
    ),
    (
        321,
        "Invalid hook call. Hooks can only be called inside of the body of a function component.",
    ),
    (
        418,
        "Hydration failed because the initial UI does not match what was rendered on the server.",
    ),
    (
        419,
        "The server could not finish this Suspense boundary, likely due to an error during server rendering. Switched to client rendering.",
    ),
    (
        421,
        "This Suspense boundary received an update before it finished hydrating.",
    ),
    (
        422,
        "There was an error while hydrating this Suspense boundary. Switched to client rendering.",
    ),
    (
        423,
        "There was an error while hydrating. Because the error happened outside of a Suspense boundary, the entire root will switch to client rendering.",
    ),
    (
        425,
        "Text content does not match server-rendered HTML.",
    ),
    (
        426,
        "A component suspended while responding to synchronous input.",
    ),
];

struct AdTechVendor {
    name: &'static str,
    sources: &'static [&'static str],
    files: &'static [&'static str],
}

const AD_TECH_VENDORS: &[AdTechVendor] = &[
    AdTechVendor {
        name: "AnyMind",
        sources: &["anymind360.com"],
        files: &[],
    },
    AdTechVendor {
        name: "Prebid",
        sources: &[],
        files: &["prebid"],
    },
    AdTechVendor {
        name: "Meta Pixel",
        sources: &["connect.facebook.net"],
        files: &[],
    },
    AdTechVendor {
        name: "Google Tag Manager",
        sources: &["googletagmanager.com"],
        files: &[],
    },
    AdTechVendor {
        name: "OneTrust",
        sources: &["cookielaw.org"],
        files: &[],
    },
    AdTechVendor {
        name: "Google Ads",
        sources: &[
            "googlesyndication.com",
            "doubleclick.net",
            "googleadservices.com",
        ],
        files: &[],
    },
    AdTechVendor {
        name: "Nagich",
        sources: &["nagich.co.il"],
        files: &[],
    },
    AdTechVendor {
        name: "Vector",
        sources: &["cdn.vector.co"],
        files: &[],
    },
    AdTechVendor {
        name: "Chase Reporting",
        sources: &["asset.chase.com/web/library/digddsautomation/reportingjs/"],
        files: &[],
    },
];

const AD_TECH_APIS: &[(&str, &str)] = &[
    ("browsingTopics", "ad tech"),
    ("joinAdInterestGroup", "ad tech"),
    ("runAdAuction", "ad tech"),
    ("adsbygoogle", "Google Ads"),
    ("_prebidjs", "Prebid"),
];

/// Static `<img>` tag candidate evaluated by `broken-image`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct ImageSourceCandidate {
    /// Selector label reported in findings.
    pub selector: Option<String>,
    /// File extension used for framework dynamic-binding syntax (for example `".html"` or `".svelte"`).
    pub file_extension: String,
    /// Raw `<img ...>` tag text when available for framework template scanning.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_tag: Option<String>,
    /// Parsed attribute name-value pairs when extracted from a document tree.
    #[serde(default)]
    pub attributes: Vec<(String, String)>,
    /// Precomputed dynamic-binding flag when supplied by a caller.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_dynamic_binding: Option<bool>,
    /// One-based source line number, when available.
    pub line: u32,
    /// Source file path, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

/// Uncaught page or worker script error captured during browser load.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct PageScriptErrorEvent {
    /// Raw or pre-trimmed exception message text.
    pub message: String,
    /// Top stack frame location (`at <fn>, <url>:<line>:<col>` or `at <url>:<line>:<col>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// One scroll-tested hidden root element for `content-hidden-at-rest`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct HiddenRootScrollProbe {
    /// Identifier of the largest invisible subtree root.
    pub root_element_id: u64,
    /// One-based probe rank by hidden character count.
    pub probe_rank: u32,
    /// Hidden UTF-16 characters under this root before probing.
    pub subtree_hidden_chars: u32,
    /// Cumulative probe budget consumed at completion in milliseconds.
    pub elapsed_ms: u64,
    /// True when scrolling into view revealed the subtree.
    pub revealed_on_scroll: bool,
}

/// Post-reveal text visibility tally for `content-hidden-at-rest`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct RevealVisibilityTally {
    /// Counted UTF-16 characters across visible and invisible subtrees.
    pub total_chars: u32,
    /// Counted UTF-16 characters remaining invisible after scroll probes.
    pub hidden_chars: u32,
    /// Characters skipped in excluded tags, closed containers, or parked clips.
    pub excluded_chars: u32,
    /// Characters inside unstarted slider containers (left out of both counts).
    pub unstarted_slider_chars: u32,
    /// Up to 3 trimmed hidden text excerpts (max 40 UTF-16 units each).
    #[serde(default)]
    pub hidden_samples: Vec<String>,
    /// Up to 3 trimmed unstarted slider excerpts (max 40 UTF-16 units each).
    #[serde(default)]
    pub unstarted_slider_samples: Vec<String>,
    /// Completed scroll probes, when initial hidden share triggered probing.
    #[serde(default)]
    pub scroll_probes: Vec<HiddenRootScrollProbe>,
}

/// Return true when an attribute name names an image source (`src`, `srcset`, `ngSrc`, or bindings).
#[must_use]
pub fn names_image_source(name: &str) -> bool {
    let is_source = |candidate: &str| {
        candidate.eq_ignore_ascii_case("src")
            || candidate.eq_ignore_ascii_case("srcset")
            || candidate.eq_ignore_ascii_case("ngSrc")
    };
    let unwrapped = match name
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        Some(inner) => inner.strip_prefix("attr.").unwrap_or(inner),
        None => name,
    };
    let base = unwrapped.split('.').next().unwrap_or(unwrapped);
    is_source(base)
        || base
            .rsplit_once([':', '-'])
            .is_some_and(|(_, last)| is_source(last))
}

/// Scan an `<img>` start tag (bounded to `max_tag_bytes`) and return true when no usable source or binding exists.
#[must_use]
pub fn image_source_is_missing(tag: &str, ext: &str, max_tag_bytes: usize) -> bool {
    let limit = tag.len().min(max_tag_bytes);
    let bounded = &tag[..limit];
    let bytes = bounded.as_bytes();
    if bytes.len() < 4 || !bounded[..4].eq_ignore_ascii_case("<img") {
        return false;
    }
    let shorthand = matches!(ext, ".svelte" | ".astro");
    let vue = ext == ".vue";
    let mut pos = 4usize;

    while pos < bytes.len() {
        while pos < bytes.len() && (bytes[pos].is_ascii_whitespace() || bytes[pos] == b'/') {
            pos += 1;
        }
        if pos >= bytes.len() || bytes[pos] == b'>' {
            break;
        }
        if bytes[pos] == b'{' {
            let Some(close) = matching_brace_close(bytes, pos) else {
                return false;
            };
            let expr = bounded[pos + 1..close].trim();
            if shorthand && (matches!(expr, "src" | "srcset") || expr.starts_with("...")) {
                return false;
            }
            if matches!(ext, ".jsx" | ".tsx" | ".js") && expr.starts_with("...") {
                return false;
            }
            pos = close + 1;
            continue;
        }
        let start = pos;
        while pos < bytes.len()
            && !bytes[pos].is_ascii_whitespace()
            && !matches!(bytes[pos], b'=' | b'>' | b'/')
        {
            pos += 1;
        }
        let name = &bounded[start..pos];
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let is_source = names_image_source(name);
        let is_directive = name.contains(':');
        if vue && ((is_source && is_directive) || name == "v-bind") {
            return false;
        }
        if pos >= bytes.len() || bytes[pos] != b'=' {
            if is_source && is_directive {
                return false;
            }
            continue;
        }
        pos += 1;
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let value = read_tag_attr_value(bounded, bytes, &mut pos);
        let empty = value.is_some_and(|val| val.trim().is_empty() || val.trim() == "#");
        if is_source && !empty {
            return false;
        }
    }
    true
}

fn matching_brace_close(bytes: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (idx, &byte) in bytes.iter().enumerate().skip(open) {
        if byte == b'{' {
            depth += 1;
        } else if byte == b'}' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(idx);
            }
        }
    }
    None
}

fn read_tag_attr_value<'a>(bounded: &'a str, bytes: &[u8], pos: &mut usize) -> Option<&'a str> {
    if *pos < bytes.len() && matches!(bytes[*pos], b'\'' | b'"') {
        let quote = bytes[*pos];
        *pos += 1;
        let start = *pos;
        while *pos < bytes.len() && bytes[*pos] != quote {
            *pos += 1;
        }
        let value = &bounded[start..*pos];
        *pos = (*pos + 1).min(bytes.len());
        Some(value)
    } else if *pos < bytes.len() && bytes[*pos] == b'{' {
        *pos = matching_brace_close(bytes, *pos).map_or(bytes.len(), |close| close + 1);
        None
    } else {
        let start = *pos;
        while *pos < bytes.len() && !bytes[*pos].is_ascii_whitespace() && bytes[*pos] != b'>' {
            *pos += 1;
        }
        Some(&bounded[start..*pos])
    }
}

fn extract_literal_src_from_tag(tag: &str, max_tag_bytes: usize) -> Option<String> {
    let limit = tag.len().min(max_tag_bytes);
    let bounded = &tag[..limit];
    let bytes = bounded.as_bytes();
    if bytes.len() < 4 {
        return None;
    }
    let mut pos = 4usize;
    while pos < bytes.len() {
        while pos < bytes.len() && (bytes[pos].is_ascii_whitespace() || bytes[pos] == b'/') {
            pos += 1;
        }
        if pos >= bytes.len() || bytes[pos] == b'>' {
            break;
        }
        if bytes[pos] == b'{' {
            pos = matching_brace_close(bytes, pos).map_or(bytes.len(), |close| close + 1);
            continue;
        }
        let start = pos;
        while pos < bytes.len()
            && !bytes[pos].is_ascii_whitespace()
            && !matches!(bytes[pos], b'=' | b'>' | b'/')
        {
            pos += 1;
        }
        let name = &bounded[start..pos];
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() || bytes[pos] != b'=' {
            continue;
        }
        pos += 1;
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let value = read_tag_attr_value(bounded, bytes, &mut pos);
        if name.eq_ignore_ascii_case("src") {
            return value.map(ToString::to_string);
        }
    }
    None
}

pub(crate) fn evaluate_broken_image(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        BROKEN_IMAGE_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({ "max_tag_bytes": settings.broken_image_max_tag_bytes }),
    );
    let Some(candidates) = extract_motion_slice(
        snapshot,
        &MotionSurfacePolicy {
            allowed_surfaces: &["browser", "server", "html", "svg"],
            unknown_surfaces: &[],
            unknown_surface_note: "",
            inapplicable_note: "broken-image inspects static markup attributes only and does not apply to native surfaces.",
            missing_note: "Static image candidates are unavailable for broken-image.",
        },
        |motion| motion.image_candidates.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    for candidate in candidates {
        evaluate_image_candidate(snapshot, candidate, settings, &mut result);
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }
    result.notes.push(
        "Live network HTTP 404 responses on valid URLs are outside static broken-image detection."
            .into(),
    );
    result
}

fn evaluate_image_candidate(
    snapshot: &Snapshot,
    candidate: &ImageSourceCandidate,
    settings: &RuleSettings,
    result: &mut CheckResult,
) {
    if candidate.has_dynamic_binding == Some(true) {
        return;
    }
    let ext = if candidate.file_extension.is_empty() {
        ".html"
    } else {
        candidate.file_extension.as_str()
    };
    let max_bytes = usize::try_from(settings.broken_image_max_tag_bytes).unwrap_or(8192);

    let (missing_source, literal_src) = if let Some(raw_tag) = candidate.raw_tag.as_deref() {
        let missing = image_source_is_missing(raw_tag, ext, max_bytes);
        let src = extract_literal_src_from_tag(raw_tag, max_bytes);
        (missing, src)
    } else {
        let has_usable = candidate.attributes.iter().any(|(name, value)| {
            let trimmed = value.trim();
            names_image_source(name) && !trimmed.is_empty() && trimmed != "#"
        });
        let src = candidate
            .attributes
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("src"))
            .map(|(_, value)| value.clone());
        (!has_usable, src)
    };

    if !missing_source {
        return;
    }
    let (snippet, src_json, missing_attr) = match literal_src {
        Some(value) => (format!("<img src=\"{value}\">"), json!(value), false),
        None => ("<img> with no src attribute".to_string(), json!(null), true),
    };
    result.findings.push(Finding {
        check: BROKEN_IMAGE_ID.into(),
        severity: Severity::Warning,
        message: "An image tag has no usable source.".into(),
        selector: candidate.selector.clone().or_else(|| Some("img".into())),
        target_identity: candidate
            .selector
            .clone()
            .unwrap_or_else(|| snapshot.target.clone()),
        file: candidate.file.clone(),
        line: candidate.line,
        snippet: Some(snippet),
        values: json!({
            "src": src_json,
            "missing": missing_attr,
        }),
        advisory: false,
    });
}

/// Decode a minified production React error number to its readable message.
#[must_use]
pub fn decode_react_invariant(message: &str) -> String {
    const MARK: &str = "Minified React error #";
    let Some(at) = message.find(MARK) else {
        return message.to_string();
    };
    let rest = &message[at + MARK.len()..];
    let digits_len = rest.bytes().take_while(u8::is_ascii_digit).count();
    let Ok(code) = rest[..digits_len].parse::<u32>() else {
        return message.to_string();
    };
    let Some((_, text)) = REACT_INVARIANTS.iter().find(|(entry, _)| *entry == code) else {
        return message.to_string();
    };
    let tail = &rest[digits_len..];
    if !(tail.is_empty() || tail.starts_with("; visit ")) {
        return message.to_string();
    }
    format!("{}: {text}", &message[..at + MARK.len() + digits_len])
}

/// Return the React hydration error code when `message` names a recoverable hydration invariant.
#[must_use]
pub fn react_recoverable_hydration_error(message: &str) -> Option<u32> {
    const MARK: &str = "Minified React error #";
    let rest = &message[message.find(MARK)? + MARK.len()..];
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let code = rest[..digits].parse::<u32>().ok()?;
    REACT_RECOVERABLE_HYDRATION_ERRORS
        .contains(&code)
        .then_some(code)
}

/// Return true when `message` is a browser `AbortError` for an interrupted media `play()`.
#[must_use]
pub fn media_play_interrupted(message: &str) -> bool {
    message.contains("AbortError") && message.contains("The play() request was interrupted")
}

/// Identify a known third-party ad-tech vendor from the stack `source` or error `message`.
#[must_use]
pub fn ad_tech_vendor(message: &str, source: Option<&str>) -> Option<&'static str> {
    if let Some(src) = source {
        let hosts = extract_script_hosts(src);
        let files = extract_script_file_names(src);
        for vendor in AD_TECH_VENDORS {
            let host_match = vendor
                .sources
                .iter()
                .any(|entry| hosts.iter().any(|(h, p)| served_from(h, p, entry)));
            let file_match = vendor
                .files
                .iter()
                .any(|prefix| files.iter().any(|file| file.starts_with(prefix)));
            if host_match || file_match {
                return Some(vendor.name);
            }
        }
    }
    AD_TECH_APIS
        .iter()
        .find(|(api, _)| message.contains(api))
        .map(|(_, vendor)| *vendor)
}

fn extract_script_hosts(source: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for token in source.split(|ch: char| ch.is_whitespace() || matches!(ch, ',' | '(' | ')')) {
        let Some((_, rest)) = token.split_once("://") else {
            continue;
        };
        let clean = rest.split(['?', '#']).next().unwrap_or("");
        let (authority, path) = match clean.find('/') {
            Some(slash) => (&clean[..slash], &clean[slash + 1..]),
            None => (clean, ""),
        };
        let after_at = authority.rsplit('@').next().unwrap_or(authority);
        let host = after_at
            .split(':')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if !host.is_empty() {
            out.push((host, path.to_ascii_lowercase()));
        }
    }
    out
}

fn extract_script_file_names(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    for token in source.split(|ch: char| ch.is_whitespace() || matches!(ch, ',' | '(' | ')')) {
        let Some((_, rest)) = token.split_once("://") else {
            continue;
        };
        let clean = rest.split(['?', '#']).next().unwrap_or("");
        if !clean.contains('/') {
            continue;
        }
        let mut file = clean.rsplit('/').next().unwrap_or("").to_string();
        for _ in 0..2 {
            if let Some(colon) = file.rfind(':') {
                if colon > 0 && file[colon + 1..].bytes().all(|b| b.is_ascii_digit()) {
                    file.truncate(colon);
                }
            }
        }
        if !file.is_empty() {
            out.push(file.to_ascii_lowercase());
        }
    }
    out
}

fn host_is_or_under(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

fn served_from(host: &str, path: &str, source: &str) -> bool {
    match source.find('/') {
        None => host_is_or_under(host, source),
        Some(slash) => {
            host_is_or_under(host, &source[..slash]) && path.starts_with(&source[slash + 1..])
        }
    }
}

fn normalize_error_message(raw: &str, max_chars: usize) -> String {
    let first_line = raw.lines().next().unwrap_or("").trim();
    let truncated: String = first_line.chars().take(max_chars).collect();
    decode_react_invariant(&truncated)
}

fn page_error_key(message: &str) -> String {
    if let Some(rest) = message.strip_prefix("Uncaught (in promise)") {
        format!("Uncaught{rest}")
    } else {
        message.to_string()
    }
}

pub(crate) fn evaluate_script_error(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        SCRIPT_ERROR_ID,
        snapshot,
        Status::Pass,
        Severity::Error,
        json!({
            "class_cap": settings.script_error_class_cap,
            "max_collected": settings.script_error_max_collected,
            "max_message_chars": settings.script_error_max_message_chars,
        }),
    );
    let Some(events) = extract_motion_slice(
        snapshot,
        &MotionSurfacePolicy {
            allowed_surfaces: &["browser"],
            unknown_surfaces: &["server", "html", "svg"],
            unknown_surface_note: "script-error requires a live browser runtime.",
            inapplicable_note: "script-error applies to the browser runtime only.",
            missing_note: "Load-time browser script errors were not collected.",
        },
        |motion| motion.script_errors.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let max_collected = usize::try_from(settings.script_error_max_collected).unwrap_or(50);
    let max_msg = usize::try_from(settings.script_error_max_message_chars).unwrap_or(160);
    let class_cap = usize::try_from(settings.script_error_class_cap).unwrap_or(3);

    let mut seen_keys: BTreeSet<String> = BTreeSet::new();
    let mut collected: Vec<(String, Option<String>)> = Vec::new();
    for event in events {
        if collected.len() >= max_collected {
            break;
        }
        let message = normalize_error_message(&event.message, max_msg);
        if message.is_empty() {
            continue;
        }
        if seen_keys.insert(page_error_key(&message)) {
            collected.push((message, event.source.clone()));
        }
    }

    let mut counts = ScriptErrorCounts::default();
    for (message, source) in collected {
        push_classified_script_error(
            &snapshot.target,
            &message,
            source.as_deref(),
            class_cap,
            &mut counts,
            &mut result.findings,
        );
    }

    result.evidence = json!({
        "document": snapshot.document,
        "liveOnly": true,
        "replayable": false,
    });
    if counts.counted > 0 {
        result.status = Status::Fail;
        result.severity = Severity::Error;
    } else if !result.findings.is_empty() {
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
    }
    result
}

#[derive(Default)]
struct ScriptErrorCounts {
    counted: usize,
    ad_tech: usize,
    hydration: usize,
}

fn push_classified_script_error(
    target: &str,
    message: &str,
    source: Option<&str>,
    class_cap: usize,
    counts: &mut ScriptErrorCounts,
    findings: &mut Vec<Finding>,
) {
    let base_snippet = match source {
        Some(src) if !src.is_empty() => format!("{message} ({src})"),
        _ => message.to_string(),
    };
    if let Some(vendor) = ad_tech_vendor(message, source) {
        if counts.ad_tech < class_cap {
            counts.ad_tech += 1;
            findings.push(Finding {
                check: SCRIPT_ERROR_ID.into(),
                severity: Severity::Advisory,
                message: "A third-party script threw an uncaught error while the page loaded."
                    .into(),
                selector: None,
                target_identity: target.into(),
                file: None,
                line: 0,
                snippet: Some(format!("{base_snippet} (third-party: {vendor})")),
                values: json!({
                    "class": "ad_tech",
                    "source": source,
                    "vendor": vendor,
                    "replayable": false,
                }),
                advisory: true,
            });
        }
        return;
    }
    if react_recoverable_hydration_error(message).is_some() || media_play_interrupted(message) {
        if counts.hydration < class_cap {
            counts.hydration += 1;
            findings.push(Finding {
                check: SCRIPT_ERROR_ID.into(),
                severity: Severity::Advisory,
                message: "A recoverable runtime script error occurred while the page loaded."
                    .into(),
                selector: None,
                target_identity: target.into(),
                file: None,
                line: 0,
                snippet: Some(base_snippet),
                values: json!({
                    "class": "hydration_or_media",
                    "source": source,
                    "vendor": null,
                    "replayable": false,
                }),
                advisory: true,
            });
        }
        return;
    }
    if counts.counted < class_cap {
        counts.counted += 1;
        findings.push(Finding {
            check: SCRIPT_ERROR_ID.into(),
            severity: Severity::Error,
            message: "A script threw an uncaught error while the page loaded.".into(),
            selector: None,
            target_identity: target.into(),
            file: None,
            line: 0,
            snippet: Some(base_snippet),
            values: json!({
                "class": "counted",
                "source": source,
                "vendor": null,
                "replayable": false,
            }),
            advisory: false,
        });
    }
}

pub(crate) fn evaluate_content_hidden_at_rest(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        CONTENT_HIDDEN_AT_REST_ID,
        snapshot,
        Status::Pass,
        Severity::Error,
        json!({
            "min_total_chars": settings.content_hidden_min_total_chars,
            "min_hidden_chars": settings.content_hidden_min_hidden_chars,
            "max_hidden_share": settings.content_hidden_max_share,
        }),
    );
    let Some(tally) = extract_motion_opt(
        snapshot,
        &MotionSurfacePolicy {
            allowed_surfaces: &["browser"],
            unknown_surfaces: &[],
            unknown_surface_note: "",
            inapplicable_note:
                "content-hidden-at-rest requires live browser post-reveal measurement.",
            missing_note: "Post-reveal visibility tally is unavailable for content-hidden-at-rest.",
        },
        |motion| motion.visibility_tally.as_ref(),
        &mut result,
    ) else {
        return result;
    };

    if tally.hidden_chars > tally.total_chars {
        result.status = Status::Unknown;
        result
            .notes
            .push("Invalid visibility tally: hidden_chars exceeds total_chars.".into());
        return result;
    }

    if tally.unstarted_slider_chars > 0 {
        result.notes.push(format!(
            "Excluded {} UTF-16 characters inside unstarted slider containers.",
            tally.unstarted_slider_chars
        ));
    }

    let total = f64::from(tally.total_chars);
    let hidden = f64::from(tally.hidden_chars);
    let share = if tally.total_chars > 0 {
        hidden / total
    } else {
        0.0
    };
    result.inputs = json!({
        "hiddenChars": tally.hidden_chars,
        "totalChars": tally.total_chars,
        "excludedChars": tally.excluded_chars,
        "unstartedSliderChars": tally.unstarted_slider_chars,
    });

    if tally.total_chars >= settings.content_hidden_min_total_chars
        && tally.hidden_chars >= settings.content_hidden_min_hidden_chars
        && share > settings.content_hidden_max_share
    {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Share is in 0.0..=1.0 so rounded percent fits in u32"
        )]
        let percent = ((share * 100.0) + 0.5).floor() as u32;
        let sample = tally
            .hidden_samples
            .first()
            .map(|text| utf16_prefix(text.trim(), 40))
            .filter(|text| !text.is_empty());
        let suffix = sample
            .as_deref()
            .map_or_else(String::new, |text| format!(" (e.g. \"{text}\")"));
        result.status = Status::Fail;
        result.severity = Severity::Error;
        result.findings.push(Finding {
            check: CONTENT_HIDDEN_AT_REST_ID.into(),
            severity: Severity::Error,
            message: format!(
                "{percent}% of page text ({} of {} chars) stays at opacity 0 / visibility hidden after reveal handlers ran{suffix}",
                tally.hidden_chars, tally.total_chars,
            ),
            selector: None,
            target_identity: snapshot.target.clone(),
            file: None,
            line: 0,
            snippet: sample,
            values: json!({
                "hiddenChars": tally.hidden_chars,
                "totalChars": tally.total_chars,
                "percent": percent,
            }),
            advisory: false,
        });
    }

    result
}
