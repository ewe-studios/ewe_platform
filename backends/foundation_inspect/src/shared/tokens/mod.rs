//! Shared `DESIGN.md` discovery, `design.json` sidecar parsing, and token drift rules.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

pub(super) mod discovery;
pub(super) mod parser;
pub(super) mod rules;

pub use discovery::{
    design_system_start_dir, find_design_root, is_monorepo_root, load_design_system,
    monorepo_owns_path, resolve_design_md_path, resolve_design_sidecar_path, DesignMdLocation,
    DesignRootLocation,
};
pub use parser::{
    build_design_system_record, extract_radius_tokens, normalize_font_name, parse_design_color,
    parse_frontmatter, parse_yaml_subset, primary_font, resolve_length_px, split_font_stack,
    AllowedColor, AllowedFontSize, AllowedRadius, DesignSystemRecord, GENERIC_FONTS,
};
pub use rules::{ColorTokenSample, FontSizeTokenSample, FontTokenSample, RadiusTokenSample};

use serde::{Deserialize, Serialize};

use crate::shared::{CheckResult, RuleSettings, Snapshot};

pub(crate) fn evaluate_token_rule(
    rule: &str,
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> Option<CheckResult> {
    let result = match rule {
        rules::DESIGN_SYSTEM_FONT_ID => rules::evaluate_design_system_font(snapshot, settings),
        rules::DESIGN_SYSTEM_FONT_SIZE_ID => {
            rules::evaluate_design_system_font_size(snapshot, settings)
        }
        rules::DESIGN_SYSTEM_COLOR_ID => rules::evaluate_design_system_color(snapshot, settings),
        rules::DESIGN_SYSTEM_RADIUS_ID => rules::evaluate_design_system_radius(snapshot, settings),
        _ => return None,
    };
    Some(result)
}

/// Design system record and sampled token declarations for one snapshot.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct DesignSystemObservation {
    /// Loaded `DESIGN.md` and optional `design.json` sidecar allowlists, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<DesignSystemRecord>,
    /// Sampled font-family stacks and Google Fonts declarations for `design-system-font`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_samples: Option<Vec<FontTokenSample>>,
    /// Sampled literal font sizes for `design-system-font-size`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size_samples: Option<Vec<FontSizeTokenSample>>,
    /// Sampled color and shadow-color declarations for `design-system-color`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_samples: Option<Vec<ColorTokenSample>>,
    /// Sampled border-radius declarations for `design-system-radius`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius_samples: Option<Vec<RadiusTokenSample>>,
    /// Reason why design-system observation stopped early or lacked context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated_reason: Option<String>,
}
