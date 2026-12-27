use foundation_ui::components::{
    SettingsGroup, SettingsItem, SettingsItemLayout, SettingsPage, SettingsSidebar,
    navigation::{Separator, SeparatorAxis},
};
use foundation_ui_traits::Html;

fn find_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if node
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("id") && value.as_ref() == id)
    {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_id(child, id))
}

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text);
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn assert_no_baked_explorer_or_kit_classes(node: &Html) {
    if let Some(classes) = attr(node, "class") {
        assert!(
            !classes.contains("explorer-") && !classes.contains("kit-"),
            "unexpected baked-in class: {classes}"
        );
    }
    for child in &node.children {
        assert_no_baked_explorer_or_kit_classes(child);
    }
}

#[test]
fn settings_item_renders_horizontal_and_vertical_layouts_headlessly() {
    let control = Html::view_element("Switch", vec![("id".into(), "ctrl-dark".into())], false);
    let horizontal = SettingsItem::new("row-dark", "Dark Mode")
        .with_description("Switch between light and dark themes.")
        .with_utility_classes("custom-row")
        .with_copy_classes("custom-copy")
        .with_title_classes("custom-title")
        .with_description_classes("custom-desc")
        .render(control.clone());

    assert_no_baked_explorer_or_kit_classes(&horizontal);
    assert_eq!(attr(&horizontal, "id"), Some("row-dark"));
    assert_eq!(attr(&horizontal, "axis"), Some("horizontal"));
    assert_eq!(attr(&horizontal, "align"), Some("center"));
    assert_eq!(attr(&horizontal, "spacing"), Some("12"));
    assert_eq!(attr(&horizontal, "class"), Some("custom-row"));
    assert_eq!(horizontal.children.len(), 2);

    let title = find_id(&horizontal, "row-dark-label").expect("default title id");
    assert_eq!(attr(title, "class"), Some("custom-title"));
    let mut text = String::new();
    collect_text(title, &mut text);
    assert_eq!(text, "Dark Mode");

    let desc = find_id(&horizontal, "row-dark-description").expect("default description id");
    assert_eq!(attr(desc, "class"), Some("custom-desc"));

    let divider = Separator::new("row-cli-divider", SeparatorAxis::Horizontal, false).render(None);
    let vertical = SettingsItem::new("row-cli", "CLI Path")
        .with_title_id("cli-title")
        .with_description("Path to the executable.")
        .with_description_id("cli-desc")
        .with_layout(SettingsItemLayout::Vertical)
        .with_divider(divider)
        .render(control);

    assert_no_baked_explorer_or_kit_classes(&vertical);
    assert_eq!(attr(&vertical, "id"), Some("row-cli"));
    assert_eq!(attr(&vertical, "axis"), None);
    assert_eq!(attr(&vertical, "spacing"), Some("6"));
    assert_eq!(vertical.children.len(), 4);
    assert!(find_id(&vertical, "cli-title").is_some());
    assert!(find_id(&vertical, "cli-desc").is_some());
    assert!(find_id(&vertical, "row-cli-divider").is_some());

    let h_divider = Separator::new("row-div-sep", SeparatorAxis::Horizontal, false).render(None);
    let with_divider = SettingsItem::new("row-div", "Divider Row")
        .with_divider(h_divider)
        .render(Html::view_element(
            "Switch",
            vec![("id".into(), "ctrl-div".into())],
            false,
        ));
    assert_no_baked_explorer_or_kit_classes(&with_divider);
    assert_eq!(with_divider.children.len(), 2);
    assert!(find_id(&with_divider, "row-div").is_some());
    assert!(find_id(&with_divider, "row-div-sep").is_some());
}

#[test]
fn settings_group_renders_title_description_box_and_footer_headlessly() {
    let item = SettingsItem::new("row-font", "Font Family").render(Html::view_element(
        "Button",
        vec![("id".into(), "font-btn".into())],
        false,
    ));
    let footer = Html::view_element("Text", vec![("id".into(), "font-footer".into())], false);

    let group = SettingsGroup::new("group-font", "Font")
        .with_description("Configure font preferences.")
        .with_utility_classes("group-section")
        .with_title_classes("group-heading")
        .with_description_classes("group-desc")
        .with_box_classes("group-outline group-medium")
        .with_footer(footer)
        .render(vec![item]);

    assert_no_baked_explorer_or_kit_classes(&group);
    assert_eq!(attr(&group, "id"), Some("group-font"));
    assert_eq!(attr(&group, "class"), Some("group-section"));
    assert_eq!(group.children.len(), 4);

    let title = find_id(&group, "group-font-title").expect("group title");
    assert_eq!(attr(title, "class"), Some("group-heading"));
    let desc = find_id(&group, "group-font-description").expect("group description");
    assert_eq!(attr(desc, "class"), Some("group-desc"));
    let items_box = find_id(&group, "group-font-box").expect("group items box");
    assert_eq!(attr(items_box, "class"), Some("group-outline group-medium"));
    assert_eq!(items_box.children.len(), 1);
    assert!(find_id(&group, "font-footer").is_some());
}

#[test]
fn settings_sidebar_renders_header_group_headings_and_items_headlessly() {
    let search = Html::view_element("TextField", vec![("id".into(), "nav-search".into())], false);
    let heading = SettingsSidebar::group_heading("nav-group-pref", "Preferences", "nav-heading");
    let entry = Html::view_element("Button", vec![("id".into(), "nav-general".into())], false);

    let sidebar = SettingsSidebar::new("nav-root")
        .with_header(search)
        .with_utility_classes("nav-shell")
        .with_list_classes("nav-list")
        .render(vec![heading, entry]);

    assert_no_baked_explorer_or_kit_classes(&sidebar);
    assert_eq!(attr(&sidebar, "id"), Some("nav-root"));
    assert_eq!(attr(&sidebar, "class"), Some("nav-shell"));
    assert!(find_id(&sidebar, "nav-search").is_some());

    let list = find_id(&sidebar, "nav-root-list").expect("sidebar list");
    assert_eq!(attr(list, "class"), Some("nav-list"));
    assert_eq!(list.children.len(), 2);

    let heading_node = find_id(list, "nav-group-pref").expect("group heading");
    assert_eq!(attr(heading_node, "class"), Some("nav-heading"));
    let mut text = String::new();
    collect_text(heading_node, &mut text);
    assert_eq!(text, "Preferences");
}

#[test]
fn settings_page_renders_toolbar_sidebar_divider_and_content_headlessly() {
    let toolbar = Html::view_element("Stack", vec![("id".into(), "page-toolbar".into())], false);
    let sidebar = SettingsSidebar::new("page-nav").render(Vec::new());
    let divider = Separator::new("page-divider", SeparatorAxis::Vertical, false).render(None);
    let group = SettingsGroup::new("page-group", "General").render(Vec::new());

    let page = SettingsPage::new("settings-root")
        .with_body_id("settings-body")
        .with_content_id("settings-pane")
        .with_utility_classes("page-root")
        .with_body_classes("page-body")
        .with_sidebar_classes("page-rail")
        .with_content_classes("page-pane")
        .with_toolbar(toolbar)
        .with_sidebar(sidebar)
        .with_divider(divider)
        .render(vec![group]);

    assert_no_baked_explorer_or_kit_classes(&page);
    assert_eq!(attr(&page, "id"), Some("settings-root"));
    assert_eq!(attr(&page, "class"), Some("page-root"));
    assert!(find_id(&page, "page-toolbar").is_some());

    let body = find_id(&page, "settings-body").expect("settings body");
    assert_eq!(attr(body, "axis"), Some("horizontal"));
    assert_eq!(attr(body, "class"), Some("page-body"));
    assert_eq!(body.children.len(), 3);
    assert_eq!(attr(&body.children[0], "class"), Some("page-rail"));
    assert!(find_id(body, "page-nav").is_some());
    assert!(find_id(body, "page-divider").is_some());

    let content_pane = find_id(body, "settings-pane").expect("settings content pane");
    assert_eq!(attr(content_pane, "class"), Some("page-pane"));
    assert!(find_id(content_pane, "page-group").is_some());
}
