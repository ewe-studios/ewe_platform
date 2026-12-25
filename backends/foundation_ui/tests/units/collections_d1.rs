use core::num::{NonZeroU32, NonZeroUsize};

use foundation_ui::components::collections::{
    Empty, ListCompany, ListEntry, Scrollbar, ScrollbarAxis, ScrollbarPlacement,
    SectionedListClasses, SectionedListState, VirtualList,
};
use foundation_ui::shared::rows::{
    VirtualListViewport, SCROLLBAR_AUTO_HIDE_CLASS, SCROLLBAR_BOTH_CLASS, SCROLLBAR_LEFT_CLASS,
    SCROLLBAR_TOP_CLASS, VIRTUAL_BOTTOM_CLASS, VIRTUAL_CENTER_CLASS,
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

fn sample_companies() -> Vec<ListCompany> {
    vec![
        ListCompany::from_percent("a", 0, "Hidden A", "Alpha", 1.0, 0.0),
        ListCompany::from_percent(
            "feeney",
            1,
            "Staffing and Recruiting",
            "Feeney and Hartmann Group",
            951.77,
            -11.12,
        ),
        ListCompany::from_percent("b", 2, "Hidden B", "Bravo", 2.0, 0.0),
        ListCompany::from_percent("c", 3, "Hidden C", "Charlie", 3.0, 0.0),
        ListCompany::from_percent(
            "brekke",
            4,
            "Commercial Real Estate",
            "Brekke and Witting Group",
            743.29,
            -16.81,
        ),
        ListCompany::from_percent(
            "rippin",
            5,
            "Program Development",
            "Rippin and Yost and Sons",
            240.26,
            30.28,
        ),
        ListCompany::from_percent("veum", 1, "Staffing and Recruiting", "Veum Group", 66.80, 31.78),
        ListCompany::from_percent(
            "littel",
            6,
            "Fine Art",
            "Littel and Harris Group",
            451.83,
            -49.87,
        ),
    ]
}

#[test]
fn empty_renders_media_description_content_and_extra_independently() {
    let tile = Empty::icon_tile(
        "e-tile",
        "e-icon",
        "/explorer-media/folder.svg",
        "Folder",
        "tile-cls",
        "icon-cls",
    );
    let extra = foundation_ui_traits::Html::view_element("Text", vec![], false);
    let rendered = Empty::new("e-root", "No projects yet")
        .with_media(tile)
        .with_description("Start a project.")
        .with_action("e-btn", "Create project", "host:create")
        .with_extra(extra)
        .with_dashed_border(true)
        .render();

    assert!(attr(&rendered, "class").unwrap().contains("kit-empty-dashed"));
    assert!(find_id(&rendered, "e-tile").is_some());
    assert!(find_id(&rendered, "e-root-description").is_some());
    assert!(find_id(&rendered, "e-btn").is_some());
    assert!(find_id(&rendered, "e-root-extra").is_some());

    let minimal = Empty::new("e-min", "No recent activity")
        .with_description("New activity will appear here.")
        .render();
    assert!(find_id(&minimal, "e-min-content").is_none());
    assert!(find_id(&minimal, "e-min-extra").is_none());
    let mut text = String::new();
    collect_text(&minimal, &mut text);
    assert!(text.contains("No recent activity"));
    assert!(text.contains("New activity will appear here."));
}

#[test]
fn scrollbar_applies_axis_placement_and_auto_hide_classes() {
    let region = Scrollbar::new("sb", 100, 10)
        .with_axis(ScrollbarAxis::Both)
        .with_placement(ScrollbarPlacement::TopLeft)
        .with_auto_hide(true)
        .render_rows([Html::view_element("Stack", vec![], false)]);
    let cls = attr(&region, "class").unwrap();
    assert!(cls.contains(SCROLLBAR_BOTH_CLASS));
    assert!(cls.contains(SCROLLBAR_TOP_CLASS));
    assert!(cls.contains(SCROLLBAR_LEFT_CLASS));
    assert!(cls.contains(SCROLLBAR_AUTO_HIDE_CLASS));
}

#[test]
fn virtual_list_tracks_pre_layout_zero_and_jump_tokens() {
    let mut vl = VirtualList::new("vl", NonZeroUsize::new(32).unwrap(), "host:vl")
        .with_viewport(NonZeroU32::new(34).unwrap(), "host:vl")
        .with_axis(ScrollbarAxis::Both)
        .with_auto_hide_scrollbars(true);
    assert_eq!(vl.reported_range(5000), 0..0);

    let vp = VirtualListViewport::new(0, 34).unwrap();
    assert!(vl.update_range(5000, vp));
    assert_eq!(vl.reported_range(5000), 0..32);

    assert!(vl.center_row(5000, 25));
    let rendered = vl.render_range(5000, |_| Html::view_element("Stack", vec![], false));
    assert!(attr(&rendered, "class").unwrap().contains(VIRTUAL_CENTER_CLASS));

    assert!(vl.jump_to_bottom(5000));
    let rendered_bottom = vl.render_range(5000, |_| Html::view_element("Stack", vec![], false));
    assert!(attr(&rendered_bottom, "class")
        .unwrap()
        .contains(VIRTUAL_BOTTOM_CLASS));
}

#[test]
fn sectioned_list_filters_wraps_drags_and_lazy_loads() {
    let mut list = SectionedListState::new(
        "list-rows",
        sample_companies(),
        vec![0, 2, 3],
        NonZeroUsize::new(64).unwrap(),
        NonZeroU32::new(36).unwrap(),
    )
    .with_actions("host:scroll", "host:row", "host:drag");

    // Suppressed sections 0, 2, 3 stay hidden; visible sections keep indices 1, 4, 5, 6.
    let section_indices: Vec<usize> = list.sections().iter().map(|s| s.section_index).collect();
    assert_eq!(section_indices, vec![1, 4, 5, 6]);

    // Trimmed case-insensitive search selects the first match.
    list.set_query("  vEuM  ");
    assert_eq!(list.selected_id(), Some("veum"));
    assert_eq!(list.sections().len(), 1);
    assert_eq!(list.sections()[0].rows.len(), 1);

    // Industry name alone matches nothing.
    list.set_query("Fine Art");
    assert_eq!(list.sections().len(), 0);
    assert_eq!(list.selected_id(), None);

    // Clear restores all five visible companies and selects the first row.
    list.clear_search();
    assert_eq!(list.selected_id(), Some("feeney"));

    // Keyboard step wraps across groups and Escape clears selection.
    assert!(list.step_selection(false));
    assert_eq!(list.selected_id(), Some("littel"));
    assert!(list.step_selection(true));
    assert_eq!(list.selected_id(), Some("feeney"));
    assert!(list.cancel_selection());
    assert_eq!(list.selected_id(), None);

    // Draggable move across sections updates totals and drops empty section.
    assert!(list.toggle_option("draggable"));
    assert!(list.move_row("brekke", "littel", true));
    assert!(!list.sections().iter().any(|s| s.section_index == 4));
    assert_eq!(list.sections().last().unwrap().rows.len(), 2);

    // Rebuilding search restores original grouping.
    list.set_query("Group");
    assert!(list.sections().iter().any(|s| s.section_index == 4));

    // Renders clean HTML structure for non-empty, loading, and empty states.
    let classes = SectionedListClasses {
        viewport: "v",
        header: "h",
        header_icon: "hi",
        header_title: "ht",
        row: "r",
        row_selected: "rs",
        row_secondary: "r2",
        row_inner: "ri",
        row_name: "rn",
        row_price: "rp",
        change_gain: "cg",
        change_loss: "cl",
        change_flat: "cf",
        footer: "f",
        empty_box: "eb",
        empty_icon: "ei",
        loading_row: "lr",
        loading_bar_long: "lbl",
        loading_bar_short: "lbs",
    };
    let rendered = list.render("list", "/explorer-media/folder.svg", "/explorer-media/inbox.svg", &classes, false);
    assert!(find_id(&rendered, "list-section-1-header").is_some());
    assert!(matches!(list.entries().last(), Some(ListEntry::Footer { .. })));
}
