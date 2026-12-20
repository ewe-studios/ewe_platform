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

#[valtron_test]
async fn locked_find_wraps_filters_and_preserves_source() {
    use foundation_ui_native::desktop::HeadlessDesktop;

    fn click(desktop: &mut HeadlessDesktop, label: &str) {
        let point = desktop
            .find_button(label)
            .expect("Paint Find button")
            .center();
        desktop.pointer_press(point);
        desktop.pointer_release(point);
    }

    fn highlighted(desktop: &mut HeadlessDesktop, offset: usize, expected: gpui::Rgba) -> bool {
        let point = desktop.editor_position("editor-content", offset).unwrap();
        let scale = desktop.scale_factor();
        desktop.painted_quads().iter().any(|quad| {
            let Some(fill) = quad.background.as_solid() else {
                return false;
            };
            let color: gpui::Rgba = fill.into();
            (color.r - expected.r).abs() < 0.01
                && (color.g - expected.g).abs() < 0.01
                && (color.b - expected.b).abs() < 0.01
                && (color.a - expected.a).abs() < 0.01
                && quad.bounds.left().0 <= f32::from(point.x) * scale
                && quad.bounds.right().0 >= f32::from(point.x) * scale
                && quad.bounds.top().0 <= f32::from(point.y) * scale
                && quad.bounds.bottom().0 >= f32::from(point.y) * scale
        })
    }

    let (find, copy) = if cfg!(target_os = "macos") {
        ("cmd-f", "cmd-c")
    } else {
        ("ctrl-f", "ctrl-c")
    };
    let field = "editor-content";
    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        desktop.resize(gpui::size(px(1600.), px(1399.)));
        for name in [
            "catalog-components",
            "Editor",
            "editor-options",
            "editor-readonly",
        ] {
            assert!(desktop.enter_named(name), "Open {name}");
        }
        let source = desktop.draft_value(field).unwrap();
        let first = source.find("progress::Progress").unwrap();
        let second = first + "progress::".len();
        assert!(desktop.focus_named(field));
        desktop.press_key(find);
        for key in ["p", "r", "o", "g", "r", "e", "s", "s"] {
            desktop.press_key(key);
        }
        assert_eq!(desktop.editor_find_count(field), Some((1, 8)));
        assert!(highlighted(&mut desktop, first + 2, gpui::rgb(0x0024_57c5)));
        assert!(highlighted(
            &mut desktop,
            second + 2,
            gpui::rgba(0x5689_dd55)
        ));
        desktop.press_key("shift-enter");
        assert_eq!(desktop.editor_find_count(field), Some((8, 8)));
        desktop.press_key("enter");
        assert_eq!(desktop.editor_find_count(field), Some((1, 8)));
        click(&mut desktop, "Next match");
        assert_eq!(desktop.editor_find_count(field), Some((2, 8)));
        click(&mut desktop, "Previous match");
        assert_eq!(desktop.editor_find_count(field), Some((1, 8)));
        click(&mut desktop, "Match case");
        assert_eq!(desktop.editor_find_count(field), Some((1, 6)));
        assert!(!highlighted(
            &mut desktop,
            second + 2,
            gpui::rgba(0x5689_dd55)
        ));
        for _ in 0..4 {
            desktop.press_key("backspace");
        }
        assert_eq!(desktop.editor_find_count(field), Some((1, 6)));
        click(&mut desktop, "Whole word");
        for arrow in ["Previous match", "Next match"] {
            click(&mut desktop, arrow);
            assert_eq!(desktop.editor_find_count(field), Some((0, 0)));
        }
        assert!(!highlighted(
            &mut desktop,
            first + 2,
            gpui::rgb(0x0024_57c5)
        ));
        desktop.press_key("escape");
        assert_eq!(desktop.editor_find_count(field), None);
        assert!(desktop.find_button("Next match").is_none());

        let header = source.find("pub struct").unwrap();
        let member = source.find("progress: f32").unwrap();
        let close = member + source[member..].find('}').unwrap();
        let mut gutter = desktop.editor_position(field, header).unwrap();
        gutter.x -= px(7.);
        let before = desktop.editor_position(field, close).unwrap();
        desktop.pointer_press(gutter);
        desktop.pointer_release(gutter);
        assert!(desktop.editor_position(field, member).is_none());
        assert_eq!(
            desktop.editor_position(field, close).unwrap().y,
            before.y - px(20.)
        );
        assert!(desktop
            .editor_position(field, source.find("impl ProjectOverview").unwrap())
            .is_some());
        desktop.pointer_press(gutter);
        desktop.pointer_release(gutter);
        assert_eq!(desktop.editor_position(field, close), Some(before));
        let word = desktop.editor_position(field, member + 2).unwrap();
        desktop.pointer_double_click(word);
        desktop.press_key(copy);
        assert_eq!(desktop.clipboard_text().as_deref(), Some("progress"));
        desktop.press_key("x");
        assert_eq!(desktop.draft_value(field), Some(source));
    }
}
