//! Present the named desktop Button comparisons.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::{
    language::{AnnouncementPriority, LiveRegion},
    overlays::{Progress, ProgressFormat, Spinner},
    visuals::{DrawingCommand, DrawingMark, Icon},
    Button,
};
use foundation_ui_runtime::view::template_types::Html;

use super::action_ref;

pub(super) const ROOT: &str = "button-demo-gallery";
pub(super) const STATUS: &str = "button-demo-last-action";
pub(super) const COUNT: &str = "button-demo-activation-count";
const RESET: &str = "button-demo-reset";
const MULTIPLE: &str = "button-option-multiple";
const SHADOW: &str = "button-option-shadow";

#[derive(Clone, Copy)]
enum Tone {
    Default,
    Primary,
    Secondary,
    Danger,
    Warning,
    Success,
    Info,
    Ghost,
    Link,
    Text,
    Custom,
}

impl Tone {
    const fn class(self, outline: bool) -> &'static str {
        match (self, outline) {
            (Self::Default, _) => "button-demo-default",
            (Self::Primary, false) => "button-demo-primary",
            (Self::Primary, true) => "button-demo-outline-primary",
            (Self::Secondary, _) => "button-demo-secondary",
            (Self::Danger, false) => "button-demo-danger",
            (Self::Danger, true) => "button-demo-outline-danger",
            (Self::Warning, false) => "button-demo-warning",
            (Self::Warning, true) => "button-demo-outline-warning",
            (Self::Success, false) => "button-demo-success",
            (Self::Success, true) => "button-demo-outline-success",
            (Self::Info, false) => "button-demo-info",
            (Self::Info, true) => "button-demo-outline-info",
            (Self::Ghost, _) => "button-demo-ghost",
            (Self::Link, _) => "button-demo-link",
            (Self::Text, _) => "button-demo-text",
            (Self::Custom, false) => "button-demo-custom",
            (Self::Custom, true) => "button-demo-outline-custom",
        }
    }

    const fn glyph_color(self, outline: bool) -> u32 {
        match (self, outline) {
            (Self::Primary, false) => 0xFFFF_FFFF,
            (Self::Danger, _) => 0xCA57_60FF,
            (Self::Custom, _) => 0xAC61_D0FF,
            _ => 0x6685_B7FF,
        }
    }
}

#[derive(Clone, Copy)]
enum Glyph {
    Check,
    Close,
    Maximize,
    Caret,
    Search,
    Info,
    Back,
    Heart,
    Bell,
    Eye,
}

impl Glyph {
    const fn paths(self) -> &'static [&'static [[f32; 2]]] {
        match self {
            Self::Check => &[&[[0.18, 0.52], [0.41, 0.73], [0.82, 0.27]]],
            Self::Close => &[&[[0.23, 0.23], [0.77, 0.77]], &[[0.77, 0.23], [0.23, 0.77]]],
            Self::Maximize => &[
                &[[0.17, 0.37], [0.17, 0.17], [0.37, 0.17]],
                &[[0.63, 0.17], [0.83, 0.17], [0.83, 0.37]],
                &[[0.83, 0.63], [0.83, 0.83], [0.63, 0.83]],
                &[[0.37, 0.83], [0.17, 0.83], [0.17, 0.63]],
            ],
            Self::Caret => &[&[[0.24, 0.38], [0.5, 0.64], [0.76, 0.38]]],
            Self::Search => &[
                &[
                    [0.42, 0.14],
                    [0.63, 0.21],
                    [0.72, 0.42],
                    [0.63, 0.62],
                    [0.42, 0.71],
                    [0.21, 0.62],
                    [0.13, 0.42],
                    [0.21, 0.21],
                    [0.42, 0.14],
                ],
                &[[0.64, 0.64], [0.87, 0.87]],
            ],
            Self::Info => &[
                &[
                    [0.5, 0.12],
                    [0.77, 0.23],
                    [0.88, 0.5],
                    [0.77, 0.77],
                    [0.5, 0.88],
                    [0.23, 0.77],
                    [0.12, 0.5],
                    [0.23, 0.23],
                    [0.5, 0.12],
                ],
                &[[0.5, 0.43], [0.5, 0.7]],
                &[[0.5, 0.28], [0.5, 0.3]],
            ],
            Self::Back => &[
                &[[0.83, 0.5], [0.17, 0.5]],
                &[[0.45, 0.22], [0.17, 0.5], [0.45, 0.78]],
            ],
            Self::Heart => &[&[
                [0.5, 0.82],
                [0.17, 0.49],
                [0.12, 0.32],
                [0.23, 0.18],
                [0.39, 0.18],
                [0.5, 0.29],
                [0.61, 0.18],
                [0.77, 0.18],
                [0.88, 0.32],
                [0.83, 0.49],
                [0.5, 0.82],
            ]],
            Self::Eye => &[
                &[
                    [0.12, 0.5],
                    [0.28, 0.32],
                    [0.5, 0.26],
                    [0.72, 0.32],
                    [0.88, 0.5],
                    [0.72, 0.68],
                    [0.5, 0.74],
                    [0.28, 0.68],
                    [0.12, 0.5],
                ],
                &[[0.5, 0.40], [0.6, 0.5], [0.5, 0.6], [0.4, 0.5], [0.5, 0.40]],
            ],
            Self::Bell => &[
                &[
                    [0.19, 0.68],
                    [0.29, 0.58],
                    [0.3, 0.36],
                    [0.37, 0.22],
                    [0.5, 0.15],
                    [0.63, 0.22],
                    [0.7, 0.36],
                    [0.71, 0.58],
                    [0.81, 0.68],
                    [0.19, 0.68],
                ],
                &[[0.37, 0.8], [0.5, 0.87], [0.63, 0.8]],
            ],
        }
    }
}

#[derive(Clone, Copy)]
enum Face {
    Text,
    Leading(Glyph),
    Trailing(Glyph),
    Glyph(Glyph),
    Custom,
}

#[derive(Clone, Copy)]
struct Demo {
    id: &'static str,
    label: &'static str,
    tone: Tone,
    outline: bool,
    passive: bool,
    face: Face,
}

impl Demo {
    const fn new(id: &'static str, label: &'static str, tone: Tone) -> Self {
        Self {
            id,
            label,
            tone,
            outline: false,
            passive: false,
            face: Face::Text,
        }
    }

    const fn passive(mut self) -> Self {
        self.passive = true;
        self
    }

    const fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    const fn face(mut self, face: Face) -> Self {
        self.face = face;
        self
    }
}

use Tone::{
    Custom, Danger, Default, Ghost, Info, Link, Primary, Secondary, Success, Text, Warning,
};

const PRESSED: &[Demo] = &[Demo::new("custom-pressed-style", "Press me", Default)];
const VARIANTS: &[Demo] = &[
    Demo::new("button-0", "Default", Default),
    Demo::new("button-1", "Primary", Primary),
    Demo::new("button-2", "Secondary", Secondary),
    Demo::new("button-4", "Danger", Danger),
    Demo::new("button-4-warning", "Warning", Warning),
    Demo::new("button-4-success", "Success", Success),
    Demo::new("button-5-info", "Info", Info),
    Demo::new("button-5-ghost", "Ghost", Ghost),
    Demo::new("button-5-link", "Link", Link),
    Demo::new("button-5-text", "Text", Text),
];
const ICONS: &[Demo] = &[
    Demo::new("button-icon-1", "Confirm", Default)
        .outline()
        .face(Face::Leading(Glyph::Check)),
    Demo::new("button-icon-2", "Abort", Default)
        .outline()
        .face(Face::Leading(Glyph::Close)),
    Demo::new("button-icon-3", "Maximize", Default)
        .outline()
        .face(Face::Leading(Glyph::Maximize)),
    Demo::new("button-icon-4", "Custom child", Default).face(Face::Custom),
    Demo::new("button-icon-5-ghost", "Confirm", Ghost).face(Face::Leading(Glyph::Check)),
    Demo::new("button-icon-6-link", "Link", Link).face(Face::Leading(Glyph::Check)),
    Demo::new("button-icon-6-text", "Text Button", Text).face(Face::Leading(Glyph::Check)),
];
const OUTLINES: &[Demo] = &[
    Demo::new("button-outline-1", "Primary Button", Primary).outline(),
    Demo::new("button-outline-2", "Normal Button", Default).outline(),
    Demo::new("button-outline-4-danger", "Danger Button", Danger).outline(),
    Demo::new("button-outline-4-warning", "Warning Button", Warning).outline(),
    Demo::new("button-outline-4-success", "Success Button", Success).outline(),
    Demo::new("button-outline-5-info", "Info Button", Info).outline(),
    Demo::new("button-outline-5-ghost", "Ghost Button", Ghost).outline(),
    Demo::new("button-outline-5-link", "Link Button", Link).outline(),
    Demo::new("button-outline-5-text", "Text Button", Text).outline(),
];
const DROPDOWN: &[Demo] = &[
    Demo::new("button-dropdown-caret-primary", "Primary Button", Primary)
        .face(Face::Trailing(Glyph::Caret)),
    Demo::new("button-dropdown-caret-default", "Default Button", Default)
        .face(Face::Trailing(Glyph::Caret)),
    Demo::new("button-outline-3", "Secondary Button", Secondary).face(Face::Trailing(Glyph::Caret)),
    Demo::new("button-dropdown-caret-ghost", "Ghost Button", Ghost)
        .face(Face::Trailing(Glyph::Caret)),
    Demo::new("button-dropdown-caret-link", "Link Button", Link).face(Face::Trailing(Glyph::Caret)),
    Demo::new("button-dropdown-caret-small", "Small Button", Default)
        .outline()
        .face(Face::Trailing(Glyph::Caret)),
];
const HORIZONTAL: &[Demo] = &[
    Demo::new("button-one", "One", Default).outline(),
    Demo::new("button-two", "Two", Default).outline(),
    Demo::new("button-three", "Three", Default).outline(),
];
const VERTICAL: &[Demo] = &[
    Demo::new("button-vertical-one", "One", Default).outline(),
    Demo::new("button-vertical-two", "Two", Default).outline(),
    Demo::new("button-vertical-three", "Three", Default).outline(),
];
const ICON_ONLY: &[Demo] = &[
    Demo::new("icon-button-primary", "Search", Primary).face(Face::Glyph(Glyph::Search)),
    Demo::new("icon-button-secondary", "Info", Secondary)
        .passive()
        .face(Face::Glyph(Glyph::Info)),
    Demo::new("icon-button-danger", "Close", Danger).face(Face::Glyph(Glyph::Close)),
    Demo::new("icon-button-small-primary", "Search", Primary).face(Face::Glyph(Glyph::Search)),
    Demo::new("icon-button-outline", "Search", Default)
        .outline()
        .face(Face::Glyph(Glyph::Search)),
    Demo::new("icon-button-ghost", "Back", Ghost).face(Face::Glyph(Glyph::Back)),
];
const CUSTOM_SIZE: &[Demo] =
    &[Demo::new("icon-button-9", "Favorite", Ghost).face(Face::Glyph(Glyph::Heart))];
const CUSTOM_COLOR: &[Demo] = &[
    Demo::new("button-6-custom", "Custom Button", Custom),
    Demo::new("button-outline-6-custom", "Outline Button", Custom).outline(),
    Demo::new("button-outline-6-custom-1", "Icon Button", Custom)
        .outline()
        .face(Face::Leading(Glyph::Bell)),
];

const ACTIONS: &[&[Demo]] = &[
    PRESSED,
    VARIANTS,
    ICONS,
    OUTLINES,
    DROPDOWN,
    HORIZONTAL,
    VERTICAL,
    ICON_ONLY,
    CUSTOM_SIZE,
    CUSTOM_COLOR,
];

#[derive(Clone, Copy)]
struct OptionSpec {
    id: &'static str,
    selection: &'static str,
    label: &'static str,
    mask: u8,
}

const OPTIONS: [OptionSpec; 4] = [
    OptionSpec {
        id: "button-option-disabled",
        selection: "disabled-toggle-button",
        label: "Disabled",
        mask: 1,
    },
    OptionSpec {
        id: "button-option-loading",
        selection: "loading-toggle-button",
        label: "Loading",
        mask: 2,
    },
    OptionSpec {
        id: "button-option-selected",
        selection: "selected-toggle-button",
        label: "Selected",
        mask: 4,
    },
    OptionSpec {
        id: "button-option-compact",
        selection: "compact-toggle-button",
        label: "Compact",
        mask: 8,
    },
];
const DISABLED: u8 = 1;
const LOADING: u8 = 2;
const SELECTED: u8 = 4;
const COMPACT: u8 = 8;
const SIZES: [(&str, &str, &str); 4] = [
    ("button-size-xs", "Extra small", "button-demo-xs"),
    ("button-size-small", "Small", "button-demo-small"),
    ("button-size-medium", "Medium", "button-demo-medium"),
    ("button-size-large", "Large", "button-demo-large"),
];

#[derive(Debug)]
pub(super) struct State {
    options: u8,
    size: usize,
    multiple: bool,
    shadow: bool,
    count: usize,
    last: Option<&'static str>,
}

impl std::default::Default for State {
    fn default() -> Self {
        Self {
            options: 0,
            size: 2,
            multiple: false,
            shadow: true,
            count: 0,
            last: None,
        }
    }
}

pub(super) enum Change {
    Replace,
    Receipt,
}

impl State {
    fn selected(&self, mask: u8) -> bool {
        self.options & mask != 0
    }

    fn available(&self) -> bool {
        self.options & (DISABLED | LOADING) == 0
    }

    pub(super) fn activate(&mut self, name: &str) -> Option<Change> {
        if let Some(option) = OPTIONS
            .iter()
            .find(|option| option.id == name || option.selection == name)
        {
            if option.selection == name && !self.multiple {
                self.options = if self.selected(option.mask) {
                    0
                } else {
                    option.mask
                };
            } else {
                self.options ^= option.mask;
            }
        } else if let Some(size) = SIZES.iter().position(|(id, _, _)| *id == name) {
            self.size = size;
        } else {
            match name {
                RESET => *self = Self::default(),
                MULTIPLE => self.multiple = !self.multiple,
                SHADOW => self.shadow = !self.shadow,
                _ => {
                    let demo = ACTIONS
                        .iter()
                        .flat_map(|section| section.iter())
                        .find(|demo| demo.id == name)?;
                    if !self.available() || demo.passive {
                        return None;
                    }
                    self.count = self.count.saturating_add(1);
                    self.last = Some(demo.label);
                    return Some(Change::Receipt);
                }
            }
        }
        Some(Change::Replace)
    }
}

fn button<const SERVER: bool>(
    id: &'static str,
    label: impl Into<foundation_ui_runtime::view::template_types::HtmlText>,
) -> Button {
    let button = Button::new(id, label, action_ref::<SERVER>()).with_value(id);
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn glyph(id: String, shape: Glyph, color: u32) -> Html {
    let commands = shape
        .paths()
        .iter()
        .flat_map(|path| {
            path.iter().enumerate().map(|(i, point)| {
                if i == 0 {
                    DrawingCommand::Move(*point)
                } else {
                    DrawingCommand::Line(*point)
                }
            })
        })
        .collect();
    Icon::new(id, "")
        .with_utility_classes("button-demo-glyph")
        .render_inline(vec![DrawingMark {
            name: "symbol".into(),
            color,
            stroke_width: 0.075,
            commands,
        }])
        .expect("Use validated normalized glyph geometry")
}

fn demo_button<const SERVER: bool>(state: &State, demo: Demo, extra: &str) -> Html {
    let size = match demo.id {
        "icon-button-9" => "button-demo-fixed-icon",
        "icon-button-small-primary" | "button-dropdown-caret-small" => "button-demo-small",
        _ if state.selected(COMPACT) => "button-demo-compact",
        _ => SIZES[state.size].2,
    };
    let tone = demo.tone.class(demo.outline);
    let shadow = if demo.id == "custom-pressed-style" && state.shadow {
        " button-demo-shadow"
    } else {
        ""
    };
    let button = if demo.passive {
        Button::passive(demo.id, demo.label)
    } else {
        button::<SERVER>(demo.id, demo.label)
    }
    .with_utility_classes(format!("button-demo {tone} {size}{shadow} {extra}"))
    .with_selected(state.selected(SELECTED));
    let available = !state.selected(DISABLED) && (demo.passive || !state.selected(LOADING));
    if state.selected(LOADING) {
        let spinner = Spinner::new(format!("{}-busy", demo.id), "Loading")
            .compact()
            .render();
        let label = (!matches!(demo.face, Face::Glyph(_))).then_some(demo.label);
        let face = foundation_ui_runtime::html! {
            <Stack class="button-demo-face" axis="horizontal" spacing="5">{spinner}<Text>{label.unwrap_or_default()}</Text></Stack>
        };
        return button.render_with_content(face, available);
    }
    let (shape, leading, label) = match demo.face {
        Face::Text => return button.render(available),
        Face::Leading(shape) => (shape, true, Some(demo.label)),
        Face::Trailing(shape) => (shape, false, Some(demo.label)),
        Face::Glyph(shape) => (shape, true, None),
        Face::Custom => {
            let color = demo.tone.glyph_color(demo.outline);
            let caret = glyph(format!("{}-caret", demo.id), Glyph::Caret, color);
            let eye = glyph(format!("{}-eye", demo.id), Glyph::Eye, color);
            let caption = demo.label;
            let face = foundation_ui_runtime::html! {
                <Stack class="button-demo-face" axis="horizontal" spacing="5"><Text>{caption}</Text>{caret}{eye}</Stack>
            };
            return button.render_with_content(face, available);
        }
    };
    let mark = glyph(
        format!("{}-glyph", demo.id),
        shape,
        demo.tone.glyph_color(demo.outline),
    );
    let (left, right) = if leading {
        (Some(mark), None)
    } else {
        (None, Some(mark))
    };
    let face = foundation_ui_runtime::html! {
        <Stack class="button-demo-face" axis="horizontal" spacing="5">{left}<Text>{label.unwrap_or_default()}</Text>{right}</Stack>
    };
    button.render_with_content(face, available)
}

fn controls<const SERVER: bool>(state: &State) -> Html {
    let options = OPTIONS
        .iter()
        .map(|option| {
            button::<SERVER>(option.id, option.label)
                .with_selected(state.selected(option.mask))
                .render(true)
        })
        .collect::<Vec<_>>();
    let choices = SIZES
        .iter()
        .enumerate()
        .map(|(i, (name, label, _))| {
            button::<SERVER>(name, *label)
                .with_selected(state.size == i)
                .render(true)
        })
        .collect::<Vec<_>>();
    let shadow = button::<SERVER>(SHADOW, "Shadow")
        .with_selected(state.shadow)
        .render(true);
    let multiple = button::<SERVER>(MULTIPLE, "Multiple selection")
        .with_selected(state.multiple)
        .render(true);
    let reset = button::<SERVER>(RESET, "Reset examples").render(true);
    foundation_ui_runtime::html! {
        <Stack spacing="8">
            <Stack axis="horizontal" class="explorer-wrapping-row" spacing="6">{choices}</Stack>
            <Stack axis="horizontal" class="explorer-wrapping-row" spacing="6">{options}{shadow}{multiple}{reset}</Stack>
        </Stack>
    }
}

fn section(
    name: &'static str,
    title: Cow<'static, str>,
    description: Cow<'static, str>,
    content: Html,
) -> Html {
    foundation_ui_runtime::html! {
        <Stack id={name} class="button-demo-section" spacing="6">
            <Text class="button-demo-heading">{title}</Text>
            <Text class="button-demo-description">{description}</Text>
            <Stack class="button-demo-card">{content}</Stack>
        </Stack>
    }
}

fn row<const SERVER: bool>(state: &State, demos: &[Demo]) -> Html {
    let choices = demos
        .iter()
        .map(|demo| demo_button::<SERVER>(state, *demo, ""))
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack class="button-demo-row explorer-wrapping-row" axis="horizontal" spacing="8">{choices}</Stack>
    }
}

fn group<const SERVER: bool>(state: &State, demos: &[Demo], axis: &'static str) -> Html {
    let choices = demos
        .iter()
        .map(|demo| demo_button::<SERVER>(state, *demo, "button-demo-segment"))
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack class="button-demo-row" axis="horizontal">
            <Stack class="button-demo-joined" axis={axis} spacing="0">{choices}</Stack>
        </Stack>
    }
}

fn selection<const SERVER: bool>(state: &State) -> Html {
    let toggles = OPTIONS
        .iter()
        .map(|option| {
            button::<SERVER>(option.selection, option.label)
                .with_utility_classes("button-demo-segment")
                .with_selected(state.selected(option.mask))
                .render(true)
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack class="button-demo-row button-demo-joined explorer-wrapping-row" axis="horizontal" spacing="0">{toggles}</Stack>
    }
}

fn progress() -> Html {
    let rows = [25_u8, 35, 68, 85]
        .into_iter()
        .enumerate()
        .map(|(index, percent)| {
            let id = index + 1;
            let value = Progress::new(
                format!("circle-progress-{id}"),
                format!("Installing {percent}%"),
            )
            .with_value(u64::from(percent), 100)
            .render(ProgressFormat::Radial);
            let ring = |value: u8| {
                (0_u8..=32)
                    .map(|step| {
                        let angle = std::f32::consts::TAU * f32::from(step) * f32::from(value)
                            / 3200.
                            - std::f32::consts::FRAC_PI_2;
                        let point = [0.5 + 0.36 * angle.cos(), 0.5 + 0.36 * angle.sin()];
                        if step == 0 {
                            DrawingCommand::Move(point)
                        } else {
                            DrawingCommand::Line(point)
                        }
                    })
                    .collect()
            };
            let arc = Icon::new(format!("progress-button-{id}-ring"), "")
                .with_utility_classes("button-demo-glyph")
                .render_inline(vec![
                    DrawingMark {
                        name: "track".into(),
                        color: 0xA5B3_C4FF,
                        stroke_width: 0.12,
                        commands: ring(100),
                    },
                    DrawingMark {
                        name: "fill".into(),
                        color: if index == 0 { 0xFFFF_FFFF } else { 0x426E_CEFF },
                        stroke_width: 0.12,
                        commands: ring(percent),
                    },
                ])
                .expect("Use finite progress geometry");
            let name = format!("progress-button-{id}");
            let label = "Installing…";
            let style = if index == 0 {
                "button-demo-progress button-demo-primary"
            } else {
                "button-demo-progress"
            };
            foundation_ui_runtime::html! {
                <Stack id={name} class={style} axis="horizontal" align="center" spacing="5">
                    {arc}<Text>{label}</Text>{value}
                </Stack>
            }
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack class="button-demo-row explorer-wrapping-row" axis="horizontal" spacing="8">{rows}</Stack>
    }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let section_controls = controls::<SERVER>(state);
    let entries = [
        section(
            "button-section-pressed",
            foundation_i18n::text!(ctx, "Pressed style"),
            "Press the button to compare its shadow.".into(),
            row::<SERVER>(state, PRESSED),
        ),
        section(
            "button-section-variants",
            foundation_i18n::text!(ctx, "Variants"),
            "Compare action priorities.".into(),
            row::<SERVER>(state, VARIANTS),
        ),
        section(
            "button-section-icons",
            foundation_i18n::text!(ctx, "Icons"),
            "Compare icons before and after labels.".into(),
            row::<SERVER>(state, ICONS),
        ),
        section(
            "button-section-progress",
            foundation_i18n::text!(ctx, "Progress"),
            "Compare four measured values.".into(),
            progress(),
        ),
        section(
            "button-section-outline",
            foundation_i18n::text!(ctx, "Outline"),
            "Compare outlined and quiet controls.".into(),
            row::<SERVER>(state, OUTLINES),
        ),
        section(
            "button-section-dropdown",
            foundation_i18n::text!(ctx, "Dropdown"),
            "Compare caret treatments.".into(),
            row::<SERVER>(state, DROPDOWN),
        ),
        section(
            "button-section-horizontal",
            foundation_i18n::text!(ctx, "Horizontal group"),
            "Run one command in a horizontal group.".into(),
            group::<SERVER>(state, HORIZONTAL, "horizontal"),
        ),
        section(
            "button-section-vertical",
            foundation_i18n::text!(ctx, "Vertical group"),
            "Run one command in a vertical group.".into(),
            group::<SERVER>(state, VERTICAL, "vertical"),
        ),
        section(
            "button-section-selection",
            foundation_i18n::text!(ctx, "Selection group"),
            "Select options in single or multiple mode.".into(),
            selection::<SERVER>(state),
        ),
        section(
            "button-section-icon-only",
            foundation_i18n::text!(ctx, "Icon-only"),
            "Activate compact controls with accessible names.".into(),
            row::<SERVER>(state, ICON_ONLY),
        ),
        section(
            "button-section-custom-size",
            foundation_i18n::text!(ctx, "Custom size"),
            "Use one 24-point icon control.".into(),
            row::<SERVER>(state, CUSTOM_SIZE),
        ),
        section(
            "button-section-custom-color",
            foundation_i18n::text!(ctx, "Custom color"),
            "Compare three custom color treatments.".into(),
            row::<SERVER>(state, CUSTOM_COLOR),
        ),
    ]
    .into_iter()
    .collect::<Vec<_>>();
    let count = foundation_i18n::text!(ctx, "Example activations: {count}", count = state.count);
    let last = state.last.map_or_else(
        || foundation_i18n::text!(ctx, "No example activated"),
        |label| foundation_i18n::text!(ctx, "Activated: {label}", label = label),
    );
    let mut receipt = LiveRegion::new(STATUS, AnnouncementPriority::Polite);
    receipt.update(last);
    let receipt = receipt.render();
    foundation_ui_runtime::html! {
        <Stack id={ROOT} class="button-demo-gallery" spacing="16">
            {section_controls}
            <Stack spacing="3">{receipt}<Text id={COUNT}>{count}</Text></Stack>
            {entries}
        </Stack>
    }
}
