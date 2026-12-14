//! Register the interactive gallery samples and their shared detail state.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, RegistrationError},
    view::template_types::Html,
};

use foundation_ui_wire::MountSurface;

use crate::{
    catalog::{refresh_panel, refresh_preview, Section},
    document::{input_error, Document},
};

mod button;
mod checkbox;
mod dialog;
mod input;
mod reference;
mod switch;
mod tabs;

pub use reference::REFERENCE_PANELS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Category {
    Settings,
    Actions,
    Forms,
    Navigation,
    Dialogs,
}

impl Category {
    pub(super) const ALL: [Self; 5] = [
        Self::Settings,
        Self::Actions,
        Self::Forms,
        Self::Navigation,
        Self::Dialogs,
    ];

    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::Actions => "actions",
            Self::Forms => "forms",
            Self::Navigation => "navigation",
            Self::Dialogs => "dialogs",
        }
    }

    pub(super) fn label(self, ctx: &Ctx) -> Cow<'static, str> {
        match self {
            Self::Settings => foundation_i18n::text!(ctx, "Settings"),
            Self::Actions => foundation_i18n::text!(ctx, "Actions"),
            Self::Forms => foundation_i18n::text!(ctx, "Forms"),
            Self::Navigation => foundation_i18n::text!(ctx, "Navigation"),
            Self::Dialogs => foundation_i18n::text!(ctx, "Dialogs"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Sample {
    Checkbox,
    Switch,
    Button,
    Input,
    Tabs,
    Dialog,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Panel {
    pub(super) key: &'static str,
    pub(super) title: fn(&Ctx) -> Cow<'static, str>,
    pub(super) related_story: &'static str,
    pub(super) category: Category,
    sample: Sample,
}

impl Panel {
    pub(super) fn description(self, ctx: &Ctx) -> Cow<'static, str> {
        match self.sample {
            Sample::Checkbox => foundation_i18n::text!(ctx, "Select one file or the entire group."),
            Sample::Switch => foundation_i18n::text!(ctx, "Turn a preference on or off."),
            Sample::Button => {
                foundation_i18n::text!(ctx, "Run a named action with a clear result.")
            }
            Sample::Input => {
                foundation_i18n::text!(ctx, "Enter a value and keep the draft in view.")
            }
            Sample::Tabs => foundation_i18n::text!(ctx, "Keep the selected section close at hand."),
            Sample::Dialog => foundation_i18n::text!(ctx, "Act on a request and keep your draft."),
        }
    }
}

pub(super) const PANELS: &[Panel] = &[
    Panel {
        key: "Checkbox",
        title: checkbox::title,
        related_story: "product-updates",
        category: Category::Settings,
        sample: Sample::Checkbox,
    },
    Panel {
        key: "Switch",
        title: switch::title,
        related_story: "product-updates",
        category: Category::Settings,
        sample: Sample::Switch,
    },
    Panel {
        key: "Button",
        title: button::title,
        related_story: "product-updates",
        category: Category::Actions,
        sample: Sample::Button,
    },
    Panel {
        key: "Input",
        title: input::title,
        related_story: "quantity-range",
        category: Category::Forms,
        sample: Sample::Input,
    },
    Panel {
        key: "Tabs",
        title: tabs::title,
        related_story: "workspace-overflow",
        category: Category::Navigation,
        sample: Sample::Tabs,
    },
    Panel {
        key: "Dialog",
        title: dialog::title,
        related_story: "interrupt-draft",
        category: Category::Dialogs,
        sample: Sample::Dialog,
    },
];

#[derive(Debug, Default)]
pub(super) struct State {
    checkbox: checkbox::Selection,
    switch: switch::State,
    button: button::State,
    input: input::State,
    tabs: tabs::State,
    dialog: dialog::State,
}

pub(super) fn render<const SERVER: bool>(
    panel: &Panel,
    document: &Document,
    render: &Ctx,
    surface: MountSurface,
) -> Html {
    let state = &document.panel_state;
    match panel.sample {
        Sample::Checkbox => checkbox::render::<SERVER>(&state.checkbox, render),
        Sample::Switch => switch::render::<SERVER>(&state.switch, render, surface),
        Sample::Button => button::render::<SERVER>(&state.button, render),
        Sample::Input => input::render::<SERVER>(&state.input, render),
        Sample::Tabs => tabs::render::<SERVER>(&state.tabs, render),
        Sample::Dialog => dialog::render::<SERVER>(&state.dialog, render),
    }
}

pub(super) fn preview<const SERVER: bool>(
    panel: &Panel,
    document: &Document,
    ctx: &Ctx,
    surface: MountSurface,
) -> Html {
    let mut view = match panel.sample {
        Sample::Button => button::preview::<SERVER>(&document.panel_state.button, ctx),
        Sample::Dialog => dialog::preview::<SERVER>(&document.panel_state.dialog, ctx),
        _ => render::<SERVER>(panel, document, ctx, surface),
    };
    match panel.sample {
        Sample::Checkbox => view.children.truncate(3),
        Sample::Switch => view.children.truncate(1),
        Sample::Input | Sample::Tabs => view.children.truncate(2),
        Sample::Button | Sample::Dialog => {}
    }
    namespace_preview(&mut view);
    view
}

pub(super) fn namespace_preview(view: &mut Html) {
    for (attribute, value) in &mut view.attributes {
        if attribute.name() == Some("id") {
            *value = format!("gallery-{value}").into();
        }
    }
    for child in &mut view.children {
        namespace_preview(child);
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
    dialog::register::<SERVER>(actions)
}
