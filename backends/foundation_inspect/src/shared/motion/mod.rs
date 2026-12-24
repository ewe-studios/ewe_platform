//! Shared motion, load state, rest visibility, and runtime error models and rules.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

pub(super) mod animation;
pub(super) mod runtime;

pub use animation::{
    bounce_names_only_pulse, is_cursor_glyph, is_round_dot_radius, parse_cubic_beziers,
    CaretCandidate, KeyframeBehaviorSummary, MarqueeLoopCandidate, MotionSample, SAFE_TAGS,
};
pub use runtime::{
    ad_tech_vendor, decode_react_invariant, image_source_is_missing, media_play_interrupted,
    names_image_source, react_recoverable_hydration_error, HiddenRootScrollProbe,
    ImageSourceCandidate, PageScriptErrorEvent, RevealVisibilityTally,
};

use serde::{Deserialize, Serialize};

use crate::shared::{CheckResult, RuleSettings, Snapshot, Status};

pub(crate) fn evaluate_motion_rule(
    rule: &str,
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> Option<CheckResult> {
    let result = match rule {
        animation::BOUNCE_EASING_ID => animation::evaluate_bounce_easing(snapshot, settings),
        animation::PULSING_DOT_ID => animation::evaluate_pulsing_dot(snapshot, settings),
        animation::BLINKING_CURSOR_ID => animation::evaluate_blinking_cursor(snapshot, settings),
        animation::MARQUEE_ID => animation::evaluate_marquee(snapshot, settings),
        runtime::BROKEN_IMAGE_ID => runtime::evaluate_broken_image(snapshot, settings),
        runtime::SCRIPT_ERROR_ID => runtime::evaluate_script_error(snapshot, settings),
        runtime::CONTENT_HIDDEN_AT_REST_ID => {
            runtime::evaluate_content_hidden_at_rest(snapshot, settings)
        }
        _ => return None,
    };
    Some(result)
}

/// Motion, asset loading, runtime error, and rest visibility observations for one snapshot.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct MotionObservation {
    /// Element and style motion samples for `bounce-easing` and `pulsing-dot`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motion_samples: Option<Vec<MotionSample>>,
    /// Keyframe behavior summaries indexed by authored `@keyframes` name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keyframes: Vec<KeyframeBehaviorSummary>,
    /// Live browser caret candidates for `blinking-cursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caret_candidates: Option<Vec<CaretCandidate>>,
    /// Marquee tag and infinite horizontal loop candidates for `marquee`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marquee_candidates: Option<Vec<MarqueeLoopCandidate>>,
    /// Static `<img>` tag candidates for `broken-image`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_candidates: Option<Vec<ImageSourceCandidate>>,
    /// Uncaught browser script errors collected during load for `script-error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script_errors: Option<Vec<PageScriptErrorEvent>>,
    /// Post-reveal text visibility tally for `content-hidden-at-rest`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility_tally: Option<RevealVisibilityTally>,
    /// Reason why motion or runtime capture stopped early or lacked context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated_reason: Option<String>,
}

pub(super) struct MotionSurfacePolicy<'a> {
    pub allowed_surfaces: &'a [&'a str],
    pub unknown_surfaces: &'a [&'a str],
    pub unknown_surface_note: &'a str,
    pub inapplicable_note: &'a str,
    pub missing_note: &'a str,
}

pub(super) fn extract_motion_slice<'a, T>(
    snapshot: &'a Snapshot,
    policy: &MotionSurfacePolicy<'_>,
    getter: impl FnOnce(&'a MotionObservation) -> Option<&'a [T]>,
    result: &mut CheckResult,
) -> Option<&'a [T]> {
    if policy.unknown_surfaces.contains(&snapshot.surface.as_str()) {
        result.status = Status::Unknown;
        result.notes.push(policy.unknown_surface_note.into());
        return None;
    }
    if !policy.allowed_surfaces.contains(&snapshot.surface.as_str()) {
        result.status = Status::NotApplicable;
        result.notes.push(policy.inapplicable_note.into());
        return None;
    }
    let Some(motion) = snapshot.motion.as_deref() else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Motion and runtime observations are unavailable.".into());
        return None;
    };
    if let Some(reason) = &motion.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return None;
    }
    let Some(samples) = getter(motion) else {
        result.status = Status::Unknown;
        result.notes.push(policy.missing_note.into());
        return None;
    };
    Some(samples)
}

pub(super) fn extract_motion_opt<'a, T>(
    snapshot: &'a Snapshot,
    policy: &MotionSurfacePolicy<'_>,
    getter: impl FnOnce(&'a MotionObservation) -> Option<&'a T>,
    result: &mut CheckResult,
) -> Option<&'a T> {
    if policy.unknown_surfaces.contains(&snapshot.surface.as_str()) {
        result.status = Status::Unknown;
        result.notes.push(policy.unknown_surface_note.into());
        return None;
    }
    if !policy.allowed_surfaces.contains(&snapshot.surface.as_str()) {
        result.status = Status::NotApplicable;
        result.notes.push(policy.inapplicable_note.into());
        return None;
    }
    let Some(motion) = snapshot.motion.as_deref() else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Motion and runtime observations are unavailable.".into());
        return None;
    };
    if let Some(reason) = &motion.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return None;
    }
    let Some(value) = getter(motion) else {
        result.status = Status::Unknown;
        result.notes.push(policy.missing_note.into());
        return None;
    };
    Some(value)
}

pub(super) fn format_num(value: f64) -> String {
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
