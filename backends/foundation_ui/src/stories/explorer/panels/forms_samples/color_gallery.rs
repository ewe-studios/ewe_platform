//! Keep the gallery selection independent from the editable card preview.
mod palette;
mod view;

use crate::components::fields::{
    ColorPickerSize, ColorPickerTab, ColorSelect, RgbColor,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    Sizes,
    Picker(usize),
}

const TARGETS: [&str; 3] = ["accent", "first", "second"];

#[derive(Debug)]
pub(super) struct Gallery {
    fields: [ColorSelect; 3],
    size: ColorPickerSize,
    open: Option<Open>,
    tab: ColorPickerTab,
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
            size: ColorPickerSize::Medium,
            open: None,
            tab: ColorPickerTab::Palette,
            editing: false,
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
            name if self.tab == ColorPickerTab::Hsla => {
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
