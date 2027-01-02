//! Keep the current form color separate from the open picker draft.

use super::{RgbColor, FOCUS_ON_UPDATE_CLASS};
use crate::shared::slider::SliderRange;
use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::num::NonZeroU32;
use foundation_ui_traits::{Html, HtmlText};

use super::super::{overlays::Popover, visuals::Icon, Button, Slider, Tab, TextInput};

const KIT_FEATURED_SWATCHES: [ColorSwatch; 11] = [
    ColorSwatch::themed(RgbColor::new(0x00dc_2626), RgbColor::new(0x00f8_7171)),
    ColorSwatch::themed(RgbColor::new(0x00f8_7171), RgbColor::new(0x00fc_a5a5)),
    ColorSwatch::themed(RgbColor::new(0x0025_63eb), RgbColor::new(0x0060_a5fa)),
    ColorSwatch::themed(RgbColor::new(0x0060_a5fa), RgbColor::new(0x0093_c5fd)),
    ColorSwatch::themed(RgbColor::new(0x0016_a34a), RgbColor::new(0x004a_de80)),
    ColorSwatch::themed(RgbColor::new(0x004a_de80), RgbColor::new(0x0086_efac)),
    ColorSwatch::themed(RgbColor::new(0x00ca_8a04), RgbColor::new(0x00fa_cc15)),
    ColorSwatch::themed(RgbColor::new(0x00fa_cc15), RgbColor::new(0x00fd_e047)),
    ColorSwatch::themed(RgbColor::new(0x0008_91b2), RgbColor::new(0x0022_d3ee)),
    ColorSwatch::themed(RgbColor::new(0x0022_d3ee), RgbColor::new(0x0067_e8f9)),
    ColorSwatch::themed(RgbColor::new(0x0093_33ea), RgbColor::new(0x00c0_84fc)),
];

const STONE_SHADES: [RgbColor; 11] = [
    RgbColor::new(0x000c_0a09),
    RgbColor::new(0x001c_1917),
    RgbColor::new(0x0029_2524),
    RgbColor::new(0x0044_403c),
    RgbColor::new(0x0057_534e),
    RgbColor::new(0x0078_716c),
    RgbColor::new(0x00a8_a29e),
    RgbColor::new(0x00d6_d3d1),
    RgbColor::new(0x00e7_e5e4),
    RgbColor::new(0x00f5_f5f4),
    RgbColor::new(0x00fa_faf9),
];

const RED_SHADES: [RgbColor; 11] = [
    RgbColor::new(0x0045_0a0a),
    RgbColor::new(0x007f_1d1d),
    RgbColor::new(0x0099_1b1b),
    RgbColor::new(0x00b9_1c1c),
    RgbColor::new(0x00dc_2626),
    RgbColor::new(0x00ef_4444),
    RgbColor::new(0x00f8_7171),
    RgbColor::new(0x00fc_a5a5),
    RgbColor::new(0x00fe_caca),
    RgbColor::new(0x00fe_e2e2),
    RgbColor::new(0x00fe_f2f2),
];

const ORANGE_SHADES: [RgbColor; 11] = [
    RgbColor::new(0x0043_1407),
    RgbColor::new(0x007c_2d12),
    RgbColor::new(0x009a_3412),
    RgbColor::new(0x00c2_410c),
    RgbColor::new(0x00ea_580c),
    RgbColor::new(0x00f9_7316),
    RgbColor::new(0x00fb_923c),
    RgbColor::new(0x00fd_ba74),
    RgbColor::new(0x00fe_d7aa),
    RgbColor::new(0x00ff_edd5),
    RgbColor::new(0x00ff_f7ed),
];

const YELLOW_SHADES: [RgbColor; 11] = [
    RgbColor::new(0x0042_2006),
    RgbColor::new(0x0071_3f12),
    RgbColor::new(0x0085_4d0e),
    RgbColor::new(0x00a1_6207),
    RgbColor::new(0x00ca_8a04),
    RgbColor::new(0x00ea_b308),
    RgbColor::new(0x00fa_cc15),
    RgbColor::new(0x00fd_e047),
    RgbColor::new(0x00fe_f08a),
    RgbColor::new(0x00fe_f9c3),
    RgbColor::new(0x00fe_fce8),
];

const GREEN_SHADES: [RgbColor; 11] = [
    RgbColor::new(0x0005_2e16),
    RgbColor::new(0x0014_532d),
    RgbColor::new(0x0016_6534),
    RgbColor::new(0x0015_803d),
    RgbColor::new(0x0016_a34a),
    RgbColor::new(0x0022_c55e),
    RgbColor::new(0x004a_de80),
    RgbColor::new(0x0086_efac),
    RgbColor::new(0x00bb_f7d0),
    RgbColor::new(0x00dc_fce7),
    RgbColor::new(0x00f0_fdf4),
];

const CYAN_SHADES: [RgbColor; 11] = [
    RgbColor::new(0x0008_3344),
    RgbColor::new(0x0016_4e63),
    RgbColor::new(0x0015_5e75),
    RgbColor::new(0x000e_7490),
    RgbColor::new(0x0008_91b2),
    RgbColor::new(0x0006_b6d4),
    RgbColor::new(0x0022_d3ee),
    RgbColor::new(0x0067_e8f9),
    RgbColor::new(0x00a5_f3fc),
    RgbColor::new(0x00cf_fafe),
    RgbColor::new(0x00ec_feff),
];

const BLUE_SHADES: [RgbColor; 11] = [
    RgbColor::new(0x0017_2554),
    RgbColor::new(0x001e_3a8a),
    RgbColor::new(0x001e_40af),
    RgbColor::new(0x001d_4ed8),
    RgbColor::new(0x0025_63eb),
    RgbColor::new(0x003b_82f6),
    RgbColor::new(0x0060_a5fa),
    RgbColor::new(0x0093_c5fd),
    RgbColor::new(0x00bf_dbfe),
    RgbColor::new(0x00db_eafe),
    RgbColor::new(0x00ef_f6ff),
];

const PURPLE_SHADES: [RgbColor; 11] = [
    RgbColor::new(0x003b_0764),
    RgbColor::new(0x0058_1c87),
    RgbColor::new(0x006b_21a8),
    RgbColor::new(0x007e_22ce),
    RgbColor::new(0x0093_33ea),
    RgbColor::new(0x00a8_55f7),
    RgbColor::new(0x00c0_84fc),
    RgbColor::new(0x00d8_b4fe),
    RgbColor::new(0x00e9_d5ff),
    RgbColor::new(0x00f3_e8ff),
    RgbColor::new(0x00fa_f5ff),
];

const PINK_SHADES: [RgbColor; 11] = [
    RgbColor::new(0x0050_0724),
    RgbColor::new(0x0083_1843),
    RgbColor::new(0x009d_174d),
    RgbColor::new(0x00be_185d),
    RgbColor::new(0x00db_2777),
    RgbColor::new(0x00ec_4899),
    RgbColor::new(0x00f4_72b6),
    RgbColor::new(0x00f9_a8d4),
    RgbColor::new(0x00fb_cfe8),
    RgbColor::new(0x00fc_e7f3),
    RgbColor::new(0x00fd_f2f8),
];

const KIT_SHADE_ROWS: [ColorSwatchRow<'static>; 9] = [
    ColorSwatchRow {
        name: "stone",
        colors: &STONE_SHADES,
    },
    ColorSwatchRow {
        name: "red",
        colors: &RED_SHADES,
    },
    ColorSwatchRow {
        name: "orange",
        colors: &ORANGE_SHADES,
    },
    ColorSwatchRow {
        name: "yellow",
        colors: &YELLOW_SHADES,
    },
    ColorSwatchRow {
        name: "green",
        colors: &GREEN_SHADES,
    },
    ColorSwatchRow {
        name: "cyan",
        colors: &CYAN_SHADES,
    },
    ColorSwatchRow {
        name: "blue",
        colors: &BLUE_SHADES,
    },
    ColorSwatchRow {
        name: "purple",
        colors: &PURPLE_SHADES,
    },
    ColorSwatchRow {
        name: "pink",
        colors: &PINK_SHADES,
    },
];

/// A hue in degrees and three percentages for saturation, lightness and alpha.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ColorChannels {
    /// The hue angle in degrees.
    pub hue: u32,
    /// The saturation percentage.
    pub saturation: u32,
    /// The lightness percentage.
    pub lightness: u32,
    /// The opacity percentage.
    pub alpha: u32,
}

impl ColorChannels {
    pub(super) fn from_rgb(color: RgbColor) -> Self {
        let [_, r, g, b] = color.as_u32().to_be_bytes().map(i32::from);
        let high = r.max(g).max(b);
        let low = r.min(g).min(b);
        let range = high - low;
        let sum = high + low;
        let round = |value: i32, divisor: i32| {
            u32::try_from((value + divisor / 2) / divisor)
                .expect("A color channel cannot be negative")
        };
        let (hue, saturation) = if range == 0 {
            (0, 0)
        } else {
            let sector = if high == r {
                g - b
            } else if high == g {
                b - r + 2 * range
            } else {
                r - g + 4 * range
            };
            (
                round(60 * sector.rem_euclid(6 * range), range),
                round(100 * range, 255 - (sum - 255).abs()),
            )
        };
        Self {
            hue,
            saturation,
            lightness: round(100 * sum, 510),
            alpha: 100,
        }
    }

    fn rgb(self) -> Option<RgbColor> {
        if self.hue > 360 || self.saturation > 100 || self.lightness > 100 || self.alpha > 100 {
            return None;
        }
        // Calculate each channel in hundredths of a percent, then round to one byte.
        let chroma = (100 - (2 * self.lightness).abs_diff(100)) * self.saturation;
        let base = (200 * self.lightness - chroma) * 30;
        let middle = chroma * (60 - (self.hue % 120).abs_diff(60));
        let full = 60 * chroma;
        let [r, g, b] = match self.hue / 60 {
            1 => [middle, full, 0],
            2 => [0, full, middle],
            3 => [0, middle, full],
            4 => [middle, 0, full],
            5 => [full, 0, middle],
            _ => [full, middle, 0],
        }
        .map(|v| ((base + v) * 255 + 300_000) / 600_000);
        Some(RgbColor::new((r << 16) | (g << 8) | b))
    }
}

/// Size presets for color triggers and select fields.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ColorPickerSize {
    /// 20-pixel select field and 16-pixel card trigger.
    XSmall,
    /// 24-pixel select field and 20-pixel card trigger.
    Small,
    /// 32-pixel select field and 32-pixel card trigger.
    #[default]
    Medium,
    /// 44-pixel select field and 44-pixel card trigger.
    Large,
}

impl ColorPickerSize {
    /// Return the visible size label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    /// Return the command key suffix for this size.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::XSmall => "size-xs",
            Self::Small => "size-sm",
            Self::Medium => "size-md",
            Self::Large => "size-lg",
        }
    }

    /// Return all size presets in display order.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [Self::XSmall, Self::Small, Self::Medium, Self::Large]
    }

    /// Match a command key such as `"size-md"` to its size preset.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "size-xs" => Some(Self::XSmall),
            "size-sm" => Some(Self::Small),
            "size-md" => Some(Self::Medium),
            "size-lg" => Some(Self::Large),
            _ => None,
        }
    }

    /// Return the square trigger side length in logical pixels.
    #[must_use]
    pub const fn trigger_side(self) -> u8 {
        match self {
            Self::XSmall => 16,
            Self::Small => 20,
            Self::Medium => 32,
            Self::Large => 44,
        }
    }

    /// Return the select field height in logical pixels.
    #[must_use]
    pub const fn field_height(self) -> u8 {
        match self {
            Self::XSmall => 20,
            Self::Small => 24,
            Self::Medium => 32,
            Self::Large => 44,
        }
    }

    /// Return the select swatch side length in logical pixels.
    #[must_use]
    pub const fn swatch_side(self) -> u8 {
        match self {
            Self::XSmall => 12,
            Self::Small => 14,
            Self::Medium => 16,
            Self::Large => 20,
        }
    }
}

/// Active tab inside a desktop color picker panel.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ColorPickerTab {
    /// Swatch grid view.
    #[default]
    Palette,
    /// Hue, saturation, lightness, and alpha (HSLA) sliders view.
    Hsla,
}

/// Selectable swatch with an optional dark-theme counterpart.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ColorSwatch {
    /// Default and light-theme color value.
    pub color: RgbColor,
    /// Optional dark-theme color value.
    pub dark: Option<RgbColor>,
}

impl ColorSwatch {
    /// Create a single-theme swatch.
    #[must_use]
    pub const fn new(color: RgbColor) -> Self {
        Self { color, dark: None }
    }

    /// Create a swatch pair with light and dark colors.
    #[must_use]
    pub const fn themed(light: RgbColor, dark: RgbColor) -> Self {
        Self {
            color: light,
            dark: Some(dark),
        }
    }
}

/// Named row of shade swatches in a palette grid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ColorSwatchRow<'a> {
    /// Row identifier suffix.
    pub name: &'a str,
    /// Ordered shade colors in this row.
    pub colors: &'a [RgbColor],
}

/// Swatch grid definition with featured swatches and named shade rows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ColorPalette<'a> {
    /// Featured top swatches split after the eleventh item.
    pub featured: &'a [ColorSwatch],
    /// Named rows of shade swatches below the featured rows.
    pub rows: &'a [ColorSwatchRow<'a>],
}

impl<'a> ColorPalette<'a> {
    /// Create a palette from featured swatches and named shade rows.
    #[must_use]
    pub const fn new(featured: &'a [ColorSwatch], rows: &'a [ColorSwatchRow<'a>]) -> Self {
        Self { featured, rows }
    }

    /// Return the default Kit swatch palette.
    #[must_use]
    pub const fn kit() -> ColorPalette<'static> {
        ColorPalette {
            featured: &KIT_FEATURED_SWATCHES,
            rows: &KIT_SHADE_ROWS,
        }
    }

    /// Resolve a named swatch value (`"{prefix}-swatch-{hex}"`, `"{prefix}-swatch-{hex}/dark"`, or `"{prefix}-shade-{hex}"`).
    #[must_use]
    pub fn resolve_swatch(&self, prefix: &str, name: &str) -> Option<RgbColor> {
        if let Some(id) = name.strip_suffix("/dark") {
            let swatch_prefix = format!("{prefix}-swatch-");
            let digits = id.strip_prefix(&swatch_prefix)?;
            let parsed = parse_hex_six(digits)?;
            return self
                .featured
                .iter()
                .find(|swatch| swatch.color == parsed)
                .and_then(|swatch| swatch.dark);
        }
        let rest = name
            .strip_prefix(prefix)
            .and_then(|suffix| suffix.strip_prefix('-'))?;
        let (kind, digits) = rest.split_once('-')?;
        let parsed = parse_hex_six(digits)?;
        match kind {
            "shade" => self
                .rows
                .iter()
                .any(|row| row.colors.contains(&parsed))
                .then_some(parsed),
            "swatch" => self
                .featured
                .iter()
                .any(|swatch| swatch.color == parsed)
                .then_some(parsed),
            _ => None,
        }
    }

    /// Render the swatch grid with featured rows and named shade rows.
    #[must_use]
    pub fn render(
        &self,
        prefix: &str,
        action: impl Into<Cow<'static, str>>,
        attach_state: bool,
    ) -> Html {
        let action = action.into();
        let mut grid = Html::view_element(
            "Stack",
            vec![
                ("width".into(), "260".into()),
                ("spacing".into(), "4".into()),
            ],
            false,
        );
        let featured_limit = self.featured.len().min(11);
        if featured_limit > 0 {
            grid.children.push(render_swatch_row(
                prefix,
                "featured",
                "swatch",
                &self.featured[..featured_limit],
                &action,
                attach_state,
            ));
        }
        if self.featured.len() > 11 {
            grid.children.push(render_swatch_row(
                prefix,
                "last",
                "swatch",
                &self.featured[11..],
                &action,
                attach_state,
            ));
        }
        if !self.rows.is_empty() {
            let mut shades = Html::view_element(
                "Stack",
                vec![
                    ("class".into(), "picker-rule picker-grid".into()),
                    ("spacing".into(), "4".into()),
                ],
                false,
            );
            for row in self.rows {
                let row_swatches: Vec<ColorSwatch> =
                    row.colors.iter().copied().map(ColorSwatch::new).collect();
                shades.children.push(render_swatch_row(
                    prefix,
                    row.name,
                    "shade",
                    &row_swatches,
                    &action,
                    attach_state,
                ));
            }
            grid.children.push(shades);
        }
        grid
    }
}

impl Default for ColorPalette<'static> {
    fn default() -> Self {
        Self::kit()
    }
}

/// Accessible labels for the four HSLA channel sliders.
#[derive(Clone, Debug)]
pub struct ColorPickerChannelLabels {
    /// Label for the hue angle slider.
    pub hue: HtmlText,
    /// Label for the saturation percentage slider.
    pub saturation: HtmlText,
    /// Label for the lightness percentage slider.
    pub lightness: HtmlText,
    /// Label for the alpha opacity percentage slider.
    pub alpha: HtmlText,
}

impl Default for ColorPickerChannelLabels {
    fn default() -> Self {
        Self {
            hue: "Hue".into(),
            saturation: "Saturation".into(),
            lightness: "Lightness".into(),
            alpha: "Alpha".into(),
        }
    }
}

/// Text labels for a color picker preview card.
#[derive(Clone, Debug)]
pub struct ColorCardLabels {
    /// Primary title shown above the help text.
    pub title: HtmlText,
    /// Supporting description below the title.
    pub help: HtmlText,
    /// Footer caption beside the committed hex code.
    pub selected: HtmlText,
    /// Placeholder text when no color is committed.
    pub placeholder: HtmlText,
}

/// Presentation options for rendering a framed color select trigger.
#[derive(Clone, Debug)]
pub struct ColorSelectOptions {
    /// Control size preset.
    pub size: ColorPickerSize,
    /// Placeholder text shown when no color is committed.
    pub placeholder: HtmlText,
    /// Asset key for the trailing chevron icon.
    pub caret_asset: HtmlText,
    /// Attach signed view state to the trigger action.
    pub attach_state: bool,
    /// Enable trigger activation when true.
    pub enabled: bool,
    /// Optional utility classes appended to the outer trigger wrapper.
    pub wrap_class: Option<Cow<'static, str>>,
    /// Optional utility classes appended to the trigger button.
    pub trigger_class: Option<Cow<'static, str>>,
    /// Optional utility classes appended to the trigger value text.
    pub value_class: Option<Cow<'static, str>>,
}

impl Default for ColorSelectOptions {
    fn default() -> Self {
        Self {
            size: ColorPickerSize::Medium,
            placeholder: "Pick a color".into(),
            caret_asset: "/explorer-media/chevron-down.svg".into(),
            attach_state: false,
            enabled: true,
            wrap_class: None,
            trigger_class: None,
            value_class: None,
        }
    }
}

/// Configuration for rendering a desktop color picker panel.
#[derive(Clone, Debug)]
pub struct ColorPickerPanelConfig<'a> {
    /// ID prefix for panel controls.
    pub prefix: Cow<'static, str>,
    /// Action string for swatch, slider, and hexadecimal input events.
    pub action: Cow<'static, str>,
    /// Attach signed view state to swatch button actions.
    pub attach_state: bool,
    /// Button definition for the Palette tab.
    pub palette_tab: Button,
    /// Button definition for the HSLA tab.
    pub hsla_tab: Button,
    /// Palette swatches rendered in the Palette tab.
    pub palette: ColorPalette<'a>,
    /// Accessible label for the hexadecimal text input.
    pub hex_label: HtmlText,
    /// Labels for the four HSLA channel sliders.
    pub channel_labels: ColorPickerChannelLabels,
}

impl<'a> ColorPickerPanelConfig<'a> {
    /// Create a panel configuration with the default Kit palette and English channel labels.
    #[must_use]
    pub fn new(
        prefix: impl Into<Cow<'static, str>>,
        action: impl Into<Cow<'static, str>>,
        palette_tab: Button,
        hsla_tab: Button,
    ) -> Self {
        Self {
            prefix: prefix.into(),
            action: action.into(),
            attach_state: false,
            palette_tab,
            hsla_tab,
            palette: ColorPalette::kit(),
            hex_label: "Hexadecimal color".into(),
            channel_labels: ColorPickerChannelLabels::default(),
        }
    }

    /// Attach signed view state to swatch button actions.
    #[must_use]
    pub const fn with_action_state(mut self, attach_state: bool) -> Self {
        self.attach_state = attach_state;
        self
    }

    /// Replace the palette rendered in the Palette tab.
    #[must_use]
    pub const fn with_palette(mut self, palette: ColorPalette<'a>) -> Self {
        self.palette = palette;
        self
    }

    /// Set the accessible label for the hexadecimal input.
    #[must_use]
    pub fn with_hex_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.hex_label = label.into();
        self
    }

    /// Set translated labels for the four HSLA channel sliders.
    #[must_use]
    pub fn with_channel_labels(mut self, labels: ColorPickerChannelLabels) -> Self {
        self.channel_labels = labels;
        self
    }
}

/// A color field can start empty. A preview never changes its saved value.
#[derive(Debug, Clone)]
pub struct ColorSelect {
    saved: Option<RgbColor>,
    alpha: u32,
    preview: Option<RgbColor>,
    draft: String,
    channels: ColorChannels,
}

impl ColorSelect {
    /// Start a picker with a saved color or an empty field.
    #[must_use]
    pub fn new(value: Option<RgbColor>) -> Self {
        let mut field = Self {
            saved: value,
            alpha: 100,
            preview: None,
            draft: String::new(),
            channels: ColorChannels::from_rgb(RgbColor::new(0)),
        };
        field.dismiss();
        field
    }

    /// Read the saved color, without any preview.
    #[must_use]
    pub const fn committed(&self) -> Option<RgbColor> {
        self.saved
    }

    /// Read the last valid draft color.
    #[must_use]
    pub const fn displayed(&self) -> Option<RgbColor> {
        self.preview
    }

    /// Read the edit text, including incomplete or invalid input.
    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }

    /// Return the current slider positions.
    #[must_use]
    pub const fn channels(&self) -> ColorChannels {
        self.channels
    }

    /// Read the saved opacity percentage.
    #[must_use]
    pub const fn opacity(&self) -> u32 {
        self.alpha
    }

    /// Restore the committed value when the picker closes.
    pub fn dismiss(&mut self) {
        self.preview = self.saved;
        self.channels = ColorChannels::from_rgb(self.saved.unwrap_or(RgbColor::new(0)));
        self.channels.alpha = self.alpha;
        self.draft = self.saved.map_or_else(String::new, |color| {
            color.to_uppercase_hex_with_alpha(self.alpha)
        });
    }

    /// Show a swatch until a click or another preview.
    pub fn preview(&mut self, value: RgbColor) {
        self.preview = Some(value);
        self.channels = ColorChannels::from_rgb(value);
        self.draft = value.to_uppercase_hex_with_alpha(self.channels.alpha);
    }

    /// Retain incomplete drafts without discarding the last valid preview.
    pub fn edit(&mut self, text: &str) {
        alloc::borrow::ToOwned::clone_into(text, &mut self.draft);
        if let Some((value, alpha)) = RgbColor::parse_with_alpha(text) {
            self.preview = Some(value);
            self.channels = ColorChannels::from_rgb(value);
            self.channels.alpha = alpha;
        }
    }

    /// Commit a valid draft. Return whether the saved value changed.
    pub fn confirm(&mut self) -> bool {
        let Some((color, alpha)) = RgbColor::parse_with_alpha(&self.draft) else {
            return false;
        };
        let changed = self.saved != Some(color) || self.alpha != alpha;
        self.saved = Some(color);
        self.alpha = alpha;
        self.dismiss();
        changed
    }

    /// Apply the sliders immediately. Reject invalid ranges without changing the field.
    pub fn adjust(&mut self, channels: ColorChannels) -> bool {
        let Some(computed) = channels.rgb() else {
            return false;
        };
        let same_hsl = channels.hue == self.channels.hue
            && channels.saturation == self.channels.saturation
            && channels.lightness == self.channels.lightness;
        let color = if same_hsl {
            self.preview.or(self.saved).unwrap_or(computed)
        } else {
            computed
        };
        self.saved = Some(color);
        self.preview = Some(color);
        self.channels = channels;
        self.alpha = channels.alpha;
        self.draft = color.to_uppercase_hex_with_alpha(channels.alpha);
        true
    }

    /// Render a framed select trigger showing the current color chip, hex label, and caret.
    #[must_use]
    pub fn render_trigger(
        &self,
        id: impl Into<Cow<'static, str>>,
        action: impl Into<Cow<'static, str>>,
        options: &ColorSelectOptions,
    ) -> Html {
        let id = id.into();
        let committed = self.committed();
        let label: HtmlText = committed.map_or_else(
            || options.placeholder.clone(),
            |color| color.to_uppercase_hex_with_alpha(self.opacity()).into(),
        );
        let base_value_class = if committed.is_some() {
            "kit-combo-label picker-value"
        } else {
            "picker-help picker-value"
        };
        let value_class = match options
            .value_class
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            Some(extra) => format!("{base_value_class} {extra}"),
            None => String::from(base_value_class),
        };
        let value_node = labeled_text(format!("{id}-value"), label.clone(), value_class);
        let side = options.size.swatch_side();
        let height = options.size.field_height();
        let ink = committed.map_or_else(
            || String::from("picker-empty"),
            |color| color.fill_class(self.opacity()),
        );
        let swatch = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{id}-swatch").into()),
                (
                    "class".into(),
                    format!("picker-chip picker-square-{side} {ink}").into(),
                ),
            ],
            false,
        );
        let mut caret = Icon::new(format!("{id}-caret"), "")
            .with_utility_classes("icon-tint kit-combo-icon")
            .render(options.caret_asset.clone());
        let caret_size: HtmlText = side.min(16).to_string().into();
        caret.attributes.push(("width".into(), caret_size.clone()));
        caret.attributes.push(("height".into(), caret_size));

        let mut face = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "8".into()),
                ("align".into(), "center".into()),
                ("class".into(), "kit-combo-face".into()),
            ],
            false,
        );
        face.children.extend([swatch, value_node, caret]);

        let trigger_classes = match options
            .trigger_class
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            Some(extra) => format!("picker-field picker-height-{height} center-face {extra}"),
            None => format!("picker-field picker-height-{height} center-face"),
        };
        let mut trigger =
            Button::new(id, label.clone(), action).with_utility_classes(trigger_classes);
        if committed.is_some() {
            trigger = trigger.with_value(label);
        }
        if options.attach_state {
            trigger = trigger.with_action_state();
        }
        let mut rendered = trigger.render_with_content(face, options.enabled);
        if let Some(extra) = options
            .wrap_class
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            if let Some((_, value)) = rendered
                .attributes
                .iter_mut()
                .find(|(name, _)| name.name() == Some("class"))
            {
                let current = value.as_ref();
                *value = if current.is_empty() {
                    extra.to_owned().into()
                } else {
                    format!("{current} {extra}").into()
                };
            } else {
                rendered
                    .attributes
                    .push(("class".into(), extra.to_owned().into()));
            }
        }
        rendered
    }

    /// Render the swatch card with title, help text, square trigger, and color sample footer.
    #[must_use]
    pub fn render_card(
        &self,
        card_prefix: &str,
        trigger: Button,
        labels: &ColorCardLabels,
        size: ColorPickerSize,
    ) -> Html {
        render_color_card(
            self.committed(),
            self.opacity(),
            card_prefix,
            trigger,
            labels,
            size,
        )
    }

    /// Render the picker panel with Palette and HSLA tabs and an optional hexadecimal editor.
    #[must_use]
    pub fn render_panel(
        &self,
        config: &ColorPickerPanelConfig<'_>,
        tab: ColorPickerTab,
        focus_hex: bool,
    ) -> Html {
        self.panel(config, tab, focus_hex).render()
    }

    /// Build a standalone [`ColorPickerPanel`] initialized from this field's preview and channels.
    #[must_use]
    pub fn panel<'a>(
        &'a self,
        config: &ColorPickerPanelConfig<'a>,
        tab: ColorPickerTab,
        focus_hex: bool,
    ) -> ColorPickerPanel<'a> {
        ColorPickerPanel::new(config.clone())
            .with_displayed(self.displayed())
            .with_channels(self.channels())
            .with_draft(self.draft())
            .with_tab(tab)
            .with_focus_hex(focus_hex)
    }

    /// Render the picker panel inside an open popover anchored to a named trigger.
    #[must_use]
    pub fn render_popover(
        &self,
        popup_id: impl Into<Cow<'static, str>>,
        popup_label: impl Into<HtmlText>,
        anchor: impl Into<Cow<'static, str>>,
        config: &ColorPickerPanelConfig<'_>,
        tab: ColorPickerTab,
        focus_hex: bool,
    ) -> Option<Html> {
        ColorPickerPopup::new(
            popup_id,
            popup_label,
            anchor,
            self.panel(config, tab, focus_hex),
        )
        .render()
    }
}

/// Standalone color picker panel with Palette and HSLA tabs and an optional hexadecimal editor.
#[derive(Clone, Debug)]
pub struct ColorPickerPanel<'a> {
    config: ColorPickerPanelConfig<'a>,
    displayed: Option<RgbColor>,
    channels: ColorChannels,
    draft: Cow<'a, str>,
    tab: ColorPickerTab,
    focus_hex: bool,
    utility_classes: Option<Cow<'static, str>>,
}

impl<'a> ColorPickerPanel<'a> {
    /// Create a panel from the given configuration, defaulting to the Palette tab.
    #[must_use]
    pub fn new(config: ColorPickerPanelConfig<'a>) -> Self {
        Self {
            config,
            displayed: None,
            channels: ColorChannels::from_rgb(RgbColor::new(0)),
            draft: Cow::Borrowed(""),
            tab: ColorPickerTab::Palette,
            focus_hex: false,
            utility_classes: None,
        }
    }

    /// Set the previewed color shown in the footer swatch.
    #[must_use]
    pub const fn with_displayed(mut self, color: Option<RgbColor>) -> Self {
        self.displayed = color;
        self
    }

    /// Set the HSLA channel values shown on the slider tab and preview swatch.
    #[must_use]
    pub const fn with_channels(mut self, channels: ColorChannels) -> Self {
        self.channels = channels;
        self
    }

    /// Set the hexadecimal text draft shown in the footer input.
    #[must_use]
    pub fn with_draft(mut self, draft: impl Into<Cow<'a, str>>) -> Self {
        self.draft = draft.into();
        self
    }

    /// Select the active panel tab (`Palette` or `HSLA`).
    #[must_use]
    pub const fn with_tab(mut self, tab: ColorPickerTab) -> Self {
        self.tab = tab;
        self
    }

    /// Request focus on the hexadecimal input when rendering the updated tree.
    #[must_use]
    pub const fn with_focus_hex(mut self, focus_hex: bool) -> Self {
        self.focus_hex = focus_hex;
        self
    }

    /// Append theme utility classes to the panel container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the standalone color picker panel.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut panel = render_color_panel(
            self.displayed,
            self.channels,
            &self.draft,
            &self.config,
            self.tab,
            self.focus_hex,
        );
        if let Some(classes) = self.utility_classes.as_deref() {
            append_classes(&mut panel, classes);
        }
        panel
    }
}

/// Standalone anchored popover composing a [`ColorPickerPanel`] inside [`Popover`].
#[derive(Clone, Debug)]
pub struct ColorPickerPopup<'a> {
    popup_id: Cow<'static, str>,
    popup_label: HtmlText,
    anchor: Cow<'static, str>,
    panel: ColorPickerPanel<'a>,
    utility_classes: Option<Cow<'static, str>>,
}

impl<'a> ColorPickerPopup<'a> {
    /// Create an anchored popup hosting a [`ColorPickerPanel`].
    #[must_use]
    pub fn new(
        popup_id: impl Into<Cow<'static, str>>,
        popup_label: impl Into<HtmlText>,
        anchor: impl Into<Cow<'static, str>>,
        panel: ColorPickerPanel<'a>,
    ) -> Self {
        Self {
            popup_id: popup_id.into(),
            popup_label: popup_label.into(),
            anchor: anchor.into(),
            panel,
            utility_classes: None,
        }
    }

    /// Append extra theme utility classes to the popover container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the open popover containing the color picker panel.
    #[must_use]
    pub fn render(&self) -> Option<Html> {
        let mut view = render_color_popover(
            self.popup_id.clone(),
            self.popup_label.clone(),
            self.anchor.clone(),
            self.panel.render(),
        )?;
        if let Some(classes) = self.utility_classes.as_deref() {
            append_classes(&mut view, classes);
        }
        Some(view)
    }
}

pub(super) fn render_color_card(
    committed: Option<RgbColor>,
    alpha: u32,
    card_prefix: &str,
    trigger: Button,
    labels: &ColorCardLabels,
    size: ColorPickerSize,
) -> Html {
    let trigger_id = trigger.name().to_owned();
    let ink = committed.map_or_else(
        || String::from("picker-empty"),
        |color| color.fill_class(alpha),
    );
    let hex_text: HtmlText = committed.map_or_else(
        || labels.placeholder.clone(),
        |color| color.to_uppercase_hex_with_alpha(alpha).into(),
    );

    let title = labeled_text(
        format!("{trigger_id}-label"),
        labels.title.clone(),
        "picker-label",
    );
    let help = labeled_text(
        format!("{trigger_id}-help"),
        labels.help.clone(),
        "picker-help",
    );
    let selected = labeled_text(
        format!("{card_prefix}-selected-label"),
        labels.selected.clone(),
        "picker-help",
    );
    let hex = labeled_text(format!("{trigger_id}-value"), hex_text, "picker-code");

    let trigger = trigger
        .with_utility_classes(format!(
            "picker-accent picker-square-{} {ink}",
            size.trigger_side()
        ))
        .render_with_content(Html::view_element("Stack", Vec::new(), false), true);

    let mut header_copy = Html::view_element("Stack", vec![("spacing".into(), "4".into())], false);
    header_copy.children.extend([title, help]);

    let mut header = Html::view_element(
        "Stack",
        vec![
            ("class".into(), "picker-between".into()),
            ("axis".into(), "horizontal".into()),
            ("align".into(), "center".into()),
            ("spacing".into(), "16".into()),
        ],
        false,
    );
    header.children.extend([header_copy, trigger]);

    let sample = Html::view_element(
        "Stack",
        vec![
            ("id".into(), format!("{card_prefix}-sample").into()),
            ("class".into(), format!("picker-sample {ink}").into()),
        ],
        false,
    );
    let mut footer = Html::view_element(
        "Stack",
        vec![
            ("class".into(), "picker-between picker-footer".into()),
            ("axis".into(), "horizontal".into()),
            ("align".into(), "center".into()),
        ],
        false,
    );
    footer.children.extend([selected, hex]);

    let mut result = Html::view_element(
        "Stack",
        vec![
            ("id".into(), format!("{card_prefix}-result").into()),
            ("class".into(), "picker-result".into()),
            ("spacing".into(), "0".into()),
        ],
        false,
    );
    result.children.extend([sample, footer]);

    let mut card = Html::view_element(
        "Stack",
        vec![
            ("id".into(), format!("{card_prefix}-card").into()),
            ("class".into(), "picker-width picker-card".into()),
            ("spacing".into(), "16".into()),
        ],
        false,
    );
    card.children.extend([header, result]);
    card
}

pub(super) fn render_color_panel(
    displayed: Option<RgbColor>,
    channels: ColorChannels,
    draft: &str,
    config: &ColorPickerPanelConfig<'_>,
    tab: ColorPickerTab,
    focus_hex: bool,
) -> Html {
    let tab_classes = |active| {
        if active {
            "picker-tab picker-current center-face"
        } else {
            "picker-tab center-face"
        }
    };
    let palette_tab = config
        .palette_tab
        .clone()
        .with_selected(tab == ColorPickerTab::Palette)
        .with_utility_classes(tab_classes(tab == ColorPickerTab::Palette))
        .render(true);
    let hsla_tab = config
        .hsla_tab
        .clone()
        .with_selected(tab == ColorPickerTab::Hsla)
        .with_utility_classes(tab_classes(tab == ColorPickerTab::Hsla))
        .render(true);
    let tabs = Tab::render_strip(
        format!("{}-tabs", config.prefix),
        "picker-tabs",
        "0",
        vec![palette_tab, hsla_tab],
    );

    let body = match tab {
        ColorPickerTab::Palette => {
            config
                .palette
                .render(&config.prefix, config.action.clone(), config.attach_state)
        }
        ColorPickerTab::Hsla => render_channel_sliders(
            &config.prefix,
            channels,
            &config.channel_labels,
            &config.action,
        ),
    };

    let mut panel = Html::view_element(
        "Stack",
        vec![
            ("width".into(), "264".into()),
            ("padding".into(), "2".into()),
            ("spacing".into(), "12".into()),
            ("align".into(), "center".into()),
        ],
        false,
    );
    panel.children.extend([tabs, body]);

    if let Some(color) = displayed {
        let preview = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-preview", config.prefix).into()),
                (
                    "class".into(),
                    format!(
                        "picker-square-20 picker-chip picker-preview {}",
                        color.fill_class(channels.alpha)
                    )
                    .into(),
                ),
            ],
            false,
        );
        let hex_classes = if focus_hex {
            format!("picker-hex input-uppercase-ascii {FOCUS_ON_UPDATE_CLASS}")
        } else {
            String::from("picker-hex input-uppercase-ascii")
        };
        let mut input = TextInput::new(format!("{}-hex", config.prefix), config.hex_label.clone())
            .with_local_selection()
            .with_change(config.action.clone())
            .with_submit(config.action.clone())
            .with_utility_classes(hex_classes);
        if config.attach_state {
            input = input.with_action_state();
        }
        let input = input.render(draft.to_owned());
        let mut footer = Html::view_element(
            "Stack",
            vec![
                ("class".into(), "picker-rule".into()),
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "8".into()),
                ("align".into(), "center".into()),
            ],
            false,
        );
        footer.children.extend([preview, input]);
        panel.children.push(footer);
    }

    panel
}

pub(super) fn render_color_popover(
    popup_id: impl Into<Cow<'static, str>>,
    popup_label: impl Into<HtmlText>,
    anchor: impl Into<Cow<'static, str>>,
    body: Html,
) -> Option<Html> {
    let mut popup = Popover::new(popup_id, popup_label).with_anchor(anchor);
    popup.open();
    let mut view = popup.render(body)?;
    append_classes(
        &mut view,
        "picker-popover popup-gap-4 popup-bounded dismiss-on-trigger",
    );
    Some(view)
}

fn render_channel_sliders(
    prefix: &str,
    channels: ColorChannels,
    labels: &ColorPickerChannelLabels,
    action: &str,
) -> Html {
    let mut stack = Html::view_element(
        "Stack",
        vec![
            ("width".into(), "260".into()),
            ("spacing".into(), "8".into()),
        ],
        false,
    );
    let rows = [
        ("hue", &labels.hue, 360, channels.hue),
        ("saturation", &labels.saturation, 100, channels.saturation),
        ("lightness", &labels.lightness, 100, channels.lightness),
        ("alpha", &labels.alpha, 100, channels.alpha),
    ];
    for (key, title, max, value) in rows {
        let label = labeled_text(
            format!("{prefix}-{key}-label"),
            title.clone(),
            "picker-channel-label",
        );
        let number = labeled_text(
            format!("{prefix}-{key}-value"),
            value.to_string(),
            "picker-channel-value",
        );
        let slider_classes = match key {
            "hue" => String::from("picker-channel-slider picker-slider-hue"),
            "saturation" => format!(
                "picker-channel-slider picker-slider-saturation picker-hsla-h-{} picker-hsla-l-{}",
                channels.hue, channels.lightness
            ),
            "lightness" => format!(
                "picker-channel-slider picker-slider-lightness picker-hsla-h-{} picker-hsla-s-{}",
                channels.hue, channels.saturation
            ),
            _ => format!(
                "picker-channel-slider picker-slider-alpha picker-hsla-h-{} picker-hsla-s-{} picker-hsla-l-{}",
                channels.hue, channels.saturation, channels.lightness
            ),
        };
        let range = SliderRange::new(0, max, NonZeroU32::MIN)
            .expect("Each color channel has a positive range");
        let slider = Slider::new(
            format!("{prefix}-{key}"),
            title.clone(),
            range,
            String::from(action),
        )
        .with_utility_classes(slider_classes)
        .render(value, true);

        let mut row = Html::view_element(
            "Stack",
            vec![
                ("class".into(), "picker-channel-row".into()),
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "8".into()),
                ("align".into(), "center".into()),
            ],
            false,
        );
        row.children.extend([label, slider, number]);
        stack.children.push(row);
    }
    stack
}

fn render_swatch_row(
    prefix: &str,
    row_name: &str,
    kind: &str,
    swatches: &[ColorSwatch],
    action: &str,
    attach_state: bool,
) -> Html {
    let mut row = Html::view_element(
        "Stack",
        vec![
            ("id".into(), format!("{prefix}-row-{row_name}").into()),
            ("axis".into(), "horizontal".into()),
            ("spacing".into(), "4".into()),
        ],
        false,
    );
    for swatch in swatches {
        let digits = format!("{:06x}", swatch.color.as_u32());
        let key = format!("{kind}-{digits}");
        let id = format!("{prefix}-{key}");
        let class = match swatch.dark {
            Some(dark) => format!(
                "picker-tile preview-on-hover themed-swatch color-fill-{digits}ff-{:06x}ff",
                dark.as_u32()
            ),
            None => format!("picker-tile preview-on-hover color-fill-{digits}ff"),
        };
        let mut button = Button::new(id.clone(), format!("#{digits}"), String::from(action))
            .with_utility_classes(class)
            .with_value(id);
        if attach_state {
            button = button.with_action_state();
        }
        row.children.push(button.render(true));
    }
    row
}

fn parse_hex_six(digits: &str) -> Option<RgbColor> {
    if digits.len() != 6 || digits.starts_with('#') {
        return None;
    }
    RgbColor::parse(digits)
}

fn labeled_text(
    id: impl Into<HtmlText>,
    label: impl Into<HtmlText>,
    class: impl Into<HtmlText>,
) -> Html {
    let mut node = Html::view_element(
        "Text",
        vec![("id".into(), id.into()), ("class".into(), class.into())],
        false,
    );
    node.children.push(Html {
        text: Some(label.into()),
        ..Html::new()
    });
    node
}

fn append_classes(node: &mut Html, classes: &str) {
    if let Some((_, current)) = node
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("class"))
    {
        *current = format!("{} {classes}", current.as_ref()).into();
    } else {
        node.attributes
            .push(("class".into(), String::from(classes).into()));
    }
}
