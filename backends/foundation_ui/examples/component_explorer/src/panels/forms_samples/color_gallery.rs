//! Keep the gallery selection independent from the editable card preview.
mod palette;
mod view;

use foundation_ui::components::fields::{ColorSelect, RgbColor};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    Sizes,
    Picker(usize),
}

const TARGETS: [&str; 3] = ["accent", "first", "second"];
const SIZES: [(&str, &str, u8, u8, u8); 4] = [
    ("size-xs", "XSmall", 16, 20, 12),
    ("size-sm", "Small", 20, 24, 14),
    ("size-md", "Medium", 32, 32, 16),
    ("size-lg", "Large", 44, 44, 20),
];

#[derive(Debug)]
pub(super) struct Gallery {
    fields: [ColorSelect; 3],
    size: usize,
    open: Option<Open>,
    sliders: bool,
    editing: bool,
}

impl Default for Gallery {
    fn default() -> Self {
        let indigo = RgbColor::parse("#6366F1").expect("The gallery starts with indigo");
        Self {
            fields: [
                ColorSelect::new(Some(indigo)),
                ColorSelect::new(Some(indigo)),
                ColorSelect::new(None),
            ],
            size: 2,
            open: None,
            sliders: false,
            editing: false,
        }
    }
}

pub(super) fn swatch(name: &str) -> Option<RgbColor> {
    if let Some(id) = name.strip_suffix("/dark") {
        return RgbColor::parse(palette::dark_swatch(
            id.strip_prefix("color-picker-swatch-")?,
        )?);
    }
    let id = name.strip_prefix("color-picker-")?;
    let (kind, digits) = id.split_once('-')?;
    let known = match kind {
        "shade" => palette::ROWS.iter().any(|(_, row)| row.contains(&digits)),
        "swatch" => palette::FEATURED.contains(&digits),
        _ => false,
    };
    if !known {
        return None;
    }
    RgbColor::parse(digits)
}

impl Gallery {
    fn close(&mut self) {
        if let Some(Open::Picker(i)) = self.open.take() {
            self.fields[i].dismiss();
        }
        self.sliders = false;
        self.editing = false;
    }

    pub(super) fn command(&mut self, command: &str) -> Option<()> {
        if matches!(self.open, Some(Open::Picker(_))) && matches!(command, "palette" | "hsla") {
            self.editing = false;
            self.sliders = command == "hsla";
            return Some(());
        }
        let next = match command {
            "size" => Open::Sizes,
            command if self.open == Some(Open::Sizes) && command.starts_with("size-") => {
                self.size = SIZES.iter().position(|size| size.0 == command)?;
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
        if matches!(field, "color-picker-first" | "color-picker-second") && event == "tap" {
            self.command(field.strip_prefix("color-picker-")?)?;
            return Some(true);
        }
        let Open::Picker(i) = self.open? else {
            return None;
        };
        let current = &mut self.fields[i];
        match field {
            "swatch" if !self.sliders && matches!(event, "preview" | "tap") => {
                let color = swatch(value)?;
                if event == "preview" && current.displayed() == Some(color) {
                    return Some(false);
                }
                self.editing = false;
                current.preview(color);
                if event == "tap" {
                    current.confirm();
                    self.close();
                }
            }
            "color-picker-hex" if current.displayed().is_some() => {
                current.edit(value);
                if RgbColor::parse(value).is_none() {
                    // Keep the native selection while the user enters incomplete digits.
                    return Some(false);
                }
                self.editing = true;
                if event == "submit" {
                    current.confirm();
                    self.close();
                }
            }
            name if self.sliders => {
                let mut channels = current.channels();
                let channel = match name {
                    "color-picker-hue" => &mut channels.hue,
                    "color-picker-saturation" => &mut channels.saturation,
                    "color-picker-lightness" => &mut channels.lightness,
                    "color-picker-alpha" => &mut channels.alpha,
                    _ => return None,
                };
                *channel = value.parse().ok()?;
                current.adjust(channels).then_some(())?;
            }
            _ => return None,
        }
        Some(true)
    }
}
