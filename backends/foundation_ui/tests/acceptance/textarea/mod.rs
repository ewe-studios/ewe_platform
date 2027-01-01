//! Verify `Textarea` rendering, builders, editing helpers, `TokenComposerState`, and directionality.

use foundation_ui::{
    components::{Button, InlineTokenKind, TextInputSize, Textarea, TokenComposerState},
    shared::{
        input_format::{PUBLIC_DRAFT, READ_ONLY},
        phone_mask::SELECTABLE_INPUT_CLASS,
    },
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

#[test]
fn textarea_render_applies_sizes_appearance_invalid_disabled_and_actions() {
    for (size, expected_class) in [
        (TextInputSize::XSmall, "textarea-xsmall"),
        (TextInputSize::Small, "textarea-small"),
        (TextInputSize::Medium, "textarea-medium"),
        (TextInputSize::Large, "textarea-large"),
    ] {
        let field = Textarea::new("notes", "Notes")
            .with_placeholder("Enter notes...")
            .with_size(size)
            .with_appearance(false)
            .with_invalid(true)
            .with_change("notes_change")
            .with_submit("notes_submit")
            .with_action_state()
            .with_utility_classes("custom-ta");

        assert_eq!(field.name(), "notes");

        let enabled = field.render("Line 1\nLine 2", true);
        assert_eq!(attr(&enabled, "id"), Some("notes"));
        assert_eq!(attr(&enabled, "a11y_label"), Some("Notes"));
        assert_eq!(attr(&enabled, "value"), Some("Line 1\nLine 2"));
        assert_eq!(attr(&enabled, "placeholder"), Some("Enter notes..."));
        assert_eq!(attr(&enabled, "ewe:on:change"), Some("notes_change"));
        assert_eq!(attr(&enabled, "ewe:on:submit"), Some("notes_submit"));
        assert_ne!(attr(&enabled, "enabled"), Some("false"));
        assert!(has_class(&enabled, "textarea"));
        assert!(has_class(&enabled, expected_class));
        assert!(has_class(&enabled, "textarea-frameless"));
        assert!(has_class(&enabled, "textarea-invalid"));
        assert!(has_class(&enabled, "custom-ta"));
        assert!(!has_class(&enabled, "textarea-disabled"));
        assert_eq!(enabled.parts.len(), 1);

        let disabled = field.render("Locked", false);
        assert_eq!(attr(&disabled, "enabled"), Some("false"));
        assert_eq!(attr(&disabled, "ewe:on:change"), None);
        assert_eq!(attr(&disabled, "ewe:on:submit"), None);
        assert!(has_class(&disabled, "textarea-disabled"));
        assert!(disabled.parts.is_empty());
    }
}

#[test]
fn textarea_builders_emit_layout_editing_token_and_paste_classes() {
    let field = Textarea::new("editor", "Editor")
        .with_rows(8)
        .with_auto_grow(2, 6)
        .with_no_wrap()
        .with_spell_check()
        .with_context_menu("spell-trigger")
        .with_public_draft()
        .read_only()
        .with_atomic_range(0..10)
        .with_atomic_ranges([15..21]);

    let html = field.render("/commit-pr for @alice", true);
    assert!(has_class(&html, "textarea-rows-8"));
    assert!(has_class(&html, "textarea-auto-grow-2-6"));
    assert!(has_class(&html, "textarea-no-wrap"));
    assert!(has_class(&html, "textarea-spell-check"));
    assert!(has_class(&html, "input-context-trigger-spell-trigger"));
    assert!(has_class(&html, PUBLIC_DRAFT));
    assert!(has_class(&html, READ_ONLY));
    assert!(has_class(&html, SELECTABLE_INPUT_CLASS));
    assert!(has_class(&html, "input-token-0-10"));
    assert!(has_class(&html, "input-token-15-21"));

    let paste_btn = field
        .paste_action(Button::new("paste-btn", "Paste", "paste_action"))
        .render(true);
    assert_eq!(attr(&paste_btn, "value"), Some("editor"));
    assert!(has_class(&paste_btn, "input-paste-field"));
}

#[test]
fn textarea_editing_helpers_handle_utf8_boundaries_chat_trim_and_attachments() {
    let text = "Hello 世界\nSecond line";
    assert_eq!(Textarea::line_column(text, 0), (0, 0));
    assert_eq!(Textarea::line_column(text, "Hello 世".len()), (0, 7));
    // Non-UTF-8 boundary clamps down to the preceding character boundary.
    assert_eq!(Textarea::line_column(text, "Hello ".len() + 1), (0, 6));
    assert_eq!(Textarea::line_column(text, text.len() + 99), (1, 11));

    let (inserted, next_pos) = Textarea::insert_at("Hello 世界", 0, "Hi ");
    assert_eq!(inserted, "Hi Hello 世界");
    assert_eq!(next_pos, 3);

    let (replaced, replaced_pos) = Textarea::replace_range("Hello 世界", 6..12, "GPUI");
    assert_eq!(replaced, "Hello GPUI");
    assert_eq!(replaced_pos, 10);

    assert_eq!(Textarea::trim_chat_message("   \n\t "), None);
    assert_eq!(
        Textarea::trim_chat_message("  Line 1\nLine 2  "),
        Some(String::from("Line 1\nLine 2"))
    );

    assert_eq!(Textarea::next_attachment_name(0), "pasted-image-0.png");
    assert_eq!(Textarea::next_attachment_name(3), "pasted-image-3.png");
}

#[test]
fn token_composer_state_tracks_references_draft_restore_send_and_locks() {
    let mut state = TokenComposerState::default();
    assert!(!state.has_saved());
    assert!(!state.can_restore());
    assert!(!state.is_readonly());
    assert!(!state.is_disabled());
    assert_eq!(state.references().len(), 4);

    assert!(state.save_draft());
    assert!(state.has_saved());
    assert!(state.can_restore());
    assert_eq!(state.status(), Some("Draft saved"));

    assert!(state.insert_token(InlineTokenKind::Command, None));
    assert_eq!(state.references().len(), 5);

    assert!(state.restore_draft());
    assert_eq!(state.references().len(), 4);
    assert_eq!(state.status(), Some("Draft restored"));

    assert!(state.send());
    let sent = state.status().expect("send status");
    assert!(sent.contains("with 4 references"));
    assert!(sent.contains("\\n"));

    assert!(state.toggle_readonly());
    assert!(state.is_readonly());
    assert!(!state.can_restore());
    assert!(!state.set_text("blocked"));
    assert!(!state.insert_token(InlineTokenKind::Mention, None));
    assert!(!state.restore_draft());

    state.toggle_disabled();
    assert!(state.is_disabled());
    assert!(!state.toggle_readonly());
    assert!(!state.save_draft());
    assert!(!state.send());
}

#[test]
fn textarea_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let rendered = Textarea::new("dir-textarea", "Message")
            .with_size(TextInputSize::Medium)
            .render("Hello", true);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(rendered);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let field = find_by_id(&container, "dir-textarea").expect("textarea node");
        assert_eq!(attr(field, "dir"), None);
    }
}
