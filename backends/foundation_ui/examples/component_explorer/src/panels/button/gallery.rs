//! Present the named desktop Button comparisons.

use foundation_context::Ctx;
use foundation_ui::components::{
    visuals::{DrawingCommand, DrawingMark, Icon},
    Button,
};
use foundation_ui_runtime::view::template_types::Html;

use super::{action_ref, icons::Glyph};

pub(super) const ROOT: &str = "button-demo-gallery";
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
    Demo::new("button-icon-4", "Custom Child", Default).face(Face::Custom),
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
    Demo::new("icon-button-secondary", "Info", Default)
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
    ("button-size-xs", "XSmall", "button-demo-xs"),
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
    menu: Option<&'static str>,
}

impl std::default::Default for State {
    fn default() -> Self {
        Self {
            options: 0,
            size: 2,
            multiple: false,
            shadow: true,
            menu: None,
        }
    }
}

pub(super) enum Change {
    Replace,
    NoUpdate,
}

impl State {
    fn selected(&self, mask: u8) -> bool {
        self.options & mask != 0
    }

    fn loading(&self, id: &str) -> bool {
        self.selected(LOADING) && !HORIZONTAL.iter().chain(VERTICAL).any(|item| item.id == id)
    }

    pub(super) fn activate(&mut self, name: &str) -> Option<Change> {
        if let Some(id) = ["story-size", "button-options"]
            .into_iter()
            .find(|id| *id == name)
        {
            self.menu = (self.menu != Some(id)).then_some(id);
            return Some(Change::Replace);
        }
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
                MULTIPLE => self.multiple = !self.multiple,
                SHADOW => self.shadow = !self.shadow,
                _ => {
                    let demo = ACTIONS
                        .iter()
                        .flat_map(|section| section.iter())
                        .find(|demo| demo.id == name)?;
                    if self.selected(DISABLED)
                        || self.loading(name)
                        || demo.passive
                        || matches!(demo.face, Face::Glyph(_))
                    {
                        return None;
                    }
                    return Some(Change::NoUpdate);
                }
            }
        }
        self.menu = None;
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

fn face_style(state: &State, demo: Demo, joined: &str) -> String {
    let mut classes = format!(
        "button-demo center-face selected-face {} {} {joined}",
        demo.tone.class(demo.outline),
        SIZES[state.size].2
    );
    if demo.id == "icon-button-danger" {
        classes.push_str(" button-icon-danger");
    }
    if state.selected(COMPACT) && demo.id != "custom-pressed-style" {
        classes.push_str(
            [
                "",
                " button-compact-small",
                " button-compact",
                " button-compact",
            ][state.size],
        );
    }
    if matches!(demo.tone, Tone::Link | Tone::Text) {
        classes.push_str(
            [
                " button-inline-xs",
                " button-inline-small",
                " button-inline-medium",
                " button-inline-large",
            ][state.size],
        );
        if demo.outline {
            classes.push_str(" button-inline-outline");
        }
    }
    if state.selected(SELECTED) {
        classes.push_str(" button-demo-selected");
    }
    if state.loading(demo.id) && !state.selected(DISABLED) {
        classes.push_str(" loading-face");
    }
    if state.selected(DISABLED) {
        classes.push_str(match (demo.tone, demo.outline) {
            (Tone::Custom, true) => " button-disabled-outline-custom",
            (Tone::Custom, false) => " button-disabled-custom",
            _ => " button-demo-disabled",
        });
    }
    if matches!(demo.face, Face::Glyph(_)) {
        classes.push_str(if demo.id == "icon-button-9" {
            " button-demo-fixed-icon"
        } else {
            [
                " button-square-xs",
                " button-square-small",
                " button-square",
                " button-square",
            ][state.size]
        });
    }
    if state.size == 2 && !state.selected(COMPACT) && !state.loading(demo.id) {
        classes.push_str(match demo.id {
            "button-6-custom" => " button-custom-width",
            "button-outline-6-custom" => " button-custom-outline-width",
            "button-outline-6-custom-1" => " button-custom-bell-width",
            _ => "",
        });
    }
    if demo.id == "custom-pressed-style" && state.shadow && !state.selected(DISABLED) {
        classes.push_str(" button-demo-shadow");
    }
    classes
}

fn demo_button<const SERVER: bool>(state: &State, demo: Demo, joined: &str) -> Html {
    let loading = state.loading(demo.id);
    let available = !state.selected(DISABLED);
    let icon_only = matches!(demo.face, Face::Glyph(_));
    let button = if demo.passive || icon_only || loading {
        Button::passive(demo.id, demo.label)
    } else {
        button::<SERVER>(demo.id, demo.label)
    }
    .with_utility_classes(face_style(state, demo, joined))
    .with_selected(state.selected(SELECTED));
    let size = [12, 14, 16, 24][state.size];
    let tint = match demo.tone {
        Tone::Primary if !demo.outline => "button-inverse-icon",
        Tone::Danger if icon_only || demo.outline => "button-danger-icon",
        Tone::Danger => "button-light-icon",
        Tone::Ghost => "button-ghost-icon",
        Tone::Custom => "button-custom-icon",
        _ => "button-neutral-icon",
    };
    let label = demo.label;
    let glyph = |shape: Glyph| shape.render(format!("{}-glyph", demo.id), size, tint);
    let spinner = || {
        let shape = if matches!(demo.id, "icon-button-primary" | "icon-button-ghost") {
            Glyph::LoaderCircle
        } else {
            Glyph::Loader
        };
        shape.render(format!("{}-busy", demo.id), size, tint)
    };
    if let Face::Glyph(shape) = demo.face {
        let image = if loading { spinner() } else { glyph(shape) };
        return button.render_with_content(image, available);
    }
    let left = match demo.face {
        _ if loading => Some(spinner()),
        Face::Text => return button.render(available),
        Face::Leading(shape) => Some(glyph(shape)),
        _ => None,
    };
    let gap = if state.size < 2 { "4" } else { "8" };
    let content = if matches!(demo.face, Face::Custom) {
        let child_size = [12, 14, 14, 16][state.size];
        let caret = Glyph::Caret.render(format!("{}-caret", demo.id), child_size, tint);
        let eye = Glyph::Eye.render(format!("{}-eye", demo.id), child_size, tint);
        foundation_ui_runtime::html! {
            <Stack class="button-demo-face" axis="horizontal" spacing="8">
                <Text>{label}</Text>{caret}{eye}
            </Stack>
        }
    } else {
        foundation_ui_runtime::html! { <Text>{label}</Text> }
    };
    let right = match demo.face {
        Face::Trailing(shape) => Some(shape.render(
            format!("{}-glyph", demo.id),
            size,
            &format!("{tint} button-caret"),
        )),
        _ => None,
    };
    let face = foundation_ui_runtime::html! {
        <Stack class="button-demo-face" axis="horizontal" spacing={gap}>
            {left}{content}{right}
        </Stack>
    };
    button.render_with_content(face, available)
}

fn menu<const SERVER: bool>(state: &State, key: &'static str, caption: String) -> Html {
    let expanded = state.menu == Some(key);
    let trigger = button::<SERVER>(key, caption)
        .with_utility_classes("accordion-tool button-tool center-face menu-trigger selected-face")
        .with_selected(expanded)
        .render(true);
    let choices = expanded.then(|| menu_entries::<SERVER>(state, key));
    let id = format!("{key}-menu");
    foundation_ui_runtime::html! {<Stack id={id} class="menu" spacing="0">{trigger}{choices}</Stack>}
}

fn menu_entries<const SERVER: bool>(state: &State, key: &'static str) -> Html {
    let item = |id, label: &'static str, checked| {
        button::<SERVER>(id, label)
            .with_selected(checked)
            .with_utility_classes("menu-item accordion-option avatar-choice selected-face")
            .render(true)
    };
    let mut items = Vec::new();
    if key == "story-size" {
        for (i, (id, label, _)) in SIZES.into_iter().enumerate() {
            items.push(item(id, label, state.size == i));
        }
    } else {
        for option in OPTIONS {
            items.push(item(option.id, option.label, state.selected(option.mask)));
        }
        items.push(item(SHADOW, "Shadow", state.shadow));
        let divider = foundation_ui_runtime::html! {<Stack id="button-option-divider" class="accordion-divider"/>};
        items.push(divider);
        items.push(item(MULTIPLE, "Multiple selection", state.multiple));
    }
    let id = format!("{key}-choices");
    let class = format!("menu-entries button-demo-menu popup-anchor-{key} popup-top-right");
    foundation_ui_runtime::html! {<Stack id={id} class={class}>{items}</Stack>}
}

fn section(
    key: &str,
    title: std::borrow::Cow<'static, str>,
    description: &'static str,
    content: Html,
) -> Html {
    let name = format!("button-section-{key}");
    let frame = format!("{name}-frame");
    let caption = (!description.is_empty()).then(|| {
        foundation_ui_runtime::html! {<Text class="button-demo-description">{description}</Text>}
    });
    foundation_ui_runtime::html! {
        <Stack id={name} class="button-demo-section" spacing="0">
            <Text class="button-demo-heading">{title}</Text>{caption}
            <Stack id={frame} class="button-demo-card" align="center">{content}</Stack>
        </Stack>
    }
}

fn row<const SERVER: bool>(state: &State, demos: &[Demo]) -> Html {
    let choices = demos
        .iter()
        .map(|demo| demo_button::<SERVER>(state, *demo, ""))
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {<Stack class="button-demo-row" axis="horizontal" spacing="16">{choices}</Stack>}
}

fn rows<const SERVER: bool>(state: &State, lines: &[&[Demo]]) -> Html {
    let children = lines
        .iter()
        .map(|line| row::<SERVER>(state, line))
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {<Stack class="example-block" spacing="16">{children}</Stack>}
}

fn group<const SERVER: bool>(state: &State, vertical: bool) -> Html {
    let (axis, items, classes) = if vertical {
        (
            "vertical",
            VERTICAL,
            ["joined-top", "joined-middle", "joined-bottom"],
        )
    } else {
        (
            "horizontal",
            HORIZONTAL,
            ["joined-left", "joined-center", "joined-right"],
        )
    };
    let choices = items
        .iter()
        .zip(classes)
        .map(|(item, class)| demo_button::<SERVER>(state, *item, class))
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {<Stack class="button-demo-joined" axis={axis} spacing="0">{choices}</Stack>}
}

fn selection<const SERVER: bool>(state: &State) -> Html {
    let toggles = OPTIONS
        .iter()
        .zip([
            "joined-left",
            "joined-center",
            "joined-center",
            "joined-right",
        ])
        .map(|(option, edge)| {
            let selected = state.selected(option.mask);
            let fill = if selected {
                "button-demo-selected"
            } else {
                "button-demo-default"
            };
            let padding = [
                "",
                "button-compact-small",
                "button-compact",
                "button-compact",
            ][state.size];
            button::<SERVER>(option.selection, option.label)
                .with_selected(selected)
                .with_utility_classes(format!(
                    "button-demo center-face selected-face {} {edge} {fill} {padding}",
                    SIZES[state.size].2
                ))
                .render(true)
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {<Stack class="button-demo-joined" axis="horizontal" spacing="0">{toggles}</Stack>}
}
fn progress(state: &State) -> Html {
    let rows = [25_u8, 35, 68, 85]
        .into_iter()
        .enumerate()
        .map(|(index, percent)| {
            let id = index + 1;
            let ring = |value: u8| {
                (0_u8..=32)
                    .map(|step| {
                        let angle = std::f32::consts::TAU * f32::from(step) * f32::from(value)
                            / 3200.
                            - std::f32::consts::FRAC_PI_2;
                        let point = [0.5 + 0.425 * angle.cos(), 0.5 + 0.425 * angle.sin()];
                        if step == 0 {
                            DrawingCommand::Move(point)
                        } else {
                            DrawingCommand::Line(point)
                        }
                    })
                    .collect()
            };
            let arc = Icon::new(format!("progress-button-{id}-ring"), "")
                .with_utility_classes(if index == 0 {
                    "button-demo-glyph button-primary-ring"
                } else {
                    "button-demo-glyph button-default-ring"
                })
                .render_inline(vec![
                    DrawingMark {
                        name: "track".into(),
                        color: if index == 0 { 0xFAFA_FA33 } else { 0x1717_1733 },
                        stroke_width: 0.15,
                        commands: ring(100),
                    },
                    DrawingMark {
                        name: "fill".into(),
                        color: if index == 0 { 0xFAFA_FAFF } else { 0x1717_17FF },
                        stroke_width: 0.15,
                        commands: ring(percent),
                    },
                ])
                .expect("Use finite progress geometry");
            let name = format!("progress-button-{id}");
            let label = "Installing...";
            let style = if index == 0 {
                "button-demo-primary"
            } else {
                "button-demo-default"
            };
            let style = format!(
                "button-demo button-demo-progress {style} {}",
                SIZES[state.size].2
            );
            foundation_ui_runtime::html! {
                <Stack id={name} class={style} axis="horizontal" align="center" spacing="5">
                    {arc}<Text>{label}</Text>
                </Stack>
            }
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack class="button-demo-row" axis="horizontal" spacing="16">{rows}</Stack>
    }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let size = menu::<SERVER>(
        state,
        "story-size",
        format!("Size: {}", SIZES[state.size].1),
    );
    let options = menu::<SERVER>(state, "button-options", "Options".to_owned());
    let entries = [
        section(
            "pressed",
            foundation_i18n::text!(ctx, "Pressed style"),
            "",
            row::<SERVER>(state, PRESSED),
        ),
        section(
            "variants",
            foundation_i18n::text!(ctx, "Variants"),
            "Visual treatments communicate action priority.",
            rows::<SERVER>(state, &[&VARIANTS[..5], &VARIANTS[5..]]),
        ),
        section(
            "icons",
            foundation_i18n::text!(ctx, "Icons"),
            "Icons can lead labels or appear in custom content.",
            row::<SERVER>(state, ICONS),
        ),
        section(
            "progress",
            foundation_i18n::text!(ctx, "Progress"),
            "Buttons can show determinate progress.",
            progress(state),
        ),
        section(
            "outline",
            foundation_i18n::text!(ctx, "Outline"),
            "Outlined treatments keep actions visually quiet.",
            rows::<SERVER>(state, &[&OUTLINES[..3], &OUTLINES[3..7], &OUTLINES[7..]]),
        ),
        section(
            "dropdown",
            foundation_i18n::text!(ctx, "Dropdown"),
            "A caret indicates an attached menu.",
            rows::<SERVER>(state, &[&DROPDOWN[..3], &DROPDOWN[3..]]),
        ),
        section(
            "horizontal",
            foundation_i18n::text!(ctx, "Horizontal group"),
            "",
            group::<SERVER>(state, false),
        ),
        section(
            "vertical",
            foundation_i18n::text!(ctx, "Vertical group"),
            "",
            group::<SERVER>(state, true),
        ),
        section(
            "selection",
            foundation_i18n::text!(ctx, "Selection group"),
            "Groups support single or multiple selection.",
            selection::<SERVER>(state),
        ),
        section(
            "icon-only",
            foundation_i18n::text!(ctx, "Icon-only"),
            "Compact actions can omit visible labels.",
            row::<SERVER>(state, ICON_ONLY),
        ),
        section(
            "custom-size",
            foundation_i18n::text!(ctx, "Custom size"),
            "A fixed pixel size is available for compact icon actions.",
            row::<SERVER>(state, CUSTOM_SIZE),
        ),
        section(
            "custom-color",
            foundation_i18n::text!(ctx, "Custom color"),
            "",
            row::<SERVER>(state, CUSTOM_COLOR),
        ),
    ]
    .into_iter()
    .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack id={ROOT} class="button-demo-gallery" spacing="24">
            <Stack class="accordion-end" axis="horizontal" spacing="0">{size}{options}</Stack>
            <Stack class="example-block" spacing="48">{entries}</Stack>
        </Stack>
    }
}
