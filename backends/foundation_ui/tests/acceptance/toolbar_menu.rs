//! Verify the reusable `ToolbarMenu` component and `ToolbarMenuState` controller.

use foundation_ui::components::{
    menus::{MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
    Button, Radio, ToolbarMenu, ToolbarMenuState,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn classes(node: &Html) -> Vec<&str> {
    node.attributes
        .iter()
        .filter(|(name, _)| name.name() == Some("class"))
        .flat_map(|(_, value)| value.split_ascii_whitespace())
        .collect()
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

#[test]
fn toolbar_menu_state_tracks_single_open_menu_and_toggles() {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Group {
        Size,
        Options,
    }

    let mut state = ToolbarMenuState::<Group>::new();
    assert_eq!(state.open(), None);
    assert!(!state.is_any_open());
    assert!(!state.is_open(Group::Size));

    assert!(state.toggle(Group::Size));
    assert_eq!(state.open(), Some(Group::Size));
    assert!(state.is_any_open());
    assert!(state.is_open(Group::Size));
    assert!(!state.is_open(Group::Options));

    assert!(state.toggle(Group::Options));
    assert_eq!(state.open(), Some(Group::Options));
    assert!(!state.is_open(Group::Size));
    assert!(state.is_open(Group::Options));

    assert!(!state.toggle(Group::Options));
    assert_eq!(state.open(), None);
    assert!(!state.is_any_open());

    state.set_open(Some(Group::Size));
    assert!(state.close());
    assert!(!state.close());
}

#[test]
fn toolbar_menu_anchors_popup_to_trigger_and_supports_rich_and_custom_entries() {
    let trigger = Button::new("story-size", "Size: Medium", "act")
        .with_value("story-size")
        .with_utility_classes("kit-alert-trigger");
    let custom_face = Html::view_element(
        "Stack",
        vec![("id".into(), "custom-face-node".into())],
        false,
    );
    let radio_entry = Radio::new("size-large", "Large", "large", "act").render(false, true);
    let entries = vec![
        MenuEntry::Command(
            MenuCommand::new("size-medium", "Medium", "act", "medium")
                .with_checked(true)
                .with_content(custom_face),
        ),
        MenuEntry::Custom(radio_entry),
    ];

    let menu = ToolbarMenu::new("story-size-wrap", "Size", trigger, entries)
        .with_container_spacing("0")
        .with_popup_id("story-size-menu")
        .with_popup_classes("kit-alert-menu");

    let closed = menu.render(false);
    assert_eq!(attr(&closed, "id"), Some("story-size-wrap"));
    assert_eq!(attr(&closed, "spacing"), Some("0"));
    assert!(find_by_id(&closed, "story-size").is_some());
    assert!(find_by_id(&closed, "story-size-menu").is_none());

    let open = menu.render(true);
    let trigger_node = find_by_id(&open, "story-size").expect("trigger button");
    let trigger_cls = classes(trigger_node);
    assert!(trigger_cls.contains(&"kit-alert-trigger"));
    assert!(trigger_cls.contains(&"menu-trigger"));

    let popup = find_by_id(&open, "story-size-menu").expect("open popup");
    let popup_cls = classes(popup);
    assert!(popup_cls.contains(&"menu-entries"));
    assert!(popup_cls.contains(&"kit-alert-menu"));
    assert!(popup_cls.contains(&"popup-anchor-story-size"));
    assert!(popup_cls.contains(&"popup-top-right"));
    assert!(popup_cls.contains(&"popup-dropdown"));
    assert!(popup_cls.contains(&"popup-gap-4"));
    assert!(find_by_id(popup, "custom-face-node").is_some());
    assert!(find_by_id(popup, "size-large").is_some());
}

#[test]
fn toolbar_menu_supports_rich_items_and_top_right_placement() {
    let trigger = Button::new("panel-options", "Options", "act").with_value("options");
    let entries = vec![MenuEntry::checkbox(
        "opt-overlay",
        "Overlay",
        "act",
        "overlay",
        true,
    )];
    let menu = ToolbarMenu::new("panel-options-wrap", "Options", trigger, entries)
        .with_popup_id("panel-options-menu")
        .with_popup_placement(MenuPopupPlacement::TopRight)
        .with_popup_classes("kit-menu-popup")
        .with_rich_items(MenuCheckSide::Left, MenuIcons::from_root("/explorer-media"));

    let popup = menu.render_popup();
    assert_eq!(attr(&popup, "id"), Some("panel-options-menu"));
    let popup_cls = classes(&popup);
    assert!(popup_cls.contains(&"popup-anchor-panel-options"));
    assert!(popup_cls.contains(&"popup-top-right"));
    assert!(!popup_cls.contains(&"popup-dropdown"));
    assert!(find_by_id(&popup, "opt-overlay-check").is_some());
    assert!(find_by_id(&popup, "opt-overlay-label").is_some());
}
