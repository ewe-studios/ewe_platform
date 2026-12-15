//! Measure the rendered Toggle control at each example size.

use crate::simulated_toggle::click;
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::px;

#[valtron_test]
async fn preview_height_increases_at_each_size() {
    for server in [false, true] {
        let mut host = crate::explorer(server).await;
        assert!(host.enter_named("catalog-components"));
        crate::type_into(&mut host, "component-search", "toggle");
        assert!(host.focus_named("gallery-toggle-preview"));
        host.press_key("space");
        host.redraw();
        assert!(host.enter_named("Toggle"));
        host.redraw();
        assert_eq!(host.checked_flag("toggle-preview"), Some(false));

        let mut previous = px(0.);
        for size in ["xsmall", "small", "medium", "large"] {
            click(&mut host, &format!("toggle-size-{size}"));
            let height = host
                .named_bounds("toggle-preview")
                .expect("Measure the Toggle preview")
                .size
                .height;
            assert!(
                height > previous,
                "{size} height {height:?} after {previous:?}"
            );
            previous = height;
        }
    }
}
