use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::explorer;

async fn open_panel(server: bool, key: &str) -> HeadlessDesktop {
    let mut desktop = explorer(server).await;
    assert!(desktop.enter_named("catalog-components"));
    assert!(desktop.enter_named(key), "Open {key}, server = {server}");
    desktop.redraw();
    desktop
}

fn assert_horizontal_fit(desktop: &HeadlessDesktop, names: &[&str]) {
    let sample = desktop.named_bounds("panel-content").unwrap();
    for name in names {
        let control = desktop.named_bounds(name).unwrap();
        assert!(
            control.left() >= sample.left() && control.right() <= sample.right(),
            "{name}: {control:?} extends beyond {sample:?}"
        );
    }
}

fn tap(desktop: &mut HeadlessDesktop, name: &str) {
    let point = desktop.named_bounds(name).unwrap().center();
    desktop.pointer_press(point);
    desktop.pointer_release(point);
    desktop.redraw();
}

#[valtron_test]
async fn desktop_review_rating_keeps_both_final_choices_inside_the_panel() {
    for server in [false, true] {
        let mut desktop = open_panel(server, "Rating").await;
        for width in [1320., 640.] {
            desktop.resize(size(px(width), px(760.)));
            assert_horizontal_fit(&desktop, &["rating-stars-5", "rating-locked-5"]);
        }
        tap(&mut desktop, "rating-stars-5");
        assert_eq!(desktop.checked_flag("rating-stars-5"), Some(true));
        assert!(!desktop.focus_named("rating-locked-5"));
        tap(&mut desktop, "rating-locked-5");
        assert_eq!(desktop.checked_flag("rating-locked-3"), Some(true));
        assert!(desktop.focus_named("rating-stars-4"));
        desktop.press_key("right");
        assert_eq!(desktop.focused_name().as_deref(), Some("rating-stars-5"));
        desktop.press_key("enter");
        desktop.redraw();
        assert_eq!(desktop.checked_flag("rating-stars-5"), Some(true));
    }
}

#[valtron_test]
async fn desktop_review_pagination_keeps_next_visible_and_operable() {
    for server in [false, true] {
        let mut desktop = open_panel(server, "Pagination").await;
        for width in [1320., 640.] {
            desktop.resize(size(px(width), px(760.)));
            assert_horizontal_fit(&desktop, &["pagination-next", "pagination-locked-next"]);
        }
        tap(&mut desktop, "pagination-next");
        assert_eq!(
            desktop.named_text("pagination-current").as_deref(),
            Some("Page 2 of 50")
        );
        assert!(!desktop.focus_named("pagination-locked-next"));
        assert!(desktop.focus_named("pagination-next"));
        desktop.press_key("enter");
        desktop.redraw();
        assert_eq!(
            desktop.named_text("pagination-current").as_deref(),
            Some("Page 3 of 50")
        );
    }
}

#[valtron_test]
async fn desktop_review_grid_keeps_occupied_cell_and_move_target_inside_the_panel() {
    for server in [false, true] {
        let mut desktop = open_panel(server, "GridLayout").await;
        for width in [1320., 640.] {
            desktop.resize(size(px(width), px(760.)));
            assert_horizontal_fit(&desktop, &["grid-layout-target", "grid-layout-occupied"]);
        }
        tap(&mut desktop, "grid-layout-edit");
        let activity = desktop
            .named_bounds("grid-layout-activity")
            .unwrap()
            .center();
        let occupied = desktop
            .named_bounds("grid-layout-occupied")
            .unwrap()
            .center();
        desktop.pointer_press(activity);
        desktop.pointer_drag(gpui::point(activity.x + px(20.), activity.y));
        desktop.pointer_drag(occupied);
        desktop.pointer_release(occupied);
        desktop.redraw();
        assert_eq!(
            desktop.named_text("grid-layout-result").as_deref(),
            Some("Ready")
        );

        let activity = desktop
            .named_bounds("grid-layout-activity")
            .unwrap()
            .center();
        let target = desktop.named_bounds("grid-layout-target").unwrap().center();
        desktop.pointer_press(activity);
        desktop.pointer_drag(gpui::point(activity.x + px(20.), activity.y));
        desktop.pointer_drag(target);
        desktop.pointer_release(target);
        desktop.redraw();
        assert_eq!(
            desktop.named_text("grid-layout-result").as_deref(),
            Some("Tile moved")
        );
        assert!(desktop.focus_named("grid-layout-columns"));
        desktop.press_key("enter");
        desktop.redraw();
        let activity = desktop.named_bounds("grid-layout-activity").unwrap();
        let status = desktop.named_bounds("grid-layout-status").unwrap();
        assert!(activity.top() > status.top());
    }
}

#[valtron_test]
async fn desktop_review_badge_pin_leaves_the_attached_text_readable() {
    for server in [false, true] {
        let mut desktop = open_panel(server, "Badge").await;
        for rtl in [false, true] {
            if rtl {
                assert!(desktop.enter_named("panel-back"));
                assert!(desktop.enter_named("catalog-stories"));
                assert!(desktop.enter_named("focused-command"));
                assert!(desktop.invoke_named("language-ar"));
                assert!(desktop.enter_named("show-catalog"));
                assert!(desktop.enter_named("catalog-components"));
                assert!(desktop.enter_named("Badge"));
            }
            for width in [1320., 640.] {
                desktop.resize(size(px(width), px(760.)));
                let pin = desktop.named_bounds("badge-pinned").unwrap();
                let document = desktop.named_bounds("badge-document").unwrap();
                let clear = if rtl {
                    pin.right() <= document.left()
                } else {
                    pin.left() >= document.right()
                };
                assert!(
                    clear,
                    "Pin {pin:?} overlaps the attached text {document:?}, rtl={rtl}, server={server}"
                );
                assert_horizontal_fit(&desktop, &["badge-document", "badge-pinned"]);
            }
        }
    }
}
