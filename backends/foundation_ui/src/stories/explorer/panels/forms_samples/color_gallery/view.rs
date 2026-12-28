//! Render a compact accent selector, two form fields, and a cross-platform `ColorPickerSheet`.
use std::num::NonZeroU32;

use super::super::{action, sample_actions, Commands};
use super::{palette, Gallery, Open, SheetReadoutMode, RECENT_SHEET_COLORS, TARGETS};
use crate::{
    components::{
        fields::{
            ColorCardLabels, ColorPicker, ColorPickerPanelConfig, ColorPickerSize,
            ColorSelectOptions, RgbColor,
        },
        overlays::Popover,
        Button, Slider,
    },
    shared::slider::SliderRange,
};
use foundation_ui_runtime::view::template_types::Html;
use foundation_ui_traits::drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark};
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
    let heading = text(
        &format!("{key}-heading"),
        title,
        "picker-section-title",
    );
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
                popup
                    .render(body)
                    .map(|view| {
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
        let hex_digits = format!("{:06X}", self.sheet_color.as_u32());
        let (hue, saturation, lightness) = rgb_to_hsl(self.sheet_color);
        let [_, red, green, blue] = self.sheet_color.as_u32().to_be_bytes();
        let alpha = self.sheet_alpha;

        let badge = foundation_ui_runtime::html! {
            <Stack id={format!("color-sheet-{scope}-badge")} class="color-sheet-hex-badge" axis="horizontal" align="center" spacing="6">
                <Text id={format!("color-sheet-{scope}-hash")} class="color-sheet-hex-hash">{"#"}</Text>
                <Text id={format!("color-sheet-{scope}-hex")} class="color-sheet-hex-value tabular-nums">{hex_digits.clone()}</Text>
            </Stack>
        };

        let wheel = render_color_wheel(
            format!("color-sheet-{scope}-wheel"),
            self.sheet_color,
            hue,
            saturation,
        );

        let slider_id = if scope == "inline" && !matches!(self.open, Some(Open::Picker(_))) {
            String::from("color-picker-alpha")
        } else {
            format!("color-sheet-{scope}-alpha")
        };
        let slider_range =
            SliderRange::new(0, 100, NonZeroU32::MIN).expect("Opacity range is 0 to 100");
        let slider_classes = format!(
            "color-sheet-slider picker-channel-slider picker-slider-alpha picker-hsla-h-{hue} picker-hsla-s-{saturation} picker-hsla-l-{lightness}"
        );
        let slider = Slider::new(slider_id, "Opacity", slider_range, action::<SERVER>())
            .with_utility_classes(slider_classes)
            .render(alpha, true);
        let percent_label = format!("{alpha}%");
        let slider_row = foundation_ui_runtime::html! {
            <Stack id={format!("color-sheet-{scope}-slider-row")} class="color-sheet-slider-row" axis="horizontal" align="center" spacing="10">
                {slider}
                <Text id={format!("color-sheet-{scope}-percent")} class="color-sheet-slider-pct tabular-nums">{percent_label}</Text>
            </Stack>
        };

        let prev_btn = button::<SERVER>("sheet-mode-prev", "Previous color format")
            .with_face("<")
            .with_utility_classes("color-sheet-step-btn center-face")
            .render(true);
        let next_btn = button::<SERVER>("sheet-mode-next", "Next color format")
            .with_face(">")
            .with_utility_classes("color-sheet-step-btn center-face")
            .render(true);

        let readout_cells: Vec<Html> = match self.sheet_mode {
            SheetReadoutMode::Hsla => vec![
                readout_cell(scope, "h", &hue.to_string(), "H", false),
                readout_cell(scope, "s", &saturation.to_string(), "S", false),
                readout_cell(scope, "l", &lightness.to_string(), "L", false),
                readout_cell(scope, "a", &alpha.to_string(), "A", false),
            ],
            SheetReadoutMode::Rgba => vec![
                readout_cell(scope, "r", &red.to_string(), "R", false),
                readout_cell(scope, "g", &green.to_string(), "G", false),
                readout_cell(scope, "b", &blue.to_string(), "B", false),
                readout_cell(scope, "a", &format!("{alpha}%"), "A", false),
            ],
            SheetReadoutMode::Hex => vec![
                readout_cell(scope, "hex", &format!("#{hex_digits}"), "HEX", true),
                readout_cell(scope, "a", &format!("{alpha}%"), "A", false),
            ],
        };

        let readout_row = foundation_ui_runtime::html! {
            <Stack id={format!("color-sheet-{scope}-readout")} class="color-sheet-readout-row" axis="horizontal" align="center" spacing="6">
                {prev_btn}
                {readout_cells}
                {next_btn}
            </Stack>
        };

        let recent_section = self.render_sheet_swatches::<SERVER>(scope);

        foundation_ui_runtime::html! {
            <Stack id={format!("color-sheet-{scope}-card")} class="color-sheet-card" align="center" spacing="18">
                {badge}
                {wheel}
                {slider_row}
                {readout_row}
                {recent_section}
            </Stack>
        }
    }

    fn render_sheet_swatches<const SERVER: bool>(&self, scope: &str) -> Html {
        let mut swatch_rows = Vec::with_capacity(2);
        for row_index in 0..2 {
            let start = row_index * 6;
            let mut row_items = Vec::with_capacity(6);
            for offset in 0..6 {
                let index = start + offset;
                let (name, rgb) = RECENT_SHEET_COLORS[index];
                let color = RgbColor::new(rgb);
                let digits = format!("{:06x}", color.as_u32());
                let active_class = if color == self.sheet_color {
                    " color-sheet-swatch-active"
                } else {
                    ""
                };
                let swatch = button::<SERVER>(&format!("sheet-swatch-{index}"), name)
                    .with_face("")
                    .with_utility_classes(format!(
                        "color-sheet-swatch color-fill-{digits}ff{active_class}"
                    ))
                    .render(true);
                row_items.push(swatch);
            }
            swatch_rows.push(foundation_ui_runtime::html! {
                <Stack id={format!("color-sheet-{scope}-swatch-row-{row_index}")} class="color-sheet-swatch-row" axis="horizontal" align="center" spacing="6">
                    {row_items}
                </Stack>
            });
        }

        foundation_ui_runtime::html! {
            <Stack id={format!("color-sheet-{scope}-recent")} class="color-sheet-swatch-grid" spacing="8">
                <Text id={format!("color-sheet-{scope}-recent-title")} class="color-sheet-recent-title">{"Recent Colors"}</Text>
                {swatch_rows}
            </Stack>
        }
    }
}

fn readout_cell(scope: &str, key: &str, value: &str, label: &str, wide: bool) -> Html {
    let class = if wide {
        "color-sheet-readout-cell color-sheet-readout-wide"
    } else {
        "color-sheet-readout-cell"
    };
    let value_text = value.to_owned();
    let label_text = label.to_owned();
    foundation_ui_runtime::html! {
        <Stack id={format!("color-sheet-{scope}-cell-{key}")} class={class} align="center" spacing="2">
            <Text id={format!("color-sheet-{scope}-val-{key}")} class="color-sheet-readout-val tabular-nums">{value_text}</Text>
            <Text id={format!("color-sheet-{scope}-key-{key}")} class="color-sheet-readout-key">{label_text}</Text>
        </Stack>
    }
}

/// Convert an 8-bit RGB color to integer hue (0..=360), saturation (0..=100), and lightness (0..=100).
fn rgb_to_hsl(color: RgbColor) -> (u32, u32, u32) {
    let [_, r, g, b] = color.as_u32().to_be_bytes().map(i32::from);
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let range = high - low;
    let sum = high + low;
    let round = |value: i32, divisor: i32| {
        u32::try_from((value + divisor / 2) / divisor).unwrap_or(0)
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
    (hue, saturation, round(100 * sum, 510))
}

/// Convert HSV (hue in degrees, saturation and value in 0.0..=1.0) to packed 0xRRGGBBFF.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Clamped 0.0..=255.0 channel values fit safely in u8"
)]
fn hsv_to_rgba(hue_deg: f32, sat: f32, val: f32) -> u32 {
    let h = hue_deg.rem_euclid(360.0);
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
    let to_byte = |channel: f32| ((channel + m).clamp(0.0, 1.0) * 255.0).round() as u32;
    (to_byte(r1) << 24) | (to_byte(g1) << 16) | (to_byte(b1) << 8) | 0xFF
}

/// Render a portable circular color wheel with a white ring indicator at the selected color.
fn render_color_wheel(id: String, selected: RgbColor, hue: u32, saturation: u32) -> Html {
    const SECTORS: usize = 36;
    const RINGS: [(f32, f32, f32); 3] = [
        (0.00, 0.16, 0.25),
        (0.15, 0.32, 0.68),
        (0.31, 0.48, 1.00),
    ];
    let mut marks = Vec::with_capacity(SECTORS * RINGS.len() + 2);
    let step = core::f32::consts::TAU / 36.0;
    let half_pi = core::f32::consts::FRAC_PI_2;

    for (ring_idx, &(r_inner, r_outer, sat)) in RINGS.iter().enumerate() {
        for sector in 0..SECTORS {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Sector index is at most 36"
            )]
            let idx_f = sector as f32;
            let a0 = idx_f * step - half_pi;
            let a1 = (idx_f + 1.02) * step - half_pi;
            let mid_hue = (idx_f + 0.5) * (360.0 / 36.0);
            let color = hsv_to_rgba(mid_hue, sat, 1.0);
            let p0 = [0.5 + r_inner * a0.cos(), 0.5 + r_inner * a0.sin()];
            let p1 = [0.5 + r_outer * a0.cos(), 0.5 + r_outer * a0.sin()];
            let p2 = [0.5 + r_outer * a1.cos(), 0.5 + r_outer * a1.sin()];
            let p3 = [0.5 + r_inner * a1.cos(), 0.5 + r_inner * a1.sin()];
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

    // Place the white ring indicator at the selected color's polar coordinates.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Hue and saturation integers fit cleanly in f32"
    )]
    let angle = (hue as f32).to_radians() - half_pi;
    #[expect(
        clippy::cast_precision_loss,
        reason = "Saturation percentage fits cleanly in f32"
    )]
    let radius = (saturation as f32 / 100.0) * 0.38;
    let cx = 0.5 + radius * angle.cos();
    let cy = 0.5 + radius * angle.sin();
    let selected_rgba = (selected.as_u32() << 8) | 0xFF;

    marks.push(DrawingMark {
        name: String::from("wheel-indicator-fill"),
        color: selected_rgba,
        stroke_width: 0.0,
        commands: circle_commands(cx, cy, 0.048, 16),
    });
    marks.push(DrawingMark {
        name: String::from("wheel-indicator-ring"),
        color: 0xFFFF_FFFF,
        stroke_width: 0.018,
        commands: circle_commands(cx, cy, 0.052, 18),
    });

    let drawing = Drawing {
        fit: DrawingFit::Stretch,
        marks,
    };
    Html::view_element(
        "DrawingSurface",
        vec![
            ("id".into(), id.into()),
            ("class".into(), "color-sheet-wheel".into()),
            ("width".into(), "180".into()),
            ("height".into(), "180".into()),
            ("drawing".into(), drawing.to_attribute().into()),
        ],
        false,
    )
}

fn circle_commands(cx: f32, cy: f32, radius: f32, segments: usize) -> Vec<DrawingCommand> {
    let mut commands = Vec::with_capacity(segments + 1);
    #[expect(
        clippy::cast_precision_loss,
        reason = "Segment count is at most 18"
    )]
    let step = core::f32::consts::TAU / (segments as f32);
    for i in 0..segments {
        #[expect(
            clippy::cast_precision_loss,
            reason = "Segment index is at most 18"
        )]
        let theta = (i as f32) * step;
        let pt = [cx + radius * theta.cos(), cy + radius * theta.sin()];
        if i == 0 {
            commands.push(DrawingCommand::Move(pt));
        } else {
            commands.push(DrawingCommand::Line(pt));
        }
    }
    commands.push(DrawingCommand::Close);
    commands
}
