//! Render a portable color picker sheet with a wheel, opacity slider, readout stepper, and swatches.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::num::NonZeroU32;

use foundation_ui_traits::{
    drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark},
    Html, HtmlText,
};

use super::RgbColor;
use crate::{
    components::{Button, Slider},
    shared::slider::SliderRange,
};

/// Active readout format for [`ColorPickerSheet`].
///
/// The stepper cycles between Hue Saturation Lightness Alpha (HSLA),
/// Red Green Blue Alpha (RGBA), and Hexadecimal (HEX) readouts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SheetReadoutMode {
    /// Show hue, saturation, lightness, and alpha channels.
    #[default]
    Hsla,
    /// Show red, green, blue, and alpha channels.
    Rgba,
    /// Show the uppercase hexadecimal code and alpha percentage.
    Hex,
}

impl SheetReadoutMode {
    /// Advance to the next readout format.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Hsla => Self::Rgba,
            Self::Rgba => Self::Hex,
            Self::Hex => Self::Hsla,
        }
    }

    /// Move to the previous readout format.
    #[must_use]
    pub const fn prev(self) -> Self {
        match self {
            Self::Hsla => Self::Hex,
            Self::Rgba => Self::Hsla,
            Self::Hex => Self::Rgba,
        }
    }
}

/// Twelve default recent color presets for the 2x6 [`ColorPickerSheet`] swatch grid.
pub const RECENT_SHEET_COLORS: [(&str, u32); 12] = [
    ("Olive", 0x96_A9_24),
    ("Royal Blue", 0x34_6A_E0),
    ("Soft Pink", 0xF4_A7_C6),
    ("Coral", 0xFF_5D_30),
    ("Mustard", 0xD4_BE_2A),
    ("Soft Violet", 0x8B_72_F5),
    ("Orchid", 0xDF_84_E8),
    ("Periwinkle", 0x91_95_C6),
    ("Peach", 0xEE_9F_72),
    ("Cobalt", 0x3C_62_E8),
    ("Mint", 0x2B_C4_91),
    ("Sunflower", 0xFC_D7_1E),
];

/// Cross-platform color picker sheet with a wheel, opacity slider, format stepper, and swatches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorPickerSheet {
    color: RgbColor,
    alpha: u32,
    mode: SheetReadoutMode,
    recent: Vec<(Cow<'static, str>, RgbColor)>,
    attach_state: bool,
}

impl Default for ColorPickerSheet {
    fn default() -> Self {
        Self::new(RgbColor::new(0xFF_5D_30)).with_alpha(78)
    }
}

impl ColorPickerSheet {
    /// Create a color picker sheet with full opacity and the default recent swatches.
    #[must_use]
    pub fn new(color: RgbColor) -> Self {
        Self {
            color,
            alpha: 100,
            mode: SheetReadoutMode::Hsla,
            recent: RECENT_SHEET_COLORS
                .iter()
                .map(|&(name, rgb)| (Cow::Borrowed(name), RgbColor::new(rgb)))
                .collect(),
            attach_state: false,
        }
    }

    /// Set the initial opacity percentage, clamped to `0..=100`.
    #[must_use]
    pub fn with_alpha(mut self, alpha: u32) -> Self {
        self.alpha = alpha.min(100);
        self
    }

    /// Set the initial readout format.
    #[must_use]
    pub const fn with_mode(mut self, mode: SheetReadoutMode) -> Self {
        self.mode = mode;
        self
    }

    /// Replace the recent color swatches displayed in the grid.
    #[must_use]
    pub fn with_recent_colors(
        mut self,
        recent: impl IntoIterator<Item = (impl Into<Cow<'static, str>>, RgbColor)>,
    ) -> Self {
        self.recent = recent
            .into_iter()
            .map(|(name, color)| (name.into(), color))
            .collect();
        self
    }

    /// Attach signed view state to default rendered buttons when `attach_state` is true.
    #[must_use]
    pub const fn with_action_state(mut self, attach_state: bool) -> Self {
        self.attach_state = attach_state;
        self
    }

    /// Return the selected Red Green Blue (RGB) color.
    #[must_use]
    pub const fn color(&self) -> RgbColor {
        self.color
    }

    /// Return the current opacity percentage (`0..=100`).
    #[must_use]
    pub const fn alpha(&self) -> u32 {
        self.alpha
    }

    /// Return the active readout format.
    #[must_use]
    pub const fn mode(&self) -> SheetReadoutMode {
        self.mode
    }

    /// Return the configured recent color swatches.
    #[must_use]
    pub fn recent_colors(&self) -> &[(Cow<'static, str>, RgbColor)] {
        &self.recent
    }

    /// Format the selected color and opacity as uppercase hexadecimal text.
    #[must_use]
    pub fn hex(&self) -> String {
        self.color.to_uppercase_hex_with_alpha(self.alpha)
    }

    /// Replace the selected RGB color.
    pub const fn set_color(&mut self, color: RgbColor) {
        self.color = color;
    }

    /// Update the opacity percentage, clamped to `0..=100`.
    pub fn set_alpha(&mut self, alpha: u32) {
        self.alpha = alpha.min(100);
    }

    /// Parse a slider value and update opacity. Return `true` when parsing succeeds.
    pub fn set_alpha_from_input(&mut self, value: &str) -> bool {
        let Some(parsed) = parse_channel_value(value) else {
            return false;
        };
        self.alpha = parsed.min(100);
        true
    }

    /// Parse a wheel `"hue,saturation"` payload and update the selected color.
    pub fn select_wheel(&mut self, payload: &str) -> bool {
        let Some(color) = parse_wheel_color(payload) else {
            return false;
        };
        self.color = color;
        true
    }

    /// Select a recent swatch by zero-based index. Return `true` when the index exists.
    pub fn select_swatch(&mut self, index: usize) -> bool {
        let Some((_, color)) = self.recent.get(index) else {
            return false;
        };
        self.color = *color;
        true
    }

    /// Set the active readout format.
    pub const fn set_mode(&mut self, mode: SheetReadoutMode) {
        self.mode = mode;
    }

    /// Advance to the next readout format.
    pub const fn next_mode(&mut self) {
        self.mode = self.mode.next();
    }

    /// Move to the previous readout format.
    pub const fn prev_mode(&mut self) {
        self.mode = self.mode.prev();
    }

    /// Render the sheet with default button identifiers under `id_prefix`.
    #[must_use]
    pub fn render(&self, id_prefix: &str, action: impl Into<Cow<'static, str>>) -> Html {
        let action = action.into();
        let attach_state = self.attach_state;
        self.render_with_buttons(id_prefix, action.clone(), |key, label| {
            let mut button = Button::new(
                format!("{id_prefix}-{key}"),
                label.to_owned(),
                action.clone(),
            )
            .with_value(key.to_owned());
            if attach_state {
                button = button.with_action_state();
            }
            button
        })
    }

    /// Render the sheet using a caller-supplied button builder for format stepper and swatches.
    #[must_use]
    pub fn render_with_buttons(
        &self,
        id_prefix: &str,
        input_action: impl Into<Cow<'static, str>>,
        make_button: impl Fn(&str, &str) -> Button,
    ) -> Html {
        let input_action = input_action.into();
        let hex_full = self.hex();
        let hex_digits = hex_full.strip_prefix('#').unwrap_or(&hex_full).to_owned();
        let (hue, saturation, lightness) = rgb_to_hsl(self.color);

        let badge = stack(
            vec![
                ("id".into(), format!("{id_prefix}-badge").into()),
                ("class".into(), "color-sheet-hex-badge".into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "6".into()),
            ],
            vec![
                labeled_text(format!("{id_prefix}-hash"), "#", "color-sheet-hex-hash"),
                labeled_text(
                    format!("{id_prefix}-hex"),
                    hex_digits,
                    "color-sheet-hex-value tabular-nums",
                ),
            ],
        );

        let (hsv_hue, hsv_sat) = rgb_to_hsv(self.color);
        let wheel = render_color_wheel(
            format!("{id_prefix}-wheel"),
            self.color,
            hsv_hue,
            hsv_sat,
            input_action.clone(),
        );

        let slider_row = render_opacity_slider_row(
            id_prefix,
            self.alpha,
            (hue, saturation, lightness),
            input_action,
        );
        let readout_row = render_readout_row(
            id_prefix,
            self.mode,
            self.color,
            self.alpha,
            (hue, saturation, lightness),
            &hex_full,
            &make_button,
        );
        let recent_section =
            render_sheet_swatches(id_prefix, self.color, &self.recent, |index, name| {
                make_button(&format!("swatch-{index}"), name)
            });

        stack(
            vec![
                ("id".into(), format!("{id_prefix}-card").into()),
                ("class".into(), "color-sheet-card".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "18".into()),
            ],
            vec![badge, wheel, slider_row, readout_row, recent_section],
        )
    }
}

fn render_opacity_slider_row(
    id_prefix: &str,
    alpha: u32,
    (hue, saturation, lightness): (u32, u32, u32),
    input_action: Cow<'static, str>,
) -> Html {
    let slider_id = format!("{id_prefix}-alpha");
    let slider_range =
        SliderRange::new(0, 100, NonZeroU32::MIN).expect("Opacity range is 0 to 100");
    let slider_classes = format!(
        "color-sheet-slider picker-channel-slider picker-slider-alpha picker-hsla-h-{hue} picker-hsla-s-{saturation} picker-hsla-l-{lightness}"
    );
    let slider = Slider::new(slider_id, "Opacity", slider_range, input_action)
        .with_utility_classes(slider_classes)
        .render(alpha, true);
    let percent_label = format!("{alpha}%");
    stack(
        vec![
            ("id".into(), format!("{id_prefix}-slider-row").into()),
            ("class".into(), "color-sheet-slider-row".into()),
            ("axis".into(), "horizontal".into()),
            ("align".into(), "center".into()),
            ("spacing".into(), "10".into()),
        ],
        vec![
            slider,
            labeled_text(
                format!("{id_prefix}-percent"),
                percent_label,
                "color-sheet-slider-pct tabular-nums",
            ),
        ],
    )
}

fn render_readout_row(
    id_prefix: &str,
    mode: SheetReadoutMode,
    color: RgbColor,
    alpha: u32,
    (hue, saturation, lightness): (u32, u32, u32),
    hex_full: &str,
    make_button: &impl Fn(&str, &str) -> Button,
) -> Html {
    let [_, red, green, blue] = color.as_u32().to_be_bytes();
    let prev_btn = make_button("mode-prev", "Previous color format")
        .with_face("<")
        .with_utility_classes("color-sheet-step-btn center-face")
        .render(true);
    let next_btn = make_button("mode-next", "Next color format")
        .with_face(">")
        .with_utility_classes("color-sheet-step-btn center-face")
        .render(true);

    let readout_cells: Vec<Html> = match mode {
        SheetReadoutMode::Hsla => vec![
            readout_cell(id_prefix, "h", &hue.to_string(), "H", false),
            readout_cell(id_prefix, "s", &saturation.to_string(), "S", false),
            readout_cell(id_prefix, "l", &lightness.to_string(), "L", false),
            readout_cell(id_prefix, "a", &alpha.to_string(), "A", false),
        ],
        SheetReadoutMode::Rgba => vec![
            readout_cell(id_prefix, "r", &red.to_string(), "R", false),
            readout_cell(id_prefix, "g", &green.to_string(), "G", false),
            readout_cell(id_prefix, "b", &blue.to_string(), "B", false),
            readout_cell(id_prefix, "a", &format!("{alpha}%"), "A", false),
        ],
        SheetReadoutMode::Hex => vec![
            readout_cell(id_prefix, "hex", hex_full, "HEX", true),
            readout_cell(id_prefix, "a", &format!("{alpha}%"), "A", false),
        ],
    };

    let mut readout_children = Vec::with_capacity(readout_cells.len() + 2);
    readout_children.push(prev_btn);
    readout_children.extend(readout_cells);
    readout_children.push(next_btn);

    stack(
        vec![
            ("id".into(), format!("{id_prefix}-readout").into()),
            ("class".into(), "color-sheet-readout-row".into()),
            ("axis".into(), "horizontal".into()),
            ("align".into(), "center".into()),
            ("spacing".into(), "6".into()),
        ],
        readout_children,
    )
}

/// Render the 2x6 recent swatch grid for [`ColorPickerSheet`].
#[must_use]
pub fn render_sheet_swatches(
    id_prefix: &str,
    selected: RgbColor,
    recent: &[(Cow<'static, str>, RgbColor)],
    make_button: impl Fn(usize, &str) -> Button,
) -> Html {
    let mut swatch_rows = Vec::new();
    for (row_index, chunk) in recent.chunks(6).enumerate() {
        let start = row_index * 6;
        let mut row_items = Vec::with_capacity(chunk.len());
        for (offset, (name, color)) in chunk.iter().enumerate() {
            let index = start + offset;
            let digits = format!("{:06x}", color.as_u32());
            let active_class = if *color == selected {
                " color-sheet-swatch-active"
            } else {
                ""
            };
            let swatch = make_button(index, name.as_ref())
                .with_face("")
                .with_utility_classes(format!(
                    "color-sheet-swatch color-fill-{digits}ff{active_class}"
                ))
                .render(true);
            row_items.push(swatch);
        }
        swatch_rows.push(stack(
            vec![
                (
                    "id".into(),
                    format!("{id_prefix}-swatch-row-{row_index}").into(),
                ),
                ("class".into(), "color-sheet-swatch-row".into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "6".into()),
            ],
            row_items,
        ));
    }

    let mut recent_children = Vec::with_capacity(swatch_rows.len() + 1);
    recent_children.push(labeled_text(
        format!("{id_prefix}-recent-title"),
        "Recent Colors",
        "color-sheet-recent-title",
    ));
    recent_children.extend(swatch_rows);

    stack(
        vec![
            ("id".into(), format!("{id_prefix}-recent").into()),
            ("class".into(), "color-sheet-swatch-grid".into()),
            ("spacing".into(), "8".into()),
        ],
        recent_children,
    )
}

/// Convert an 8-bit RGB color to integer hue (`0..=360`), saturation (`0..=100`), and lightness (`0..=100`).
#[must_use]
pub fn rgb_to_hsl(color: RgbColor) -> (u32, u32, u32) {
    let [_, r, g, b] = color.as_u32().to_be_bytes().map(i32::from);
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let range = high - low;
    let sum = high + low;
    let round =
        |value: i32, divisor: i32| u32::try_from((value + divisor / 2) / divisor).unwrap_or(0);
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
    (hue, saturation, round(100 * sum, 510))
}

/// Convert an 8-bit RGB color to Hue Saturation Value (HSV) hue (`0.0..360.0`) and saturation (`0.0..=100.0`).
#[must_use]
pub fn rgb_to_hsv(color: RgbColor) -> (f32, f32) {
    let [_, r_b, g_b, b_b] = color.as_u32().to_be_bytes();
    let r = f32::from(r_b) / 255.0;
    let g = f32::from(g_b) / 255.0;
    let b = f32::from(b_b) / 255.0;
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let delta = high - low;
    let sat = if high <= f32::EPSILON {
        0.0
    } else {
        (delta / high) * 100.0
    };
    let hue = if delta <= f32::EPSILON {
        0.0
    } else if (high - r).abs() <= f32::EPSILON {
        60.0 * rem_euclid_f32((g - b) / delta, 6.0)
    } else if (high - g).abs() <= f32::EPSILON {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    (rem_euclid_f32(hue, 360.0), sat.clamp(0.0, 100.0))
}

/// Convert HSV (hue in degrees, saturation and value in `0.0..=1.0`) to packed `0xRRGGBBFF`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Clamped 0.0..=255.0 channel values fit safely in u8"
)]
#[must_use]
pub fn hsv_to_rgba(hue_deg: f32, sat: f32, val: f32) -> u32 {
    let h = rem_euclid_f32(hue_deg, 360.0);
    let c = val * sat;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = val - c;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    let to_byte = |channel: f32| libm::roundf((channel + m).clamp(0.0, 1.0) * 255.0) as u32;
    (to_byte(r1) << 24) | (to_byte(g1) << 16) | (to_byte(b1) << 8) | 0xFF
}

/// Parse an integer or rounded finite float slider value.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Rounded non-negative channel values fit in u32"
)]
#[must_use]
pub fn parse_channel_value(value: &str) -> Option<u32> {
    let trimmed = value.trim();
    if let Ok(int) = trimmed.parse::<u32>() {
        return Some(int);
    }
    let float = trimmed.parse::<f32>().ok()?;
    (float.is_finite() && float >= 0.0).then_some(libm::roundf(float) as u32)
}

/// Parse a wheel payload formatted as `"hue,saturation"` into an RGB color.
#[must_use]
pub fn parse_wheel_color(payload: &str) -> Option<RgbColor> {
    let (raw_h, raw_s) = payload.split_once(',')?;
    let hue = raw_h.trim().parse::<f32>().ok()?;
    let sat = raw_s.trim().parse::<f32>().ok()?;
    if !hue.is_finite() || !sat.is_finite() {
        return None;
    }
    let rgba = hsv_to_rgba(
        rem_euclid_f32(hue, 360.0),
        (sat / 100.0).clamp(0.0, 1.0),
        1.0,
    );
    Some(RgbColor::new(rgba >> 8))
}

/// Render a portable circular color wheel with a ring indicator at the selected color.
#[must_use]
pub fn render_color_wheel(
    id: impl Into<Cow<'static, str>>,
    selected: RgbColor,
    hue: f32,
    saturation: f32,
    action: impl Into<Cow<'static, str>>,
) -> Html {
    const SECTORS: usize = 72;
    const RINGS: [(f32, f32, f32); 6] = [
        (0.00, 0.09, 0.12),
        (0.08, 0.17, 0.28),
        (0.16, 0.25, 0.46),
        (0.24, 0.33, 0.65),
        (0.32, 0.41, 0.84),
        (0.40, 0.48, 1.00),
    ];
    let mut marks = Vec::with_capacity(SECTORS * RINGS.len() + 3);
    let step = core::f32::consts::TAU / 72.0;
    let half_pi = core::f32::consts::FRAC_PI_2;

    for (ring_idx, &(r_inner, r_outer, sat)) in RINGS.iter().enumerate() {
        for sector in 0..SECTORS {
            #[expect(clippy::cast_precision_loss, reason = "Sector index is at most 72")]
            let idx_f = sector as f32;
            let a0 = idx_f * step - half_pi;
            let a1 = (idx_f + 1.04) * step - half_pi;
            let mid_hue = (idx_f + 0.5) * (360.0 / 72.0);
            let color = hsv_to_rgba(mid_hue, sat, 1.0);
            let (sin0, cos0) = (libm::sinf(a0), libm::cosf(a0));
            let (sin1, cos1) = (libm::sinf(a1), libm::cosf(a1));
            let p0 = [0.5 + r_inner * cos0, 0.5 + r_inner * sin0];
            let p1 = [0.5 + r_outer * cos0, 0.5 + r_outer * sin0];
            let p2 = [0.5 + r_outer * cos1, 0.5 + r_outer * sin1];
            let p3 = [0.5 + r_inner * cos1, 0.5 + r_inner * sin1];
            marks.push(DrawingMark {
                name: format!("wheel-{ring_idx}-{sector}"),
                color,
                stroke_width: 0.0,
                commands: vec![
                    DrawingCommand::Move(p0),
                    DrawingCommand::Line(p1),
                    DrawingCommand::Line(p2),
                    DrawingCommand::Line(p3),
                    DrawingCommand::Close,
                ],
            });
        }
    }

    // Place the ring indicator at the exact HSV polar coordinates of the selected color.
    let angle = hue.to_radians() - half_pi;
    let radius = (saturation / 100.0).clamp(0.0, 1.0) * 0.48;
    let cx = (0.5 + radius * libm::cosf(angle)).clamp(0.06, 0.94);
    let cy = (0.5 + radius * libm::sinf(angle)).clamp(0.06, 0.94);
    let selected_rgba = (selected.as_u32() << 8) | 0xFF;

    marks.push(DrawingMark {
        name: String::from("wheel-indicator-shadow"),
        color: 0x0000_0055,
        stroke_width: 0.024,
        commands: circle_commands(cx, cy, 0.056, 20),
    });
    marks.push(DrawingMark {
        name: String::from("wheel-indicator-fill"),
        color: selected_rgba,
        stroke_width: 0.0,
        commands: circle_commands(cx, cy, 0.048, 20),
    });
    marks.push(DrawingMark {
        name: String::from("wheel-indicator-ring"),
        color: 0xFFFF_FFFF,
        stroke_width: 0.018,
        commands: circle_commands(cx, cy, 0.052, 20),
    });

    let drawing = Drawing {
        fit: DrawingFit::Stretch,
        marks,
    };
    Html::view_element(
        "DrawingSurface",
        vec![
            ("id".into(), id.into().into()),
            ("class".into(), "color-sheet-wheel".into()),
            ("a11y_label".into(), "Color wheel".into()),
            ("width".into(), "180".into()),
            ("height".into(), "180".into()),
            ("value".into(), format!("{hue:.0},{saturation:.0}").into()),
            ("ewe:on:change".into(), action.into().into()),
            ("drawing".into(), drawing.to_attribute().into()),
        ],
        false,
    )
}

fn rem_euclid_f32(value: f32, modulus: f32) -> f32 {
    ((value % modulus) + modulus) % modulus
}

fn stack(attributes: Vec<(foundation_ui_traits::AttrName, HtmlText)>, children: Vec<Html>) -> Html {
    let mut node = Html::view_element("Stack", attributes, false);
    node.children = children;
    node
}

fn labeled_text(
    id: impl Into<HtmlText>,
    content: impl Into<Cow<'static, str>>,
    class: &'static str,
) -> Html {
    let mut node = Html::view_element(
        "Text",
        vec![("id".into(), id.into()), ("class".into(), class.into())],
        false,
    );
    node.children.push(Html::text(content));
    node
}

fn readout_cell(id_prefix: &str, key: &str, value: &str, label: &str, wide: bool) -> Html {
    let class = if wide {
        "color-sheet-readout-cell color-sheet-readout-wide"
    } else {
        "color-sheet-readout-cell"
    };
    stack(
        vec![
            ("id".into(), format!("{id_prefix}-cell-{key}").into()),
            ("class".into(), class.into()),
            ("align".into(), "center".into()),
            ("spacing".into(), "2".into()),
        ],
        vec![
            labeled_text(
                format!("{id_prefix}-val-{key}"),
                value.to_owned(),
                "color-sheet-readout-val tabular-nums",
            ),
            labeled_text(
                format!("{id_prefix}-key-{key}"),
                label.to_owned(),
                "color-sheet-readout-key",
            ),
        ],
    )
}

fn circle_commands(cx: f32, cy: f32, radius: f32, segments: usize) -> Vec<DrawingCommand> {
    let mut commands = Vec::with_capacity(segments + 1);
    #[expect(clippy::cast_precision_loss, reason = "Segment count is at most 20")]
    let step = core::f32::consts::TAU / (segments as f32);
    for i in 0..segments {
        #[expect(clippy::cast_precision_loss, reason = "Segment index is at most 20")]
        let theta = (i as f32) * step;
        let pt = [
            cx + radius * libm::cosf(theta),
            cy + radius * libm::sinf(theta),
        ];
        if i == 0 {
            commands.push(DrawingCommand::Move(pt));
        } else {
            commands.push(DrawingCommand::Line(pt));
        }
    }
    commands.push(DrawingCommand::Close);
    commands
}
