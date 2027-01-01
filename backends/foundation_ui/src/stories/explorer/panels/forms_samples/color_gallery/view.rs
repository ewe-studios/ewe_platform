//! Render a compact accent selector, two form fields, and a cross-platform `ColorPickerSheet`.

use super::super::{action, sample_actions, Commands};
use super::{palette, Gallery, Open, TARGETS};
use crate::components::{
    fields::{
        ColorCardLabels, ColorPicker, ColorPickerPanelConfig, ColorPickerSize, ColorSelectOptions,
    },
    overlays::Popover,
    Button,
};
use foundation_ui_runtime::view::template_types::Html;
use sample_actions::with_class;

fn button<const SERVER: bool>(key: &str, label: &str) -> Button {
    sample_actions::button::<SERVER, Commands>("ColorPicker", key, label.to_owned())
}

fn text(key: &str, label: &str, class: &str) -> Html {
    let id = format!("color-picker-{key}");
    let label = label.to_owned();
    let class = class.to_owned();
    foundation_ui_runtime::html! {<Text id={id} class={class}>{label}</Text>}
}

fn section(key: &str, title: &str, description: &str, content: Html) -> Html {
    let heading = text(&format!("{key}-heading"), title, "picker-section-title");
    let note = text(
        &format!("{key}-description"),
        description,
        "picker-section-description",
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
        let accent = &self.fields[0];
        let value = accent
            .committed()
            .expect("The accent always has a saved color");
        let card = ColorPicker::new(
            "color-picker-accent",
            "Accent color",
            value,
            action::<SERVER>(),
        )
        .with_opacity(accent.opacity())
        .render_card(
            "color-picker",
            button::<SERVER>("accent", "Accent color"),
            &ColorCardLabels {
                title: "Accent color".into(),
                help: "Used for primary actions and highlights.".into(),
                selected: "Selected color".into(),
                placeholder: "Pick a color".into(),
            },
            self.size,
        );
        let theme = section(
            "theme",
            "Theme Color",
            "Select a color and preview the resulting value.",
            card,
        );
        let trigger_options = ColorSelectOptions {
            size: self.size,
            attach_state: SERVER,
            ..ColorSelectOptions::default()
        };
        let first = self.fields[1].render_trigger(
            "color-picker-first",
            action::<SERVER>(),
            &trigger_options,
        );
        let second = self.fields[2].render_trigger(
            "color-picker-second",
            action::<SERVER>(),
            &trigger_options,
        );
        let fields = foundation_ui_runtime::html! {<Stack class="picker-width" spacing="12">{first}{second}</Stack>};
        let select = section(
            "select",
            "Color Select",
            "A framed field for forms: the whole field opens the picker, like a Select.",
            fields,
        );
        let sheet_open = self.open == Some(Open::Sheet);
        let sheet_trigger_label = if sheet_open {
            "Close ColorPickerSheet"
        } else {
            "Open ColorPickerSheet"
        };
        let sheet_trigger = button::<SERVER>("sheet", sheet_trigger_label)
            .with_utility_classes("color-sheet-trigger center-face")
            .render(true);
        let inline_sheet = self.render_sheet::<SERVER>("inline");
        let sheet_body = foundation_ui_runtime::html! {
            <Stack class="color-sheet-section-body" align="center" spacing="16">
                {sheet_trigger}
                {inline_sheet}
            </Stack>
        };
        let sheet = section(
            "sheet",
            "ColorPickerSheet",
            "Cross-platform color wheel, opacity slider, format stepper, and recent swatches.",
            sheet_body,
        );
        let popup = self.popup::<SERVER>();
        foundation_ui_runtime::html! {<Stack class="kit-combo-section" spacing="0">
            {size}{theme}
            <Stack class="kit-combo-section picker-lower">{select}</Stack>
            <Stack class="kit-combo-section picker-lower">{sheet}</Stack>
            {popup}
        </Stack>}
    }

    fn toolbar<const SERVER: bool>(&self) -> Html {
        let label = format!("Size: {}", self.size.label());
        let trigger = button::<SERVER>("size", &label)
            .with_utility_classes("picker-size center-face")
            .render(true);
        foundation_ui_runtime::html! {<Stack class="kit-combo-section picker-toolbar" align="end">{trigger}</Stack>}
    }

    fn popup<const SERVER: bool>(&self) -> Option<Html> {
        match self.open? {
            Open::Sizes => {
                let options = ColorPickerSize::all()
                    .into_iter()
                    .map(|size| {
                        button::<SERVER>(size.key(), size.label())
                            .with_utility_classes("picker-option menu-item")
                            .with_selected(size == self.size)
                            .render(true)
                    })
                    .collect::<Vec<_>>();
                let body =
                    foundation_ui_runtime::html! {<Stack width="126" spacing="2">{options}</Stack>};
                let mut popup = Popover::new("color-picker-popup", "Choose a value")
                    .with_anchor("color-picker-size");
                popup.open();
                popup.render(body).map(|view| {
                    with_class(
                        view,
                        "popup-top-right popup-dropdown popup-gap-4 dismiss-on-trigger",
                    )
                })
            }
            Open::Picker(index) => {
                let config = ColorPickerPanelConfig::new(
                    "color-picker",
                    action::<SERVER>(),
                    button::<SERVER>("palette", "Palette"),
                    button::<SERVER>("hsla", "HSLA"),
                )
                .with_action_state(SERVER)
                .with_palette(palette::palette());
                self.fields[index].render_popover(
                    "color-picker-popup",
                    "Choose a value",
                    format!("color-picker-{}", TARGETS[index]),
                    &config,
                    self.tab,
                    self.editing,
                )
            }
            Open::Sheet => {
                let body = self.render_sheet::<SERVER>("popup");
                let mut popup = Popover::new("color-picker-popup", "ColorPickerSheet")
                    .with_anchor("color-picker-sheet");
                popup.open();
                popup.render(body).map(|view| {
                    with_class(
                        view,
                        "popup-top-right popup-dropdown popup-gap-4 dismiss-on-trigger",
                    )
                })
            }
        }
    }

    fn render_sheet<const SERVER: bool>(&self, scope: &str) -> Html {
        self.sheet.render_with_buttons(
            &format!("color-sheet-{scope}"),
            action::<SERVER>(),
            |key, label| button::<SERVER>(&format!("sheet-{scope}-{key}"), label),
        )
    }
}
