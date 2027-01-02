//! Verify `Settings` layout primitives, resettable state, navigation state, and direction neutrality.

use foundation_ui::components::{
    matches_settings_query, ResettableSetting, SettingsGroup, SettingsGroupSize,
    SettingsGroupVariant, SettingsItem, SettingsItemLayout, SettingsNavigationState, SettingsPage,
    SettingsSidebar,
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

fn control_stub(id: &str, label: &str) -> Html {
    let mut node = Html::view_element("Text", vec![("id".into(), id.to_owned().into())], false);
    node.children.push(Html {
        text: Some(label.to_owned().into()),
        ..Html::new()
    });
    node
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SamplePage {
    General,
    Updates,
    About,
}

#[test]
fn settings_query_variants_and_resettable_state() {
    assert!(matches_settings_query(&["dark mode"], ""));
    assert!(matches_settings_query(&["dark mode", "theme"], "theme"));
    assert!(!matches_settings_query(&["dark mode"], "update"));

    assert_eq!(
        SettingsGroupVariant::Normal.class(),
        "settings-group-normal"
    );
    assert_eq!(
        SettingsGroupVariant::Outline.class(),
        "settings-group-outline"
    );
    assert_eq!(SettingsGroupVariant::Fill.class(), "settings-group-fill");

    assert_eq!(
        SettingsGroupSize::Medium.class(),
        "settings-group-size-medium"
    );
    assert_eq!(
        SettingsGroupSize::Small.class(),
        "settings-group-size-small"
    );
    assert_eq!(
        SettingsGroupSize::XSmall.class(),
        "settings-group-size-xsmall"
    );

    let mut font_size = ResettableSetting::new(14_u64);
    assert_eq!(*font_size.value(), 14);
    assert_eq!(*font_size.default_value(), 14);
    assert!(!font_size.is_modified());
    assert!(!font_size.can_reset(true));
    assert!(!font_size.reset());

    font_size.set(18);
    assert!(font_size.is_modified());
    assert!(font_size.can_reset(true));
    assert!(!font_size.can_reset(false));
    assert!(font_size.reset());
    assert_eq!(*font_size.value(), 14);
}

#[test]
fn settings_navigation_state_tracks_pages_groups_queries_and_focus() {
    let mut nav =
        SettingsNavigationState::new(SamplePage::General).with_expanded(SamplePage::General);
    assert_eq!(nav.page(), SamplePage::General);
    assert!(nav.is_expanded(SamplePage::General));
    assert_eq!(nav.active_group(), None);

    // Selecting active expandable page toggles expansion off, then back on.
    nav.select_page(SamplePage::General, true);
    assert!(!nav.is_expanded(SamplePage::General));
    nav.select_page(SamplePage::General, true);
    assert!(nav.is_expanded(SamplePage::General));

    // Selecting subgroup expands parent page and sets effective group.
    nav.select_group(SamplePage::General, "font");
    assert_eq!(nav.effective_group(), Some("font"));

    // Setting a query clears active_group and falls back to first matching page.
    nav.set_query("  UPDATE ");
    assert_eq!(nav.normalized_query(), "update");
    assert_eq!(nav.effective_group(), None);
    let displayed = nav.displayed_page(
        &[SamplePage::General, SamplePage::Updates, SamplePage::About],
        |page, needle| matches!(page, SamplePage::Updates) && needle == "update",
    );
    assert_eq!(displayed, SamplePage::Updates);

    nav.clear_query();
    assert_eq!(nav.query(), "");

    nav.set_focus_target(Some("settings-reveal-line-height"));
    assert_eq!(nav.focus_target(), Some("settings-reveal-line-height"));
    nav.clear_focus_target();
    assert_eq!(nav.focus_target(), None);
}

#[test]
fn settings_page_sidebar_group_and_items_render_expected_structure() {
    let toolbar = control_stub("s-toolbar", "Toolbar");
    let search = control_stub("s-search", "Search");
    let heading = SettingsSidebar::group_heading("s-nav-heading", "Preferences", "nav-group-cls");
    let sidebar = SettingsSidebar::new("s-sidebar")
        .with_list_id("s-sidebar-items")
        .with_header(search)
        .with_utility_classes("sidebar-cls")
        .with_list_classes("sidebar-list-cls")
        .render(vec![heading, control_stub("s-nav-general", "General")]);

    let horizontal_item = SettingsItem::new("s-row-theme", "Dark Mode")
        .with_description("Switch between light and dark themes.")
        .with_utility_classes("row-cls")
        .with_highlighted(true)
        .with_dimmed(false)
        .render(control_stub("s-switch", "Off"));
    assert_eq!(attr(&horizontal_item, "id"), Some("s-row-theme"));
    assert!(has_class(&horizontal_item, "row-cls"));
    assert!(has_class(&horizontal_item, "kit-combo-highlight"));

    let vertical_item = SettingsItem::new("s-row-cli", "CLI Path")
        .with_title_id("s-cli-title")
        .with_description("Path to executable.")
        .with_description_id("s-cli-desc")
        .with_layout(SettingsItemLayout::Vertical)
        .with_dimmed(true)
        .render(control_stub("s-cli-input", "/usr/local/bin/bash"));
    assert_eq!(attr(&vertical_item, "id"), Some("s-row-cli"));
    assert!(has_class(&vertical_item, "kit-carousel-dim"));
    assert_eq!(
        text_content(find_by_id(&vertical_item, "s-cli-title").expect("cli title")),
        "CLI Path"
    );
    assert_eq!(
        text_content(find_by_id(&vertical_item, "s-cli-desc").expect("cli description")),
        "Path to executable."
    );

    let group = SettingsGroup::new("s-group-appearance", "Appearance")
        .with_description("Theme and visual preferences.")
        .with_variant(SettingsGroupVariant::Fill)
        .with_size(SettingsGroupSize::Small)
        .with_box_classes("extra-box")
        .with_footer(control_stub("s-group-footer", "Footer text"))
        .render(vec![horizontal_item, vertical_item]);

    let group_box = find_by_id(&group, "s-group-appearance-box").expect("group box");
    assert!(has_class(group_box, "settings-group-fill"));
    assert!(has_class(group_box, "settings-group-size-small"));
    assert!(has_class(group_box, "extra-box"));
    assert!(find_by_id(&group, "s-group-footer").is_some());

    let page = SettingsPage::new("s-page")
        .with_body_id("s-body")
        .with_content_id("s-content")
        .with_toolbar(toolbar)
        .with_sidebar(sidebar)
        .with_divider(control_stub("s-divider", "|"))
        .with_utility_classes("page-root")
        .render(vec![group]);

    assert_eq!(attr(&page, "id"), Some("s-page"));
    assert!(has_class(&page, "page-root"));
    assert!(find_by_id(&page, "s-toolbar").is_some());
    assert!(find_by_id(&page, "s-body").is_some());
    assert!(find_by_id(&page, "s-sidebar-items").is_some());
    assert!(find_by_id(&page, "s-divider").is_some());
    assert!(find_by_id(&page, "s-content").is_some());
}

#[test]
fn settings_page_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let rendered = SettingsPage::new("dir-settings").render(vec![SettingsGroup::new(
            "dir-group",
            "General",
        )
        .render(vec![
            SettingsItem::new("dir-item", "Option").render(control_stub("dir-ctrl", "On"))
        ])]);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(rendered);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let root = find_by_id(&container, "dir-settings").expect("settings page");
        assert_eq!(attr(root, "dir"), None);
    }
}
