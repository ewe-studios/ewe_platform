//! OpenType and TrueType metadata inspection backed by `skrifa`.

use alloc::string::{String, ToString};
use skrifa::raw::tables::os2::SelectionFlags;
use skrifa::raw::types::{NameId, Tag};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, MetadataProvider};

use super::FontError;

/// Weight axis range reported for a static or variable font face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightRange {
    /// Minimum supported CSS weight (1.0..=1000.0).
    pub min: f32,
    /// Default CSS weight (1.0..=1000.0).
    pub default: f32,
    /// Maximum supported CSS weight (1.0..=1000.0).
    pub max: f32,
}

impl Default for WeightRange {
    fn default() -> Self {
        Self {
            min: 400.0,
            default: 400.0,
            max: 400.0,
        }
    }
}

/// Inspected OpenType metadata for one font face.
#[derive(Debug, Clone, PartialEq)]
pub struct FontMetadata {
    /// Typographic family name (name ID 16) with fallback to legacy family name (name ID 1).
    pub family: String,
    /// Typographic subfamily name (name ID 17) with fallback to legacy subfamily name (name ID 2).
    pub subfamily: Option<String>,
    /// Supported weight range from `fvar` `wght` axis or `OS/2` `usWeightClass`.
    pub weight: WeightRange,
    /// True when the face declares italic or oblique style in `OS/2`, `head`, or `fvar`.
    pub italic: bool,
    /// True when the `post` table marks the face as fixed-pitch monospace.
    pub monospace: bool,
    /// True when the face exposes an OpenType `fvar` variation table.
    pub is_variable: bool,
    /// Number of glyphs declared in `maxp`.
    pub glyph_count: u16,
}

/// Parse the first font in `data` and validate that it carries a `head` table.
fn parse_font(data: &[u8]) -> Result<FontRef<'_>, FontError> {
    let font = FontRef::from_index(data, 0).map_err(|err| FontError::InvalidFont(err.to_string()))?;
    font.head()
        .map_err(|err| FontError::InvalidFont(err.to_string()))?;
    Ok(font)
}

/// Read the first Unicode-encoded string for `id` (Unicode platform or Windows BMP/symbol).
fn font_name(font: &FontRef<'_>, id: NameId) -> Option<String> {
    let name = font.name().ok()?;
    name.name_record()
        .iter()
        .filter(|record| {
            record.name_id() == id
                && matches!((record.platform_id(), record.encoding_id()), (0, _) | (3, 0 | 1))
        })
        .find_map(|record| record.string(name.string_data()).ok())
        .map(|value| value.chars().collect())
}

/// Return the preferred family name of a raw TrueType or OpenType font.
///
/// Checks `TYPOGRAPHIC_FAMILY_NAME` (name ID 16) first, then falls back to
/// `FAMILY_NAME` (name ID 1).
///
/// # Errors
///
/// Returns [`FontError::InvalidFont`] when `data` is not a valid font or
/// [`FontError::MissingFamilyName`] when no Unicode family name exists.
pub fn parse_font_family(data: &[u8]) -> Result<String, FontError> {
    let font = parse_font(data)?;
    font_name(&font, NameId::TYPOGRAPHIC_FAMILY_NAME)
        .or_else(|| font_name(&font, NameId::FAMILY_NAME))
        .ok_or(FontError::MissingFamilyName)
}

/// Inspect family name, weight axis, italic flag, and monospace metadata from raw font bytes.
///
/// # Errors
///
/// Returns [`FontError::InvalidFont`] when `data` is not a valid font or
/// [`FontError::MissingFamilyName`] when no Unicode family name exists.
pub fn inspect_font_metadata(data: &[u8]) -> Result<FontMetadata, FontError> {
    let font = parse_font(data)?;
    let family = font_name(&font, NameId::TYPOGRAPHIC_FAMILY_NAME)
        .or_else(|| font_name(&font, NameId::FAMILY_NAME))
        .ok_or(FontError::MissingFamilyName)?;
    let subfamily = font_name(&font, NameId::TYPOGRAPHIC_SUBFAMILY_NAME)
        .or_else(|| font_name(&font, NameId::SUBFAMILY_NAME));

    let axes = font.axes();
    let is_variable = !axes.is_empty();

    let weight = if let Some(wght) = axes.get_by_tag(Tag::new(b"wght")) {
        WeightRange {
            min: wght.min_value().clamp(1.0, 1000.0),
            default: wght.default_value().clamp(1.0, 1000.0),
            max: wght.max_value().clamp(1.0, 1000.0),
        }
    } else if let Ok(os2) = font.os2() {
        let value = f32::from(os2.us_weight_class()).clamp(1.0, 1000.0);
        WeightRange {
            min: value,
            default: value,
            max: value,
        }
    } else {
        WeightRange::default()
    };

    let os2_italic = font.os2().is_ok_and(|os2| {
        let flags = os2.fs_selection();
        flags.contains(SelectionFlags::ITALIC) || flags.contains(SelectionFlags::OBLIQUE)
    });
    let head_italic = font
        .head()
        .is_ok_and(|head| head.mac_style().bits() & 0b10 != 0);
    let axis_italic = axes
        .get_by_tag(Tag::new(b"ital"))
        .is_some_and(|axis| axis.default_value() > 0.0)
        || axes
            .get_by_tag(Tag::new(b"slnt"))
            .is_some_and(|axis| axis.default_value().abs() > f32::EPSILON);

    let monospace = font.post().is_ok_and(|post| post.is_fixed_pitch() != 0);

    let glyph_count = font.maxp().map_or(0, |maxp| maxp.num_glyphs());

    Ok(FontMetadata {
        family,
        subfamily,
        weight,
        italic: os2_italic || head_italic || axis_italic,
        monospace,
        is_variable,
        glyph_count,
    })
}
