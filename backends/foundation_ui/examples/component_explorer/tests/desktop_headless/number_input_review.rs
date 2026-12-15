//! Test the desktop number fields through both delivery modes.

use super::{explorer, type_into};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

async fn open(server: bool) -> HeadlessDesktop {
    let mut app = explorer(server).await;
    assert!(app.enter_named("catalog-components"));
    assert!(app.enter_named("NumberInput"));
    app
}

fn expect(app: &HeadlessDesktop, name: &str, value: &str) {
    assert_eq!(app.draft_value(name).as_deref(), Some(value), "{name}");
    assert_eq!(app.surface_error(), None);
}

fn step(app: &mut HeadlessDesktop, name: &str, direction: &str, value: &str) {
    let target = format!("{name}-{direction}");
    assert!(app.enter_named(&target), "{target}");
    app.redraw();
    expect(app, name, value);
}

fn clear(app: &mut HeadlessDesktop, name: &str) {
    assert!(app.focus_named(name));
    for _ in 0..app.draft_value(name).unwrap().len() {
        app.press_key("backspace");
    }
    expect(app, name, "");
}

#[valtron_test]
async fn signed_steps_follow_the_last_valid_edit_and_leave_other_entries_alone() {
    for server in [false, true] {
        let mut app = open(server).await;
        let field = "number-input-default";
        expect(&app, field, "1");
        let center = app
            .named_bounds("number-input-default-decrease")
            .unwrap()
            .center();
        app.pointer_press(center);
        app.pointer_release(center);
        app.redraw();
        expect(&app, field, "0");
        step(&mut app, field, "decrease", "-1");
        clear(&mut app, field);
        type_into(&mut app, field, "42");
        app.press_key("x");
        expect(&app, field, "42x");
        step(&mut app, field, "increase", "43");
        expect(&app, "number-input-range", "10");
        expect(&app, "number-input-quantity", "8");
    }
}

#[valtron_test]
async fn disabled_input_rejects_edits_and_steps() {
    for server in [false, true] {
        let mut app = open(server).await;
        expect(&app, "number-input-disabled", "100");
        for name in [
            "number-input-disabled",
            "number-input-disabled-decrease",
            "number-input-disabled-increase",
        ] {
            let center = app.named_bounds(name).unwrap().center();
            assert!(!app.focus_named(name));
            assert!(!app.invoke_named(name));
            app.pointer_press(center);
            app.pointer_release(center);
            app.press_key("7");
            app.redraw();
            expect(&app, "number-input-disabled", "100");
        }
    }
}

#[valtron_test]
async fn suffix_accepts_digits_and_keeps_help_independent() {
    for server in [false, true] {
        let mut app = open(server).await;
        let field = "number-input-suffix";
        expect(&app, field, "");
        type_into(&mut app, field, "2x5");
        expect(&app, field, "25");
        assert!(app.enter_named("number-input-info"));
        assert!(app
            .named_text("number-input-help")
            .is_some_and(|s| !s.is_empty()));
        expect(&app, field, "25");
        step(&mut app, field, "increase", "26");
        clear(&mut app, field);
        step(&mut app, field, "increase", "1");
        step(&mut app, field, "decrease", "0");
        assert!(!app.enter_named("number-input-suffix-decrease"));
    }
}

#[valtron_test]
async fn range_disables_only_the_outward_step_and_recovers_from_invalid_edits() {
    for server in [false, true] {
        let mut app = open(server).await;
        let field = "number-input-range";
        expect(&app, field, "10");
        assert!(!app.enter_named("number-input-range-increase"));
        step(&mut app, field, "decrease", "9");
        step(&mut app, field, "increase", "10");
        clear(&mut app, field);
        type_into(&mut app, field, "0");
        assert!(!app.enter_named("number-input-range-decrease"));
        step(&mut app, field, "increase", "1");
        type_into(&mut app, field, "1");
        expect(&app, field, "11");
        assert!(!app.enter_named("number-input-range-increase"));
        assert!(!app.enter_named("number-input-range-decrease"));
        assert!(app.focus_named(field));
        app.press_key("backspace");
        step(&mut app, field, "increase", "2");
    }
}

#[valtron_test]
async fn formatted_steps_keep_two_decimal_places_and_stop_at_zero() {
    for server in [false, true] {
        let mut app = open(server).await;
        let field = "number-input-format";
        expect(&app, field, "1234.56");
        assert!(app
            .current_accessibility_tree()
            .unwrap()
            .contains("1,234.56"));
        step(&mut app, field, "increase", "1334.56");
        step(&mut app, field, "decrease", "1234.56");
        clear(&mut app, field);
        type_into(&mut app, field, "99.999");
        expect(&app, field, "99.99");
        step(&mut app, field, "decrease", "0.00");
        assert!(!app.enter_named("number-input-format-decrease"));
        step(&mut app, field, "increase", "100.00");
    }
}

#[valtron_test]
async fn steps_change_at_one_without_rounding_drift() {
    for server in [false, true] {
        let mut app = open(server).await;
        let field = "number-input-custom";
        expect(&app, field, "0.9");
        for (direction, value) in [
            ("increase", "1.0"),
            ("increase", "1.5"),
            ("decrease", "1.0"),
            ("decrease", "0.9"),
        ] {
            step(&mut app, field, direction, value);
        }
        assert!(app.enter_named("number-input-reset"));
        expect(&app, field, "0.9");
        expect(&app, "number-input-default", "1");
    }
}

#[valtron_test]
async fn quantity_preview_keeps_its_value_until_reset_at_both_widths() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        type_into(&mut app, "component-search", "numberinput");
        step(&mut app, "gallery-number-input-quantity", "increase", "9");
        assert!(app.enter_named("NumberInput"));
        expect(&app, "number-input-quantity", "9");
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            app.resize(size(px(width), px(height)));
            app.redraw();
            for suffix in ["default", "disabled", "suffix", "range", "format", "custom"] {
                let id = format!("number-input-{suffix}");
                let left = app.named_bounds(&format!("{id}-decrease")).unwrap();
                let right = app.named_bounds(&format!("{id}-increase")).unwrap();
                let input = app.named_bounds(&id).unwrap();
                assert!(
                    left.right() <= input.left()
                        && input.right() <= right.left()
                        && right.right() <= px(width),
                    "{id} {left:?} {input:?} {right:?}"
                );
            }
        }
        step(&mut app, "number-input-quantity", "increase", "10");
        assert!(app.enter_named("panel-back"));
        expect(&app, "gallery-number-input-quantity", "10");
        assert_eq!(app.focused_name().as_deref(), Some("NumberInput"));
        assert!(app.enter_named("NumberInput"));
        assert!(app.enter_named("number-input-reset"));
        expect(&app, "number-input-quantity", "8");
    }
}
