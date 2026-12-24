//! Evaluators for the four design-system token drift rules.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::shared::paint::RgbaColor;
use crate::shared::tokens::parser::{
    contains_var_ci, extract_radius_tokens, is_font_size_literal, parse_clamp_args,
    parse_design_color, primary_font, resolve_length_px, strip_important_tail, DesignSystemRecord,
    GENERIC_FONTS,
};
use crate::shared::{
    collapse_whitespace_trimmed, CheckResult, Finding, RuleSettings, Severity, Snapshot, Status,
};

pub(crate) const DESIGN_SYSTEM_FONT_ID: &str = "design-system-font";
pub(crate) const DESIGN_SYSTEM_FONT_SIZE_ID: &str = "design-system-font-size";
pub(crate) const DESIGN_SYSTEM_COLOR_ID: &str = "design-system-color";
pub(crate) const DESIGN_SYSTEM_RADIUS_ID: &str = "design-system-radius";

/// One font stack or Google Fonts declaration sampled for `design-system-font`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct FontTokenSample {
    /// Raw font-family stack or Google Fonts family name.
    pub font_family: String,
    /// Declaration context label (for example `"font-family"`, `"fontFamily"`, or `"Google Fonts"`).
    pub context: String,
    /// Element selector when sampled from static HTML or a browser DOM.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Source file path, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// One-based source line number, when available.
    pub line: u32,
    /// Source line or declaration snippet, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

/// One literal font-size declaration sampled for `design-system-font-size`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct FontSizeTokenSample {
    /// Raw CSS, JavaScript, or Tailwind `text-[...]` font-size token.
    pub font_size: String,
    /// Declaration context label (for example `"font-size"`, `"fontSize"`, or `"text-[…] class"`).
    pub context: String,
    /// Source file path, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// One-based source line number, when available.
    pub line: u32,
    /// Source line snippet, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

/// One color or shadow-color declaration sampled for `design-system-color`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct ColorTokenSample {
    /// Raw literal or computed CSS color string.
    pub color: String,
    /// True when the color sits in a `box-shadow` or `text-shadow` declaration.
    pub is_shadow: bool,
    /// Property or role label (for example `"color"`, `"background"`, or `"box-shadow"`).
    pub context: String,
    /// Element selector when sampled from static HTML or a browser DOM.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Source file path, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// One-based source line number, when available.
    pub line: u32,
    /// Source line or declaration snippet, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

/// One border-radius declaration sampled for `design-system-radius`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct RadiusTokenSample {
    /// Raw literal or computed `border-radius` string.
    pub border_radius: String,
    /// Property context label (for example `"border-radius"` or `"borderRadius"`).
    pub context: String,
    /// Element selector when sampled from static HTML or a browser DOM.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Source file path, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// One-based source line number, when available.
    pub line: u32,
    /// Source line or declaration snippet, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

struct DesignContextPolicy<'a> {
    allowed_surfaces: &'a [&'a str],
    inapplicable_surface_note: &'a str,
    empty_allowlist_note: &'a str,
    missing_samples_note: &'a str,
}

fn extract_design_context<'a, T>(
    snapshot: &'a Snapshot,
    policy: &DesignContextPolicy<'_>,
    has_allowlist: impl FnOnce(&DesignSystemRecord) -> bool,
    get_samples: impl FnOnce(&'a super::DesignSystemObservation) -> Option<&'a [T]>,
    result: &mut CheckResult,
) -> Option<(&'a DesignSystemRecord, &'a [T])> {
    if !policy.allowed_surfaces.contains(&snapshot.surface.as_str()) {
        result.status = Status::NotApplicable;
        result.notes.push(policy.inapplicable_surface_note.into());
        return None;
    }
    let Some(obs) = snapshot.design_system.as_deref() else {
        result.status = Status::NotApplicable;
        result
            .notes
            .push("No DESIGN.md design system record exists for this target.".into());
        return None;
    };
    if let Some(reason) = &obs.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return None;
    }
    let Some(record) = obs.record.as_ref() else {
        result.status = Status::NotApplicable;
        result
            .notes
            .push("No DESIGN.md design system record exists for this target.".into());
        return None;
    };
    if !has_allowlist(record) {
        result.status = Status::NotApplicable;
        result.notes.push(policy.empty_allowlist_note.into());
        return None;
    }
    if record.md_newer_than_json {
        result.notes.push(
            "DESIGN.md is more than 1000 ms newer than its design.json sidecar; regenerate the sidecar."
                .into(),
        );
    }
    let Some(samples) = get_samples(obs) else {
        result.status = Status::Unknown;
        result.notes.push(policy.missing_samples_note.into());
        return None;
    };
    Some((record, samples))
}

pub(crate) fn evaluate_design_system_font(
    snapshot: &Snapshot,
    _settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        DESIGN_SYSTEM_FONT_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({}),
    );
    let Some((record, samples)) = extract_design_context(
        snapshot,
        &DesignContextPolicy {
            allowed_surfaces: &["server", "browser", "html"],
            inapplicable_surface_note:
                "design-system-font applies to server, html, and browser surfaces.",
            empty_allowlist_note: "DESIGN.md declares no typography fontFamily allowlist.",
            missing_samples_note: "Font token samples are unavailable for design-system-font.",
        },
        |rec| rec.has_fonts,
        |obs| obs.font_samples.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    result.inputs = json!({ "allowedFonts": record.allowed_fonts });
    for sample in samples {
        let primary = primary_font(&sample.font_family);
        if primary.is_empty()
            || GENERIC_FONTS.contains(&primary.as_str())
            || record.allowed_fonts.contains(&primary)
        {
            continue;
        }
        let context = if sample.context.is_empty() {
            "font-family"
        } else {
            sample.context.as_str()
        };
        let display = title_case_ascii_words(&primary);
        result.findings.push(Finding {
            check: DESIGN_SYSTEM_FONT_ID.into(),
            severity: Severity::Warning,
            message: format!("{context}: {display} is not declared in DESIGN.md typography"),
            selector: sample.selector.clone(),
            target_identity: sample
                .selector
                .clone()
                .or_else(|| sample.file.clone())
                .unwrap_or_else(|| snapshot.target.clone()),
            file: sample.file.clone(),
            line: sample.line,
            snippet: sample
                .snippet
                .clone()
                .or_else(|| Some(format!("{context}: {}", sample.font_family.trim()))),
            values: json!({
                "family": primary,
                "allowed": record.allowed_fonts,
            }),
            advisory: false,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }
    result
}

pub(crate) fn evaluate_design_system_font_size(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        DESIGN_SYSTEM_FONT_SIZE_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({ "tolerancePx": settings.design_system_font_size_tolerance_px }),
    );
    let Some((record, samples)) = extract_design_context(
        snapshot,
        &DesignContextPolicy {
            allowed_surfaces: &["server"],
            inapplicable_surface_note:
                "design-system-font-size runs on source scans (server surface) only.",
            empty_allowlist_note: "DESIGN.md declares no non-fluid font-size ramp steps.",
            missing_samples_note:
                "Font-size token samples are unavailable for design-system-font-size.",
        },
        |rec| rec.has_font_sizes,
        |obs| obs.font_size_samples.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let ramp_px: Vec<f64> = record.allowed_font_sizes.iter().map(|s| s.px).collect();
    result.inputs = json!({
        "tolerancePx": settings.design_system_font_size_tolerance_px,
        "rampPx": ramp_px,
    });

    for sample in samples {
        evaluate_font_size_sample(snapshot, sample, record, &ramp_px, settings, &mut result);
    }

    if !result.findings.is_empty() {
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
    }
    result
}

fn evaluate_font_size_sample(
    snapshot: &Snapshot,
    sample: &FontSizeTokenSample,
    record: &DesignSystemRecord,
    ramp_px: &[f64],
    settings: &RuleSettings,
    result: &mut CheckResult,
) {
    let token = sample.font_size.trim();
    let cleaned = strip_important_tail(token).to_ascii_lowercase();
    let context = if sample.context.is_empty() {
        "font-size"
    } else {
        sample.context.as_str()
    };
    let identity = sample
        .file
        .clone()
        .unwrap_or_else(|| snapshot.target.clone());
    let snippet = sample
        .snippet
        .clone()
        .or_else(|| Some(format!("{context}: {token}")));
    if let Some(args) = parse_clamp_args(&cleaned) {
        let off: Vec<String> = [args[0].clone(), args[2].clone()]
            .into_iter()
            .filter(|endpoint| {
                font_size_step_off_ramp(
                    endpoint,
                    record,
                    settings.design_system_font_size_tolerance_px,
                )
            })
            .collect();
        if !off.is_empty() {
            let plural = if off.len() > 1 { "s" } else { "" };
            result.findings.push(Finding {
                check: DESIGN_SYSTEM_FONT_SIZE_ID.into(),
                severity: Severity::Advisory,
                message: format!(
                    "{context}: {token} has fluid endpoint{plural} {} off the DESIGN.md type ramp",
                    off.join(" and ")
                ),
                selector: None,
                target_identity: identity,
                file: sample.file.clone(),
                line: sample.line,
                snippet,
                values: json!({
                    "offEndpoints": off,
                    "rampPx": ramp_px,
                }),
                advisory: true,
            });
        }
        return;
    }
    if font_size_step_off_ramp(
        &cleaned,
        record,
        settings.design_system_font_size_tolerance_px,
    ) {
        let px = resolve_length_px(&cleaned, 16.0);
        result.findings.push(Finding {
            check: DESIGN_SYSTEM_FONT_SIZE_ID.into(),
            severity: Severity::Advisory,
            message: format!("{context}: {token} is off the DESIGN.md type ramp"),
            selector: None,
            target_identity: identity,
            file: sample.file.clone(),
            line: sample.line,
            snippet,
            values: json!({
                "sizePx": px,
                "rampPx": ramp_px,
            }),
            advisory: true,
        });
    }
}

fn font_size_step_off_ramp(raw: &str, record: &DesignSystemRecord, tolerance_px: f64) -> bool {
    let text = raw.trim().to_ascii_lowercase();
    if !is_font_size_literal(&text) {
        return false;
    }
    let Some(px) = resolve_length_px(&text, 16.0) else {
        return false;
    };
    if !px.is_finite() || px <= 0.0 {
        return false;
    }
    !record
        .allowed_font_sizes
        .iter()
        .any(|entry| (entry.px - px).abs() <= tolerance_px)
}

pub(crate) fn evaluate_design_system_color(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        DESIGN_SYSTEM_COLOR_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "channelTolerance": settings.design_system_color_channel_tolerance,
            "shadowAlphaTolerance": settings.design_system_shadow_alpha_tolerance,
        }),
    );
    let Some((record, samples)) = extract_design_context(
        snapshot,
        &DesignContextPolicy {
            allowed_surfaces: &["server", "browser", "html"],
            inapplicable_surface_note:
                "design-system-color applies to server, html, and browser surfaces.",
            empty_allowlist_note: "DESIGN.md and sidecar declare no color allowlist.",
            missing_samples_note: "Color token samples are unavailable for design-system-color.",
        },
        |rec| rec.has_colors,
        |obs| obs.color_samples.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    for sample in samples {
        let label = collapse_whitespace_trimmed(&sample.color);
        let lower = label.to_ascii_lowercase();
        if lower.is_empty()
            || matches!(
                lower.as_str(),
                "transparent" | "currentcolor" | "inherit" | "initial"
            )
            || contains_var_ci(&lower)
        {
            continue;
        }
        let Some(parsed) = parse_design_color(&lower) else {
            continue;
        };
        if parsed.alpha_or_one() <= settings.design_system_color_min_alpha {
            continue;
        }
        let in_palette = record.allowed_colors.iter().any(|entry| {
            colors_close(
                parsed,
                entry.color,
                settings.design_system_color_channel_tolerance,
            )
        });
        if in_palette {
            continue;
        }
        if sample.is_shadow
            && record.allowed_shadow_colors.iter().any(|entry| {
                colors_close(
                    parsed,
                    *entry,
                    settings.design_system_color_channel_tolerance,
                ) && (parsed.alpha_or_one() - entry.alpha_or_one()).abs()
                    <= settings.design_system_shadow_alpha_tolerance + 1e-9
            })
        {
            continue;
        }
        let min_delta = record
            .allowed_colors
            .iter()
            .map(|entry| max_channel_delta(parsed, entry.color))
            .fold(f64::INFINITY, f64::min);
        result.findings.push(Finding {
            check: DESIGN_SYSTEM_COLOR_ID.into(),
            severity: Severity::Advisory,
            message: format!("Undocumented color {label} is outside DESIGN.md colors"),
            selector: sample.selector.clone(),
            target_identity: sample
                .selector
                .clone()
                .or_else(|| sample.file.clone())
                .unwrap_or_else(|| snapshot.target.clone()),
            file: sample.file.clone(),
            line: sample.line,
            snippet: sample.snippet.clone().or_else(|| Some(label.clone())),
            values: json!({
                "color": label,
                "isShadow": sample.is_shadow,
                "channelDelta": if min_delta.is_finite() { json!(min_delta) } else { json!(null) },
            }),
            advisory: true,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
    }
    result
}

pub(crate) fn evaluate_design_system_radius(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        DESIGN_SYSTEM_RADIUS_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "tolerancePx": settings.design_system_radius_tolerance_px,
            "pillRadiusPx": settings.design_system_pill_radius_px,
        }),
    );
    let Some((record, samples)) = extract_design_context(
        snapshot,
        &DesignContextPolicy {
            allowed_surfaces: &["server", "browser", "html"],
            inapplicable_surface_note:
                "design-system-radius applies to server, html, and browser surfaces.",
            empty_allowlist_note: "DESIGN.md and sidecar declare no border-radius allowlist.",
            missing_samples_note: "Radius token samples are unavailable for design-system-radius.",
        },
        |rec| rec.has_radii,
        |obs| obs.radius_samples.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let allowed_px: Vec<f64> = record.allowed_radii.iter().map(|entry| entry.px).collect();
    result.inputs = json!({
        "allowedPx": allowed_px,
        "hasPillRadius": record.has_pill_radius,
        "tolerancePx": settings.design_system_radius_tolerance_px,
    });

    for sample in samples {
        let context = if sample.context.is_empty() {
            "border-radius"
        } else {
            sample.context.as_str()
        };
        for token in extract_radius_tokens(&sample.border_radius) {
            if is_allowed_radius_token(&token, record, settings) {
                continue;
            }
            let px = resolve_length_px(&token, 16.0);
            result.findings.push(Finding {
                check: DESIGN_SYSTEM_RADIUS_ID.into(),
                severity: Severity::Advisory,
                message: format!("{context}: {token} is outside the DESIGN.md rounded scale"),
                selector: sample.selector.clone(),
                target_identity: sample
                    .selector
                    .clone()
                    .or_else(|| sample.file.clone())
                    .unwrap_or_else(|| snapshot.target.clone()),
                file: sample.file.clone(),
                line: sample.line,
                snippet: sample
                    .snippet
                    .clone()
                    .or_else(|| Some(format!("{context}: {token}"))),
                values: json!({
                    "radiusPx": px,
                    "token": token,
                    "allowedPx": allowed_px,
                }),
                advisory: true,
            });
        }
    }

    if !result.findings.is_empty() {
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
    }
    result
}

fn is_allowed_radius_token(
    token: &str,
    record: &DesignSystemRecord,
    settings: &RuleSettings,
) -> bool {
    let lower = token.trim().to_ascii_lowercase();
    if lower.is_empty()
        || matches!(lower.as_str(), "0" | "none" | "initial" | "inherit")
        || contains_var_ci(&lower)
        || lower.contains('%')
    {
        return true;
    }
    let Some(px) = resolve_length_px(&lower, 16.0) else {
        return true;
    };
    if !px.is_finite() || px <= settings.design_system_radius_tolerance_px {
        return true;
    }
    if record.has_pill_radius && px >= settings.design_system_pill_radius_px {
        return true;
    }
    record
        .allowed_radii
        .iter()
        .any(|entry| (entry.px - px).abs() <= settings.design_system_radius_tolerance_px)
}

fn max_channel_delta(a: RgbaColor, b: RgbaColor) -> f64 {
    (a.r - b.r)
        .abs()
        .max((a.g - b.g).abs())
        .max((a.b - b.b).abs())
}

fn colors_close(a: RgbaColor, b: RgbaColor, tolerance: f64) -> bool {
    max_channel_delta(a, b) <= tolerance
}

fn title_case_ascii_words(input: &str) -> String {
    input
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
