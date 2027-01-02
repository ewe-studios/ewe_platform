//! Verify `NativeMenu` rendering, surface configuration, context triggers, and popup markup.

use foundation_ui::components::{
    menus::{
        Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement, MenuSurface,
        MenuTriggerMode, NativeMenu,
    },
    Button,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

fn text_content(node: &Html) -> String {
    let mut out = String::new();
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        out.push_str(&text_content(child));
    }
    out
}

fn sample_entries() -> Vec<MenuEntry> {
    let sub_trigger = Button::new("nm-sub-trigger", "Open Recent", "menu_action");
    let submenu = Menu::new(
        "nm-recent-menu",
        "Open Recent",
        sub_trigger,
        vec![
            MenuEntry::Command(MenuCommand::new(
                "nm-project-a",
                "project-a",
                "menu_action",
                "project-a",
            )),
            MenuEntry::Command(MenuCommand::new(
                "nm-project-b",
                "project-b",
                "menu_action",
                "project-b",
            )),
        ],
    );

    vec![
        MenuEntry::Command(MenuCommand::new("nm-cut", "Cut", "menu_action", "cut")),
        MenuEntry::Separator,
        MenuEntry::Command(
            MenuCommand::new("nm-disabled", "Disabled item", "menu_action", "disabled")
                .with_enabled(false),
        ),
        MenuEntry::Command(
            MenuCommand::new("nm-wrap", "Word Wrap", "menu_action", "word-wrap").with_checked(true),
        ),
        MenuEntry::Submenu(submenu, false),
    ]
}

#[test]
fn menu_surface_selects_expected_trigger_mode_prompt_placement_and_projection() {
    assert_eq!(
        MenuSurface::Desktop.context_trigger_mode(),
        MenuTriggerMode::Context
    );
    assert_eq!(
        MenuSurface::Desktop.context_trigger_prompt(),
        "Right-click here"
    );
    assert_eq!(
        MenuSurface::Desktop.context_popup_placement(),
        MenuPopupPlacement::Context
    );
    assert!(MenuSurface::Desktop.uses_native_projection());

    assert_eq!(
        MenuSurface::Web.context_trigger_mode(),
        MenuTriggerMode::Menu
    );
    assert_eq!(
        MenuSurface::Web.context_trigger_prompt(),
        "Click to open menu"
    );
    assert_eq!(
        MenuSurface::Web.context_popup_placement(),
        MenuPopupPlacement::Default
    );
    assert!(!MenuSurface::Web.uses_native_projection());

    assert_eq!(
        MenuSurface::Mobile.context_trigger_mode(),
        MenuTriggerMode::Menu
    );
    assert_eq!(
        MenuSurface::Mobile.context_trigger_prompt(),
        "Tap to open menu"
    );
    assert_eq!(
        MenuSurface::Mobile.context_popup_placement(),
        MenuPopupPlacement::Default
    );
    assert!(!MenuSurface::Mobile.uses_native_projection());
}

#[test]
fn native_menu_render_mounts_trigger_and_toggles_popup_entries() {
    let trigger = Button::new("nm-root-trigger", "File", "menu_action");
    let menu = Menu::new("nm-root", "File", trigger, sample_entries());
    let native = NativeMenu::new(menu);

    let closed = native.render(false);
    assert!(find_by_id(&closed, "nm-root-trigger").is_some());
    let closed_entries = find_by_id(&closed, "nm-root-entries").expect("retained popup entries");
    assert_eq!(
        attr(closed_entries, "hidden"),
        Some("true"),
        "Closed NativeMenu must hide popup entries while keeping commands mounted"
    );
    assert!(
        find_by_id(&closed, "nm-cut").is_some(),
        "Closed NativeMenu retains named commands for system activation"
    );

    let open = native.render(true);
    assert!(find_by_id(&open, "nm-root-trigger").is_some());
    let open_entries = find_by_id(&open, "nm-root-entries").expect("open popup entries");
    assert_eq!(
        attr(open_entries, "hidden"),
        Some("false"),
        "Open NativeMenu must show popup entries"
    );
    assert_eq!(
        text_content(find_by_id(&open, "nm-cut").expect("cut command")),
        "Cut"
    );
    let disabled = find_by_id(&open, "nm-disabled").expect("disabled command");
    assert_eq!(attr(disabled, "enabled"), Some("false"));
    assert_eq!(attr(disabled, "ewe:on:tap"), None);
    let wrap = find_by_id(&open, "nm-wrap").expect("word wrap command");
    assert_eq!(attr(wrap, "checked"), Some("true"));
    assert!(find_by_id(&open, "nm-sub-trigger").is_some());
}

#[test]
fn native_menu_render_popup_for_surface_toggles_native_projection_markup() {
    let popup = Menu::popup("nm-popup", sample_entries())
        .with_rich_items(true)
        .with_icons(MenuIcons::from_root("/explorer-media"))
        .with_check_side(MenuCheckSide::Left)
        .with_popup_anchor("nm-builder-trigger")
        .with_popup_placement(MenuPopupPlacement::Default)
        .with_popup_classes("kit-menu-popup menu-root");
    let native = NativeMenu::new(popup);

    let desktop_html = native.render_popup_for_surface(MenuSurface::Desktop);
    let web_html = native.render_popup_for_surface(MenuSurface::Web);
    let mobile_html = native.render_popup_for_surface(MenuSurface::Mobile);
    let direct_native = native.render_popup();

    assert_eq!(attr(&desktop_html, "id"), Some("nm-popup"));
    assert_eq!(attr(&web_html, "id"), Some("nm-popup"));
    assert_eq!(attr(&mobile_html, "id"), Some("nm-popup"));
    assert_eq!(attr(&direct_native, "id"), Some("nm-popup"));

    assert!(
        has_class(&desktop_html, "native-dropdown"),
        "Desktop surface popup must emit native-dropdown projection class"
    );
    assert!(
        has_class(&direct_native, "native-dropdown"),
        "render_popup must emit native-dropdown projection class"
    );
    assert!(
        !has_class(&web_html, "native-dropdown"),
        "Web surface popup must omit native-dropdown projection class"
    );
    assert!(
        !has_class(&mobile_html, "native-dropdown"),
        "Mobile surface popup must omit native-dropdown projection class"
    );
    assert!(
        find_by_id(&web_html, "nm-wrap-check").is_some(),
        "Checked rich command must render check icon"
    );
}

#[test]
fn native_menu_render_context_trigger_applies_surface_prompt_and_class() {
    for surface in [MenuSurface::Desktop, MenuSurface::Web, MenuSurface::Mobile] {
        let trigger = Button::new(
            "nm-ctx-trigger",
            surface.context_trigger_prompt(),
            "menu_action",
        )
        .with_utility_classes("menu-region kit-nm-area");
        let rendered =
            NativeMenu::render_context_trigger(trigger, "nm-ctx-label", surface, "kit-nm-muted");

        let btn = find_by_id(&rendered, "nm-ctx-trigger").expect("context trigger button");
        assert!(has_class(
            btn,
            surface.context_trigger_mode().trigger_class()
        ));
        assert!(has_class(btn, "menu-region"));
        assert!(has_class(btn, "kit-nm-area"));

        let label = find_by_id(&rendered, "nm-ctx-label").expect("context trigger label");
        assert!(has_class(label, "kit-nm-muted"));
        assert_eq!(text_content(label), surface.context_trigger_prompt());
    }
}
