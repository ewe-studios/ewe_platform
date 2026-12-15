//! Additional desktop examples for structured input.

use super::explorer;
use foundation_core::valtron::valtron_test;

fn check_mask(tree: &str, label: &str, hidden: &str) {
    fn inspect(value: &serde_json::Value, hidden: &str) {
        match value {
            serde_json::Value::String(text) => {
                assert!(!text.contains(hidden), "Private text in accessible output")
            }
            serde_json::Value::Array(items) => {
                for item in items {
                    inspect(item, hidden);
                }
            }
            serde_json::Value::Object(attributes) => {
                for item in attributes.values() {
                    inspect(item, hidden);
                }
            }
            _ => {}
        }
    }
    let parsed: serde_json::Value = serde_json::from_str(tree).unwrap();
    let nodes = parsed["nodes"].as_object().unwrap();
    for node in nodes.values() {
        inspect(&node["aria"], hidden);
    }
    let target = nodes
        .values()
        .find(|node| node["aria"]["label"] == label && node["aria"]["role"] == "PasswordInput")
        .expect("Find masked field");
    assert_eq!(
        target["aria"]["value"],
        "•".repeat(hidden.chars().count()),
        "Check masked length for {label}"
    );
}

// Each field provides a purpose and accepts independent edits.
// Masked fields must remain private in the accessibility tree.
#[valtron_test]
async fn content_types_expose_distinct_labels_and_protect_sensitive_values() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        let fields = [
            ("name", "Name", "TextInput"),
            ("username", "Username", "TextInput"),
            ("password", "Password", "PasswordInput"),
            ("new-password", "New password", "PasswordInput"),
            ("one-time-code", "One-time code", "TextInput"),
            ("email", "Email", "EmailInput"),
            ("telephone", "Telephone", "PhoneNumberInput"),
            ("url", "URL", "UrlInput"),
            ("card", "Credit card number", "TextInput"),
            ("expiration", "Credit card expiration", "TextInput"),
            (
                "security-code",
                "Credit card security code",
                "PasswordInput",
            ),
            ("postal-code", "Postal code", "TextInput"),
        ];
        let mut values = Vec::new();
        for (name, label, role) in fields {
            let id = format!("input-content-{name}");
            let prior = app
                .draft_value(&id)
                .unwrap_or_else(|| panic!("Missing {name}"));
            assert!(!prior.is_empty(), "{name}");
            if role == "PasswordInput" {
                check_mask(&app.current_accessibility_tree().unwrap(), label, &prior);
            }
            assert!(app.focus_named(&id), "{name}");
            app.press_key("7");
            let typed = format!("{prior}7");
            assert_eq!(
                app.draft_value(&id).as_deref(),
                Some(typed.as_str()),
                "{name}"
            );
            let tree = app.current_accessibility_tree().unwrap();
            let parsed: serde_json::Value = serde_json::from_str(&tree).unwrap();
            let matching = parsed["nodes"]
                .as_object()
                .unwrap()
                .values()
                .any(|node| node["aria"]["label"] == label && node["aria"]["role"] == role);
            assert!(matching, "{name} needs {label} and {role}");
            if role == "PasswordInput" {
                check_mask(&tree, label, &typed);
            }
            values.push((id, typed));
        }
        for (id, typed) in values {
            assert_eq!(app.draft_value(&id), Some(typed), "{id}");
        }
    }
}

// Composed input actions belong to their field. A disabled group blocks both.
#[valtron_test]
async fn search_prefix_and_suffix_preserve_other_values_and_reject_disabled_actions() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        assert!(app.focus_named("input-search"));
        app.press_key("q");
        assert!(app.focus_named("input-search-filtered"));
        for key in ["a", "1", "!", "b"] {
            app.press_key(key);
        }
        assert_eq!(
            app.draft_value("input-search-filtered").as_deref(),
            Some("a1b")
        );
        let locked = app
            .draft_value("input-search-disabled")
            .expect("Disabled example");
        assert!(!app.focus_named("input-search-disabled"));
        assert!(!app.enter_named("input-search-disabled-clear"));
        assert!(app.enter_named("input-search-composed-clear"));
        assert_eq!(app.focused_name().as_deref(), Some("input-search-composed"));
        assert_eq!(
            app.draft_value("input-search-composed").as_deref(),
            Some("")
        );
        assert_eq!(app.draft_value("input-search").as_deref(), Some("q"));
        assert_eq!(app.draft_value("input-search-disabled"), Some(locked));
    }
}

// Verify that clipboard operations affect only the field that opens the menu.
#[valtron_test]
async fn context_commands_target_the_current_input_and_restore_focus() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        let field = "input-context";
        assert!(app.focus_named(field));
        app.press_key("q");
        app.press_key("shift-f10");
        assert!(app.enter_named("input-context-custom"));
        assert_eq!(app.focused_name().as_deref(), Some(field));
        assert!(app
            .named_text("input-context-status")
            .is_some_and(|text| text.contains("q")));
        app.press_key("shift-f10");
        assert!(app.enter_named("input-context-copy"));
        assert_eq!(app.clipboard_text().as_deref(), Some("q"));
        assert_eq!(app.focused_name().as_deref(), Some(field));
        app.press_key("backspace");
        app.press_key("a");
        app.press_key("shift-f10");
        assert!(app.enter_named("input-context-paste"));
        assert_eq!(app.draft_value(field).as_deref(), Some("aq"));
        assert_eq!(app.draft_value("input-draft").as_deref(), Some(""));
        app.press_key("shift-f10");
        app.press_key("escape");
        assert_eq!(app.focused_name().as_deref(), Some(field));
        assert!(app.named_bounds("input-context-copy").is_none());
    }
}

// On a saved draft, Backspace removes the adjacent token as one unit.
// Restoring the draft must also restore its entity references.
#[valtron_test]
async fn tokens_keep_identity_through_backspace_restore_and_disabled_state() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        let original = app
            .named_text("input-token-references")
            .expect("Draft references");
        assert!(original.contains("person") && original.contains("image"));
        assert!(app.enter_named("input-token-save"));
        assert!(app.focus_named("input-token-editor"));
        app.press_key("backspace");
        let removed = app
            .named_text("input-token-references")
            .expect("Edited references");
        assert!(removed.contains("person") && !removed.contains("image"));
        assert!(app.enter_named("input-token-restore"));
        assert_eq!(
            app.named_text("input-token-references"),
            Some(original.clone())
        );
        assert!(app.enter_named("input-token-readonly"));
        assert!(app.focus_named("input-token-editor"));
        app.press_key("backspace");
        assert_eq!(app.named_text("input-token-references"), Some(original));
        assert!(app.enter_named("input-token-disabled"));
        assert!(!app.focus_named("input-token-editor"));
    }
}

// The menu displays matches for a typed query. Escape keeps the draft.
#[valtron_test]
async fn suggestions_filter_and_insert_without_submitting_the_message() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        assert!(app.focus_named("input-list"));
        for key in ["g", "p", "u"] {
            app.press_key(key);
        }
        assert!(app.named_bounds("input-list-match-0").is_some());
        app.press_key("escape");
        assert!(app.named_bounds("input-list-match-0").is_none());
        assert_eq!(app.draft_value("input-list").as_deref(), Some("gpu"));
        app.press_key("i");
        assert!(app.enter_named("input-list-match-0"));
        assert_eq!(app.focused_name().as_deref(), Some("input-list"));
        assert!(app
            .draft_value("input-list")
            .is_some_and(|text| text.to_lowercase().contains("gpui")));
        assert!(app.focus_named("input-completion"));
        app.press_key("$");
        assert!(app.named_bounds("input-completion-choice-0").is_some());
        app.press_key("enter");
        assert!(app
            .draft_value("input-completion")
            .is_some_and(|text| text.len() > 1));
        assert!(app.named_bounds("input-completion-choice-0").is_none());
        assert_eq!(
            app.named_text("input-submission-count").as_deref(),
            Some("Submissions: 0")
        );
    }
}

// Moving across a token must select its full text. Undo restores its identity.
#[valtron_test]
async fn token_keyboard_selection_copy_delete_and_undo_keep_identity() {
    let (copy, undo) = if cfg!(target_os = "macos") {
        ("cmd-c", "cmd-z")
    } else {
        ("ctrl-c", "ctrl-z")
    };
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        let original = app.named_text("input-token-references").unwrap();
        let draft = app.draft_value("input-token-editor").unwrap();
        assert!(app.focus_named("input-token-editor"));
        app.press_key("shift-left");
        app.press_key(copy);
        assert_eq!(app.clipboard_text().as_deref(), Some("[Image 1]"));
        app.press_key("delete");
        assert!(!app
            .named_text("input-token-references")
            .unwrap()
            .contains("image"));
        app.press_key(undo);
        assert_eq!(app.draft_value("input-token-editor"), Some(draft));
        assert_eq!(app.named_text("input-token-references"), Some(original));
    }
}

// Accept a highlighted search result. Submit ordinary text when nothing is selected.
#[valtron_test]
async fn list_keys_highlight_a_match_and_submit_unrestricted_text() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        assert!(app.focus_named("input-list"));
        for key in ["g", "p", "u", "down", "down"] {
            app.press_key(key);
        }
        assert_eq!(app.selected_flag("input-list-match-1"), Some(true));
        app.press_key("up");
        assert_eq!(app.selected_flag("input-list-match-0"), Some(true));
        app.press_key("enter");
        assert_eq!(app.draft_value("input-list").as_deref(), Some("GPUI Kit"));
        assert!(app.enter_named("input-reset"));
        assert!(app.focus_named("input-list"));
        for key in ["x", "z", "enter"] {
            app.press_key(key);
        }
        assert_eq!(
            app.named_text("input-list-submitted").as_deref(),
            Some("xz")
        );
        assert!(app.focus_named("input-completion"));
        for key in ["a", "b", "enter"] {
            app.press_key(key);
        }
        assert_eq!(
            app.named_text("input-completion-submitted").as_deref(),
            Some("ab")
        );
        assert_eq!(
            app.named_text("input-submission-count").as_deref(),
            Some("Submissions: 0")
        );
    }
}

// Both pointer targets must stay inside the popup at each desktop width.
// Check all edges, then click near the two outer edges and verify the highlighted match.
#[valtron_test]
async fn suggestion_actions_fit_inside_the_popup_and_accept_pointer_input() {
    use foundation_ui_native::desktop::{px, size};
    use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
    let mut failures = Vec::new();
    for server in [false, true] {
        for (width, height) in [(640., 760.), (1320., 1000.)] {
            let mut app = explorer(server).await;
            app.resize(size(px(width), px(height)));
            assert!(app.enter_named("catalog-components"));
            assert!(app.enter_named("Input"));
            let viewport = app.named_bounds("panel-detail-scroll").unwrap();
            let list = app.named_bounds("input-list").unwrap();
            app.scroll_event(ScrollEvent {
                position: point(viewport.right() - px(4.), viewport.center().y),
                delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - list.center().y)),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
            });
            app.redraw();
            let list = app.named_bounds("input-list").unwrap();
            assert!(
                list.top() >= viewport.top() && list.bottom() <= viewport.bottom(),
                "Scroll the input into view"
            );
            assert!(app.focus_named("input-list"));
            for key in ["g", "p", "u", "down"] {
                app.press_key(key);
            }
            assert_eq!(app.selected_flag("input-list-match-0"), Some(true));
            let popup = app
                .named_bounds("input-popup")
                .expect("Open the suggestion popup");
            let mut contained = true;
            for id in ["input-list-previous", "input-list-next"] {
                let target = app.named_bounds(id).expect("Measure the match action");
                if target.left() < popup.left()
                    || target.right() > popup.right()
                    || target.top() < popup.top()
                    || target.bottom() > popup.bottom()
                    || target.size.height < px(44.)
                    || target.size.width < px(44.)
                {
                    failures.push(format!("{width} server={server} {id}: {target:?} outside {popup:?} or below the action size"));
                    contained = false;
                }
            }
            if !contained {
                continue;
            }
            for (id, expected) in [
                ("input-list-next", "input-list-match-1"),
                ("input-list-previous", "input-list-match-0"),
            ] {
                let target = app.named_bounds(id).unwrap();
                let x = if id == "input-list-next" {
                    target.right() - px(6.)
                } else {
                    target.left() + px(6.)
                };
                let pointer = point(x, target.center().y);
                app.pointer_press(pointer);
                app.pointer_release(pointer);
                app.redraw();
                assert_eq!(
                    app.selected_flag(expected),
                    Some(true),
                    "{id} at {width}, server={server}"
                );
                assert_eq!(app.draft_value("input-list").as_deref(), Some("gpu"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
