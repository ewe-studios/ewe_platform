//! Render a compact accent selector and two independent form fields.
use super::super::{action, sample_actions, Commands};
use super::{palette, Gallery, Open, SIZES, TARGETS};
use foundation_ui::{
    components::{fields::RgbColor, overlays::Popover, visuals::Icon, Button, Slider, TextInput},
    shared::slider::SliderRange,
};
use foundation_ui_runtime::view::template_types::Html;
use sample_actions::with_class;
use std::num::NonZeroU32;

fn button<const SERVER: bool>(key: &str, label: &str, classes: &str) -> Button {
    sample_actions::button::<SERVER, Commands>("ColorPicker", key, label.to_owned())
        .with_utility_classes(classes.to_owned())
}

fn color_button<const SERVER: bool>(key: &str, label: &str, classes: String) -> Button {
    let b = Button::new(
        format!("color-picker-{key}"),
        label.to_owned(),
        action::<SERVER>(),
    )
    .with_utility_classes(classes);
    if SERVER {
        b.with_action_state()
    } else {
        b
    }
}

fn fill(color: RgbColor, alpha: u32) -> String {
    let digits = color.to_string();
    format!(
        "color-fill-{}{:02x}",
        &digits[1..],
        (alpha * 255 + 50) / 100
    )
}

fn text(key: &str, label: &str, class: &str) -> Html {
    let id = format!("color-picker-{key}");
    let label = label.to_owned();
    let class = class.to_owned();
    foundation_ui_runtime::html! {<Text id={id} class={class}>{label}</Text>}
}

fn section(key: &str, title: &str, description: &str, content: Html) -> Html {
    let heading = text(
        &format!("{key}-heading"),
        title,
        "kit-confirm-section-title",
    );
    let note = text(
        &format!("{key}-description"),
        description,
        "kit-confirm-section-description",
    );
    let frame = format!("color-picker-{key}-frame");
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            {heading}{note}
            <Stack id={frame} class="kit-confirm-frame" align="center" spacing="0">{content}</Stack>
        </Stack>
    }
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let size = self.toolbar::<SERVER>();
        let theme = section(
            "theme",
            "Theme Color",
            "Select a color and preview the resulting value.",
            self.card::<SERVER>(),
        );
        let first = self.field::<SERVER>(1);
        let second = self.field::<SERVER>(2);
        let fields = foundation_ui_runtime::html! {<Stack class="picker-width" spacing="12">{first}{second}</Stack>};
        let select = section(
            "select",
            "Color Select",
            "A framed field for forms: the whole field opens the picker, like a Select.",
            fields,
        );
        let popup = self.popup::<SERVER>();
        foundation_ui_runtime::html! {<Stack class="kit-combo-section" spacing="0">
            {size}{theme}
            <Stack class="kit-combo-section picker-lower">{select}</Stack>
            {popup}
        </Stack>}
    }

    fn toolbar<const SERVER: bool>(&self) -> Html {
        let label = format!("Size: {}", SIZES[self.size].1);
        let trigger = button::<SERVER>("size", &label, "picker-size center-face").render(true);
        foundation_ui_runtime::html! {<Stack class="kit-combo-section picker-toolbar" align="end">{trigger}</Stack>}
    }

    fn card<const SERVER: bool>(&self) -> Html {
        let accent = &self.fields[0];
        let value = accent
            .committed()
            .expect("The accent always has a saved color");
        let ink = fill(value, accent.opacity());
        let label = text("accent-label", "Accent color", "picker-label");
        let help = text(
            "accent-help",
            "Used for primary actions and highlights.",
            "picker-help",
        );
        let selected = text("selected-label", "Selected color", "picker-help");
        let hex = text(
            "accent-value",
            &value.to_string().to_uppercase(),
            "picker-code",
        );
        let class = format!("picker-accent picker-square-{} {ink}", SIZES[self.size].2);
        let trigger = button::<SERVER>("accent", "Accent color", &class)
            .render_with_content(foundation_ui_runtime::html! {<Stack/>}, true);
        let sample = format!("picker-sample {ink}");
        foundation_ui_runtime::html! {
            <Stack id="color-picker-card" class="picker-width picker-card" spacing="16">
                <Stack class="picker-between" axis="horizontal" align="center" spacing="16">
                    <Stack spacing="4">{label}{help}</Stack>{trigger}
                </Stack>
                <Stack id="color-picker-result" class="picker-result" spacing="0">
                    <Stack id="color-picker-sample" class={sample}/>
                    <Stack class="picker-between picker-footer" axis="horizontal" align="center">{selected}{hex}</Stack>
                </Stack>
            </Stack>
        }
    }

    fn field<const SERVER: bool>(&self, index: usize) -> Html {
        let key = TARGETS[index];
        let field = &self.fields[index];
        let committed = field.committed();
        let label = committed.map_or_else(
            || "Pick a color".to_owned(),
            |v| v.to_string().to_uppercase(),
        );
        let class = if committed.is_some() {
            "kit-combo-label picker-value"
        } else {
            "picker-help picker-value"
        };
        let value = text(&format!("{key}-value"), &label, class);
        let (_, _, _, height, side) = SIZES[self.size];
        let ink = committed.map_or_else(
            || "picker-empty".to_owned(),
            |color| fill(color, field.opacity()),
        );
        let class = format!("picker-chip picker-square-{side} {ink}");
        let swatch = format!("color-picker-{key}-swatch");
        let mut caret = Icon::new(format!("color-picker-{key}-caret"), "")
            .with_utility_classes("icon-tint kit-combo-icon")
            .render("/explorer-media/chevron-down.svg");
        for key in ["width", "height"] {
            caret
                .attributes
                .push((key.into(), side.min(16).to_string().into()));
        }
        let face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" spacing="8" align="center" class="kit-combo-face">
                <Stack id={swatch} class={class}/>{value}{caret}
            </Stack>
        };
        let class = format!("picker-field picker-height-{height} center-face");
        let mut trigger = color_button::<SERVER>(key, &label, class);
        if committed.is_some() {
            trigger = trigger.with_value(label);
        }
        trigger.render_with_content(face, true)
    }

    fn popup<const SERVER: bool>(&self) -> Option<Html> {
        let (anchor, body) = match self.open? {
            Open::Sizes => {
                let options = SIZES
                    .iter()
                    .enumerate()
                    .map(|(i, (key, label, ..))| {
                        button::<SERVER>(key, label, "picker-option menu-item")
                            .with_selected(i == self.size)
                            .render(true)
                    })
                    .collect::<Vec<_>>();
                (
                    "size",
                    foundation_ui_runtime::html! {<Stack width="126" spacing="2">{options}</Stack>},
                )
            }
            Open::Picker(i) => (TARGETS[i], self.panel::<SERVER>(i)),
        };
        let mut popup = Popover::new("color-picker-popup", "Choose a value")
            .with_anchor(format!("color-picker-{anchor}"));
        popup.open();
        popup
            .render(body)
            .map(|view| with_class(view, "popup-bounded dismiss-on-trigger"))
    }

    fn panel<const SERVER: bool>(&self, index: usize) -> Html {
        let field = &self.fields[index];
        let tab = |key, label, selected| {
            button::<SERVER>(
                key,
                label,
                if selected {
                    "picker-tab picker-current center-face"
                } else {
                    "picker-tab center-face"
                },
            )
            .render(true)
        };
        let palette_tab = tab("palette", "Palette", !self.sliders);
        let hsla = tab("hsla", "HSLA", self.sliders);
        let body = if self.sliders {
            self.channels::<SERVER>(index)
        } else {
            palette::<SERVER>()
        };
        let footer = field.displayed().map(|color| {
            let class = format!(
                "picker-square-20 picker-chip picker-preview {}",
                fill(color, field.channels().alpha)
            );
            let input = TextInput::new("color-picker-hex", "Hexadecimal color")
                .with_local_selection()
                .with_change(action::<SERVER>())
                .with_submit(action::<SERVER>())
                .render(field.draft().to_owned());
            let input = with_class(input, "picker-hex input-uppercase-ascii");
            let input = if self.editing {
                with_class(
                    input,
                    foundation_ui::components::fields::FOCUS_ON_UPDATE_CLASS,
                )
            } else {
                input
            };
            foundation_ui_runtime::html! {
                <Stack class="picker-rule" axis="horizontal" spacing="8" align="center">
                    <Stack id="color-picker-preview" class={class}/>{input}
                </Stack>
            }
        });
        foundation_ui_runtime::html! {
            <Stack width="270" spacing="12" align="center">
                <Stack axis="horizontal" spacing="0" class="picker-tabs">{palette_tab}{hsla}</Stack>
                {body}{footer}
            </Stack>
        }
    }

    fn channels<const SERVER: bool>(&self, index: usize) -> Html {
        let c = self.fields[index].channels();
        let rows = [
            ("Hue", 360, c.hue),
            ("Saturation", 100, c.saturation),
            ("Lightness", 100, c.lightness),
            ("Alpha", 100, c.alpha),
        ]
        .into_iter()
        .map(|(title, max, value)| {
            let key = title.to_lowercase();
            let label = text(&format!("{key}-label"), title, "picker-help");
            let number = text(&format!("{key}-value"), &value.to_string(), "picker-code");
            let range = SliderRange::new(0, max, NonZeroU32::MIN)
                .expect("Each color channel has a positive range");
            let slider = Slider::new(
                format!("color-picker-{key}"),
                title,
                range,
                action::<SERVER>(),
            )
            .render(value, true);
            foundation_ui_runtime::html! {
                <Stack class="kit-combo-section" spacing="4">
                    <Stack axis="horizontal" class="picker-between">{label}{number}</Stack>{slider}
                </Stack>
            }
        })
        .collect::<Vec<_>>();
        foundation_ui_runtime::html! {<Stack width="260" spacing="12">{rows}</Stack>}
    }
}

fn palette<const SERVER: bool>() -> Html {
    let row = |name: &str, kind: &str, values: &[&str]| {
        let id = format!("color-picker-row-{name}");
        let cells = values
            .iter()
            .map(|digits| {
                let key = format!("{kind}-{digits}");
                let class = match palette::dark_swatch(digits).filter(|_| kind == "swatch") {
                    Some(dark) => format!(
                        "picker-tile preview-on-hover themed-swatch color-fill-{digits}ff-{dark}ff"
                    ),
                    None => format!("picker-tile preview-on-hover color-fill-{digits}ff"),
                };
                color_button::<SERVER>(&key, &format!("#{digits}"), class)
                    .with_value(format!("color-picker-{key}"))
                    .render(true)
            })
            .collect::<Vec<_>>();
        foundation_ui_runtime::html! {<Stack id={id} axis="horizontal" spacing="4">{cells}</Stack>}
    };
    let first = row("featured", "swatch", &palette::FEATURED[..11]);
    let last = row("last", "swatch", &palette::FEATURED[11..]);
    let shades = palette::ROWS
        .iter()
        .map(|(name, colors)| row(name, "shade", colors))
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack width="260" spacing="4">
            {first}{last}
            <Stack class="picker-rule picker-grid" spacing="4">{shades}</Stack>
        </Stack>
    }
}
