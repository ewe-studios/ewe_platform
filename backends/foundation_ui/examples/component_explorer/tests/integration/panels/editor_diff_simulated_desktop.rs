//! Measure labeled row geometry through the original desktop input sequence.

use crate::simulated_editor_diff::{
    open, resize, scroll, toggle_line_numbers, MODIFIED_HEADING, MODIFIED_LINE, ORIGINAL_HEADING,
    ORIGINAL_LINE, REVISION_VIEWPORT,
};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::px;

#[valtron_test]
async fn comparison_keeps_column_geometry_and_fixed_headings() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        for width in [1320., 640.] {
            resize(&mut desktop, width);
            for _ in 0..2 {
                let before = desktop.named_bounds(ORIGINAL_LINE).unwrap();
                let after = desktop.named_bounds(MODIFIED_LINE).unwrap();
                let original = desktop.named_bounds(ORIGINAL_HEADING).unwrap();
                let modified = desktop.named_bounds(MODIFIED_HEADING).unwrap();
                let viewport = desktop.named_bounds(REVISION_VIEWPORT).unwrap();
                assert_eq!(before.top(), after.top());
                assert!(
                    after.left() >= before.right() + px(8.),
                    "Keep the eight-pixel column gap"
                );
                assert!(
                    after.right() <= viewport.right(),
                    "Keep Modified inside the viewport"
                );
                assert_eq!(before.left(), original.left());
                assert_eq!(after.left(), modified.left());
                assert!(toggle_line_numbers(&mut desktop));
            }

            let line_y = desktop.named_bounds(ORIGINAL_LINE).unwrap().top();
            let original_heading_y = desktop.named_bounds(ORIGINAL_HEADING).unwrap().top();
            let modified_heading_y = desktop.named_bounds(MODIFIED_HEADING).unwrap().top();

            for delta in [-96., 96.] {
                scroll(&mut desktop, delta);
                let before_y = desktop.named_bounds(ORIGINAL_LINE).unwrap().top();
                let after_y = desktop.named_bounds(MODIFIED_LINE).unwrap().top();
                assert_eq!(before_y, after_y);
                assert_eq!(
                    desktop.named_bounds(ORIGINAL_HEADING).unwrap().top(),
                    original_heading_y
                );
                assert_eq!(
                    desktop.named_bounds(MODIFIED_HEADING).unwrap().top(),
                    modified_heading_y
                );
                if delta < 0. {
                    assert!(before_y < line_y);
                } else {
                    assert_eq!(before_y, line_y);
                }
            }
        }
    }
}
