//! Check the shared path structure without a desktop renderer.

use foundation_ui::components::{
    navigation::{Breadcrumb, BreadcrumbItem},
    Button,
};
use foundation_ui_traits::Html;

fn attribute<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| &**value)
}

#[test]
fn only_the_final_crumb_is_current_even_when_it_is_a_link() {
    for (rtl, source) in [(false, "right.svg"), (true, "left.svg")] {
        let trail = Breadcrumb::new("files", rtl).with_chevrons("left.svg", "right.svg");
        let path = trail.render(&[
            BreadcrumbItem::Location("home".into(), "Home".into()),
            BreadcrumbItem::Route(Button::new("notes", "Notes", "host:notes"), true),
        ]);
        let [home, separator, notes] = path.children.as_slice() else {
            panic!("One separator between two levels")
        };
        assert_eq!(attribute(home, "ewe:on:tap"), None);
        assert_eq!(
            attribute(home, "class"),
            Some("breadcrumb-location breadcrumb-muted")
        );
        assert_eq!(attribute(separator, "source"), Some(source));
        assert_eq!(attribute(separator, "id"), Some("files-separator-0"));
        assert_eq!(attribute(notes, "ewe:on:tap"), Some("host:notes"));
        assert_eq!(
            attribute(notes, "class"),
            Some("breadcrumb-route breadcrumb-current")
        );
        assert_eq!(trail.render(&[]).children.len(), 0);
    }
}

#[test]
fn paths_without_custom_assets_retain_their_text_separator() {
    let path = Breadcrumb::new("plain", false).render(&[
        BreadcrumbItem::Location("home".into(), "Home".into()),
        BreadcrumbItem::Location("notes".into(), "Notes".into()),
    ]);
    assert_eq!(path.children[1].children[0].text.as_deref(), Some("›"));
    assert_eq!(attribute(&path.children[2], "class"), None);
}
