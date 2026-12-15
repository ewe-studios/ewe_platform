//! Compare the upload and project analysis in both delivery modes.

use std::time::Duration;

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, HeadlessDesktop};

use super::{explorer, type_into};

async fn preview(server: bool) -> HeadlessDesktop {
    let mut app = explorer(server).await;
    assert!(app.enter_named("catalog-components"));
    type_into(&mut app, "component-search", "progress");
    app.redraw();
    app
}

fn text(app: &mut HeadlessDesktop, name: &str, expected: &str) {
    assert_eq!(app.named_text(name).as_deref(), Some(expected), "{name}");
}

fn values(app: &mut HeadlessDesktop, expected: &str) {
    text(app, "progress-linear", expected);
    text(app, "progress-radial", expected);
}

#[valtron_test]
async fn presets_share_one_value_across_preview_and_detail() {
    for server in [false, true] {
        let mut app = preview(server).await;
        text(&mut app, "gallery-progress-linear", "25%");
        assert!(app.enter_named("gallery-progress-value-75"));
        assert!(app.enter_named("Progress"));
        values(&mut app, "75%");
        text(&mut app, "progress-upload", "Uploading design-assets.zip");
        text(&mut app, "progress-transfer", "24.8 MB of 96 MB");
        text(&mut app, "progress-analysis", "Analyzing project");
        for percent in [0, 25, 75, 100] {
            assert!(app.enter_named(&format!("progress-value-{percent}")));
            values(&mut app, &format!("{percent}%"));
            for option in [0, 25, 75, 100] {
                assert_eq!(
                    app.selected_flag(&format!("progress-value-{option}")),
                    Some(option == percent)
                );
            }
        }
        assert!(app.enter_named("panel-back"));
        app.redraw();
        text(&mut app, "gallery-progress-radial", "100%");
    }
}

#[valtron_test]
async fn loading_keeps_the_upload_value_and_hides_the_analysis_percentage() {
    for server in [false, true] {
        let mut app = preview(server).await;
        assert!(app.enter_named("Progress"));
        let target = app.named_bounds("progress-loading").unwrap().center();
        app.pointer_press(target);
        app.pointer_release(target);
        app.redraw();
        assert_eq!(app.selected_flag("progress-loading"), Some(true));
        text(&mut app, "progress-upload-value", "25%");
        text(&mut app, "progress-linear", "Calculating…");
        text(&mut app, "progress-radial", "Preparing analysis…");
        assert!(app.enter_named("progress-value-75"));
        text(&mut app, "progress-upload-value", "75%");
        text(&mut app, "progress-radial", "Preparing analysis…");
        assert!(app.enter_named("progress-loading"));
        assert_eq!(app.selected_flag("progress-loading"), Some(false));
        values(&mut app, "75%");
        text(&mut app, "progress-estimate", "About 1 min left");
        text(
            &mut app,
            "progress-description",
            "Scanning components and dependencies.",
        );
    }
}

#[valtron_test]
async fn circular_sizes_preserve_the_upload_and_expose_the_selection() {
    for server in [false, true] {
        let mut app = preview(server).await;
        assert!(app.enter_named("Progress"));
        assert_eq!(app.selected_flag("progress-medium"), Some(true));

        for size in ["xsmall", "small", "medium", "large"] {
            let name = format!("progress-{size}");
            assert!(app.focus_named(&name));
            app.press_key("enter");
            app.redraw();
            assert_eq!(app.selected_flag(&name), Some(true));
            let width = app.named_bounds("progress-ring").unwrap().size.width;
            // The story sets the final circle width after it applies the size choice.
            assert_eq!(width, px(80.));
            values(&mut app, "25%");
        }
    }
}

#[valtron_test]
async fn cancel_stops_both_displays_and_play_can_finish_again() {
    for server in [false, true] {
        let mut app = preview(server).await;
        assert!(app.enter_named("Progress"));
        assert!(app.enter_named("progress-start"));
        values(&mut app, "60%");
        assert!(app.enter_named("progress-cancel"));
        values(&mut app, "Cancelled");
        assert!(app.enter_named("progress-play"));
        values(&mut app, "0%");
        app.advance_animation(Duration::from_millis(15));
        app.redraw();
        values(&mut app, "2%");
        assert!(app.enter_named("progress-cancel"));
        app.advance_animation(Duration::from_millis(30));
        values(&mut app, "Cancelled");
        assert!(app.enter_named("progress-play"));
        for _ in 0..50 {
            app.advance_animation(Duration::from_millis(15));
            app.redraw();
        }
        values(&mut app, "100%");
        assert!(app.enter_named("progress-play"));
        assert!(app.enter_named("progress-reset"));
        app.advance_animation(Duration::from_millis(30));
        values(&mut app, "Sample upload");
    }
}
