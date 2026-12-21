//! Check the native gallery navigation at the desktop layout boundary.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

fn boundary(host: &mut HeadlessDesktop) {
    for width in [1320_u16, 841, 840, 728, 640, 841] {
        host.resize(size(px(f32::from(width)), px(875.)));
        host.redraw();
        if width == 841 {
            let first = host
                .named_bounds("gallery-card-Checkbox")
                .expect("Show Checkbox");
            let second = host
                .named_bounds("gallery-card-Switch")
                .expect("Show Switch");
            let third = host
                .named_bounds("gallery-card-Button")
                .expect("Show Button");
            assert_eq!(first.top(), second.top());
            assert!(first.right() <= second.left());
            assert!(third.top() >= first.bottom());
        }
        let wide = width > 840;
        for name in ["catalog-components", "catalog-stories", "catalog-theme"] {
            assert!(host.named_bounds(name).is_some(), "{name} at {width}");
        }
        for name in [
            "catalog-brand",
            "gallery-side-scroll",
            "gallery-side-Button",
        ] {
            assert_eq!(host.named_bounds(name).is_some(), wide, "{name} at {width}");
        }
        assert_eq!(
            host.named_bounds("catalog-menu").is_some(),
            !wide,
            "Menu at {width}"
        );
    }
}

#[valtron_test]
async fn local_navigation_boundary() {
    boundary(&mut crate::explorer(false).await);
}

#[valtron_test]
async fn server_navigation_boundary() {
    boundary(&mut crate::explorer(true).await);
}

fn enter(host: &mut HeadlessDesktop, name: &str) {
    assert!(host.enter_named(name), "Activate {name}");
    host.redraw();
}

fn click(host: &mut HeadlessDesktop, name: &str) {
    let point = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"))
        .center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}

fn drawer(host: &mut HeadlessDesktop, open: bool) {
    for name in ["catalog-close-rail", "catalog-scrim"] {
        assert_eq!(host.named_bounds(name).is_some(), open, "{name}");
    }
}

fn select_component(host: &mut HeadlessDesktop) {
    host.resize(size(px(728.), px(875.)));
    host.redraw();
    crate::type_into(host, "component-search", "button");
    host.redraw();
    drawer(host, false);
    click(host, "catalog-menu");
    drawer(host, true);
    assert!(host.named_bounds("drawer-side-Button").is_some());
    assert!(host.named_bounds("drawer-side-Calendar").is_none());
    click(host, "drawer-side-Button");
    drawer(host, false);
    assert_eq!(host.named_text("panel-title").as_deref(), Some("Button"));
    enter(host, "panel-back");
    assert_eq!(
        host.named_value("component-search").as_deref(),
        Some("button")
    );
    assert!(host.named_bounds("gallery-card-Button").is_some());
    assert!(host.named_bounds("gallery-card-Calendar").is_none());
}

fn dismiss(host: &mut HeadlessDesktop) {
    host.resize(size(px(840.), px(875.)));
    host.redraw();
    enter(host, "catalog-menu");
    drawer(host, true);
    enter(host, "catalog-close-rail");
    drawer(host, false);
    enter(host, "catalog-menu");
    drawer(host, true);
    let outside = host
        .named_bounds("catalog-scrim")
        .expect("Show the backdrop")
        .center();
    let panel = host
        .named_bounds("catalog-drawer-panel")
        .expect("Show the sidebar");
    assert!(outside.x > panel.right(), "Dismiss outside the panel");
    click(host, "catalog-scrim");
    drawer(host, false);
    enter(host, "catalog-menu");
    drawer(host, true);
    assert_eq!(host.focused_name().as_deref(), Some("catalog-close-rail"));
    host.press_key("escape");
    host.redraw();
    drawer(host, false);
    assert_eq!(host.focused_name().as_deref(), Some("catalog-menu"));

    enter(host, "catalog-menu");
    drawer(host, true);
    host.resize(size(px(841.), px(875.)));
    host.redraw();
    drawer(host, false);
    assert!(host.named_bounds("gallery-side-scroll").is_some());
    host.resize(size(px(840.), px(875.)));
    host.redraw();
    drawer(host, false);

    enter(host, "catalog-stories");
    assert!(host.named_bounds("story-search").is_some());
    enter(host, "catalog-menu");
    drawer(host, true);
    assert!(host.named_bounds("drawer-story-settings").is_some());
    enter(host, "drawer-story-all");
    drawer(host, false);
    assert!(host.named_bounds("story-search").is_some());
}

#[valtron_test]
async fn local_filtered_selection() {
    select_component(&mut crate::explorer(false).await);
}

#[valtron_test]
async fn server_filtered_selection() {
    select_component(&mut crate::explorer(true).await);
}

#[valtron_test]
async fn local_navigation_dismissal() {
    dismiss(&mut crate::explorer(false).await);
}

#[valtron_test]
async fn server_navigation_dismissal() {
    dismiss(&mut crate::explorer(true).await);
}
