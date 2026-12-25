//! Render the seven Kit Questionnaire sections with Local and Server parity.

use super::{
    action, input_error, sample_actions::with_class, ActionResult, Button, Dialog, Document, Html,
    Site,
};
use crate::components::{
    fields::{
        ConfirmOutcome, Question, QuestionChoice, QuestionRule, Questionnaire,
        QuestionnaireActionLabels, QuestionnaireRenderOptions, QuestionnaireSize,
    },
    menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
    overlays::SheetTitle,
};
use foundation_ui_runtime::action::Interaction;

const SIZES: &[(QuestionnaireSize, &str, &str)] = &[
    (QuestionnaireSize::XSmall, "XSmall", "size-xsmall"),
    (QuestionnaireSize::Small, "Small", "size-small"),
    (QuestionnaireSize::Medium, "Medium", "size-medium"),
    (QuestionnaireSize::Large, "Large", "size-large"),
];

#[derive(Debug)]
pub(super) struct Gallery {
    size: QuestionnaireSize,
    size_menu: bool,
    flow: Questionnaire,
    internal: Questionnaire,
    external: Questionnaire,
    external_submitted: Option<String>,
    letters: Questionnaire,
    numbers: Questionnaire,
    letters_focus_label: String,
    keyboard_events: Vec<String>,
    controlled: Questionnaire,
    card: Questionnaire,
    dialog: Questionnaire,
    dialog_open: bool,
    dialog_submitted: Option<String>,
    custom: Questionnaire,
}

impl Gallery {
    pub(super) fn new<const SERVER: bool>() -> Self {
        let act = action::<SERVER>();
        Self {
            size: QuestionnaireSize::Medium,
            size_menu: false,
            flow: build_flow(act.clone()),
            internal: build_internal(act.clone()),
            external: build_external(act.clone()),
            external_submitted: None,
            letters: build_letters(act.clone()),
            numbers: build_numbers(act.clone()),
            letters_focus_label: String::from("item group or none"),
            keyboard_events: Vec::new(),
            controlled: build_controlled(act.clone()),
            card: build_card(act.clone()),
            dialog: build_dialog(act.clone()),
            dialog_open: false,
            dialog_submitted: None,
            custom: build_custom(act),
        }
    }

    pub(super) fn owns<T>(&self, site: Site, document: &Document, event: &Interaction<T>) -> bool {
        let owns = |id: &str| site.owns(document, id, event);
        if owns("questionnaire-size")
            || SIZES
                .iter()
                .any(|(_, _, cmd)| owns(&format!("questionnaire-{cmd}")))
            || owns("questionnaire-flow-reset")
            || owns("questionnaire-external-apply")
            || owns("questionnaire-external-clear")
            || owns("questionnaire-external-fix")
            || owns("questionnaire-controlled-jump")
            || owns("questionnaire-dialog-open")
            || owns("questionnaire-dialog-cancel")
        {
            return true;
        }
        [
            "questionnaire-flow",
            "questionnaire-internal",
            "questionnaire-external",
            "questionnaire-letters",
            "questionnaire-numbers",
            "questionnaire-controlled",
            "questionnaire-card",
            "questionnaire-dialog-flow",
            "questionnaire-custom",
        ]
        .into_iter()
        .any(|prefix| {
            let val = event.input_value.as_str();
            let is_match = |suffix: &str| owns(&format!("{prefix}-{suffix}"));
            is_match("previous")
                || is_match("skip")
                || is_match("confirm")
                || is_match("freeform")
                || is_match("hold-step")
                || val
                    .split_once(':')
                    .is_some_and(|(_, tail)| {
                        tail.strip_prefix("choice:")
                            .is_some_and(|key| {
                                let q = match prefix {
                                    "questionnaire-flow" => &self.flow,
                                    "questionnaire-internal" => &self.internal,
                                    "questionnaire-external" => &self.external,
                                    "questionnaire-letters" => &self.letters,
                                    "questionnaire-numbers" => &self.numbers,
                                    "questionnaire-controlled" => &self.controlled,
                                    "questionnaire-card" => &self.card,
                                    "questionnaire-dialog-flow" => &self.dialog,
                                    _ => &self.custom,
                                };
                                q.current_key()
                                    .is_some_and(|cur| owns(&format!("{prefix}-{cur}-{key}")))
                            })
                    })
        })
    }

    fn set_size(&mut self, size: QuestionnaireSize) {
        self.size = size;
        self.flow.set_size(size);
        self.internal.set_size(size);
        self.external.set_size(size);
        self.letters.set_size(size);
        self.numbers.set_size(size);
        self.controlled.set_size(size);
        self.card.set_size(size);
        // Dialog composition always preserves Small size regardless of page toolbar selection.
        self.custom.set_size(size);
    }

    fn push_kbd_event(&mut self, entry: String) {
        self.keyboard_events.push(entry);
        if self.keyboard_events.len() > 4 {
            let drain = self.keyboard_events.len() - 4;
            self.keyboard_events.drain(0..drain);
        }
    }

    pub(super) fn render<const SERVER: bool>(&self, site: Site) -> Html {
        if matches!(site, Site::Preview) {
            return self.flow.render_step(
                SERVER,
                &QuestionnaireRenderOptions {
                    narrow_column: true,
                    value_prefix: "flow:".into(),
                    ..QuestionnaireRenderOptions::default()
                },
            );
        }

        let toolbar = self.render_toolbar::<SERVER>();
        let sec1 = self.render_sec_flow::<SERVER>();
        let sec2 = self.render_sec_validation::<SERVER>();
        let sec3 = self.render_sec_nav::<SERVER>();
        let sec4 = self.render_sec_kbd::<SERVER>();
        let sec5 = self.render_sec_controlled::<SERVER>();
        let sec6 = self.render_sec_card_dialog::<SERVER>();
        let sec7 = self.render_sec_custom::<SERVER>();

        let mut page = foundation_ui_runtime::html! {
            <Stack id="questionnaire-gallery" spacing="16" class="q-page">
                {toolbar}
                <Stack spacing="24" class="q-sections">
                    {sec1}
                    {sec2}
                    {sec3}
                    {sec4}
                    {sec5}
                    {sec6}
                    {sec7}
                </Stack>
            </Stack>
        };
        allow_full_column_input(&mut page);
        page
    }

    fn render_toolbar<const SERVER: bool>(&self) -> Html {
        let size_label = SIZES
            .iter()
            .find(|(sz, _, _)| *sz == self.size)
            .map_or("Medium", |(_, label, _)| *label);
        let mut size_trigger = Button::new(
            "questionnaire-size",
            format!("Size: {size_label}"),
            action::<SERVER>(),
        )
        .with_value("questionnaire-size")
        .with_utility_classes("kit-alert-trigger");
        if SERVER {
            size_trigger = size_trigger.with_action_state();
        }
        let entries = SIZES
            .iter()
            .map(|&(sz, label, cmd)| {
                let mut entry = MenuCommand::new(
                    format!("questionnaire-{cmd}"),
                    label,
                    action::<SERVER>(),
                    cmd,
                )
                .with_checked(sz == self.size)
                .with_utility_classes("kit-alert-choice");
                if SERVER {
                    entry = entry.with_action_state();
                }
                MenuEntry::Command(entry)
            })
            .collect();
        let size_menu = Menu::new(
            "questionnaire-size-menu",
            "Size",
            size_trigger,
            entries,
        )
        .with_popup_id("questionnaire-size-choices")
        .with_popup_anchor("questionnaire-size")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
        .render(self.size_menu);
        foundation_ui_runtime::html! {
            <Stack class="example-toolbar" axis="horizontal">
                {size_menu}
            </Stack>
        }
    }

    fn render_sec_flow<const SERVER: bool>(&self) -> Html {
        section(
            "questionnaire-sec-flow",
            "Complete flow",
            "Required single choice, multiple choice, freeform input, skip, disabled item, and submit events.",
            self.flow.render_step(
                SERVER,
                &QuestionnaireRenderOptions {
                    narrow_column: true,
                    value_prefix: "flow:".into(),
                    ..QuestionnaireRenderOptions::default()
                },
            ),
        )
    }

    fn render_sec_validation<const SERVER: bool>(&self) -> Html {
        let internal_step = self.internal.render_step(
            SERVER,
            &QuestionnaireRenderOptions {
                value_prefix: "internal:".into(),
                ..QuestionnaireRenderOptions::default()
            },
        );
        let external_step = self.external.render_step(
            SERVER,
            &QuestionnaireRenderOptions {
                value_prefix: "external:".into(),
                ..QuestionnaireRenderOptions::default()
            },
        );
        let apply_btn = with_class(
            Button::new(
                "questionnaire-external-apply",
                "Apply server error",
                action::<SERVER>(),
            )
            .with_value("external-apply")
            .render(true),
            "q-btn-outline",
        );
        let clear_btn = with_class(
            Button::new(
                "questionnaire-external-clear",
                "Clear error",
                action::<SERVER>(),
            )
            .with_value("external-clear")
            .render(true),
            "q-btn-outline",
        );
        let fix_btn = with_class(
            Button::new(
                "questionnaire-external-fix",
                "Fix and submit again",
                action::<SERVER>(),
            )
            .with_value("external-fix")
            .render(true),
            "q-btn-primary",
        );
        let ext_status = self
            .external
            .error_for("workspace")
            .map_or_else(|| String::from("External error: none"), |err| format!("External error: {err}"));
        let ext_submitted = self.external_submitted.as_deref().map(|ws| {
            let text = format!("Submitted workspace: {ws}");
            foundation_ui_runtime::html! { <Text id="questionnaire-external-submitted" class="q-muted-center">{text}</Text> }
        });
        let body = foundation_ui_runtime::html! {
            <Stack class="q-width-600" spacing="16" align="center">
                <Text id="questionnaire-validation-internal-heading" class="q-subheading">{"Internal validation"}</Text>
                {internal_step}
                <Text id="questionnaire-validation-external-heading" class="q-subheading">{"External error lifecycle"}</Text>
                {external_step}
                <Stack axis="horizontal" spacing="8" align="center">
                    {apply_btn}
                    {clear_btn}
                    {fix_btn}
                </Stack>
                <Text id="questionnaire-external-status" class="q-muted-center">{ext_status}</Text>
                {ext_submitted}
            </Stack>
        };
        section(
            "questionnaire-sec-validation",
            "Validation and external errors",
            "Next validates the active item; external errors remain host-owned until cleared or fixed.",
            body,
        )
    }

    fn render_sec_nav<const SERVER: bool>(&self) -> Html {
        let nav_reset = with_class(
            Button::new(
                "questionnaire-flow-reset",
                "Reset complete flow",
                action::<SERVER>(),
            )
            .with_value("flow-reset")
            .render(true),
            "q-btn-outline",
        );
        let nav_current = format!(
            "Current: {} · enabled items: {} · complete: {}",
            self.flow.current_key().unwrap_or("none"),
            self.flow.enabled_count(),
            self.flow.is_complete()
        );
        let nav_statuses = format!(
            "direction: {} · tools: {} · tone: {} · advanced: {}",
            self.flow.item_status("direction").label(),
            self.flow.item_status("tools").label(),
            self.flow.item_status("tone").label(),
            self.flow.item_status("advanced").label(),
        );
        let nav_actions = self.flow.navigation_state().summary();
        let nav_answers = format!(
            "Answers: direction={} · tools={} · tone={}",
            self.flow.answer_for("direction").summary(),
            self.flow.answer_for("tools").summary(),
            self.flow.answer_for("tone").summary(),
        );
        let nav_events = (!self.flow.events().is_empty()).then(|| {
            let text = self.flow.events().join(" · ");
            foundation_ui_runtime::html! { <Text id="questionnaire-nav-events" class="q-muted-center">{text}</Text> }
        });
        let body = foundation_ui_runtime::html! {
            <Stack class="q-width-600" spacing="10" align="center">
                {nav_reset}
                <Text id="questionnaire-nav-current" class="q-muted-center">{nav_current}</Text>
                <Text id="questionnaire-nav-statuses" class="q-muted-center">{nav_statuses}</Text>
                <Text id="questionnaire-nav-actions" class="q-muted-center">{nav_actions}</Text>
                <Text id="questionnaire-nav-answers" class="q-muted-center">{nav_answers}</Text>
                {nav_events}
            </Stack>
        };
        section(
            "questionnaire-sec-nav",
            "Navigation state",
            "The host can inspect current item, answers, status, available actions, and events.",
            body,
        )
    }

    fn render_sec_kbd<const SERVER: bool>(&self) -> Html {
        let letters_step = self.letters.render_step(
            SERVER,
            &QuestionnaireRenderOptions {
                value_prefix: "letters:".into(),
                focus_group_header: Some(("questionnaire-letters-focus".into(), "Letters".into())),
                ..QuestionnaireRenderOptions::default()
            },
        );
        let numbers_step = self.numbers.render_step(
            SERVER,
            &QuestionnaireRenderOptions {
                value_prefix: "numbers:".into(),
                focus_group_header: Some(("questionnaire-numbers-focus".into(), "Numbers".into())),
                ..QuestionnaireRenderOptions::default()
            },
        );
        let kbd_summary = format!(
            "Letters focus: {} · answer={} · draft=\"{}\"",
            self.letters_focus_label,
            self.letters.answer_for("pick").summary(),
            self.letters.draft_for("pick")
        );
        let kbd_events = (!self.keyboard_events.is_empty()).then(|| {
            let text = self.keyboard_events.join(" · ");
            foundation_ui_runtime::html! { <Text id="questionnaire-kbd-events" class="q-muted-center">{text}</Text> }
        });
        let body = foundation_ui_runtime::html! {
            <Stack class="q-fill-col" spacing="16" align="center">
                <Stack class="q-width-600" spacing="4" align="center">
                    <Text class="q-muted-center">{"Up/Down: move through choices and the freeform input; text editing keeps native arrow behavior."}</Text>
                    <Text class="q-muted-center">{"Left/Right: switch items outside text input and radio focus; Right requires an answer."}</Text>
                    <Text class="q-muted-center">{"Enter: confirm a filled answer. Command/Ctrl+Enter: confirm the current item."}</Text>
                    <Text class="q-muted-center">{"A–Z or 1–9: activate enabled choices. While input is focused, typed characters edit the draft and are not intercepted."}</Text>
                </Stack>
                <Stack class="q-kbd-columns" axis="horizontal" spacing="16" align="start">
                    <Stack class="q-kbd-col">{letters_step}</Stack>
                    <Stack class="q-kbd-col">{numbers_step}</Stack>
                </Stack>
                <Text id="questionnaire-kbd-summary" class="q-muted-center">{kbd_summary}</Text>
                {kbd_events}
            </Stack>
        };
        section(
            "questionnaire-sec-kbd",
            "Shortcuts and keyboard",
            "The fixture exposes focus, answers, drafts, and events while testing the full keyboard contract.",
            body,
        )
    }

    fn render_sec_controlled<const SERVER: bool>(&self) -> Html {
        let cloud_enabled = self
            .controlled
            .answer_for("runtime")
            .choices
            .iter()
            .any(|c| c == "cloud");
        let jump_btn = with_class(
            Button::new(
                "questionnaire-controlled-jump",
                "Jump to runtime question",
                action::<SERVER>(),
            )
            .with_value("controlled-jump")
            .render(true),
            "q-btn-outline",
        );
        let controlled_status = if cloud_enabled {
            "Environment enabled: Runtime is Cloud"
        } else {
            "Environment disabled: choose Cloud on Runtime"
        };
        let controlled_step = self.controlled.render_step(
            SERVER,
            &QuestionnaireRenderOptions {
                value_prefix: "controlled:".into(),
                ..QuestionnaireRenderOptions::default()
            },
        );
        let body = foundation_ui_runtime::html! {
            <Stack class="q-width-600" spacing="16" align="center">
                <Stack axis="horizontal" spacing="12" align="center">
                    {jump_btn}
                    <Text id="questionnaire-controlled-status" class="q-muted-left">{controlled_status}</Text>
                </Stack>
                {controlled_step}
            </Stack>
        };
        section(
            "questionnaire-sec-controlled",
            "Controlled current, conditional items, and custom actions",
            "The host synchronizes Environment from the Runtime answer; custom actions use NavigationState visibility.",
            body,
        )
    }

    fn render_sec_card_dialog<const SERVER: bool>(&self) -> Html {
        let card_step = self.card.render_step(
            SERVER,
            &QuestionnaireRenderOptions {
                value_prefix: "card:".into(),
                ..QuestionnaireRenderOptions::default()
            },
        );
        let open_dialog_btn = with_class(
            Button::new(
                "questionnaire-dialog-open",
                "Open Questionnaire Dialog",
                action::<SERVER>(),
            )
            .with_value("dialog-open")
            .render(true),
            "q-btn-outline",
        );
        let dialog_modal = self.dialog_open.then(|| {
            let dialog_title = SheetTitle::new("questionnaire-dialog-title", "Workspace setup")
                .with_utility_classes("q-dialog-title")
                .render();
            let header = foundation_ui_runtime::html! {
                <Stack class="q-dialog-header" spacing="4" align="start">
                    {dialog_title}
                    <Text id="questionnaire-dialog-description" class="q-dialog-description">
                        {"Questionnaire validates the answer; the Dialog host owns close and cancel."}
                    </Text>
                </Stack>
            };
            let dialog_step = self.dialog.render_step(
                SERVER,
                &QuestionnaireRenderOptions {
                    value_prefix: "dialog:".into(),
                    cancel_button: Some((
                        "questionnaire-dialog-cancel".into(),
                        "Cancel".into(),
                        "dialog-cancel".into(),
                    )),
                    ..QuestionnaireRenderOptions::default()
                },
            );
            let body = foundation_ui_runtime::html! {
                <Stack class="q-dialog-body" spacing="12" align="start">
                    {header}
                    <Stack class="q-dialog-inner" align="start">{dialog_step}</Stack>
                </Stack>
            };
            Dialog::new("questionnaire-dialog", "Workspace setup")
                .with_size_class("q-dialog-surface")
                .render(body)
        });
        let body = foundation_ui_runtime::html! {
            <Stack class="q-width-600" spacing="16" align="center">
                <Stack id="questionnaire-card-box" class="q-group-box" spacing="12" align="start">
                    <Text id="questionnaire-card-heading" class="q-card-heading">{"Workspace access"}</Text>
                    {card_step}
                </Stack>
                {open_dialog_btn}
                {dialog_modal}
            </Stack>
        };
        section(
            "questionnaire-sec-card-dialog",
            "Card and Dialog composition",
            "GroupBox or Dialog owns the surface and its close behavior; the questionnaire keeps progress, items, and actions together.",
            body,
        )
    }

    fn render_sec_custom<const SERVER: bool>(&self) -> Html {
        let custom_step = self.custom.render_step(
            SERVER,
            &QuestionnaireRenderOptions {
                show_progress: false,
                value_prefix: "custom:".into(),
                custom_choice_layout: true,
                ..QuestionnaireRenderOptions::default()
            },
        );
        let body = foundation_ui_runtime::html! {
            <Stack class="q-width-600" align="center">{custom_step}</Stack>
        };
        section(
            "questionnaire-sec-custom",
            "Custom choice composition",
            "Customize indicator, content, shortcut renderers, and style seams while preserving Questionnaire state and behavior.",
            body,
        )
    }
}

fn allow_full_column_input(node: &mut Html) {
    // Explorer prepends explorer-detail-field (400px cap), so let q-input expand to 100%.
    if let Some((_, classes)) = node
        .attributes
        .iter_mut()
        .find(|(key, _)| key.name() == Some("class"))
    {
        if classes.split_ascii_whitespace().any(|class| class == "q-input") {
            *classes = format!("{classes} kit-textarea-col").into();
        }
    }
    for child in &mut node.children {
        allow_full_column_input(child);
    }
}

fn apply_command(q: &mut Questionnaire, command: &str, immediate_single: bool) {
    if let Some(choice) = command.strip_prefix("choice:") {
        let _ = q.select_choice(choice, immediate_single);
    } else if let Some(gen_str) = command.strip_prefix("hold:") {
        if let Ok(gen) = gen_str.parse::<u64>() {
            let _ = q.confirm_hold(gen);
        }
    } else {
        match command {
            "previous" => {
                let _ = q.previous();
            }
            "skip" => {
                let _ = q.skip_current();
            }
            "confirm" => {
                let _ = q.confirm_current();
            }
            _ => {}
        }
    }
}

fn section(id: &str, heading: &str, description: &str, content: Html) -> Html {
    let heading_id = format!("{id}-heading");
    let desc_id = format!("{id}-description");
    let frame_id = format!("{id}-frame");
    let heading = heading.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack id={id.to_owned()} class="kit-section" spacing="0">
            <Text id={heading_id} class="kit-alert-section-title">{heading}</Text>
            <Text id={desc_id} class="kit-alert-caption">{description}</Text>
            <Stack id={frame_id} class="kit-alert-frame" align="center">
                {content}
            </Stack>
        </Stack>
    }
}

fn build_flow(action: String) -> Questionnaire {
    let q1 = Question::required("direction", "What should we prototype next?")
        .with_description("Choose one direction or write your own.")
        .with_choice_item(
            QuestionChoice::new("delegation", "Delegation")
                .with_description("Show how work moves to a specialist.")
                .with_shortcut("A"),
        )
        .with_choice_item(
            QuestionChoice::new("question_prompts", "Question prompts")
                .with_description("Show choices while the interface waits.")
                .with_shortcut("B"),
        )
        .with_choice_item(QuestionChoice::new("both", "Both together").with_shortcut("C"))
        .with_freeform("Type another direction...");

    let q2 = Question::required("tools", "Which tools do you use?")
        .with_description("Choose any that belong in the prototype.")
        .with_multiple_choices()
        .with_choice_item(QuestionChoice::new("editor", "Editor").with_shortcut("A"))
        .with_choice_item(QuestionChoice::new("terminal", "Terminal").with_shortcut("B"))
        .with_choice_item(
            QuestionChoice::new("browser", "Browser")
                .with_shortcut("C")
                .with_disabled(true),
        )
        .with_freeform("Add another tool...");

    let q3 = Question::optional("tone", "What tone should the interface use?")
        .with_description("This optional question can be intentionally skipped.")
        .with_choice_item(QuestionChoice::new("direct", "Direct").with_shortcut("A"))
        .with_choice_item(QuestionChoice::new("warm", "Warm").with_shortcut("B"));

    let q4 = Question::optional("advanced", "Advanced preferences")
        .with_description("Enable advanced options")
        .with_enabled(false);

    let mut q = Questionnaire::new("questionnaire-flow", "Complete flow", [q1, q2, q3, q4], action);
    q.seed_answer("direction", [String::from("delegation")], None);
    q.seed_answer("tools", Vec::new(), Some("Terminal"));
    q
}

fn build_internal(action: String) -> Questionnaire {
    let q1 = Question::required("handle", "Choose a public handle")
        .with_description("The validator rejects short handles.")
        .with_freeform("At least three characters")
        .with_rule(QuestionRule::MinLength {
            min: 3,
            message: "Use at least three characters.".into(),
        });
    let q2 = Question::required("summary", "How should we summarize it?")
        .with_choice_item(QuestionChoice::new("short", "Short"))
        .with_choice_item(QuestionChoice::new("detailed", "Detailed"));
    Questionnaire::new(
        "questionnaire-internal",
        "Internal validation",
        [q1, q2],
        action,
    )
}

fn build_external(action: String) -> Questionnaire {
    let q1 = Question::required("workspace", "Which workspace should we connect?")
        .with_choice_item(QuestionChoice::new("personal", "Personal"))
        .with_choice_item(QuestionChoice::new("team", "Team"));
    let mut q = Questionnaire::new(
        "questionnaire-external",
        "External error lifecycle",
        [q1],
        action,
    );
    q.external_error("workspace", "This workspace is not available.");
    q
}

fn build_letters(action: String) -> Questionnaire {
    let q1 = Question::optional("pick", "Choose an answer or type your own")
        .with_description("Use Up/Down to include the freeform input in the answer focus order.")
        .with_choice_item(QuestionChoice::new("first", "First choice").with_shortcut("A"))
        .with_choice_item(QuestionChoice::new("second", "Second choice").with_shortcut("B"))
        .with_choice_item(QuestionChoice::new("third", "Third choice").with_shortcut("C"))
        .with_freeform("Type without triggering A, B, or C...");
    let q2 = Question::required("review", "Confirm the keyboard result")
        .with_choice_item(QuestionChoice::new("keep", "Keep it").with_shortcut("A"))
        .with_choice_item(QuestionChoice::new("change", "Change it").with_shortcut("B"));
    Questionnaire::new("questionnaire-letters", "Letters", [q1, q2], action)
}

fn build_numbers(action: String) -> Questionnaire {
    let q1 = Question::optional("pick", "Choose an answer with a number")
        .with_choice_item(QuestionChoice::new("first", "First choice").with_shortcut("1"))
        .with_choice_item(QuestionChoice::new("second", "Second choice").with_shortcut("2"))
        .with_choice_item(QuestionChoice::new("third", "Third choice").with_shortcut("3"));
    Questionnaire::new("questionnaire-numbers", "Numbers", [q1], action)
}

fn build_controlled(action: String) -> Questionnaire {
    let q1 = Question::required("runtime", "Where will this workflow run?")
        .with_description("Selecting Cloud enables the Environment question.")
        .with_choice_item(QuestionChoice::new("local", "Local"))
        .with_choice_item(QuestionChoice::new("cloud", "Cloud"));
    let q2 = Question::optional("delivery", "How should updates be delivered?")
        .with_choice_item(QuestionChoice::new("guided", "Guided"))
        .with_choice_item(QuestionChoice::new("automatic", "Automatic"));
    let q3 = Question::required("environment", "Which cloud environment?")
        .with_choice_item(QuestionChoice::new("staging", "Staging"))
        .with_choice_item(QuestionChoice::new("production", "Production"))
        .with_enabled(false);
    let mut q = Questionnaire::new(
        "questionnaire-controlled",
        "Controlled current",
        [q1, q2, q3],
        action,
    );
    q.set_action_labels(QuestionnaireActionLabels {
        previous: "Back".into(),
        skip: "Not now".into(),
        next: "Continue".into(),
        submit: "Finish".into(),
    });
    q
}

fn build_card(action: String) -> Questionnaire {
    let q1 = Question::required("access", "Who can use this workspace?")
        .with_choice_item(QuestionChoice::new("team_members", "Team members"))
        .with_choice_item(QuestionChoice::new("everyone", "Everyone"));
    let q2 = Question::required("updates", "Send setup updates?")
        .with_choice_item(QuestionChoice::new("yes", "Yes"))
        .with_choice_item(QuestionChoice::new("no", "No"));
    Questionnaire::new("questionnaire-card", "Workspace access", [q1, q2], action)
}

fn build_dialog(action: String) -> Questionnaire {
    let q1 = Question::required("workspace", "Which workspace should we open?")
        .with_choice_item(QuestionChoice::new("personal", "Personal"))
        .with_choice_item(QuestionChoice::new("team", "Team"));
    let q2 = Question::required("verify", "How should we verify the setup?")
        .with_choice_item(QuestionChoice::new("targeted", "Targeted checks"))
        .with_choice_item(QuestionChoice::new("full", "Full verification"));
    let mut q = Questionnaire::new(
        "questionnaire-dialog-flow",
        "Workspace setup",
        [q1, q2],
        action,
    );
    q.set_size(QuestionnaireSize::Small);
    q
}

fn build_custom(action: String) -> Questionnaire {
    let q1 = Question::required("presentation", "Choose a presentation")
        .with_choice_item(
            QuestionChoice::new("compact", "Compact")
                .with_description("A custom indicator and composed description.")
                .with_shortcut("A")
                .with_custom_indicator(),
        )
        .with_choice_item(
            QuestionChoice::new("comfortable", "Comfortable")
                .with_shortcut("B")
                .with_muted_opacity(),
        );
    Questionnaire::new("questionnaire-custom", "Custom choice", [q1], action)
}

#[derive(Clone, Copy)]
enum QuestionnaireHit {
    ToggleSize,
    SetSize(QuestionnaireSize),
    FlowReset,
    ExternalApply,
    ExternalClear,
    ExternalFix,
    ControlledJump,
    DialogOpen,
    DialogCancel,
    FlowFreeform,
    InternalFreeform,
    LettersFreeform,
    Command,
}

enum QuestionnaireEffect {
    None,
    Replace,
    Refresh(&'static [&'static str]),
}

pub(super) fn interact<const SERVER: bool, T>(
    ctx: &foundation_ui_runtime::action::Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    let hit = locate_hit(document, site, event);
    let gallery = document
        .panel_state
        .forms_samples
        .questionnaire_gallery
        .get_or_insert_with(Gallery::new::<SERVER>);

    let effect = apply_hit::<SERVER, T>(gallery, hit, event)?;
    match effect {
        QuestionnaireEffect::None => Ok(()),
        QuestionnaireEffect::Replace => site.replace::<SERVER>(ctx, document, "Questionnaire"),
        QuestionnaireEffect::Refresh(ids) => {
            site.refresh::<SERVER>(ctx, document, "Questionnaire", ids)
        }
    }
}

fn locate_hit<T>(document: &Document, site: Site, event: &Interaction<T>) -> QuestionnaireHit {
    let owns = |id: &str| site.owns(document, id, event);
    if owns("questionnaire-size") {
        QuestionnaireHit::ToggleSize
    } else if let Some(&(sz, _, _)) = SIZES
        .iter()
        .find(|(_, _, cmd)| owns(&format!("questionnaire-{cmd}")))
    {
        QuestionnaireHit::SetSize(sz)
    } else if owns("questionnaire-flow-reset") {
        QuestionnaireHit::FlowReset
    } else if owns("questionnaire-external-apply") {
        QuestionnaireHit::ExternalApply
    } else if owns("questionnaire-external-clear") {
        QuestionnaireHit::ExternalClear
    } else if owns("questionnaire-external-fix") {
        QuestionnaireHit::ExternalFix
    } else if owns("questionnaire-controlled-jump") {
        QuestionnaireHit::ControlledJump
    } else if owns("questionnaire-dialog-open") {
        QuestionnaireHit::DialogOpen
    } else if owns("questionnaire-dialog-cancel") {
        QuestionnaireHit::DialogCancel
    } else if owns("questionnaire-flow-freeform") {
        QuestionnaireHit::FlowFreeform
    } else if owns("questionnaire-internal-freeform") {
        QuestionnaireHit::InternalFreeform
    } else if owns("questionnaire-letters-freeform") {
        QuestionnaireHit::LettersFreeform
    } else {
        QuestionnaireHit::Command
    }
}

fn apply_hit<const SERVER: bool, T>(
    gallery: &mut Gallery,
    hit: QuestionnaireHit,
    event: &Interaction<T>,
) -> Result<QuestionnaireEffect, foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>> {
    match hit {
        QuestionnaireHit::ToggleSize => {
            gallery.size_menu = !gallery.size_menu;
            Ok(QuestionnaireEffect::Replace)
        }
        QuestionnaireHit::SetSize(sz) => {
            gallery.set_size(sz);
            gallery.size_menu = false;
            Ok(QuestionnaireEffect::Replace)
        }
        QuestionnaireHit::FlowReset => {
            let act = action::<SERVER>();
            gallery.flow = build_flow(act);
            gallery.flow.set_size(gallery.size);
            Ok(QuestionnaireEffect::Replace)
        }
        QuestionnaireHit::ExternalApply => {
            gallery
                .external
                .external_error("workspace", "This workspace is not available.");
            Ok(QuestionnaireEffect::Replace)
        }
        QuestionnaireHit::ExternalClear => {
            gallery.external.clear_error("workspace");
            Ok(QuestionnaireEffect::Replace)
        }
        QuestionnaireHit::ExternalFix => {
            let outcome = gallery.external.fix_and_submit("workspace", "team");
            if outcome == ConfirmOutcome::Submitted {
                gallery.external_submitted = Some(String::from("team"));
            }
            Ok(QuestionnaireEffect::Replace)
        }
        QuestionnaireHit::ControlledJump => {
            gallery.controlled.set_current("runtime");
            Ok(QuestionnaireEffect::Replace)
        }
        QuestionnaireHit::DialogOpen => {
            let act = action::<SERVER>();
            gallery.dialog = build_dialog(act);
            gallery.dialog_open = true;
            Ok(QuestionnaireEffect::Replace)
        }
        QuestionnaireHit::DialogCancel => {
            gallery.dialog_open = false;
            Ok(QuestionnaireEffect::Replace)
        }
        QuestionnaireHit::FlowFreeform => {
            let text = event.input_value.as_str();
            let Some(key) = gallery.flow.current_key().map(str::to_owned) else {
                return Ok(QuestionnaireEffect::None);
            };
            gallery.flow.set_freeform_draft(&key, text);
            if event.event_name == "submit" {
                let _ = gallery.flow.confirm_current();
                Ok(QuestionnaireEffect::Replace)
            } else {
                Ok(QuestionnaireEffect::Refresh(&[
                    "questionnaire-nav-current",
                    "questionnaire-nav-statuses",
                    "questionnaire-nav-actions",
                    "questionnaire-nav-answers",
                ]))
            }
        }
        QuestionnaireHit::InternalFreeform => {
            let text = event.input_value.as_str();
            gallery.internal.set_freeform_draft("handle", text);
            if event.event_name == "submit" {
                let _ = gallery.internal.confirm_current();
                Ok(QuestionnaireEffect::Replace)
            } else {
                Ok(QuestionnaireEffect::None)
            }
        }
        QuestionnaireHit::LettersFreeform => {
            let text = event.input_value.as_str();
            gallery.letters_focus_label = String::from("freeform input");
            gallery.letters.set_freeform_draft("pick", text);
            if event.event_name == "submit" {
                if !text.trim().is_empty() && gallery.letters.navigation_state().can_confirm {
                    let _ = gallery.letters.confirm_current();
                    gallery.push_kbd_event(String::from("confirm via Enter"));
                }
                Ok(QuestionnaireEffect::Replace)
            } else {
                gallery.push_kbd_event(format!("draft=\"{text}\""));
                Ok(QuestionnaireEffect::Refresh(&[
                    "questionnaire-kbd-summary",
                    "questionnaire-kbd-events",
                ]))
            }
        }
        QuestionnaireHit::Command => {
            apply_target_command(gallery, event.input_value.as_str())?;
            Ok(QuestionnaireEffect::Replace)
        }
    }
}

fn apply_target_command(
    gallery: &mut Gallery,
    value: &str,
) -> Result<(), foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>> {
    let (target_id, command) = value
        .split_once(':')
        .ok_or_else(|| input_error("Use a named questionnaire action"))?;
    match target_id {
        "flow" => apply_command(&mut gallery.flow, command, false),
        "internal" => apply_command(&mut gallery.internal, command, false),
        "external" => {
            if let Some(choice) = command.strip_prefix("choice:") {
                let _ = gallery.external.select_choice(choice, true);
                if gallery.external.is_complete() {
                    gallery.external_submitted = gallery
                        .external
                        .answer_for("workspace")
                        .choices
                        .first()
                        .cloned();
                }
            } else if command == "confirm"
                && gallery.external.confirm_current() == ConfirmOutcome::Submitted
            {
                gallery.external_submitted = gallery
                    .external
                    .answer_for("workspace")
                    .choices
                    .first()
                    .cloned();
            }
        }
        "letters" => {
            gallery.letters_focus_label = String::from("item group or none");
            if let Some(choice) = command.strip_prefix("choice:") {
                gallery.push_kbd_event(format!("choice={choice}"));
            } else {
                gallery.push_kbd_event(format!("action={command}"));
            }
            apply_command(&mut gallery.letters, command, true);
        }
        "numbers" => apply_command(&mut gallery.numbers, command, true),
        "controlled" => {
            apply_command(&mut gallery.controlled, command, false);
            let cloud = gallery
                .controlled
                .answer_for("runtime")
                .choices
                .iter()
                .any(|c| c == "cloud");
            gallery.controlled.set_item_enabled("environment", cloud);
        }
        "card" => apply_command(&mut gallery.card, command, false),
        "dialog" => {
            if command == "confirm" {
                if gallery.dialog.confirm_current() == ConfirmOutcome::Submitted {
                    gallery.dialog_submitted = Some(String::from("submitted"));
                    gallery.dialog_open = false;
                }
            } else {
                apply_command(&mut gallery.dialog, command, false);
                if gallery.dialog.is_complete() {
                    gallery.dialog_submitted = Some(String::from("submitted"));
                    gallery.dialog_open = false;
                }
            }
        }
        "custom" => {
            if let Some(choice) = command.strip_prefix("choice:") {
                let _ = gallery.custom.select_choice(choice, false);
            } else {
                apply_command(&mut gallery.custom, command, false);
            }
        }
        _ => return Err(input_error("Use a named questionnaire control")),
    }
    Ok(())
}
