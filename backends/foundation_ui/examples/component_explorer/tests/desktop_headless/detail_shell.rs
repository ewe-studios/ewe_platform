use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::{explorer, type_into};

fn open(desktop: &mut HeadlessDesktop, name: &str) {
    assert!(desktop.enter_named(name), "Open {name}");
}

fn wheel(desktop: &mut HeadlessDesktop, name: &str, distance: f32) {
    let bounds = desktop.named_bounds(name).unwrap();
    desktop.scroll_event(ScrollEvent {
        position: point(bounds.right() - px(4.), bounds.center().y),
        delta: ScrollDelta::Pixels(point(px(0.), px(distance))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    desktop.redraw();
}

#[valtron_test]
async fn detail_shell_search_and_selection_keep_the_gallery_state() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.named_bounds("catalog-title").is_some());
        assert!(desktop.named_bounds("catalog-intro").is_some());
        type_into(&mut desktop, "component-search", "calendar");
        assert!(desktop.named_bounds("gallery-card-Button").is_none());
        open(&mut desktop, "Calendar");
        assert_eq!(desktop.focused_name().as_deref(), Some("panel-back"));
        assert!(desktop.named_bounds("catalog-title").is_none());
        assert!(desktop.named_bounds("catalog-intro").is_none());
        assert!(desktop.named_bounds("catalog-stories").is_some());

        let search = desktop
            .named_bounds("panel-side-search")
            .expect("Show the searchable detail rail at 1320 points");
        let title = desktop.named_bounds("panel-title").unwrap();
        assert!(search.right() <= title.left());
        assert_eq!(desktop.selected_flag("panel-side-Calendar"), Some(true));
        let selected_row = desktop.named_bounds("panel-side-Calendar").unwrap();
        let example = desktop.named_bounds("panel-content").unwrap();
        wheel(&mut desktop, "panel-side-scroll", -220.);
        assert!(desktop.named_bounds("panel-side-Calendar").unwrap().top() < selected_row.top());
        assert_eq!(desktop.named_bounds("panel-content"), Some(example));

        type_into(&mut desktop, "panel-side-search", "button");
        assert!(desktop.named_bounds("panel-side-Calendar").is_none());
        open(&mut desktop, "panel-side-Button");
        assert_eq!(desktop.named_text("panel-title").as_deref(), Some("Button"));
        assert_eq!(desktop.selected_flag("panel-side-Button"), Some(true));
        assert_eq!(
            desktop.named_value("panel-side-search").as_deref(),
            Some("button")
        );
        assert_eq!(desktop.focused_name().as_deref(), Some("panel-side-Button"));

        open(&mut desktop, "panel-back");
        assert!(desktop.named_bounds("catalog-title").is_some());
        assert!(desktop.named_bounds("catalog-intro").is_some());
        assert_eq!(
            desktop.named_value("component-search").as_deref(),
            Some("calendar")
        );
        assert!(desktop.named_bounds("gallery-card-Button").is_none());
        assert!(desktop.named_bounds("gallery-card-Calendar").is_some());
        assert_eq!(desktop.focused_name().as_deref(), Some("Calendar"));
    }
}

#[valtron_test]
async fn detail_shell_keeps_the_heading_fixed_during_example_scroll() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        desktop.resize(size(px(640.), px(590.)));
        open(&mut desktop, "Calendar");
        let title = desktop.named_bounds("panel-title").unwrap();
        let description = desktop
            .named_bounds("panel-description")
            .expect("Measure the fixed description");
        let viewport = desktop.named_bounds("panel-detail-scroll").unwrap();
        let sample = desktop.named_bounds("panel-content").unwrap();
        assert!(description.bottom() <= viewport.top());

        wheel(&mut desktop, "panel-detail-scroll", -240.);
        let moved = desktop.named_bounds("panel-content").unwrap();
        assert!(moved.top() < sample.top());
        assert_eq!(desktop.named_bounds("panel-title"), Some(title));
        assert_eq!(desktop.named_bounds("panel-description"), Some(description));
        assert_eq!(desktop.named_bounds("panel-detail-scroll"), Some(viewport));
        assert!(desktop.enter_named("panel-back"));
    }
}

#[valtron_test]
async fn detail_shell_resize_hides_rail_controls_and_keeps_back_reachable() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        open(&mut desktop, "Input");
        desktop.redraw();
        let rail = desktop.named_bounds("panel-side-scroll").unwrap();
        let selected = desktop.named_bounds("panel-side-Input").unwrap();
        assert!(selected.top() >= rail.top() && selected.bottom() <= rail.bottom());
        assert!(desktop.focus_named("panel-side-search"));
        desktop.resize(size(px(640.), px(760.)));
        assert!(desktop.named_bounds("panel-side-search").is_none());
        assert!(!desktop.focus_named("panel-side-search"));
        assert!(!desktop.focus_named("panel-side-Input"));
        assert_eq!(desktop.focused_name().as_deref(), Some("panel-back"));
        assert!(desktop.named_bounds("panel-title").is_some());

        desktop.resize(size(px(1320.), px(900.)));
        assert!(desktop.named_bounds("panel-side-search").is_some());
        assert_eq!(desktop.selected_flag("panel-side-Input"), Some(true));
        assert_eq!(desktop.named_text("panel-title").as_deref(), Some("Input"));
        open(&mut desktop, "panel-back");
        assert_eq!(desktop.focused_name().as_deref(), Some("Input"));

        open(&mut desktop, "catalog-stories");
        assert!(desktop.named_bounds("catalog-title").is_some());
        assert!(desktop.named_bounds("catalog-intro").is_some());
        assert!(desktop.named_bounds("story-group-language").is_some());
        assert!(desktop.named_bounds("panel-side-search").is_none());
    }
}
