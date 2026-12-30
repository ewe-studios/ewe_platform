//! Render the Kit Dialog sections, modal variants, and focus return check.

use std::borrow::Cow;

use crate::components::{
    Button, CancelButton, Dialog, SheetTitle, TextInput,
    collections::Scrollbar,
    menus::{Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
    messages::SELECTABLE_DOCUMENT_CLASS,
    overlays::{Notification, Tooltip, TooltipPlacement},
    visuals::Icon,
};
use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{RenderPlatform, template_types::Html, typed_action_reference},
};

use super::Site;

mod share;

use crate::stories::explorer::document::{input_error, render_context, with_state};

const PREVIEW_CANCEL: &str = "dialog-preview-cancel";
const PREVIEW_SAMPLE: &str = "dialog-sample";
const BIRTH: &str = "dialog-birth";
const CONFIRM: &str = "dialog-confirm";
const OTHER: &str = "dialog-other-open";
const BACK: &str = "dialog-other-close";
const RESET: &str = "dialog-reset";
const BRIEF: &str = "dialog-brief";
const NOTES: &str = "dialog-notes";
const TABLE_EXTRA_ROWS: [&str; 18] = [
    "dialog-table-row-2",
    "dialog-table-row-3",
    "dialog-table-row-4",
    "dialog-table-row-5",
    "dialog-table-row-6",
    "dialog-table-row-7",
    "dialog-table-row-8",
    "dialog-table-row-9",
    "dialog-table-row-10",
    "dialog-table-row-11",
    "dialog-table-row-12",
    "dialog-table-row-13",
    "dialog-table-row-14",
    "dialog-table-row-15",
    "dialog-table-row-16",
    "dialog-table-row-17",
    "dialog-table-row-18",
    "dialog-table-row-19",
];
const OPTIONS: &str = "dialog-options";
const OPT_OVERLAY: &str = "dialog-option-overlay";
const OPT_CLOSABLE: &str = "dialog-option-closable";
const OPT_CLOSE_BTN: &str = "dialog-option-close-button";
const OPT_KEYBOARD: &str = "dialog-option-keyboard";
const ENTRANCE_SLIDE: &str = "dialog-entrance-slide";
const ENTRANCE_FADE: &str = "dialog-entrance-fade";
const ENTRANCE_FADE_SLIDE: &str = "dialog-entrance-fade-slide";
const ENTRANCE_NONE: &str = "dialog-entrance-none";
const RUN_ACTION: &str = "dialog-run-action";
const HEADER_CLOSE: &str = "dialog-header-close";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Entrance {
    #[default]
    SlideDown,
    Fade,
    FadeSlide,
    None,
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug)]
struct Options {
    open: bool,
    overlay: bool,
    overlay_closable: bool,
    close_button: bool,
    keyboard: bool,
    entrance: Entrance,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            open: false,
            overlay: true,
            overlay_closable: true,
            close_button: true,
            keyboard: true,
            entrance: Entrance::SlideDown,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Example {
    Form,
    Untitled,
    Restart,
    Scroll,
    Table,
    Padding,
    Style,
    Width,
    Text,
}

struct SectionSpec {
    button_id: &'static str,
    example: Example,
    heading: &'static str,
    description: &'static str,
}

const SECTIONS: [SectionSpec; 9] = [
    SectionSpec {
        button_id: "dialog-open",
        example: Example::Form,
        heading: "Default",
        description: "Compose form controls and footer actions.",
    },
    SectionSpec {
        button_id: "dialog-custom",
        example: Example::Restart,
        heading: "Custom actions",
        description: "Replace the default footer actions.",
    },
    SectionSpec {
        button_id: "dialog-scroll",
        example: Example::Scroll,
        heading: "Scrollable",
        description: "Keep long content inside a fixed dialog size.",
    },
    SectionSpec {
        button_id: "dialog-table",
        example: Example::Table,
        heading: "Data table",
        description: "Embed a full interactive component.",
    },
    SectionSpec {
        button_id: "dialog-untitled",
        example: Example::Untitled,
        heading: "Without title",
        description: "Render content without a heading.",
    },
    SectionSpec {
        button_id: "dialog-padding",
        example: Example::Padding,
        heading: "Padding",
        description: "Control spacing around dialog content.",
    },
    SectionSpec {
        button_id: "dialog-style",
        example: Example::Style,
        heading: "Custom style",
        description: "Customize color, radius, and foreground.",
    },
    SectionSpec {
        button_id: "dialog-width",
        example: Example::Width,
        heading: "Custom content",
        description: "Compose header, body, and footer explicitly.",
    },
    SectionSpec {
        button_id: "dialog-text",
        example: Example::Text,
        heading: "Selectable text",
        description: "Embed selectable rich text.",
    },
];

#[derive(Debug, Default, Clone)]
struct Form {
    reply: String,
    birth: String,
}

const CLOSE: &str = "dialog-close";
const SLOT: &str = "dialog-slot";
const MODAL: &str = "dialog-modal";
const DRAFT: &str = "dialog-draft";
const DRAFT_STATUS: &str = "dialog-draft-status";
const FORM: &str = "dialog-form-input";

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Default)]
pub(super) struct State {
    open: Option<Example>,
    other: bool,
    selected: Option<&'static str>,
    decisions: usize,
    show_status: bool,
    action_notice: bool,
    last: Option<(Example, bool)>,
    preview_cancelled: bool,
    draft: String,
    saved: Form,
    form: Form,
    options: Options,
    share: share::State,
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Dialog")
}

fn activation<const SERVER: bool>() -> Cow<'static, str> {
    if SERVER {
        typed_action_reference::<ServerChange, String>().into()
    } else {
        typed_action_reference::<LocalChange, String>().into()
    }
}

fn button<const SERVER: bool>(name: &'static str, label: Cow<'static, str>) -> Html {
    let style = if name == CONFIRM {
        "kit-dialog-primary-btn center-face"
    } else {
        "kit-dialog-outline-btn center-face"
    };
    styled_button::<SERVER>(name, label, style)
}

fn styled_button<const SERVER: bool>(
    name: &'static str,
    label: Cow<'static, str>,
    style: &'static str,
) -> Html {
    let button = Button::new(name, label, activation::<SERVER>())
        .with_value(name)
        .with_utility_classes(style);
    if SERVER {
        button.with_action_state().render(true)
    } else {
        button.render(true)
    }
}

fn styled_cancel<const SERVER: bool>(
    name: &'static str,
    label: Cow<'static, str>,
    style: &'static str,
) -> Html {
    let button = CancelButton::new(name, label, activation::<SERVER>())
        .with_value(name)
        .with_utility_classes(style);
    let button = if SERVER {
        button.with_action_state()
    } else {
        button
    };
    button.render(true)
}

fn cancel<const SERVER: bool>(name: &'static str, label: Cow<'static, str>) -> Html {
    styled_cancel::<SERVER>(name, label, "kit-dialog-outline-btn center-face")
}

fn field<const SERVER: bool>(name: &'static str, label: Cow<'static, str>, value: &str) -> Html {
    let input = TextInput::new(name, label.clone())
        .with_placeholder(label.clone())
        .with_utility_classes("kit-sheet-input")
        .with_change(activation::<SERVER>())
        .with_submit(activation::<SERVER>());
    let input = if SERVER {
        input.with_action_state()
    } else {
        input
    };
    let input = input.render(value.to_owned());
    foundation_ui_runtime::html! {
        <Stack class="explorer-share-body" spacing="6">
            <Text class="kit-dialog-field-label">{label}</Text>
            {input}
        </Stack>
    }
}

fn scroll_doc_rows() -> impl Iterator<Item = Html> {
    const SECTIONS: [(&str, &str, bool); 14] = [
        (
            "GPUI Kit",
            "Build fast desktop and web interfaces with Rust, semantic theming, and accessible components.",
            false,
        ),
        (
            "Framework Architecture",
            "Three layers separate core behavior, styled components, and host runtime extensions.",
            false,
        ),
        (
            "Layer Stack",
            "gpui-kit -> gpui-base (behavior & state) -> gpui-component (styled UI system)",
            true,
        ),
        (
            "75+ Components and Primitives",
            "Forms, navigation, overlays, data tables, and feedback ship with cohesive defaults.",
            false,
        ),
        (
            "Native Feel and Theming",
            "Semantic Light and Dark tokens adapt cleanly across macOS, Linux, and Windows.",
            false,
        ),
        (
            "Accessibility Built In",
            "AccessKit roles, focus traps, keyboard shortcuts, and live announcements work out of the box.",
            false,
        ),
        (
            "Data Tables and Virtual Lists",
            "Virtual scrolling keeps large collections smooth without mounting off-screen rows.",
            false,
        ),
        (
            "Overlay Scrollbars",
            "Scrollbars remain hidden at rest and appear on wheel or hover without reserving gutter width.",
            false,
        ),
        (
            "Rich Document Layout",
            "Keep long headings, body text, and code snippets readable inside a fixed dialog viewport.",
            false,
        ),
        (
            "Deterministic UI Testing",
            "Drive pointer, wheel, and keyboard input in headless windows to verify layout and focus.",
            false,
        ),
        (
            "Cargo Dependency",
            "[dependencies]  foundation_ui = \"1\"  # single entry point for UI components",
            true,
        ),
        (
            "Icons and Media",
            "Bundle scalable SVG icons with automatic foreground tinting on light and dark surfaces.",
            false,
        ),
        (
            "Cross-Platform Delivery",
            "Ship one Rust application codebase to desktop, mobile, and WebAssembly targets.",
            false,
        ),
        (
            "Release Verification",
            "Run integration, accessibility, and visual checks across every platform before merging.",
            false,
        ),
    ];

    SECTIONS.into_iter().enumerate().map(|(index, (heading, detail, is_code))| {
        let row_id = format!("dialog-row-{}", index + 1);
        if is_code {
            foundation_ui_runtime::html! {
                <Stack id={row_id} class="explorer-share-body kit-dialog-doc-section" spacing="4">
                    <Text class="kit-dialog-doc-heading">{heading}</Text>
                    <Stack class="explorer-share-body kit-dialog-doc-code">
                        <Text class="kit-dialog-doc-code-text">{detail}</Text>
                    </Stack>
                </Stack>
            }
        } else {
            foundation_ui_runtime::html! {
                <Stack id={row_id} class="explorer-share-body kit-dialog-doc-section" spacing="2">
                    <Text class="kit-dialog-doc-heading">{heading}</Text>
                    <Text class="kit-dialog-doc-body">{detail}</Text>
                </Stack>
            }
        }
    })
}

fn table_row<const SERVER: bool>(
    row_id: &'static str,
    id_col: String,
    name_col: String,
    email_col: String,
    role_col: &'static str,
    status_col: &'static str,
    selected: bool,
) -> Html {
    let row_class = if selected {
        "explorer-share-body kit-dialog-table-row kit-dialog-table-row-selected"
    } else {
        "explorer-share-body kit-dialog-table-row"
    };
    let cells = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="12" class="explorer-share-body kit-dialog-table-row-inner">
            <Text class="kit-dialog-col-id kit-dialog-table-cell-muted">{id_col}</Text>
            <Text class="kit-dialog-col-name kit-dialog-table-cell">{name_col.clone()}</Text>
            <Text class="kit-dialog-col-email kit-dialog-table-cell-muted">{email_col}</Text>
            <Text class="kit-dialog-col-role kit-dialog-table-cell">{role_col}</Text>
            <Text class="kit-dialog-col-status kit-dialog-table-status">{status_col}</Text>
        </Stack>
    };
    let button = Button::new(row_id, name_col, activation::<SERVER>())
        .with_value(row_id)
        .with_selected(selected)
        .with_utility_classes(row_class);
    let button = if SERVER {
        button.with_action_state()
    } else {
        button
    };
    button.render_with_content(cells, true)
}

fn render_table_body<const SERVER: bool>(state: &State) -> Html {
    let mut rows = Vec::with_capacity(20);
    rows.push(table_row::<SERVER>(
        BRIEF,
        "0".into(),
        "Brief".into(),
        "brief@mail.com".into(),
        "Editor",
        "Active",
        state.selected == Some(BRIEF),
    ));
    rows.push(table_row::<SERVER>(
        NOTES,
        "1".into(),
        "Notes".into(),
        "notes@mail.com".into(),
        "Reviewer",
        "Active",
        state.selected == Some(NOTES),
    ));
    for (offset, row_id) in TABLE_EXTRA_ROWS.into_iter().enumerate() {
        let index = offset + 2;
        rows.push(table_row::<SERVER>(
            row_id,
            index.to_string(),
            format!("User {index}"),
            format!("user-{index}@mail.com"),
            "User",
            "Active",
            state.selected == Some(row_id),
        ));
    }
    let scroll = Scrollbar::new("dialog-table-scroll", rows.len(), 10)
        .with_auto_hide(true)
        .with_utility_classes("kit-scrollbar-scroll kit-dialog-table-scroll")
        .render_rows(rows);
    foundation_ui_runtime::html! {
        <Stack class="explorer-share-body" spacing="12">
            <Text class="kit-dialog-description">{"This is a dialog that contains a table component."}</Text>
            <Stack id="dialog-files" class="explorer-share-body kit-dialog-table-box" height="400" spacing="0">
                <Stack axis="horizontal" align="center" spacing="12" class="explorer-share-body kit-dialog-table-header">
                    <Text class="kit-dialog-col-id kit-dialog-table-head-text">{"ID"}</Text>
                    <Text class="kit-dialog-col-name kit-dialog-table-head-text">{"Name"}</Text>
                    <Text class="kit-dialog-col-email kit-dialog-table-head-text">{"Email"}</Text>
                    <Text class="kit-dialog-col-role kit-dialog-table-head-text">{"Role"}</Text>
                    <Text class="kit-dialog-col-status kit-dialog-table-head-text">{"Status"}</Text>
                </Stack>
                {scroll}
            </Stack>
        </Stack>
    }
}

fn body<const SERVER: bool>(example: Example, state: &State, ctx: &Ctx) -> Html {
    match example {
        Example::Form => {
            let reply = field::<SERVER>(
                FORM,
                foundation_i18n::text!(ctx, "Reply"),
                &state.form.reply,
            );
            let birth = field::<SERVER>(
                BIRTH,
                foundation_i18n::text!(ctx, "Date of Birth"),
                &state.form.birth,
            );
            foundation_ui_runtime::html! {
                <Stack class="explorer-share-body" spacing="12">
                    <Text class="kit-dialog-description">
                        {"This is a basic dialog created using the declarative API."}
                    </Text>
                    <Text class="kit-dialog-body-text">
                        {"This is a dialog, you can put anything here."}
                    </Text>
                    {reply}{birth}
                </Stack>
            }
        }
        Example::Restart => {
            let mut icon = Icon::new("dialog-restart-icon", "Warning")
                .with_utility_classes("icon-tint kit-dialog-warning-icon")
                .render("/explorer-media/triangle-alert.svg");
            icon.attributes.extend([
                ("width".into(), "32".into()),
                ("height".into(), "32".into()),
            ]);
            let msg = foundation_i18n::text!(
                ctx,
                "Update successful, we need to restart the application."
            );
            foundation_ui_runtime::html! {
                <Stack class="explorer-share-body" align="center" spacing="12">
                    <Stack class="kit-dialog-warning-badge" align="center">{icon}</Stack>
                    <Text class="kit-dialog-body-text">{msg}</Text>
                </Stack>
            }
        }
        Example::Scroll => {
            let scroll = Scrollbar::new("dialog-rows", 14, 6)
                .with_auto_hide(true)
                .with_utility_classes("kit-scrollbar-scroll kit-dialog-scroll-viewport")
                .render_rows(scroll_doc_rows());
            foundation_ui_runtime::html! {
                <Stack class="explorer-share-body kit-dialog-scroll-frame" height="420">
                    {scroll}
                </Stack>
            }
        }
        Example::Table => render_table_body::<SERVER>(state),
        Example::Text => {
            let message = foundation_i18n::text!(ctx, "Select this message.");
            foundation_ui_runtime::html! {
                <Stack class={format!("explorer-share-body {SELECTABLE_DOCUMENT_CLASS} kit-dialog-selectable-box")}>
                    <Text id="dialog-message" class="kit-dialog-body-text">{message}</Text>
                </Stack>
            }
        }
        Example::Width => {
            let desc = foundation_i18n::text!(ctx, "This dialog has a custom width of 400px.");
            let message = foundation_i18n::text!(
                ctx,
                "Content area with custom width configuration, and the footer uses flex 1 button widths."
            );
            foundation_ui_runtime::html! {
                <Stack class="explorer-share-body" spacing="8">
                    <Text class="kit-dialog-description">{desc}</Text>
                    <Text class="kit-dialog-body-text">{message}</Text>
                </Stack>
            }
        }
        Example::Padding => {
            let message = foundation_i18n::text!(
                ctx,
                "This is a custom dialog content, we can use paddings to control the layout and spacing within the dialog."
            );
            foundation_ui_runtime::html! { <Text class="kit-dialog-body-text">{message}</Text> }
        }
        Example::Style => {
            let message = foundation_i18n::text!(ctx, "This is a custom dialog content.");
            foundation_ui_runtime::html! { <Text class="kit-dialog-custom-text">{message}</Text> }
        }
        Example::Untitled => {
            let message = foundation_i18n::text!(
                ctx,
                "This is a dialog without title, you can use it when the title is not necessary."
            );
            foundation_ui_runtime::html! { <Text class="kit-dialog-body-text">{message}</Text> }
        }
    }
}

fn header_close<const SERVER: bool>() -> Html {
    let mut icon = Icon::new("dialog-header-close-icon", "")
        .with_utility_classes("icon-tint kit-dialog-close-icon")
        .render("/explorer-media/close.svg");
    icon.attributes.extend([
        ("width".into(), "16".into()),
        ("height".into(), "16".into()),
    ]);
    let button = Button::new(HEADER_CLOSE, "Close", activation::<SERVER>())
        .with_value(CLOSE)
        .with_utility_classes("kit-dialog-close-btn center-face skip-tab");
    let button = if SERVER {
        button.with_action_state()
    } else {
        button
    };
    button.render_with_content(icon, true)
}

fn other_dialog<const SERVER: bool>(ctx: &Ctx) -> Html {
    let title = foundation_i18n::text!(ctx, "Other Dialog");
    let heading = SheetTitle::new("dialog-other-title", title.clone())
        .with_utility_classes("kit-confirm-title")
        .render();
    let copy = foundation_ui_runtime::html! {
        <Text class="kit-dialog-body-text">{"This is another dialog."}</Text>
    };
    let back = cancel::<SERVER>(BACK, foundation_i18n::text!(ctx, "Cancel"));
    let other_footer = Dialog::trailing_footer(
        "explorer-share-actions kit-dialog-footer",
        "explorer-share-spacer",
        "8",
        [back],
    );
    Dialog::new("dialog-other", title)
        .with_style_class("kit-dialog-modal")
        .render_sections(
            "dialog-other-content",
            "explorer-share-body",
            "12",
            Some(heading),
            [copy],
            Some(other_footer),
        )
}

fn modal_footer<const SERVER: bool>(example: Example, keyboard: bool, ctx: &Ctx) -> Html {
    // Use CancelButton so outside clicks and Escape dismiss every dialog variant consistently.
    let close_label = if example == Example::Restart {
        foundation_i18n::text!(ctx, "Later")
    } else {
        foundation_i18n::text!(ctx, "Cancel")
    };
    let close_style = if example == Example::Width {
        "kit-dialog-outline-btn kit-dialog-flex-btn center-face"
    } else {
        "kit-dialog-outline-btn center-face"
    };
    let close = if keyboard && example != Example::Restart {
        styled_cancel::<SERVER>(CLOSE, close_label, close_style)
    } else {
        styled_button::<SERVER>(CLOSE, close_label, close_style)
    };
    let confirm_style = if example == Example::Width {
        "kit-dialog-primary-btn kit-dialog-flex-btn center-face"
    } else {
        "kit-dialog-primary-btn center-face"
    };
    let confirm = match example {
        Example::Restart => Some(foundation_i18n::text!(ctx, "Restart Now")),
        Example::Width => Some(foundation_i18n::text!(ctx, "Done")),
        Example::Form | Example::Scroll | Example::Text => {
            Some(foundation_i18n::text!(ctx, "Confirm"))
        }
        _ => None,
    }
    .map(|label| styled_button::<SERVER>(CONFIRM, label, confirm_style));

    match example {
        Example::Form => {
            let open_other =
                button::<SERVER>(OTHER, foundation_i18n::text!(ctx, "Open Other Dialog"));
            let actions = Dialog::footer("8", [close].into_iter().chain(confirm));
            foundation_ui_runtime::html! {
                <Stack axis="horizontal" spacing="8" class="explorer-share-actions kit-dialog-footer">
                    {open_other}
                    {actions}
                </Stack>
            }
        }
        Example::Width => foundation_ui_runtime::html! {
            <Stack axis="horizontal" spacing="8" class="explorer-share-body kit-dialog-footer-stretch">
                {close}
                {confirm}
            </Stack>
        },
        _ => Dialog::trailing_footer(
            "explorer-share-actions kit-dialog-footer",
            "explorer-share-spacer",
            "8",
            [close].into_iter().chain(confirm),
        ),
    }
}

fn modal<const SERVER: bool>(example: Example, state: &State, ctx: &Ctx) -> Html {
    let label = match example {
        Example::Form => foundation_i18n::text!(ctx, "Example dialog"),
        Example::Untitled => foundation_i18n::text!(ctx, "Dialog without Title"),
        Example::Restart => foundation_i18n::text!(ctx, "Restart application"),
        Example::Scroll => foundation_i18n::text!(ctx, "Dialog with scrollbar"),
        Example::Table => foundation_i18n::text!(ctx, "Dialog with Table"),
        Example::Padding | Example::Style => foundation_i18n::text!(ctx, "Custom Dialog Title"),
        Example::Width => foundation_i18n::text!(ctx, "Custom Width"),
        Example::Text => foundation_i18n::text!(ctx, "TextView Dialog"),
    };
    let title_class = if example == Example::Style {
        "kit-confirm-title kit-dialog-custom-title"
    } else {
        "kit-confirm-title"
    };
    let header = (example != Example::Untitled).then(|| {
        let heading = SheetTitle::new("dialog-title", label.clone())
            .with_utility_classes(title_class)
            .render();
        if state.options.close_button {
            Dialog::header("kit-dialog-header", [heading, header_close::<SERVER>()])
        } else {
            heading
        }
    });
    let body = body::<SERVER>(example, state, ctx);
    let footer = modal_footer::<SERVER>(example, state.options.keyboard, ctx);
    let mut sections = vec![body, footer];
    if state.other {
        sections.push(other_dialog::<SERVER>(ctx));
    }
    let mut modal_classes = Vec::new();
    if !state.options.overlay {
        modal_classes.push("sheet-no-overlay");
    }
    if state.options.overlay_closable {
        modal_classes.push("sheet-overlay-closable");
    } else {
        modal_classes.push("sheet-overlay-locked");
    }
    let dialog = match example {
        Example::Padding => Dialog::new(MODAL, label).with_padding_class("explorer-dialog-padded"),
        Example::Width => Dialog::new(MODAL, label).with_size_class("explorer-dialog-compact"),
        Example::Style => Dialog::new(MODAL, label)
            .with_style_class("explorer-share-modal kit-dialog-custom-style"),
        Example::Scroll => {
            Dialog::new(MODAL, label).with_style_class("kit-dialog-modal kit-dialog-scroll-modal")
        }
        Example::Table => {
            Dialog::new(MODAL, label).with_style_class("kit-dialog-modal kit-dialog-table-modal")
        }
        _ => Dialog::new(MODAL, label).with_style_class("kit-dialog-modal"),
    }
    .with_utility_classes(modal_classes.join(" "));
    dialog.render_sections(
        "dialog-content",
        "explorer-share-body",
        "12",
        header,
        sections,
        None,
    )
}

fn dialog_slot<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let dialog = state
        .open
        .map(|example| modal::<SERVER>(example, state, ctx));
    let status = (state.show_status || state.decisions > 0 || state.last.is_some()).then(|| {
        let result = match state.last {
            None => foundation_i18n::text!(ctx, "No decision"),
            Some((Example::Restart, true)) => foundation_i18n::text!(ctx, "Restart requested"),
            Some((Example::Restart, false)) => foundation_i18n::text!(ctx, "Restart postponed"),
            Some((Example::Width, true)) => foundation_i18n::text!(ctx, "Done"),
            Some((_, true)) => foundation_i18n::text!(ctx, "Confirmed"),
            Some((_, false)) => foundation_i18n::text!(ctx, "Cancelled"),
        };
        let count = foundation_i18n::text!(ctx, "Decisions: {count}", count = state.decisions);
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" spacing="12" class="kit-dialog-status-row">
                <Text id="dialog-result" class="att-caption">{result}</Text>
                <Text id="dialog-count" class="att-caption">{count}</Text>
            </Stack>
        }
    });
    foundation_ui_runtime::html! {
        <Stack id={SLOT}>{status}{dialog}</Stack>
    }
}

fn options_entry<const SERVER: bool>(
    id: &'static str,
    label: &'static str,
    checked: bool,
    radio: bool,
) -> MenuEntry {
    let mut cmd = if radio {
        MenuCommand::radio(id, label, activation::<SERVER>(), id, checked)
    } else {
        MenuCommand::checkbox(id, label, activation::<SERVER>(), id, checked)
    }
    .with_utility_classes("kit-menu-row notif-menu-row");
    if SERVER {
        cmd = cmd.with_action_state();
    }
    MenuEntry::Command(cmd)
}

fn render_toolbar<const SERVER: bool>(options: &Options) -> Html {
    let trigger =
        styled_button::<SERVER>(OPTIONS, "Options".into(), "kit-alert-trigger center-face");
    let menu = options.open.then(|| {
        let entries = vec![
            options_entry::<SERVER>(OPT_OVERLAY, "Overlay", options.overlay, false),
            options_entry::<SERVER>(
                OPT_CLOSABLE,
                "Close on overlay click",
                options.overlay_closable,
                false,
            ),
            options_entry::<SERVER>(OPT_CLOSE_BTN, "Close button", options.close_button, false),
            options_entry::<SERVER>(OPT_KEYBOARD, "Keyboard", options.keyboard, false),
            MenuEntry::Separator,
            MenuEntry::Label {
                id: "dialog-entrance-label".into(),
                text: "Entrance".into(),
            },
            options_entry::<SERVER>(
                ENTRANCE_SLIDE,
                "Slide down",
                options.entrance == Entrance::SlideDown,
                true,
            ),
            options_entry::<SERVER>(
                ENTRANCE_FADE,
                "Fade",
                options.entrance == Entrance::Fade,
                true,
            ),
            options_entry::<SERVER>(
                ENTRANCE_FADE_SLIDE,
                "Fade and slide",
                options.entrance == Entrance::FadeSlide,
                true,
            ),
            options_entry::<SERVER>(
                ENTRANCE_NONE,
                "No animation",
                options.entrance == Entrance::None,
                true,
            ),
        ];
        Menu::popup("dialog-options-menu", entries)
            .with_popup_anchor(OPTIONS)
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_rich_items(true)
            .with_check_side(MenuCheckSide::Left)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_popup_classes("kit-menu-popup kit-menu-short")
            .render_popup()
    });
    foundation_ui_runtime::html! {
        <Stack class="example-toolbar" axis="horizontal">
            <Stack>{trigger}{menu}</Stack>
        </Stack>
    }
}

fn section_button_label(example: Example, ctx: &Ctx) -> Cow<'static, str> {
    match example {
        Example::Form => foundation_i18n::text!(ctx, "Open Dialog"),
        Example::Restart => foundation_i18n::text!(ctx, "Custom Buttons"),
        Example::Scroll => foundation_i18n::text!(ctx, "Scrollable Dialog"),
        Example::Table => foundation_i18n::text!(ctx, "Table Dialog"),
        Example::Untitled => foundation_i18n::text!(ctx, "Dialog without Title"),
        Example::Padding => foundation_i18n::text!(ctx, "Custom Paddings"),
        Example::Style => foundation_i18n::text!(ctx, "Custom Dialog Style"),
        Example::Width => foundation_i18n::text!(ctx, "Custom Width (400px)"),
        Example::Text => foundation_i18n::text!(ctx, "TextView Dialog"),
    }
}

fn render_section<const SERVER: bool>(spec: &SectionSpec, ctx: &Ctx) -> Html {
    let trigger = button::<SERVER>(spec.button_id, section_button_label(spec.example, ctx));
    let id = spec.button_id;
    foundation_ui_runtime::html! {
        <Stack class="example-block" spacing="0">
            <Text id={format!("{id}-heading")} class="att-heading">{spec.heading}</Text>
            <Text id={format!("{id}-caption")} class="att-caption">{spec.description}</Text>
            <Stack id={format!("{id}-frame")} class="att-frame" align="center">
                {trigger}
            </Stack>
        </Stack>
    }
}

fn render_focus_return<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let draft_input = TextInput::new(DRAFT, foundation_i18n::text!(ctx, "Message draft"))
        .with_placeholder("Type before opening a dialog")
        .with_utility_classes("kit-dialog-focus-input")
        .with_submit(activation::<SERVER>());
    let draft_input = if SERVER {
        draft_input.with_action_state()
    } else {
        draft_input
    };
    let draft_field = draft_input.render(state.draft.clone());

    let run_btn = styled_button::<SERVER>(
        RUN_ACTION,
        "Run Action".into(),
        "kit-dialog-outline-btn center-face",
    );
    let run_tipped = Tooltip::new(
        "dialog-run-action-tip",
        "Verify actions still dispatch after a dialog closes.",
    )
    .with_desktop_trigger()
    .with_placement(TooltipPlacement::TopCenter)
    .render(Some(run_btn));

    let draft_status = (!state.draft.is_empty()).then(|| {
        let label = foundation_i18n::text!(ctx, "Draft: {draft}", draft = state.draft.as_str());
        foundation_ui_runtime::html! {
            <Text id={DRAFT_STATUS} class="att-caption">{label}</Text>
        }
    });

    foundation_ui_runtime::html! {
        <Stack align="center" class="kit-dialog-focus-row">
            <Stack class="kit-dialog-focus-card" spacing="12">
                <Stack spacing="4">
                    <Text id="dialog-focus-heading" class="kit-dialog-focus-title">{"Focus return check"}</Text>
                    <Text id="dialog-focus-desc" class="kit-dialog-focus-desc">{"Type here, then open and close any dialog."}</Text>
                </Stack>
                <Stack axis="horizontal" align="center" spacing="8" class="kit-dialog-focus-controls">
                    {draft_field}
                    {run_tipped}
                </Stack>
                {draft_status}
            </Stack>
        </Stack>
    }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let toolbar = render_toolbar::<SERVER>(&state.options);
    let sections: Vec<Html> = SECTIONS
        .iter()
        .map(|spec| render_section::<SERVER>(spec, ctx))
        .collect();
    let focus_card = render_focus_return::<SERVER>(state, ctx);
    let slot = dialog_slot::<SERVER>(state, ctx);
    let reset = button::<SERVER>(RESET, foundation_i18n::text!(ctx, "Reset decisions"));
    let share = share::render::<SERVER>(&state.share, ctx);
    let notice = state.action_notice.then(|| {
        let mut notices = Notification::new("dialog-action-notice");
        notices.push("dialog-action-ran", "You have clicked the TestAction.");
        notices.render()
    });
    foundation_ui_runtime::html! {
        <Stack id="dialog-sample" class="kit-dialog-page" spacing="24">
            {toolbar}
            <Stack class="kit-dialog-sections" spacing="48">
                {sections}
                {focus_card}
            </Stack>
            {slot}
            {notice}
            <Stack class="kit-dialog-extras" spacing="8">
                {reset}
                {share}
            </Stack>
        </Stack>
    }
}

pub(super) fn preview<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let title = foundation_i18n::text!(ctx, "Share this file?");
    let instruction = if state.preview_cancelled {
        foundation_i18n::text!(ctx, "Sharing cancelled.")
    } else {
        foundation_i18n::text!(ctx, "Choose who can open the file.")
    };
    let cancel = foundation_i18n::text!(ctx, "Cancel");
    let cancel = Button::new(PREVIEW_CANCEL, cancel, activation::<SERVER>());
    let cancel = if SERVER {
        cancel.with_action_state()
    } else {
        cancel
    };
    let preview =
        share::preview::<SERVER>(&state.share, ctx, cancel.render(!state.preview_cancelled));
    foundation_ui_runtime::html! {
        <Stack id={PREVIEW_SAMPLE} class="explorer-dialog-preview" spacing="6">
            <Text class="explorer-dialog-title">{title}</Text>
            <Text class="explorer-dialog-description">{instruction}</Text>
            {preview}
        </Stack>
    }
}

#[allow(clippy::too_many_lines)]
fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Dialog")?;
        if matches!(event.event_name.as_str(), "input" | "change" | "submit") {
            let field = [DRAFT, FORM, BIRTH]
                .into_iter()
                .find(|name| site.owns(document, name, event))
                .ok_or_else(|| input_error("Use a mounted dialog field"))?;
            let state = &mut document.panel_state.dialog;
            match (state.open, field) {
                (None, DRAFT) if event.event_name == "submit" => {
                    state.draft.clone_from(&event.input_value);
                    return site.replace::<SERVER>(ctx, document, "Dialog");
                }
                (Some(Example::Form), FORM) if !state.other => {
                    state.form.reply.clone_from(&event.input_value);
                }
                (Some(Example::Form), BIRTH) if !state.other => {
                    state.form.birth.clone_from(&event.input_value);
                }
                _ => return Err(input_error("Edit the active dialog field")),
            }
            return if event.event_name == "submit" {
                site.refresh::<SERVER>(ctx, document, "Dialog", &[field])
            } else {
                Ok(())
            };
        }
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a dialog command"));
        }
        if matches!(site, Site::Preview) && site.owns(document, PREVIEW_CANCEL, event) {
            document.panel_state.dialog.preview_cancelled = true;
            let render = render_context(ctx, document);
            let mut sample = preview::<SERVER>(&document.panel_state.dialog, render.inner());
            super::namespace_preview(&mut sample);
            let signed = SERVER.then(|| document.action_value(""));
            document
                .mount
                .as_mut()
                .ok_or_else(|| input_error("The dialog view is no longer active"))?
                .replace_named(
                    &render,
                    ctx.receiver(),
                    &site.name(PREVIEW_SAMPLE),
                    &sample,
                    signed.as_ref(),
                )?;
            return Ok(());
        }
        let owns = |name: &str| site.owns(document, name, event);
        if owns(OPTIONS) {
            let options = &mut document.panel_state.dialog.options;
            options.open = !options.open;
            return site.replace::<SERVER>(ctx, document, "Dialog");
        }
        if let Some(opt) = [
            OPT_OVERLAY,
            OPT_CLOSABLE,
            OPT_CLOSE_BTN,
            OPT_KEYBOARD,
            ENTRANCE_SLIDE,
            ENTRANCE_FADE,
            ENTRANCE_FADE_SLIDE,
            ENTRANCE_NONE,
        ]
        .into_iter()
        .find(|name| owns(name))
        {
            let options = &mut document.panel_state.dialog.options;
            match opt {
                OPT_OVERLAY => options.overlay = !options.overlay,
                OPT_CLOSABLE => options.overlay_closable = !options.overlay_closable,
                OPT_CLOSE_BTN => options.close_button = !options.close_button,
                OPT_KEYBOARD => options.keyboard = !options.keyboard,
                ENTRANCE_SLIDE => options.entrance = Entrance::SlideDown,
                ENTRANCE_FADE => options.entrance = Entrance::Fade,
                ENTRANCE_FADE_SLIDE => options.entrance = Entrance::FadeSlide,
                ENTRANCE_NONE => options.entrance = Entrance::None,
                _ => {}
            }
            options.open = false;
            return site.replace::<SERVER>(ctx, document, "Dialog");
        }
        if owns(RUN_ACTION) {
            document.panel_state.dialog.action_notice = true;
            return site.replace::<SERVER>(ctx, document, "Dialog");
        }
        if document.panel_state.dialog.open.is_none() {
            if owns(RESET) {
                let state = &mut document.panel_state.dialog;
                state.last = None;
                state.decisions = 0;
                state.show_status = true;
            } else {
                let spec = SECTIONS
                    .iter()
                    .find(|spec| owns(spec.button_id))
                    .ok_or_else(|| input_error("Choose a dialog example"))?;
                let state = &mut document.panel_state.dialog;
                let menu_was_open = state.options.open;
                state.options.open = false;
                state.open = Some(spec.example);
                state.form.clone_from(&state.saved);
                state.selected = None;
                if menu_was_open {
                    return site.replace::<SERVER>(ctx, document, "Dialog");
                }
            }
        } else {
            let command = [OTHER, BACK, CLOSE, HEADER_CLOSE, CONFIRM, BRIEF, NOTES]
                .into_iter()
                .chain(TABLE_EXTRA_ROWS)
                .find(|name| owns(name))
                .ok_or_else(|| input_error("Use the active dialog"))?;
            let state = &mut document.panel_state.dialog;
            match (state.open, state.other, command) {
                (Some(Example::Form), false, OTHER) => state.other = true,
                (Some(Example::Form), true, BACK) => state.other = false,
                (Some(Example::Table), false, row)
                    if row == BRIEF || row == NOTES || TABLE_EXTRA_ROWS.contains(&row) =>
                {
                    let previous = state.selected;
                    state.selected = Some(row);
                    let mut targets = vec![BRIEF, NOTES, row];
                    if let Some(prev) = previous {
                        targets.push(prev);
                    }
                    return site.refresh::<SERVER>(ctx, document, "Dialog", &targets);
                }
                (Some(example), false, CLOSE | HEADER_CLOSE | CONFIRM) => {
                    let confirmed = command == CONFIRM;
                    if confirmed && example == Example::Form {
                        state.saved.clone_from(&state.form);
                    }
                    state.last = Some((example, confirmed));
                    state.decisions += 1;
                    state.open = None;
                }
                _ => return Err(input_error("Use the top dialog")),
            }
        }
        crate::stories::explorer::catalog::replace_sample_target::<SERVER>(
            ctx, document, "Dialog", site, SLOT,
        )
    })?
}

struct LocalChange;
struct ServerChange;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_dialog")]
impl RenderPlatform for LocalChange {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_dialog";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        change::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    share::register::<SERVER>(actions)?;
    if SERVER {
        actions.register(ServerChange)
    } else {
        actions.register(LocalChange)
    }
}
