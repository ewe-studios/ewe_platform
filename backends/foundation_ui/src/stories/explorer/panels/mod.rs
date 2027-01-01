//! Register the interactive gallery samples and their shared detail state.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, RegistrationError},
    view::template_types::{Html, Part},
};

use foundation_ui_wire::{MountSurface, NodeKind, Platform};

use crate::stories::explorer::{
    catalog::{Section, refresh_panel, refresh_preview, replace_sample},
    document::{input_error, is_mobile_platform, Document},
};

mod button;
mod checkbox;
mod collections;
mod dialog;
mod examples;
mod forms_samples;
mod input;
mod inputs;
mod language_samples;
mod messages;
mod navigation_samples;
mod overlays;
mod reference;
mod sample_actions;
mod settings_samples;
mod switch;
mod tabs;
mod toolbar_menu;
mod visual_information;
pub(super) use visual_information::chart_toolbar;

pub use collections::ListSeed;
pub use navigation_samples::shell_gallery;
pub use reference::REFERENCE_PANELS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Category {
    Settings,
    Actions,
    Forms,
    Navigation,
    Dialogs,
    Collections,
    Language,
    Visuals,
    Messages,
}

impl Category {
    pub(super) const ALL: [Self; 9] = [
        Self::Settings,
        Self::Actions,
        Self::Forms,
        Self::Navigation,
        Self::Dialogs,
        Self::Collections,
        Self::Language,
        Self::Visuals,
        Self::Messages,
    ];

    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::Actions => "actions",
            Self::Forms => "forms",
            Self::Navigation => "navigation",
            Self::Dialogs => "dialogs",
            Self::Collections => "collections",
            Self::Language => "language",
            Self::Visuals => "visuals",
            Self::Messages => "messages",
        }
    }

    pub(super) fn label(self, ctx: &Ctx) -> Cow<'static, str> {
        match self {
            Self::Settings => foundation_i18n::text!(ctx, "Settings"),
            Self::Actions => foundation_i18n::text!(ctx, "Actions"),
            Self::Forms => foundation_i18n::text!(ctx, "Forms"),
            Self::Navigation => foundation_i18n::text!(ctx, "Navigation"),
            Self::Dialogs => foundation_i18n::text!(ctx, "Dialogs"),
            Self::Collections => foundation_i18n::text!(ctx, "Collections"),
            Self::Language => foundation_i18n::text!(ctx, "Language"),
            Self::Visuals => foundation_i18n::text!(ctx, "Visuals"),
            Self::Messages => foundation_i18n::text!(ctx, "Messages"),
        }
    }
}

type Title = fn(&Ctx) -> Cow<'static, str>;
type Render = fn(&Document, &Ctx, MountSurface, Site, &'static str) -> Html;

#[derive(Clone, Copy, Debug)]
enum Sample {
    Checkbox,
    Switch,
    Button,
    Input,
    Tabs,
    Dialog,
    Family {
        description: Title,
        renders: [Render; 2],
    },
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Panel {
    pub(super) key: &'static str,
    pub(super) title: Title,
    pub(super) related_story: &'static str,
    pub(super) category: Category,
    pub(super) minimum_node_kind: NodeKind,
    sample: Sample,
}

impl Panel {
    pub(super) const fn new(
        key: &'static str,
        title: Title,
        description: Title,
        related_story: &'static str,
        category: Category,
        renders: [Render; 2],
    ) -> Self {
        Self {
            key,
            title,
            related_story,
            category,
            minimum_node_kind: NodeKind::UNKNOWN,
            sample: Sample::Family {
                description,
                renders,
            },
        }
    }

    pub(super) const fn requires(mut self, kind: NodeKind) -> Self {
        self.minimum_node_kind = kind;
        self
    }

    pub(super) fn description(self, ctx: &Ctx) -> Cow<'static, str> {
        match self.sample {
            Sample::Checkbox => foundation_i18n::text!(ctx, "Select one file or the entire group."),
            Sample::Switch => foundation_i18n::text!(ctx, "Turn a preference on or off."),
            Sample::Button => {
                foundation_i18n::text!(
                    ctx,
                    "Displays a button or a component that looks like a button."
                )
            }
            Sample::Input => {
                foundation_i18n::text!(ctx, "Enter a value and keep the draft in view.")
            }
            Sample::Tabs => foundation_i18n::text!(ctx, "Keep the selected section close at hand."),
            Sample::Dialog => foundation_i18n::text!(ctx, "Act on a request and keep your draft."),
            Sample::Family { description, .. } => description(ctx),
        }
    }
}

const ORIGINAL_PANELS: &[Panel] = &[
    Panel {
        key: "Checkbox",
        title: checkbox::title,
        related_story: "",
        category: Category::Settings,
        minimum_node_kind: NodeKind::UNKNOWN,
        sample: Sample::Checkbox,
    },
    Panel {
        key: "Switch",
        title: switch::title,
        related_story: "product-updates",
        category: Category::Settings,
        minimum_node_kind: NodeKind::UNKNOWN,
        sample: Sample::Switch,
    },
    Panel {
        key: "Button",
        title: button::title,
        related_story: "",
        category: Category::Actions,
        minimum_node_kind: NodeKind::UNKNOWN,
        sample: Sample::Button,
    },
    Panel {
        key: "Input",
        title: input::title,
        related_story: "quantity-range",
        category: Category::Forms,
        minimum_node_kind: NodeKind::UNKNOWN,
        sample: Sample::Input,
    },
    Panel {
        key: "Tabs",
        title: tabs::title,
        related_story: "workspace-overflow",
        category: Category::Navigation,
        minimum_node_kind: NodeKind::UNKNOWN,
        sample: Sample::Tabs,
    },
    Panel {
        key: "Dialog",
        title: dialog::title,
        related_story: "interrupt-draft",
        category: Category::Dialogs,
        minimum_node_kind: NodeKind::UNKNOWN,
        sample: Sample::Dialog,
    },
];

pub(super) fn active() -> impl Iterator<Item = &'static Panel> {
    [
        ORIGINAL_PANELS,
        settings_samples::PANELS,
        forms_samples::PANELS,
        language_samples::PANELS,
        navigation_samples::PANELS,
        collections::PANELS,
        overlays::PANELS,
        messages::PANELS,
        visual_information::PANELS,
    ]
    .into_iter()
    .flatten()
}

pub(super) fn by_key(key: &str) -> Option<&'static Panel> {
    active().find(|panel| panel.key == key)
}

#[derive(Debug, Default)]
pub(super) struct State {
    checkbox: checkbox::Selection,
    switch: switch::State,
    button: Box<button::State>,
    input: Box<input::State>,
    tabs: Box<tabs::State>,
    dialog: Box<dialog::State>,
    settings_samples: Box<settings_samples::State>,
    forms_samples: Box<forms_samples::State>,
    collections: Box<collections::State>,
    overlays: Box<overlays::State>,
    messages: Box<messages::State>,
    language: Box<language_samples::State>,
    navigation: Box<navigation_samples::State>,
    visuals: Box<visual_information::State>,
}

pub(super) fn render<const SERVER: bool>(
    panel: &Panel,
    document: &Document,
    render: &Ctx,
    surface: MountSurface,
    platform: Platform,
) -> Html {
    let state = &document.panel_state;
    match panel.sample {
        Sample::Checkbox => checkbox::render::<SERVER>(&state.checkbox, render, surface),
        Sample::Switch => switch::render::<SERVER>(&state.switch, render, surface),
        Sample::Button => button::detail::<SERVER>(&state.button, render, surface),
        Sample::Input => input::render::<SERVER>(&state.input, render, Site::Detail, surface),
        Sample::Tabs => tabs::render::<SERVER>(&state.tabs, render, is_mobile_platform(render)),
        Sample::Dialog => dialog::render::<SERVER>(&state.dialog, render),
        Sample::Family { .. } if panel.key == "Sidebar" => {
            let mut view = navigation_samples::render_sidebar::<SERVER>(document, render, platform);
            if SERVER {
                bind_signed_state(&mut view);
            }
            view
        }
        Sample::Family { renders, .. } => {
            family_view::<SERVER>(renders, panel.key, document, render, surface, Site::Detail)
        }
    }
}

pub(super) fn preview<const SERVER: bool>(
    panel: &Panel,
    document: &Document,
    ctx: &Ctx,
    surface: MountSurface,
) -> Html {
    let mut view = match panel.sample {
        Sample::Checkbox => {
            checkbox::preview::<SERVER>(&document.panel_state.checkbox, ctx, surface)
        }
        Sample::Button => button::preview::<SERVER>(&document.panel_state.button, ctx),
        Sample::Input => {
            input::render::<SERVER>(&document.panel_state.input, ctx, Site::Preview, surface)
        }
        Sample::Tabs => tabs::preview::<SERVER>(&document.panel_state.tabs, ctx),
        Sample::Dialog => dialog::preview::<SERVER>(&document.panel_state.dialog, ctx),
        Sample::Family { renders, .. } => {
            family_view::<SERVER>(renders, panel.key, document, ctx, surface, Site::Preview)
        }
        Sample::Switch => switch::preview::<SERVER>(&document.panel_state.switch, ctx, surface),
    };
    match panel.sample {
        Sample::Switch => {
            view.children.truncate(1);
            view.children[0]
                .attributes
                .push(("class".into(), "explorer-preview-switch-container".into()));
        }
        Sample::Checkbox
        | Sample::Input
        | Sample::Button
        | Sample::Dialog
        | Sample::Tabs
        | Sample::Family { .. } => {}
    }
    namespace_preview(&mut view);
    view
}

fn family_view<const SERVER: bool>(
    renders: [Render; 2],
    key: &'static str,
    document: &Document,
    ctx: &Ctx,
    surface: MountSurface,
    site: Site,
) -> Html {
    let mut view = renders[usize::from(SERVER)](document, ctx, surface, site, key);
    if SERVER {
        bind_signed_state(&mut view);
    }
    view
}

fn bind_signed_state(view: &mut Html) {
    let actionable = view
        .attributes
        .iter()
        .any(|(name, _)| name.name().is_some_and(|name| name.starts_with("ewe:on:")));
    if actionable {
        let local = view.attributes.iter().find_map(|(name, value)| {
            (name.name() == Some("primal-id"))
                .then(|| value.parse::<u32>().ok())
                .flatten()
        });
        if let Some(local) =
            local.filter(|&id| !view.parts.iter().any(|part| part.marks_state_on(id)))
        {
            view.parts.push(Part::state_marker(local));
        }
    }
    for child in &mut view.children {
        bind_signed_state(child);
    }
}

pub(super) fn namespace_preview(view: &mut Html) {
    let names = subtree_names(view);
    prefix_preview(view, &names);
}

fn subtree_names(view: &Html) -> std::collections::BTreeSet<String> {
    fn collect(view: &Html, names: &mut std::collections::BTreeSet<String>) {
        names.extend(
            view.attributes
                .iter()
                .filter(|(name, _)| name.name() == Some("id"))
                .map(|(_, value)| value.to_string()),
        );
        for child in &view.children {
            collect(child, names);
        }
    }
    let mut names = std::collections::BTreeSet::new();
    collect(view, &mut names);
    names
}

fn prefix_preview(view: &mut Html, names: &std::collections::BTreeSet<String>) {
    let selects_field = view.attributes.iter().any(|(name, value)| {
        name.name() == Some("class")
            && value
                .split_ascii_whitespace()
                .any(|class| class == "select-all-input")
    });
    let class = view.attributes.iter().find_map(|(name, value)| {
        if name.name() != Some("id") {
            return None;
        }
        match value.to_string().as_str() {
            "checkbox-sample" => Some("explorer-preview-checkboxes"),
            "switch-sample" => Some("explorer-preview-switch-container"),
            "switch-enabled" => Some("explorer-preview-switch"),
            "input-draft" | "dialog-form-input" => Some("explorer-preview-field"),
            "button-save" | "dialog-open" => Some("explorer-preview-primary"),
            "button-finish" => Some("explorer-preview-finish"),
            "button-cancel" | "dialog-preview-cancel" | "dialog-close" => {
                Some("explorer-preview-secondary")
            }
            "tabs-overview" | "tabs-details" => Some("explorer-section-tab explorer-preview-tab"),
            _ => None,
        }
    });
    if let Some(class) = class {
        if class == "explorer-preview-field" {
            crate::stories::explorer::catalog::sample_class(view, class);
        } else {
            view.attributes.push(("class".into(), class.into()));
        }
    }
    for (attribute, value) in &mut view.attributes {
        match attribute.name() {
            Some("id") => *value = format!("gallery-{value}").into(),
            Some("value") if selects_field && names.contains(value.as_ref()) => {
                *value = format!("gallery-{value}").into();
            }
            Some("drawing") => {
                if let Some(mut drawing) =
                    foundation_ui_wire::drawing::Drawing::from_attribute(value)
                {
                    for mark in &mut drawing.marks {
                        if names.contains(&mark.name) {
                            mark.name = format!("gallery-{}", mark.name);
                        }
                    }
                    *value = drawing.to_attribute().into();
                }
            }
            Some("class") if value.contains("popup-anchor-") => {
                let classes = value
                    .split_ascii_whitespace()
                    .map(|class| {
                        match class
                            .strip_prefix("popup-anchor-")
                            .filter(|anchor| names.contains(*anchor))
                        {
                            Some(anchor) => Cow::Owned(format!("popup-anchor-gallery-{anchor}")),
                            None => Cow::Borrowed(class),
                        }
                    })
                    .collect::<Vec<_>>();
                *value = classes.join(" ").into();
            }
            _ => {}
        }
    }
    for child in &mut view.children {
        prefix_preview(child, names);
    }
}

#[derive(Clone, Copy)]
pub(super) enum Site {
    Preview,
    Detail,
}

impl Site {
    pub(super) fn for_panel(
        document: &Document,
        key: &str,
    ) -> Result<Self, foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>>
    {
        if document.section == Section::Components {
            if !document.panel_open {
                return Ok(Self::Preview);
            }
            if document.selected_panel == Some(key) {
                return Ok(Self::Detail);
            }
        }
        Err(input_error("Open the component or use its gallery preview"))
    }

    pub(super) fn name(self, name: &str) -> Cow<'_, str> {
        match self {
            Self::Preview => Cow::Owned(format!("gallery-{name}")),
            Self::Detail => Cow::Borrowed(name),
        }
    }

    pub(super) fn owns<T>(self, document: &Document, name: &str, event: &Interaction<T>) -> bool {
        document
            .mount
            .as_ref()
            .is_some_and(|mount| mount.owns_event(&self.name(name), event))
    }

    pub(super) fn replace<const SERVER: bool>(
        self,
        ctx: &Context,
        document: &mut Document,
        key: &str,
    ) -> ActionResult {
        replace_sample::<SERVER>(ctx, document, key, self)
    }

    pub(super) fn refresh<const SERVER: bool>(
        self,
        ctx: &Context,
        document: &Document,
        key: &str,
        names: &[&str],
    ) -> ActionResult {
        match self {
            Self::Preview => refresh_preview::<SERVER>(ctx, document, key, names),
            Self::Detail => refresh_panel::<SERVER>(ctx, document, names),
        }
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    checkbox::register::<SERVER>(actions)?;
    switch::register::<SERVER>(actions)?;
    button::register::<SERVER>(actions)?;
    input::register::<SERVER>(actions)?;
    tabs::register::<SERVER>(actions)?;
    dialog::register::<SERVER>(actions)?;
    settings_samples::register::<SERVER>(actions)?;
    forms_samples::register::<SERVER>(actions)?;
    collections::register::<SERVER>(actions)?;
    overlays::register::<SERVER>(actions)?;
    messages::register::<SERVER>(actions)?;
    language_samples::register::<SERVER>(actions)?;
    navigation_samples::register::<SERVER>(actions)?;
    visual_information::register::<SERVER>(actions)
}
