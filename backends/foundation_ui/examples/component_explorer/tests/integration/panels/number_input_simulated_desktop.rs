//! Check the `NumberInput` accessibility text and desktop field bounds.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, HeadlessDesktop};

use crate::simulated_number_input::{observe_draft, open_detail, open_preview, resize};

fn expect_draft(app: &HeadlessDesktop, name: &str, value: &str) {
    let (draft, error) = observe_draft(app, name);
    assert_eq!(draft.as_deref(), Some(value), "{name}");
    assert_eq!(error, None, "{name}");
}

#[valtron_test]
async fn formatted_field_exposes_the_grouped_decimal_in_the_accessibility_tree() {
    for server in [false, true] {
        let app = open_detail(server).await;
        expect_draft(&app, "number-input-format", "1234.56");
        let tree = app
            .current_accessibility_tree()
            .expect("Read the accessibility tree");
        assert!(tree.contains("1,234.56"), "Expose the grouped decimal");
    }
}

#[valtron_test]
async fn preview_detail_keeps_six_number_fields_within_the_window() {
    for server in [false, true] {
        let mut app = open_preview(server).await;
        assert!(
            app.enter_named("gallery-number-input-quantity-increase"),
            "Increment the preview quantity"
        );
        app.redraw();
        expect_draft(&app, "gallery-number-input-quantity", "9");
        assert!(app.enter_named("NumberInput"), "Open NumberInput");
        expect_draft(&app, "number-input-quantity", "9");

        for (width, height) in [(1320., 1000.), (640., 760.)] {
            resize(&mut app, width, height);
            for suffix in ["default", "disabled", "suffix", "range", "format", "custom"] {
                let id = format!("number-input-{suffix}");
                let left = app
                    .named_bounds(&format!("{id}-decrease"))
                    .unwrap_or_else(|| panic!("Measure the decrease control for {id}"));
                let right = app
                    .named_bounds(&format!("{id}-increase"))
                    .unwrap_or_else(|| panic!("Measure the increase control for {id}"));
                let input = app
                    .named_bounds(&id)
                    .unwrap_or_else(|| panic!("Measure the input for {id}"));
                assert!(
                    left.right() <= input.left()
                        && input.right() <= right.left()
                        && right.right() <= px(width),
                    "{id} at {width} by {height}: {left:?} {input:?} {right:?}"
                );
            }
        }
    }
}
