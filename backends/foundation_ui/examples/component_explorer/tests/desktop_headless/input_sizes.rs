//! Verify named size controls through the measured desktop view.
use super::explorer;
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

// Every named size changes the mounted fields without clearing local and application drafts.
#[valtron_test]
async fn input_size_options_resize_the_fields_without_submitting_or_resetting() {
    for server in [false, true] {
        for (width, height) in [(640., 760.), (1320., 1000.)] {
            let mut app = explorer(server).await;
            app.resize(size(px(width), px(height)));
            assert!(app.enter_named("catalog-components"));
            assert!(app.enter_named("Input"));
            let samples = [
                "input-example",
                "input-draft",
                "input-phone",
                "input-email",
                "input-readonly",
                "input-disabled",
                "input-password",
                "input-center",
                "input-right",
                "input-currency",
                "input-pattern",
                "input-validation",
                "input-custom",
                "input-color",
                "input-search",
                "input-search-filtered",
                "input-search-composed",
                "input-search-disabled",
                "input-content-username",
                "input-context",
                "input-list",
                "input-completion",
                "input-token-editor",
            ];
            let measure = |app: &HeadlessDesktop| {
                samples.map(|name| {
                    app.named_bounds(name)
                        .unwrap_or_else(|| panic!("Measure {name}"))
                        .size
                        .height
                })
            };
            let medium = measure(&app);
            assert!(app.focus_named("input-draft"));
            app.press_key("x");
            assert!(app.focus_named("input-search"));
            app.press_key("q");
            let mut last = None;
            for choice in [
                "input-size-xsmall",
                "input-size-small",
                "input-size-medium",
                "input-size-large",
            ] {
                let control = app
                    .named_bounds(choice)
                    .unwrap_or_else(|| panic!("Missing {choice} at {width}"));
                let panel = app.named_bounds("panel-detail-scroll").unwrap();
                assert!(
                    control.left() >= panel.left()
                        && control.right() <= panel.right()
                        && control.top() >= panel.top()
                        && control.bottom() <= panel.bottom(),
                    "{choice} stays in view at {width}"
                );
                assert!(app.enter_named(choice), "{choice}");
                assert_eq!(app.selected_flag(choice), Some(true));
                let current = measure(&app);
                if let Some(previous) = last {
                    for ((name, height), prior) in samples.into_iter().zip(current).zip(previous) {
                        assert!(height > prior, "{choice}: {name} should grow");
                    }
                }
                if choice == "input-size-medium" {
                    assert_eq!(current, medium);
                }
                assert_eq!(app.draft_value("input-draft").as_deref(), Some("x"));
                assert_eq!(app.draft_value("input-search").as_deref(), Some("q"));
                assert_eq!(
                    app.named_text("input-submission-count").as_deref(),
                    Some("Submissions: 0")
                );
                last = Some(current);
            }
            assert!(app.enter_named("input-reset"));
            assert_eq!(measure(&app), medium);
            assert_eq!(app.selected_flag("input-size-medium"), Some(true));
        }
    }
}

// Short labels and empty values must not collapse the field column.
// Compare the visible fields and complete compound rows against their centered sample.
#[valtron_test]
async fn input_fields_share_a_centered_column_at_both_widths() {
    for server in [false, true] {
        for (width, height) in [(640., 760.), (1320., 1000.)] {
            let mut app = explorer(server).await;
            app.resize(size(px(width), px(height)));
            assert!(app.enter_named("catalog-components"));
            assert!(app.enter_named("Input"));
            let sample = app.named_bounds("panel-content").unwrap();
            let anchor = app.named_bounds("input-phone").unwrap();
            assert!(
                (f32::from(sample.center().x - anchor.center().x)).abs() <= 1.,
                "Center the Input column at {width}: {anchor:?} in {sample:?}"
            );
            assert!(
                anchor.size.width >= px(400.),
                "Use the available width for editable input"
            );
            for id in [
                "input-message-group",
                "input-example-group",
                "input-email",
                "input-center",
                "input-right",
                "input-custom",
                "input-color",
                "input-readonly",
                "input-password",
                "input-currency",
                "input-pattern",
                "input-validation",
                "input-content-username",
                "input-search",
                "input-search-composed-group",
                "input-search-disabled-group",
                "input-token-editor",
                "input-context",
                "input-list",
                "input-completion",
            ] {
                let bounds = app
                    .named_bounds(id)
                    .unwrap_or_else(|| panic!("Measure {id}"));
                assert_eq!(bounds.left(), anchor.left(), "{id} left edge at {width}");
                assert_eq!(bounds.right(), anchor.right(), "{id} right edge at {width}");
            }
            for id in [
                "input-clear",
                "input-example-clear",
                "input-search-composed-select",
                "input-search-composed-clear",
                "input-search-disabled-clear",
            ] {
                let bounds = app
                    .named_bounds(id)
                    .unwrap_or_else(|| panic!("Measure {id}"));
                assert!(
                    bounds.left() >= anchor.left() && bounds.right() <= anchor.right(),
                    "{id} must stay inside the field column"
                );
            }
        }
    }
}
