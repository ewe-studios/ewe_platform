//! Check the final dimensions of the circular drawing surface.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::px;

use crate::simulated_progress::open_preview;

#[valtron_test]
async fn circular_progress_uses_the_story_width_for_each_size() {
    for server in [false, true] {
        let mut app = open_preview(server).await;
        assert!(app.enter_named("Progress"), "Open Progress");
        for size in ["xsmall", "small", "medium", "large"] {
            let name = format!("progress-{size}");
            assert!(app.focus_named(&name), "Focus {name}");
            app.press_key("enter");
            app.redraw();
            let width = app
                .named_bounds("progress-ring")
                .expect("Draw the circle")
                .size
                .width;
            assert_eq!(
                width,
                px(80.),
                "Apply the story width after selecting {size}"
            );
        }
    }
}
