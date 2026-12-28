//! Desktop examples share the application selection and the public Checkbox control.
use super::{
    control, terms_help, typed_action_reference, Button, CheckboxSize, Cow, Ctx, Html, LocalChange,
    MountSurface, Selection, ServerChange, ALL, AUTOMATIC, BARE, CARGO, DISABLED_OFF, DISABLED_ON,
    MAIN, NOTIFY, PROJECT, README, REMEMBER, SIZES, TERMS, UPDATES,
};
use crate::stories::explorer::catalog::sample_class;
use crate::components::menus::{Menu, MenuCommand, MenuEntry};

pub(super) const MENU: &str = "checkbox-size";
pub(super) const HELP: &str = "checkbox-automatic-help";

pub(super) fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    }
}

pub(super) fn command<const SERVER: bool>(
    id: &'static str,
    label: impl Into<Cow<'static, str>>,
    class: &str,
) -> Html {
    let button =
        Button::new(id, label.into(), action::<SERVER>()).with_utility_classes(class.to_owned());
    if SERVER {
        button.with_action_state().render(true)
    } else {
        button.render(true)
    }
}

fn toolbar<const SERVER: bool>(selection: &Selection, ctx: &Ctx) -> Html {
    let label = |option| match option {
        CheckboxSize::XSmall => foundation_i18n::text!(ctx, "XSmall"),
        CheckboxSize::Small => foundation_i18n::text!(ctx, "Small"),
        CheckboxSize::Medium => foundation_i18n::text!(ctx, "Medium"),
        CheckboxSize::Large => foundation_i18n::text!(ctx, "Large"),
    };
    let size = foundation_i18n::text!(ctx, "Size");
    let caption = format!("{size}: {}", label(selection.size));
    let items = SIZES
        .into_iter()
        .map(|(id, option)| {
            let item = MenuCommand::new(id, label(option), action::<SERVER>(), id)
                .with_checked(selection.size == option);
            MenuEntry::Command(if SERVER {
                item.with_action_state()
            } else {
                item
            })
        })
        .collect();
    let button = Button::new(MENU, caption, action::<SERVER>())
        .with_utility_classes("checkbox-size-trigger");
    let button = if SERVER {
        button.with_action_state()
    } else {
        button
    };
    let mut menu = Menu::new("checkbox-size-menu", size, button, items).render(selection.menu_open);
    if let Some(list) = menu.children.get_mut(1) {
        sample_class(
            list,
            "accordion-menu popup-anchor-checkbox-size popup-top-right",
        );
        for item in &mut list.children {
            sample_class(item, "accordion-option avatar-choice");
        }
    }
    foundation_ui_runtime::html! {<Stack axis="horizontal" class="avatar-toolbar">{menu}</Stack>}
}

fn section(
    key: &str,
    title: Cow<'static, str>,
    description: Cow<'static, str>,
    body: Html,
) -> Html {
    let name = format!("checkbox-{key}");
    let heading = format!("{name}-title");
    let detail = format!("{name}-description");
    let frame = format!("{name}-frame");
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            <Text id={heading} class="kit-combo-heading">{title}</Text>
            <Text id={detail} class="kit-combo-description">{description}</Text>
            <Stack id={frame} class="kit-combo-frame" align="center" spacing="0">{body}</Stack>
        </Stack>
    }
}

fn item<const SERVER: bool>(state: &Selection, id: &'static str, label: Cow<'static, str>) -> Html {
    let classes = if matches!(id, DISABLED_ON | DISABLED_OFF) {
        "kit-checkbox checkbox-gallery-item kit-checkbox-disabled"
    } else {
        "kit-checkbox checkbox-gallery-item"
    };
    let mut checkbox = control::<SERVER>(id, label, state.size).with_utility_classes(classes);
    if id != BARE {
        checkbox = checkbox.with_visible_label();
    }
    checkbox.render(
        state.state(if id == ALL { PROJECT } else { id }),
        !matches!(id, DISABLED_ON | DISABLED_OFF),
    )
}

fn defaults<const SERVER: bool>(s: &Selection, c: &Ctx) -> Html {
    let updates = item::<SERVER>(s, UPDATES, foundation_i18n::text!(c, "Product updates"));
    let remember = item::<SERVER>(
        s,
        REMEMBER,
        foundation_i18n::text!(c, "Remember this device"),
    );
    let row = foundation_ui_runtime::html! {<Stack class="kit-checkbox-pair" axis="horizontal" align="center" spacing="16">{updates}{remember}</Stack>};
    section(
        "default",
        foundation_i18n::text!(c, "Default"),
        foundation_i18n::text!(c, "Checked and unchecked options can be mixed freely."),
        row,
    )
}
fn files<const SERVER: bool>(s: &Selection, c: &Ctx) -> Html {
    let all = item::<SERVER>(s, ALL, foundation_i18n::text!(c, "All files"));
    let readme = item::<SERVER>(s, README, "README.md".into());
    let cargo = item::<SERVER>(s, CARGO, "Cargo.toml".into());
    let main = item::<SERVER>(s, MAIN, "main.rs".into());
    let group = foundation_ui_runtime::html! {
        <Stack spacing="8" align="start">
          {all}
          <Stack class="kit-checkbox-files" spacing="8" align="start">{readme}{cargo}{main}</Stack>
        </Stack>
    };
    section(
        "indeterminate",
        foundation_i18n::text!(c, "Indeterminate"),
        foundation_i18n::text!(
            c,
            "A group checkbox shows a dash while only some items are checked."
        ),
        group,
    )
}
fn disabled<const SERVER: bool>(s: &Selection, c: &Ctx) -> Html {
    let on = item::<SERVER>(s, DISABLED_ON, foundation_i18n::text!(c, "Checked"));
    let off = item::<SERVER>(s, DISABLED_OFF, foundation_i18n::text!(c, "Unchecked"));
    let row = foundation_ui_runtime::html! {<Stack axis="horizontal" align="center" spacing="24">{on}{off}</Stack>};
    section(
        "disabled",
        foundation_i18n::text!(c, "Disabled"),
        foundation_i18n::text!(c, "Both checked and unchecked values remain visible."),
        row,
    )
}
fn labels<const SERVER: bool>(s: &Selection, c: &Ctx) -> Html {
    let auto = item::<SERVER>(s, AUTOMATIC, foundation_i18n::text!(c, "Automatic updates"));
    let help = command::<SERVER>(
        HELP,
        foundation_i18n::text!(c, "Download updates when the application is idle."),
        "kit-checkbox-help skip-tab",
    );
    let notify = item::<SERVER>(
        s,
        NOTIFY,
        foundation_i18n::text!(c, "Notify me when a new device signs in to my account"),
    );
    let terms = item::<SERVER>(s, TERMS, foundation_i18n::text!(c, "Accept the terms"));
    let mut explanation = terms_help::<SERVER>(c, MountSurface::Native, action::<SERVER>());
    for child in &mut explanation.children {
        sample_class(child, "kit-checkbox-help");
    }
    let inset = match s.size {
        CheckboxSize::XSmall => "kit-check-inset-xs",
        CheckboxSize::Small => "kit-check-inset-sm",
        CheckboxSize::Medium => "kit-checkbox-files",
        CheckboxSize::Large => "kit-check-inset-lg",
    };
    let body = foundation_ui_runtime::html! {
        <Stack class="kit-checkbox-labels" spacing="20">
            <Stack id="checkbox-automatic-row" spacing="4">{auto}<Stack class={inset}>{help}</Stack></Stack>
            {notify}
            <Stack id="checkbox-terms-row" spacing="4">{terms}<Stack class={inset}>{explanation}</Stack></Stack>
        </Stack>
    };
    section(
        "labels",
        foundation_i18n::text!(c, "Labels"),
        foundation_i18n::text!(c, "Labels can wrap and include supporting content."),
        body,
    )
}

pub(super) fn render<const SERVER: bool>(s: &Selection, c: &Ctx) -> Html {
    let menu = toolbar::<SERVER>(s, c);
    let bare = section(
        "unlabelled",
        foundation_i18n::text!(c, "Without label"),
        foundation_i18n::text!(c, "The label can be supplied by surrounding content."),
        item::<SERVER>(s, BARE, foundation_i18n::text!(c, "Select item")),
    );
    let sections = vec![
        defaults::<SERVER>(s, c),
        bare,
        files::<SERVER>(s, c),
        disabled::<SERVER>(s, c),
        labels::<SERVER>(s, c),
    ];
    foundation_ui_runtime::html! {
        <Stack id="checkbox-sample" class="kit-combo-section" spacing="0">
          {menu}
          <Stack class="kit-combo-section" spacing="36">{sections}</Stack>
        </Stack>
    }
}
