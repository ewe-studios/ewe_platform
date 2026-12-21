//! Exercise individual selection, mixed selection and reset with the public checkbox.

use std::{borrow::Cow, collections::BTreeSet};

use foundation_context::Ctx;
use foundation_ui::{
    components::{Button, Checkbox, CheckboxSize},
    shared::ui_base::CheckState,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use foundation_ui_wire::MountSurface;

use super::Site;
use foundation_ui_wire::Platform;
mod gallery;

use crate::document::{input_error, with_state};

const ALL: &str = "checkbox-all";
const NOTES: &str = "checkbox-notes";
const PHOTOS: &str = "checkbox-photos";
const LOCKED: &str = "checkbox-locked";
const DISABLED_ON: &str = "checkbox-disabled-on";
const DISABLED_OFF: &str = "checkbox-disabled-off";
const RESET: &str = "checkbox-reset";
const SELECTED: &str = "checkbox-selected-count";
const ACCEPTED: &str = "checkbox-activation-count";

const UPDATES: &str = "checkbox-updates";
const REMEMBER: &str = "checkbox-remember";
const BARE: &str = "checkbox-unlabelled";
const AUTOMATIC: &str = "checkbox-automatic";
const NOTIFY: &str = "checkbox-notify";
const TERMS_LINK: &str = "checkbox-terms-link";
const TERMS: &str = "checkbox-terms";
const PROJECT: &str = "checkbox-project";
const README: &str = "checkbox-readme";
const CARGO: &str = "checkbox-cargo";
const MAIN: &str = "checkbox-main";
const PROJECT_FILES: &[&str] = &[README, CARGO, MAIN];
const SIZES: [(&str, CheckboxSize); 4] = [
    ("checkbox-size-xsmall", CheckboxSize::XSmall),
    ("checkbox-size-small", CheckboxSize::Small),
    ("checkbox-size-medium", CheckboxSize::Medium),
    ("checkbox-size-large", CheckboxSize::Large),
];
const OPTIONS: &[&str] = &[UPDATES, REMEMBER, BARE, AUTOMATIC, NOTIFY, TERMS];
const FILES: &[&str] = &[NOTES, PHOTOS];

#[derive(Debug)]
pub(super) struct Selection {
    checked: BTreeSet<&'static str>,
    activations: usize,
    menu_open: bool,
    size: CheckboxSize,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            checked: BTreeSet::from([REMEMBER, README]),
            activations: 0,
            menu_open: false,
            size: CheckboxSize::default(),
        }
    }
}

impl Selection {
    fn state(&self, name: &str) -> CheckState {
        let group = match name {
            ALL => FILES,
            PROJECT => PROJECT_FILES,
            LOCKED | DISABLED_ON => return CheckState::Checked,
            _ if self.checked.contains(name) => return CheckState::Checked,
            _ => return CheckState::Unchecked,
        };
        let selected = group
            .iter()
            .copied()
            .filter(|id| self.checked.contains(id))
            .collect::<Vec<_>>();
        CheckState::for_group(&selected, group)
    }

    fn set_checked(&mut self, name: &'static str, checked: bool) {
        let targets = match name {
            ALL => FILES,
            PROJECT => PROJECT_FILES,
            _ => std::slice::from_ref(&name),
        };
        let mut changed = false;
        for &id in targets {
            changed |= if checked {
                self.checked.insert(id)
            } else {
                self.checked.remove(id)
            };
        }
        if changed {
            self.activations = self.activations.saturating_add(1);
        }
    }
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Checkbox")
}

fn control<const SERVER: bool>(
    id: &'static str,
    label: Cow<'static, str>,
    state: CheckState,
    enabled: bool,
    size: CheckboxSize,
) -> Html {
    let action = if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    };
    let checkbox = Checkbox::new(id, label, action).with_size(size);
    if SERVER {
        checkbox.with_action_state().render(state, enabled)
    } else {
        checkbox.render(state, enabled)
    }
}

pub(super) fn preview<const SERVER: bool>(selection: &Selection, ctx: &Ctx) -> Html {
    let all_label = foundation_i18n::text!(ctx, "All files");
    let notes_label = foundation_i18n::text!(ctx, "Notes");
    let photos_label = foundation_i18n::text!(ctx, "Photos");
    let all = control::<SERVER>(
        ALL,
        all_label.clone(),
        selection.state(ALL),
        true,
        selection.size,
    );
    let notes = control::<SERVER>(
        NOTES,
        notes_label.clone(),
        selection.state(NOTES),
        true,
        selection.size,
    );
    let photos = control::<SERVER>(
        PHOTOS,
        photos_label.clone(),
        selection.state(PHOTOS),
        true,
        selection.size,
    );
    let mut body = foundation_ui_runtime::html! {
        <Stack id="checkbox-sample" align="start" spacing="12">
            <Stack axis="horizontal" align="center" spacing="10"><Text>{all_label}</Text>{all}</Stack>
            <Stack axis="horizontal" align="center" spacing="10"><Text>{notes_label}</Text>{notes}</Stack>
            <Stack axis="horizontal" align="center" spacing="10"><Text>{photos_label}</Text>{photos}</Stack>
        </Stack>
    };
    if ctx
        .get::<Platform>()
        .is_some_and(|p| *p == Platform::Desktop)
    {
        let locked = checkbox_row::<SERVER>(
            selection,
            MountSurface::Native,
            LOCKED,
            foundation_i18n::text!(ctx, "Locked file"),
        );
        let reset = gallery::command::<SERVER>(
            RESET,
            foundation_i18n::text!(ctx, "Reset example"),
            "kit-alert-trigger",
        );
        let activations = foundation_i18n::text!(
            ctx,
            "Checkbox activations: {count}",
            count = selection.activations
        );
        let count = foundation_ui_runtime::html! {<Text id={ACCEPTED}>{activations}</Text>};
        let total = FILES
            .iter()
            .filter(|name| selection.checked.contains(**name))
            .count();
        let label = foundation_i18n::text!(ctx, "Selected {count} of 2", count = total);
        let summary = foundation_ui_runtime::html! {<Text id={SELECTED}>{label}</Text>};
        body.children.extend([locked, summary, count, reset]);
    }
    body
}

pub(super) fn render<const SERVER: bool>(
    selection: &Selection,
    ctx: &Ctx,
    surface: MountSurface,
) -> Html {
    if surface == MountSurface::Native
        && ctx
            .get::<Platform>()
            .is_some_and(|p| *p == Platform::Desktop)
    {
        return gallery::render::<SERVER>(selection, ctx);
    }
    let row = |id, label| checkbox_row::<SERVER>(selection, surface, id, label);
    let all = row(ALL, foundation_i18n::text!(ctx, "All files"));
    let notes = row(NOTES, foundation_i18n::text!(ctx, "Notes"));
    let photos = row(PHOTOS, foundation_i18n::text!(ctx, "Photos"));
    let locked = row(LOCKED, foundation_i18n::text!(ctx, "Locked file"));
    let default_title = foundation_i18n::text!(ctx, "Default");
    let updates = row(UPDATES, foundation_i18n::text!(ctx, "Product updates"));
    let remember = row(
        REMEMBER,
        foundation_i18n::text!(ctx, "Remember this device"),
    );
    let bare_title = foundation_i18n::text!(ctx, "Without label");
    let bare = row(BARE, foundation_i18n::text!(ctx, "Select item"));
    let mixed = foundation_i18n::text!(ctx, "Indeterminate");
    let project = row(PROJECT, foundation_i18n::text!(ctx, "All project files"));
    let readme = row(README, "README.md".into());
    let cargo = row(CARGO, "Cargo.toml".into());
    let main = row(MAIN, "main.rs".into());
    let disabled = foundation_i18n::text!(ctx, "Disabled");
    let checked = row(DISABLED_ON, foundation_i18n::text!(ctx, "Checked"));
    let unchecked = row(DISABLED_OFF, foundation_i18n::text!(ctx, "Unchecked"));
    let labels = foundation_i18n::text!(ctx, "Labels");
    let automatic = row(AUTOMATIC, foundation_i18n::text!(ctx, "Automatic updates"));
    let automatic_help =
        foundation_i18n::text!(ctx, "Download updates when the application is idle.");
    let notify = row(
        NOTIFY,
        foundation_i18n::text!(ctx, "Notify me when a new device signs in to my account"),
    );
    let terms = row(TERMS, foundation_i18n::text!(ctx, "Accept the terms"));

    let selected = FILES
        .iter()
        .filter(|id| selection.checked.contains(**id))
        .count();
    let count = foundation_i18n::text!(ctx, "Selected {count} of 2", count = selected);
    let activations = foundation_i18n::text!(
        ctx,
        "Checkbox activations: {count}",
        count = selection.activations
    );
    let action = if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    };
    let terms_help = terms_help::<SERVER>(ctx, surface, action.clone());
    let (reset, sizes) = size_controls::<SERVER>(selection, ctx, &action);
    let size_label = foundation_i18n::text!(ctx, "Size");
    foundation_ui_runtime::html! {
        <Stack id="checkbox-sample" align="start" spacing="12">
            <Stack axis="horizontal" align="center" spacing="8"><Text>{size_label}</Text>{sizes}</Stack>
            {all}{notes}{photos}{locked}
            <Text id={SELECTED}>{count}</Text>
            <Text id={ACCEPTED}>{activations}</Text>
            {reset}
            <Text class="explorer-calendar-heading">{default_title}</Text>
            {updates}{remember}
            <Text class="explorer-calendar-heading">{bare_title}</Text>
            {bare}
            <Text class="explorer-calendar-heading">{mixed}</Text>
            {project}{readme}{cargo}{main}
            <Text class="explorer-calendar-heading">{disabled}</Text>
            {checked}{unchecked}
            <Text class="explorer-calendar-heading">{labels}</Text>
            <Stack align="start" spacing="2">
                {automatic}
                <Text id="checkbox-automatic-help" class="explorer-calendar-explanation">{automatic_help}</Text>
            </Stack>
            {notify}
            <Stack align="start" spacing="2">
                {terms}
                {terms_help}
            </Stack>
        </Stack>
    }
}

fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Checkbox")?;
        let desktop = ctx.surface() == MountSurface::Native && ctx.platform() == Platform::Desktop;
        let gallery = desktop && matches!(site, Site::Detail);
        if matches!(event.event_name.as_str(), "click" | "tap") {
            if gallery && site.owns(document, gallery::MENU, event) {
                let s = &mut document.panel_state.checkbox;
                s.menu_open = !s.menu_open;
                return site.replace::<SERVER>(ctx, document, "Checkbox");
            }
            if gallery && site.owns(document, gallery::HELP, event) {
                let s = &mut document.panel_state.checkbox;
                s.set_checked(AUTOMATIC, !s.checked.contains(AUTOMATIC));
                return site.refresh::<SERVER>(ctx, document, "Checkbox", &[AUTOMATIC]);
            }
            if site.owns(document, TERMS_LINK, event) && event.input_value == "terms" {
                return site.refresh::<SERVER>(
                    ctx,
                    document,
                    "Checkbox",
                    if gallery { &[TERMS] } else { &[ACCEPTED] },
                );
            }
            if site.owns(document, RESET, event) {
                document.panel_state.checkbox = Selection::default();
            } else {
                let (_, chosen_size) = SIZES
                    .into_iter()
                    .find(|(id, _)| site.owns(document, id, event))
                    .ok_or_else(|| input_error("Choose a mounted size or reset the example"))?;
                document.panel_state.checkbox.size = chosen_size;
                if gallery {
                    document.panel_state.checkbox.menu_open = false;
                    return site.replace::<SERVER>(ctx, document, "Checkbox");
                }
            }
        } else if event.event_name == "change" {
            let name = [ALL, PROJECT]
                .into_iter()
                .chain(FILES.iter().copied())
                .chain(PROJECT_FILES.iter().copied())
                .chain(OPTIONS.iter().copied())
                .find(|name| site.owns(document, name, event))
                .ok_or_else(|| input_error("Change a mounted checkbox"))?;
            let checked = match event.input_value.as_str() {
                "true" => true,
                "false" => false,
                _ => return Err(input_error("Use a Boolean checked value")),
            };
            if gallery {
                let group = name == ALL || PROJECT_FILES.contains(&name);
                document
                    .panel_state
                    .checkbox
                    .set_checked(if name == ALL { PROJECT } else { name }, checked);
                return site.refresh::<SERVER>(
                    ctx,
                    document,
                    "Checkbox",
                    if group {
                        &[ALL, README, CARGO, MAIN]
                    } else {
                        std::slice::from_ref(&name)
                    },
                );
            }
            document.panel_state.checkbox.set_checked(name, checked);
            let names: &[&str] = if name == ALL || FILES.contains(&name) {
                &[ALL, NOTES, PHOTOS, SELECTED, ACCEPTED]
            } else if name == PROJECT || PROJECT_FILES.contains(&name) {
                &[PROJECT, README, CARGO, MAIN, ACCEPTED]
            } else {
                &[name, ACCEPTED]
            };
            return site.refresh::<SERVER>(ctx, document, "Checkbox", names);
        } else {
            return Err(input_error("Use a checkbox change or the reset button"));
        }
        let mut names = vec![
            ALL,
            PROJECT,
            LOCKED,
            DISABLED_ON,
            DISABLED_OFF,
            SELECTED,
            ACCEPTED,
        ];
        names.extend_from_slice(FILES);
        names.extend_from_slice(PROJECT_FILES);
        names.extend_from_slice(OPTIONS);
        names.extend(SIZES.map(|(id, _)| id));
        site.refresh::<SERVER>(ctx, document, "Checkbox", &names)
    })?
}

struct LocalChange;
struct ServerChange;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_checkbox")]
impl RenderPlatform for LocalChange {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The checkbox queues its changes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_checkbox";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The checkbox queues its changes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        change::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerChange)
    } else {
        actions.register(LocalChange)
    }
}

fn checkbox_row<const SERVER: bool>(
    selection: &Selection,
    surface: MountSurface,
    id: &'static str,
    label: Cow<'static, str>,
) -> Html {
    let mut item = control::<SERVER>(
        id,
        label.clone(),
        selection.state(id),
        !matches!(id, LOCKED | DISABLED_ON | DISABLED_OFF),
        selection.size,
    );
    if id == BARE {
        return item;
    }
    if surface == MountSurface::Native {
        item.children.push(Html::text(label));
        item
    } else {
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="10"><Text>{label}</Text>{item}</Stack>
        }
    }
}

fn terms_help<const SERVER: bool>(ctx: &Ctx, surface: MountSurface, action: String) -> Html {
    if surface == MountSurface::Native {
        let before = foundation_i18n::text!(ctx, "Read the");
        let after = foundation_i18n::text!(ctx, "before continuing.");
        let label = foundation_i18n::text!(ctx, "terms of service");
        let link = Button::new(TERMS_LINK, label, action).as_link("terms");
        let link = if SERVER {
            link.with_action_state().render(true)
        } else {
            link.render(true)
        };
        foundation_ui_runtime::html! {
            <Stack id="checkbox-terms-help" axis="horizontal" align="center" spacing="4">
                <Text id="checkbox-terms-before">{before}</Text>
                {link}
                <Text id="checkbox-terms-after">{after}</Text>
            </Stack>
        }
    } else {
        let help = foundation_i18n::text!(ctx, "Read the terms of service before continuing.");
        foundation_ui_runtime::html! { <Text id="checkbox-terms-help">{help}</Text> }
    }
}

fn size_controls<const SERVER: bool>(
    selection: &Selection,
    ctx: &Ctx,
    action: &str,
) -> (Html, Vec<Html>) {
    let button = |id: &'static str, label: Cow<'static, str>, selected| {
        let mut button = Button::new(id, label, action.to_owned());
        if let Some(value) = selected {
            button = button.with_selected(value);
        }
        if SERVER {
            button.with_action_state().render(true)
        } else {
            button.render(true)
        }
    };
    let reset = button(RESET, foundation_i18n::text!(ctx, "Reset example"), None);

    let sizes = SIZES
        .into_iter()
        .map(|(id, size)| {
            let label = match size {
                CheckboxSize::XSmall => foundation_i18n::text!(ctx, "XSmall"),
                CheckboxSize::Small => foundation_i18n::text!(ctx, "Small"),
                CheckboxSize::Medium => foundation_i18n::text!(ctx, "Medium"),
                CheckboxSize::Large => foundation_i18n::text!(ctx, "Large"),
            };
            button(id, label, Some(selection.size == size))
        })
        .collect::<Vec<_>>();

    (reset, sizes)
}
