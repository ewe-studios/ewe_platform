//! Exercise editing and undo through the public desktop editor.

use foundation_core::valtron::valtron_test;
use gpui::{point, px, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

#[valtron_test]
async fn changing_font_size_keeps_editor_undo_and_input() {
    let (select_all, undo) = if cfg!(target_os = "macos") {
        ("cmd-a", "cmd-z")
    } else {
        ("ctrl-a", "ctrl-z")
    };
    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("Editor"));
        let source = desktop.draft_value("editor-content").unwrap();
        assert!(source.contains("pub struct ProjectOverview"));
        assert!(desktop.focus_named("editor-content"));
        let digits = source.find("72").expect("Find progress");
        let start = desktop
            .editor_position("editor-content", digits)
            .expect("Locate 72");
        let end = desktop
            .editor_position("editor-content", digits + 2)
            .expect("Locate decimal point");
        let constructor = source
            .find("    pub fn new")
            .expect("Locate the constructor");
        let mut gutter = desktop
            .editor_position("editor-content", constructor)
            .expect("Read constructor position");
        gutter.x -= px(7.);
        desktop.pointer_press(gutter);
        desktop.pointer_release(gutter);
        assert!(desktop.editor_position("editor-content", digits).is_none());
        assert!(desktop
            .editor_position("editor-content", constructor)
            .is_some());
        assert_eq!(
            desktop.draft_value("editor-content").as_deref(),
            Some(source.as_str())
        );
        desktop.pointer_press(gutter);
        desktop.pointer_release(gutter);
        assert_eq!(
            desktop.editor_position("editor-content", digits),
            Some(start)
        );
        let area = desktop.named_bounds("editor-content").unwrap();
        for delta in [-90., 90.] {
            desktop.scroll_event(ScrollEvent {
                position: area.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
            });
            let after = desktop.editor_position("editor-content", digits).unwrap();
            if delta < 0. {
                assert!(after.y < start.y);
            } else {
                assert_eq!(after, start);
            }
        }
        desktop.pointer_press(start);
        desktop.pointer_drag(end);
        desktop.pointer_release(end);
        desktop.press_key(if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        });
        assert_eq!(desktop.clipboard_text().as_deref(), Some("72"));
        desktop.press_key("8");
        desktop.press_key("4");
        assert_eq!(
            desktop.draft_value("editor-content"),
            Some(source.replacen("72", "84", 1))
        );

        assert!(desktop.enter_named("editor-options"));
        assert!(desktop.enter_named("editor-font-size-20"));
        assert!(desktop.focus_named("editor-content"));
        desktop.press_key(undo);
        assert_eq!(desktop.draft_value("editor-content"), Some(source));
        assert!(desktop.enter_named("editor-options"));
        assert_eq!(desktop.selected_flag("editor-font-size-20"), Some(true));
        assert!(desktop.enter_named("editor-options"));
        assert!(desktop.focus_named("editor-content"));

        desktop.press_key(select_all);
        desktop.press_key("backspace");
        assert_eq!(desktop.draft_value("editor-content").as_deref(), Some(""));
        desktop.press_key("enter");
        desktop.press_key("y");
        assert_eq!(
            desktop.draft_value("editor-content").as_deref(),
            Some("\ny")
        );
        desktop.press_key(select_all);
        desktop.press_key("y");
        assert_eq!(desktop.draft_value("editor-content").as_deref(), Some("y"));
    }
}

// These checks cover the source algorithms only. They cannot inspect the rendered editor.
#[valtron_test]
async fn source_algorithms_cover_the_constructor_and_comment() {
    use foundation_ui::components::editor::{rust_folds, rust_syntax, Syntax};
    const SOURCE: &str = include_str!("../../acceptance/controls/editor/code.txt");

    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("Editor"));
        let draft = desktop.draft_value("editor-content").expect("Read Code");
        assert_eq!(draft, SOURCE);
        let folds = rust_folds(&draft);
        let block = folds
            .iter()
            .find(|f| f.first_line == 8)
            .expect("Fold line 9");
        assert_eq!(block.last_line, 10);
        assert_eq!(
            &draft.lines().collect::<Vec<_>>()[9..11],
            &["        Self { progress: 72. }", "    }"]
        );
        let draft = draft.replace("72. }", "72. } // ready");
        let tokens = rust_syntax(&draft);
        for (sample, role) in [
            ("pub", Syntax::Keyword),
            ("ProjectOverview", Syntax::Type),
            ("72.", Syntax::Number),
            ("// ready", Syntax::Comment),
            ("\"Everything is moving on schedule.\"", Syntax::String),
        ] {
            let start = draft.find(sample).expect("Find example token");
            let range = start..start + sample.len();
            assert!(
                tokens.contains(&(range, role)),
                "Expected {role:?} for {sample}"
            );
        }
    }
}
