//! Keep the gallery selection independent from the editable card preview.
mod palette;
mod view;

use crate::components::fields::{ColorPickerSize, ColorPickerTab, ColorSelect, RgbColor};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    Sizes,
    Picker(usize),
    Sheet,
}

/// Active readout format displayed in the `ColorPickerSheet` stepper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SheetReadoutMode {
    Hsla,
    Rgba,
    Hex,
}

impl SheetReadoutMode {
    const fn next(self) -> Self {
        match self {
            Self::Hsla => Self::Rgba,
            Self::Rgba => Self::Hex,
            Self::Hex => Self::Hsla,
        }
    }

    const fn prev(self) -> Self {
        match self {
            Self::Hsla => Self::Hex,
            Self::Rgba => Self::Hsla,
            Self::Hex => Self::Rgba,
        }
    }
}

/// Twelve recent color presets for the 2x6 `ColorPickerSheet` swatch grid.
pub(super) const RECENT_SHEET_COLORS: [(&str, u32); 12] = [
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

const TARGETS: [&str; 3] = ["accent", "first", "second"];

#[derive(Debug)]
pub(super) struct Gallery {
    fields: [ColorSelect; 3],
    size: ColorPickerSize,
    open: Option<Open>,
    tab: ColorPickerTab,
    editing: bool,
    sheet_color: RgbColor,
    sheet_alpha: u32,
    sheet_mode: SheetReadoutMode,
}

impl Default for Gallery {
    fn default() -> Self {
        let indigo = RgbColor::parse("#6366F1").expect("The gallery starts with indigo");
        let coral = RgbColor::new(0xFF_5D_30);
        Self {
            fields: [
                ColorSelect::new(Some(indigo)),
                ColorSelect::new(Some(indigo)),
                ColorSelect::new(None),
            ],
            size: ColorPickerSize::Medium,
            open: None,
            tab: ColorPickerTab::Palette,
            editing: false,
            sheet_color: coral,
            sheet_alpha: 78,
            sheet_mode: SheetReadoutMode::Hsla,
        }
    }
}

pub(super) fn swatch(name: &str) -> Option<RgbColor> {
    palette::palette().resolve_swatch("color-picker", name)
}

impl Gallery {
    fn close(&mut self) {
        if let Some(Open::Picker(i)) = self.open.take() {
            self.fields[i].dismiss();
        }
        self.tab = ColorPickerTab::Palette;
        self.editing = false;
    }

    pub(super) fn command(&mut self, command: &str) -> Option<()> {
        if matches!(
            command,
            "sheet-mode-prev" | "sheet-inline-mode-prev" | "sheet-popup-mode-prev"
        ) {
            self.sheet_mode = self.sheet_mode.prev();
            return Some(());
        }
        if matches!(
            command,
            "sheet-mode-next" | "sheet-inline-mode-next" | "sheet-popup-mode-next"
        ) {
            self.sheet_mode = self.sheet_mode.next();
            return Some(());
        }
        if let Some(index) = command
            .strip_prefix("sheet-inline-swatch-")
            .or_else(|| command.strip_prefix("sheet-popup-swatch-"))
            .or_else(|| command.strip_prefix("sheet-swatch-"))
            .and_then(|raw| raw.parse::<usize>().ok())
        {
            let (_, rgb) = *RECENT_SHEET_COLORS.get(index)?;
            self.sheet_color = RgbColor::new(rgb);
            return Some(());
        }
        if matches!(self.open, Some(Open::Picker(_))) && matches!(command, "palette" | "hsla") {
            self.editing = false;
            self.tab = if command == "hsla" {
                ColorPickerTab::Hsla
            } else {
                ColorPickerTab::Palette
            };
            return Some(());
        }
        let next = match command {
            "size" => Open::Sizes,
            "sheet" => Open::Sheet,
            command if self.open == Some(Open::Sizes) && command.starts_with("size-") => {
                self.size = ColorPickerSize::from_key(command)?;
                self.close();
                return Some(());
            }
            name => Open::Picker(TARGETS.iter().position(|target| *target == name)?),
        };
        let dismiss = self.open == Some(next);
        self.close();
        if !dismiss {
            self.open = Some(next);
        }
        Some(())
    }

    pub(super) fn interact(&mut self, field: &str, value: &str, event: &str) -> Option<bool> {
        if matches!(field, "color-picker-first" | "color-picker-second")
            && matches!(event, "tap" | "click")
        {
            self.command(field.strip_prefix("color-picker-")?)?;
            return Some(true);
        }
        if matches!(
            field,
            "color-sheet-inline-alpha" | "color-sheet-popup-alpha"
        ) || (field == "color-picker-alpha" && !matches!(self.open, Some(Open::Picker(_))))
        {
            let parsed = parse_channel_value(value)?;
            self.sheet_alpha = parsed.min(100);
            return Some(true);
        }
        if matches!(
            field,
            "color-sheet-inline-wheel" | "color-sheet-popup-wheel"
        ) && matches!(event, "change" | "input" | "tap" | "click")
        {
            let color = parse_wheel_color(value)?;
            self.sheet_color = color;
            return Some(true);
        }
        let Open::Picker(i) = self.open? else {
            return None;
        };
        let current = &mut self.fields[i];
        match field {
            "swatch"
                if self.tab == ColorPickerTab::Palette
                    && matches!(event, "preview" | "tap" | "click") =>
            {
                let color = swatch(value)?;
                if event == "preview" && current.displayed() == Some(color) {
                    return Some(false);
                }
                self.editing = false;
                current.preview(color);
                if matches!(event, "tap" | "click") {
                    current.confirm();
                    self.close();
                }
            }
            "color-picker-hex" if current.displayed().is_some() => {
                current.edit(value);
                if RgbColor::parse_with_alpha(value).is_none() {
                    // Keep the native selection while the user enters incomplete digits.
                    return Some(false);
                }
                self.editing = true;
                if event == "submit" {
                    current.confirm();
                    self.close();
                }
            }
            name if self.tab == ColorPickerTab::Hsla => {
                let mut channels = current.channels();
                let channel = match name {
                    "color-picker-hue" => &mut channels.hue,
                    "color-picker-saturation" => &mut channels.saturation,
                    "color-picker-lightness" => &mut channels.lightness,
                    "color-picker-alpha" => &mut channels.alpha,
                    _ => return None,
                };
                *channel = parse_channel_value(value)?;
                current.adjust(channels).then_some(())?;
            }
            _ => return None,
        }
        Some(true)
    }
}

/// Parse an integer or rounded finite float slider value.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Rounded non-negative channel values fit in u32"
)]
fn parse_channel_value(value: &str) -> Option<u32> {
    let trimmed = value.trim();
    if let Ok(int) = trimmed.parse::<u32>() {
        return Some(int);
    }
    let float = trimmed.parse::<f32>().ok()?;
    (float.is_finite() && float >= 0.0).then_some(float.round() as u32)
}

/// Parse a wheel payload formatted as `"hue,saturation"` (degrees 0..360, percent 0..100) into RGB.
fn parse_wheel_color(payload: &str) -> Option<RgbColor> {
    let (raw_h, raw_s) = payload.split_once(',')?;
    let hue = raw_h.trim().parse::<f32>().ok()?;
    let sat = raw_s.trim().parse::<f32>().ok()?;
    if !hue.is_finite() || !sat.is_finite() {
        return None;
    }
    let rgba = view::hsv_to_rgba(hue.rem_euclid(360.0), (sat / 100.0).clamp(0.0, 1.0), 1.0);
    Some(RgbColor::new(rgba >> 8))
}
