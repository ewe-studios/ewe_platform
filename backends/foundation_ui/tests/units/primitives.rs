//! Unit tests for cross-cutting component primitives and builder APIs.

use foundation_ui::{
    components::{
        fields::{OtpInput, OtpInputSize},
        overlays::{SheetTitle, Tooltip, TooltipPlacement, DESKTOP_OVERLAY_TRIGGER_CLASS},
        visuals::{Tag, TagShape, TagSize, TagStyle, TagVariant},
        Button, CancelButton, Checkbox, Form, FormField, FormLabelPlacement, InlineTokenKind,
        InputGroup, Kbd, KbdStyle, TextInput, TextInputSize, Textarea, Toggle, ToggleSize,
        ToggleVariant, TokenComposerState,
    },
    shared::ui_base::CheckState,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
}

#[test]
fn kbd_renders_plain_outlined_and_utility_classes_without_actions() {
    let plain = Kbd::new("kbd-escape", "Esc").render();
    assert_eq!(plain.tag, Some("Text".into()));
    assert_eq!(attr(&plain, "id"), Some("kbd-escape"));
    assert_eq!(attr(&plain, "class"), Some("kbd kbd-plain"));
    assert_eq!(text_content(&plain), Some("Esc"));
    assert!(attr(&plain, "ewe:on:tap").is_none());

    let outlined = Kbd::new("kbd-enter", "Enter")
        .outlined()
        .with_utility_classes("explorer-keycap kbd-enter-width")
        .render();
    assert_eq!(outlined.tag, Some("Text".into()));
    assert_eq!(attr(&outlined, "id"), Some("kbd-enter"));
    assert_eq!(
        attr(&outlined, "class"),
        Some("kbd kbd-outlined explorer-keycap kbd-enter-width")
    );
    assert_eq!(text_content(&outlined), Some("Enter"));

    let via_style = Kbd::new("kbd-combo", "Shift+Win+P")
        .with_style(KbdStyle::Outlined)
        .plain()
        .render();
    assert_eq!(attr(&via_style, "class"), Some("kbd kbd-plain"));
}

#[test]
fn form_field_places_label_above_or_below_and_renders_helper_and_error() {
    let input = TextInput::new("form-email", "Email").render("pat@example.test");
    let above = FormField::new("email-field", "Email")
        .with_helper("Use your work email.")
        .with_utility_classes("explorer-form-field")
        .render(input.clone());

    assert_eq!(above.tag, Some("Stack".into()));
    assert_eq!(attr(&above, "id"), Some("email-field"));
    assert_eq!(attr(&above, "class"), Some("form-field explorer-form-field"));
    assert_eq!(above.children.len(), 3);
    assert_eq!(attr(&above.children[0], "id"), Some("email-field-label"));
    assert_eq!(text_content(&above.children[0]), Some("Email"));
    assert_eq!(attr(&above.children[1], "id"), Some("form-email"));
    assert_eq!(attr(&above.children[2], "id"), Some("email-field-helper"));
    assert_eq!(
        text_content(&above.children[2]),
        Some("Use your work email.")
    );

    let below = FormField::new("email-field", "Email")
        .with_label_placement(FormLabelPlacement::Below)
        .with_error("Enter a valid email.")
        .render(input);

    assert_eq!(attr(&below, "class"), Some("form-field form-field-invalid"));
    assert_eq!(below.children.len(), 3);
    assert_eq!(attr(&below.children[0], "id"), Some("form-email"));
    assert_eq!(attr(&below.children[1], "id"), Some("email-field-label"));
    assert_eq!(attr(&below.children[2], "id"), Some("email-field-error"));
    assert_eq!(
        text_content(&below.children[2]),
        Some("Enter a valid email.")
    );
}

#[test]
fn form_container_keeps_field_order_and_classes() {
    let email = FormField::new("email-field", "Email")
        .render(TextInput::new("form-email", "Email").render(""));
    let bio = FormField::new("bio-field", "Biography")
        .render(TextInput::new("form-bio", "Biography").render(""));
    let submit = Button::new("form-submit", "Save", "host:save").render(true);

    let form = Form::new("profile-form")
        .with_field(email)
        .with_fields([bio, submit])
        .with_utility_classes("profile-layout")
        .render();

    assert_eq!(form.tag, Some("Stack".into()));
    assert_eq!(attr(&form, "id"), Some("profile-form"));
    assert_eq!(attr(&form, "class"), Some("form profile-layout"));
    assert_eq!(form.children.len(), 3);
    assert_eq!(attr(&form.children[0], "id"), Some("email-field"));
    assert_eq!(attr(&form.children[1], "id"), Some("bio-field"));
    assert_eq!(attr(&form.children[2], "id"), Some("form-submit"));
}

#[test]
fn cancel_button_and_button_as_cancel_emit_cancel_button_wire_element() {
    let via_struct = CancelButton::new("dialog-cancel", "Cancel", "host:dismiss")
        .with_value("cancel")
        .with_utility_classes("explorer-detail-action")
        .with_action_state()
        .render(true);

    assert_eq!(via_struct.tag, Some("CancelButton".into()));
    assert_eq!(attr(&via_struct, "id"), Some("dialog-cancel"));
    assert_eq!(attr(&via_struct, "a11y_label"), Some("Cancel"));
    assert_eq!(attr(&via_struct, "enabled"), Some("true"));
    assert_eq!(attr(&via_struct, "value"), Some("cancel"));
    assert_eq!(attr(&via_struct, "class"), Some("explorer-detail-action"));
    assert_eq!(attr(&via_struct, "ewe:on:tap"), Some("host:dismiss"));
    assert_eq!(text_content(&via_struct), Some("Cancel"));
    assert_eq!(via_struct.parts.len(), 1);

    let via_builder = Button::cancel("dialog-cancel", "Cancel", "host:dismiss")
        .with_value("cancel")
        .with_utility_classes("explorer-detail-action")
        .with_action_state()
        .render(true);
    assert_eq!(via_struct, via_builder);

    let disabled = Button::new("dialog-cancel", "Cancel", "host:dismiss")
        .as_cancel()
        .render(false);
    assert_eq!(disabled.tag, Some("CancelButton".into()));
    assert_eq!(attr(&disabled, "enabled"), Some("false"));
    assert!(attr(&disabled, "ewe:on:tap").is_none());
}

#[test]
fn sheet_title_emits_sheet_title_wire_element() {
    let plain = SheetTitle::new("sheet-heading", "New todo").render();
    assert_eq!(plain.tag, Some("SheetTitle".into()));
    assert_eq!(attr(&plain, "id"), Some("sheet-heading"));
    assert!(attr(&plain, "class").is_none());
    assert_eq!(text_content(&plain), Some("New todo"));

    let styled = SheetTitle::new("detail-heading", "File options")
        .with_utility_classes("explorer-detail-title")
        .render();
    assert_eq!(styled.tag, Some("SheetTitle".into()));
    assert_eq!(attr(&styled, "id"), Some("detail-heading"));
    assert_eq!(attr(&styled, "class"), Some("explorer-detail-title"));
    assert_eq!(text_content(&styled), Some("File options"));
}

#[test]
fn textarea_with_change_binds_change_action_only_when_enabled() {
    let control = Textarea::new("textarea-notes", "Notes")
        .with_change("host:notes_change")
        .with_submit("host:notes_submit");

    let enabled = control.render("Line 1\nLine 2", true);
    assert_eq!(enabled.tag, Some("Textarea".into()));
    assert_eq!(attr(&enabled, "id"), Some("textarea-notes"));
    assert_eq!(attr(&enabled, "value"), Some("Line 1\nLine 2"));
    assert_eq!(attr(&enabled, "ewe:on:change"), Some("host:notes_change"));
    assert_eq!(attr(&enabled, "ewe:on:submit"), Some("host:notes_submit"));

    let disabled = control.render("Locked", false);
    assert_eq!(attr(&disabled, "enabled"), Some("false"));
    assert!(attr(&disabled, "ewe:on:change").is_none());
    assert!(attr(&disabled, "ewe:on:submit").is_none());
}

#[test]
fn textarea_helpers_and_token_composer_preserve_references_and_positions() {
    assert_eq!(Textarea::line_column("a\nbc", 0), (0, 0));
    assert_eq!(Textarea::line_column("aHello 你好b", 13), (0, 9));
    assert_eq!(
        Textarea::insert_at("ab", 1, "Hello 你好"),
        ("aHello 你好b".into(), 13)
    );
    assert_eq!(
        Textarea::replace_range("abcdef", 0..6, "Hello 你好"),
        ("Hello 你好".into(), 12)
    );
    assert_eq!(Textarea::trim_chat_message("  \n "), None);
    assert_eq!(
        Textarea::trim_chat_message(" one\ntwo "),
        Some("one\ntwo".into())
    );
    assert_eq!(Textarea::next_attachment_name(0), "pasted-image-0.png");

    let mut composer = TokenComposerState::default();
    let refs = composer.references();
    assert_eq!(refs.len(), 4);
    assert_eq!(refs[0].kind, InlineTokenKind::Command);
    assert_eq!(refs[0].range, 0..10);
    assert_eq!(refs[1].kind, InlineTokenKind::Mention);
    assert_eq!(refs[1].range, 44..50);
    assert_eq!(refs[2].kind, InlineTokenKind::Image);
    assert_eq!(refs[2].range, 61..70);
    assert_eq!(refs[3].kind, InlineTokenKind::Skill);
    assert_eq!(refs[3].range, 79..88);

    assert!(composer.save_draft());
    assert_eq!(composer.status(), Some("Draft saved"));
    assert!(composer.can_restore());

    assert!(composer.insert_token(InlineTokenKind::Skill, None));
    assert_eq!(composer.references().len(), 5);
    assert!(composer.restore_draft());
    assert_eq!(composer.references().len(), 4);
    assert_eq!(composer.status(), Some("Draft restored"));

    assert!(composer.toggle_readonly());
    assert!(!composer.can_restore());
    assert!(!composer.insert_token(InlineTokenKind::Command, None));
    assert!(composer.send());
    assert!(composer
        .status()
        .is_some_and(|status| status.contains("\\n") && status.ends_with("with 4 references")));
}

#[test]
fn input_group_renders_inline_and_block_addons_in_one_frame() {
    let group = InputGroup::textarea(
        "ig-script",
        Textarea::new("ig-script-editor", "Script text").with_rows(4),
    )
    .with_size(TextInputSize::Medium)
    .with_block_start(InputGroup::addon_text("ig-script-file", "script.js"))
    .with_inline_start(InputGroup::addon_icon(
        "ig-script-icon",
        "File",
        "/explorer-media/file.svg",
        16,
    ))
    .with_inline_end(InputGroup::addon_text("ig-script-meta", "JS"))
    .with_block_end(InputGroup::addon_text("ig-script-runs", "Run count: 0"))
    .with_invalid(true);

    let frame = group.render_frame("console.log('hi');", true);
    assert_eq!(attr(&frame, "id"), Some("ig-script"));
    assert!(attr(&frame, "class").is_some_and(|c| c.contains("input-group-invalid")));
    assert_eq!(frame.children.len(), 3);
    assert_eq!(attr(&frame.children[0], "id"), Some("ig-script-file"));
    assert_eq!(attr(&frame.children[2], "id"), Some("ig-script-runs"));
}

#[test]
fn otp_input_groups_digits_normalizes_fullwidth_and_rejects_paste_bursts() {
    let mut otp = OtpInput::new(
        "otp-code",
        "Verification code",
        core::num::NonZeroUsize::new(6).expect("nonzero"),
        "host:otp",
    )
    .with_groups([2, 2, 2])
    .with_size(OtpInputSize::Large)
    .with_masked(false);

    assert_eq!(otp.accept_keystroke("１"), Some(None));
    assert_eq!(otp.accept_keystroke("1２"), Some(None));
    assert_eq!(otp.accept_keystroke("12x"), None);
    assert_eq!(otp.accept_keystroke("123456"), None);
    assert_eq!(otp.value(), "12");

    otp.set_value("012345");
    let rendered = otp.render_cells(true, false);
    assert_eq!(attr(&rendered, "id"), Some("otp-code-wrapper"));
    assert_eq!(rendered.children.len(), 2);
    assert_eq!(rendered.children[1].children.len(), 3);
}

#[test]
fn form_supports_required_horizontal_labels_and_two_columns() {
    let name = FormField::new("name-field", "Name")
        .with_label_placement(FormLabelPlacement::Horizontal)
        .with_label_width(100)
        .render(TextInput::new("name", "Name").render("Jason Lee"));
    let email = FormField::new("email-field", "Email")
        .with_required(true)
        .with_label_placement(FormLabelPlacement::Horizontal)
        .with_label_width(100)
        .with_error("Email is required.")
        .with_error_icon("/explorer-media/circle-x.svg")
        .render(TextInput::new("email", "Email").render(""));
    let full = TextInput::new("note", "Note").render("Full width");

    let form = Form::new("two-col")
        .with_columns(2)
        .with_fields([name, email])
        .with_full_width_field(full)
        .render();

    assert!(attr(&form, "class").is_some_and(|c| c.contains("form-multi-column")));
    assert_eq!(form.children.len(), 2);
    assert_eq!(attr(&form.children[0], "id"), Some("two-col-row-0"));
    assert_eq!(attr(&form.children[1], "id"), Some("two-col-row-1"));
}

#[test]
fn tag_with_size_preserves_default_and_appends_size_class() {
    let default_tag = Tag::new("tag-default", "Status", TagVariant::Success).render();
    assert_eq!(
        attr(&default_tag, "class"),
        Some("tag tag-success tag-filled tag-rounded")
    );

    let sized = Tag::new("tag-large", "Important", TagVariant::Warning)
        .with_appearance(TagStyle::Outline, TagShape::Square)
        .with_size(TagSize::Large)
        .with_utility_classes("custom-tag")
        .render();
    assert_eq!(
        attr(&sized, "class"),
        Some("tag tag-warning tag-outline tag-square tag-large custom-tag")
    );

    let xsmall = Tag::new("tag-xs", "XS", TagVariant::Info)
        .with_size(TagSize::XSmall)
        .render();
    assert!(attr(&xsmall, "class").is_some_and(|classes| classes.contains("tag-xsmall")));
}

#[test]
fn tooltip_with_placement_and_delay_adds_popup_and_delay_classes() {
    let trigger = Button::new("search-btn", "Search", "host:search").render(true);
    let group = Tooltip::new("tooltip-search", "Search workspace")
        .with_desktop_trigger()
        .with_placement(TooltipPlacement::RightCenter)
        .with_delay_ms(500)
        .render(Some(trigger));

    assert_eq!(group.children.len(), 2);
    let hint = &group.children[1];
    assert_eq!(attr(hint, "id"), Some("tooltip-search"));
    assert_eq!(
        attr(hint, "class"),
        Some(
            format!(
                "tooltip {DESKTOP_OVERLAY_TRIGGER_CLASS} popup-anchor-search-btn popup-right-center tooltip-delay-500"
            )
            .as_str()
        )
    );
}

#[test]
fn checkbox_with_visible_label_adds_text_child_only_when_requested() {
    let bare = Checkbox::new("agree", "Accept terms", "host:agree")
        .render(CheckState::Unchecked, true);
    assert_eq!(bare.children.len(), 0);

    let labeled = Checkbox::new("agree", "Accept terms", "host:agree")
        .with_visible_label()
        .render(CheckState::Checked, true);
    assert_eq!(labeled.tag, Some("Checkbox".into()));
    assert_eq!(attr(&labeled, "a11y_label"), Some("Accept terms"));
    assert_eq!(text_content(&labeled), Some("Accept terms"));
}

#[test]
fn toggle_with_size_variant_and_utility_classes_preserves_default_behavior() {
    let plain = Toggle::new("toggle-bold", "Bold", "host:bold").render(true, true);
    assert_eq!(plain.tag, Some("ToggleButton".into()));
    assert!(attr(&plain, "class").is_none());

    let styled = Toggle::new("toggle-italic", "Italic", "host:italic")
        .with_size(ToggleSize::Small)
        .with_variant(ToggleVariant::Outline)
        .with_utility_classes("button-demo-segment")
        .render(false, true);
    assert_eq!(
        attr(&styled, "class"),
        Some("toggle-small toggle-outline button-demo-segment")
    );
    assert_eq!(attr(&styled, "checked"), Some("false"));
    assert_eq!(attr(&styled, "ewe:on:change"), Some("host:italic"));
}
