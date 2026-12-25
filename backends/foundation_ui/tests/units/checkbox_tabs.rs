//! Unit tests for `Checkbox` and `Tab` rendering helpers.

use foundation_ui::{
    components::{Checkbox, CheckboxSize, Tab},
    shared::{
        tabs::{TabSize, TabStyle, EDITABLE_TAB_CLASS, TAB_SCROLL_CLASS},
        ui_base::CheckState,
    },
};
use foundation_ui_traits::{Html, Part};

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
}

#[test]
fn checkbox_renders_states_sizes_utility_classes_and_visible_label() {
    let bare = Checkbox::new("accept", "Accept terms", "host:accept")
        .with_size(CheckboxSize::Small)
        .with_utility_classes("kit-checkbox")
        .render(CheckState::Indeterminate, true);

    assert_eq!(bare.tag, Some("Checkbox".into()));
    assert_eq!(attr(&bare, "id"), Some("accept"));
    assert_eq!(attr(&bare, "a11y_label"), Some("Accept terms"));
    assert_eq!(attr(&bare, "checked"), Some("false"));
    assert_eq!(attr(&bare, "indeterminate"), Some("true"));
    assert_eq!(attr(&bare, "enabled"), Some("true"));
    assert_eq!(attr(&bare, "class"), Some("checkbox-small kit-checkbox"));
    assert_eq!(attr(&bare, "ewe:on:change"), Some("host:accept"));
    assert_eq!(bare.parts, []);
    assert_eq!(bare.children, []);

    let labeled = Checkbox::new("remember", "Remember device", "server:remember")
        .with_size(CheckboxSize::Large)
        .with_utility_classes("")
        .with_visible_label()
        .with_action_state()
        .render(CheckState::Checked, true);

    assert_eq!(attr(&labeled, "checked"), Some("true"));
    assert_eq!(attr(&labeled, "indeterminate"), Some("false"));
    assert_eq!(attr(&labeled, "class"), Some("checkbox-large"));
    assert_eq!(labeled.parts, [Part::state_marker(0)]);
    assert_eq!(labeled.children.len(), 1);
    assert_eq!(labeled.children[0].text.as_deref(), Some("Remember device"));

    let disabled = Checkbox::new("locked", "Locked", "server:locked")
        .with_action_state()
        .with_visible_label()
        .render(CheckState::Unchecked, false);

    assert_eq!(attr(&disabled, "enabled"), Some("false"));
    assert!(attr(&disabled, "ewe:on:change").is_none());
    assert!(attr(&disabled, "class").is_none());
    assert_eq!(disabled.parts, []);
    assert_eq!(disabled.children.len(), 1);
    assert_eq!(disabled.children[0].text.as_deref(), Some("Locked"));
}

#[test]
fn tab_closable_content_and_strip_preserve_structure_and_classes() {
    let icon = Html::view_element("Icon", vec![("id".into(), "tab-book-0".into())], false);
    let dynamic = Tab::new("tabs-dynamic-0", "Tab 0", "host:select_tab")
        .with_style(TabStyle::Segmented)
        .with_size(TabSize::Small)
        .with_max_width(120)
        .with_editing()
        .with_action_state()
        .with_closable_content("tabs-close-0", Some(icon))
        .render("0", true);

    assert_eq!(dynamic.tag, Some("Stack".into()));
    assert_eq!(attr(&dynamic, "class"), Some("button-with-content"));
    assert_eq!(dynamic.children.len(), 2);

    let button = &dynamic.children[0];
    assert_eq!(button.tag, Some("Button".into()));
    assert_eq!(attr(button, "id"), Some("tabs-dynamic-0"));
    assert_eq!(attr(button, "checked"), Some("true"));
    assert_eq!(attr(button, "value"), Some("0"));
    assert_eq!(attr(button, "ewe:on:tap"), Some("host:select_tab"));
    assert_eq!(button.parts, [Part::state_marker(0)]);
    let button_class = attr(button, "class").unwrap();
    for expected in [
        "tab-segmented",
        "tab-small",
        "tab-limit-120",
        EDITABLE_TAB_CLASS,
        "button-with-content-trigger",
    ] {
        assert!(button_class.contains(expected), "missing {expected}");
    }

    let face = &dynamic.children[1];
    assert_eq!(face.tag, Some("Stack".into()));
    assert_eq!(attr(face, "axis"), Some("horizontal"));
    assert_eq!(attr(face, "spacing"), Some("4"));
    assert_eq!(face.children.len(), 3);
    assert_eq!(attr(&face.children[0], "id"), Some("tab-book-0"));
    assert_eq!(face.children[1].tag, Some("Text".into()));
    assert_eq!(text_content(&face.children[1]), Some("Tab 0"));
    assert_eq!(attr(&face.children[2], "id"), Some("tabs-close-0"));
    assert_eq!(text_content(&face.children[2]), Some("×"));

    let disabled_folder = Tab::new("tabs-folder-profile", "Profile", "host:select_tab")
        .with_style(TabStyle::Folder)
        .with_closable_content("tabs-close-profile", None)
        .render_enabled("profile", false, false);
    assert_eq!(attr(&disabled_folder.children[0], "enabled"), Some("false"));
    assert!(attr(&disabled_folder.children[0], "ewe:on:tap").is_none());
    assert_eq!(disabled_folder.children[1].children.len(), 2);

    let strip = Tab::render_strip(
        "tabs-strip-sample",
        TAB_SCROLL_CLASS,
        "2",
        vec![dynamic, disabled_folder],
    );
    assert_eq!(strip.tag, Some("SegmentedControl".into()));
    assert_eq!(attr(&strip, "id"), Some("tabs-strip-sample"));
    assert_eq!(
        attr(&strip, "class"),
        Some("tabs-strip tab-scroll")
    );
    assert_eq!(attr(&strip, "axis"), Some("horizontal"));
    assert_eq!(attr(&strip, "spacing"), Some("2"));
    assert_eq!(strip.children.len(), 2);

    let plain_strip = Tab::render_strip("tabs-plain", "", "12", Vec::new());
    assert_eq!(attr(&plain_strip, "class"), Some("tabs-strip"));
    assert_eq!(attr(&plain_strip, "spacing"), Some("12"));
}
