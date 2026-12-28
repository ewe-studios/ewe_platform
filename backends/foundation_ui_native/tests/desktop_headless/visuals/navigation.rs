use std::num::NonZeroUsize;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    navigation::{
        Accordion, AccordionItem, Breadcrumb, BreadcrumbItem, Collapsible, DockRegion, GridLayout,
        GroupBox, NavigationTab, Resizable, RevealTabFocus, Separator, SeparatorAxis, Shell,
        Sidebar, SidebarMode, StatusBar, Tabs, Welcome,
    },
    Button, Tab,
};
use foundation_ui_native::desktop::DesktopView;
use foundation_ui_runtime::{
    action::{ActionResult, Context, Interaction},
    html,
    view::{index_content, template_types::Html, RenderPlatform},
};
use foundation_ui_wire::{Axis, NodeKind, OwnedFrame, WireLimits};

use super::{mount, named, OpenInbox};

// WHY: Keyboard focus needs to stay visible as a user traverses a long form.
// WHAT: Real Tab events and the desktop layout keep each field in the viewport in both directions.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn reveal_tab_focus_keeps_each_focused_field_inside_the_headless_viewport() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

    let (_, view) = mount(reveal_fixture()).await;
    let mut host = HeadlessDesktop::open(view, size(px(320.0), px(120.0)));

    assert_eq!(host.focused_name().as_deref(), Some("field-1"));
    assert!(host.focus_row_is_visible("field-1"));
    assert!(
        !host.focus_row_is_visible("field-14"),
        "the last field starts below the viewport"
    );
    for index in 2..=14 {
        host.press_key("tab");
        let field = format!("field-{index}");
        assert_eq!(host.focused_name().as_deref(), Some(field.as_str()));
        assert!(
            host.focus_row_is_visible(&field),
            "{field} is below the viewport"
        );
    }
    assert!(!host.focus_row_is_visible("field-1"));
    for index in (1..14).rev() {
        host.press_key("shift-tab");
        let field = format!("field-{index}");
        assert_eq!(host.focused_name().as_deref(), Some(field.as_str()));
        assert!(
            host.focus_row_is_visible(&field),
            "{field} is above the viewport"
        );
    }
}

pub(super) struct SelectTab;
pub(super) struct OpenDocuments;

#[foundation_ui_runtime::view_defaults(name = "desktop_navigation_tab_select")]
impl RenderPlatform for SelectTab {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        index_content(ctx, tabs_fixture(&event.input_value)).await
    }
}

#[foundation_ui_runtime::view_defaults(name = "desktop_navigation_open_documents")]
impl RenderPlatform for OpenDocuments {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(
            ctx,
            html! { <Text id="route-result">{"Selected: Documents"}</Text> },
        )
        .await
    }
}

fn decode(bytes: Vec<u8>) -> DesktopView {
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Read the navigation reply");
    DesktopView::from_frame(&frame, &limits).expect("Mount the navigation reply")
}

fn accordion_fixture(multiple: bool) -> Html {
    let item = |key, name, panel, trigger, title| {
        AccordionItem::new(
            key,
            Collapsible::new(
                name,
                panel,
                Button::new(trigger, title, "host:visual_fixture_open_inbox"),
            ),
            html! { <Text>{title}</Text> },
        )
    };
    let items = [
        item("notes", "notes", "notes-panel", "open-notes", "Notes"),
        item("photos", "photos", "photos-panel", "open-photos", "Photos"),
        item("locked", "locked", "locked-panel", "open-locked", "Locked").with_enabled(false),
    ];
    let mut accordion = Accordion::new("accordion", multiple);
    assert!(accordion.toggle(&items, "photos"));
    assert!(accordion.toggle(&items, "notes"));
    assert!(!accordion.toggle(&items, "locked"));
    accordion.render(&items)
}

// WHY: Single expansion shows the active panel and excludes locked actions.
// WHAT: The desktop receives the open panel and the disabled trigger sends no action.
#[valtron_test]
async fn accordion_exposes_only_the_selected_panel_and_disables_locked_items() {
    let (_, view) = mount(accordion_fixture(false)).await;
    let root = view.root();
    assert!(!named(root, "notes-panel")
        .expect("Find the expanded Notes panel")
        .is_hidden());
    assert!(named(root, "photos-panel").is_none());
    assert!(named(root, "open-locked").unwrap().tap_action().is_none());
    let (_, multiple) = mount(accordion_fixture(true)).await;
    assert!(named(multiple.root(), "notes-panel").is_some());
    assert!(named(multiple.root(), "photos-panel").is_some());
}

fn breadcrumb_fixture() -> Html {
    Breadcrumb::new("breadcrumbs", false).render(&[
        BreadcrumbItem::Route(
            Button::new(
                "documents",
                "Documents",
                "host:desktop_navigation_open_documents",
            ),
            true,
        ),
        BreadcrumbItem::Location("current-page".into(), "Notes".into()),
    ])
}

// WHY: A breadcrumb exposes a route while the current location remains a label.
// WHAT: The desktop can dispatch Documents and cannot activate Notes as a route.
#[valtron_test]
async fn breadcrumb_dispatches_an_available_route_and_keeps_the_current_place_plain() {
    let (core, view) = mount(breadcrumb_fixture()).await;
    let documents = named(view.root(), "documents").unwrap();
    let (action, event) = documents.tap_action().expect("Find the Documents route");
    let response = core
        .trigger(action.into(), event)
        .await
        .expect("Activate Documents");
    let result = decode(response.expect("Read the selected route"));
    assert_eq!(
        named(result.root(), "route-result").unwrap().text(),
        Some("Selected: Documents")
    );
    assert!(named(view.root(), "current-page")
        .unwrap()
        .tap_action()
        .is_none());
}

fn collapsible_fixture(open: bool) -> Html {
    let nested = Collapsible::new(
        "repository",
        "repository-panel",
        Button::new(
            "nested-trigger",
            "Repository",
            "host:visual_fixture_open_inbox",
        ),
    )
    .render(true, true, html! { <Text>Files</Text> });
    Collapsible::new(
        "outer",
        "profile-panel",
        Button::new("outer-trigger", "Profile", "host:visual_fixture_open_inbox"),
    )
    .render(open, true, nested)
}

// WHY: A collapsed parent must keep its trigger reachable and exclude child actions.
// WHAT: The desktop can open Profile while the nested Repository control is unavailable.
#[valtron_test]
async fn collapsible_excludes_nested_actions_when_the_parent_closes() {
    let (_, expanded) = mount(collapsible_fixture(true)).await;
    assert!(named(expanded.root(), "nested-trigger")
        .unwrap()
        .tap_action()
        .is_some());
    let (_, view) = mount(collapsible_fixture(false)).await;
    assert!(named(view.root(), "outer-trigger")
        .unwrap()
        .tap_action()
        .is_some());
    assert!(named(view.root(), "nested-trigger").is_none());
}

fn dock_fixture(open: bool) -> Html {
    let mut region = DockRegion::new(
        "bottom-dock",
        Tabs::new("bottom-tabs", "terminal"),
        Button::new(
            "restore-bottom-dock",
            "Show bottom dock",
            "host:visual_fixture_open_inbox",
        ),
    );
    region.set_open(open);
    let terminal = NavigationTab::new(
        "terminal",
        Tab::new("terminal-tab", "Terminal", "host:visual_fixture_open_inbox"),
    );
    region.render(
        &[terminal],
        &[("terminal", html! { <Text id="terminal">Terminal</Text> })],
    )
}

// WHY: Closing a dock region must leave a named way to restore its selected panel.
// WHAT: The desktop keeps the bottom dock out of the active view and preserves the restore action.
#[valtron_test]
async fn dock_relays_a_restore_action_for_a_closed_region() {
    let (_, view) = mount(dock_fixture(false)).await;
    let root = view.root();
    assert!(named(root, "terminal").is_none());
    assert!(named(root, "restore-bottom-dock")
        .unwrap()
        .tap_action()
        .is_some());
    let (_, reopened) = mount(dock_fixture(true)).await;
    assert_eq!(
        named(reopened.root(), "terminal-tab")
            .unwrap()
            .tab_selected(),
        Some(true)
    );
    assert_eq!(
        named(reopened.root(), "terminal").unwrap().text(),
        Some("Terminal")
    );
}

fn grid_fixture() -> Html {
    GridLayout::new("dashboard", NonZeroUsize::MIN).render(vec![
        html! { <Text id="recent">Recent</Text> },
        html! { <Text id="activity">Activity</Text> },
    ])
}

// WHY: Reflow keeps named tiles and read-only layouts omit editing controls.
// WHAT: The one-column desktop view carries both tiles once and no resize action.
#[valtron_test]
async fn grid_layout_reflows_named_tiles_into_one_read_only_column() {
    let (_, view) = mount(grid_fixture()).await;
    let root = named(view.root(), "dashboard").unwrap();
    assert_eq!(root.axis(), Axis::Vertical);
    assert_eq!(
        root.children()
            .iter()
            .map(|tile| tile.name())
            .collect::<Vec<_>>(),
        [Some("recent"), Some("activity")]
    );
    assert!(named(root, "resize-recent").is_none());
}

fn group_box_fixture() -> Html {
    GroupBox::new("notifications", Some("Email notifications".into())).render(
        vec![html! { <Button id="product-news" on:tap={OpenInbox}>Product news</Button> }],
        None,
    )
}

// WHY: A named group identifies its purpose while its child retains its own action.
// WHAT: The desktop finds the Notifications group label and the Product news button.
#[valtron_test]
async fn group_box_labels_the_group_without_altering_its_child() {
    let (_, view) = mount(group_box_fixture()).await;
    let root = named(view.root(), "notifications").unwrap();
    assert_eq!(root.label(), Some("Email notifications"));
    let child = named(root, "product-news").unwrap();
    assert_eq!(child.label().or_else(|| child.text()), Some("Product news"));
    assert!(child.tap_action().is_some());
}

fn resizable_fixture() -> Html {
    let mut panes = Resizable::new("workspace", "left-region", 160..=500, 240).unwrap();
    assert!(panes.resize(100));
    panes.render(
        html! { <Text>Files</Text> },
        html! { <Stack id="main-region"><Text>Editor</Text></Stack> },
        false,
    )
}

// WHY: A programmatic resize uses the same lower bound as a divider.
// WHAT: The desktop sees the left region stop at its configured minimum.
#[valtron_test]
async fn resizable_clamps_requested_pane_size_and_keeps_the_other_pane() {
    let (_, view) = mount(resizable_fixture()).await;
    let root = view.root();
    assert_eq!(
        named(root, "left-region")
            .unwrap()
            .width()
            .map(|width| width.value),
        Some(160.0)
    );
    assert!(named(root, "main-region").is_some());
}

fn separator_fixture() -> Html {
    Separator::new("between", SeparatorAxis::Vertical, true).render(Some("or".into()))
}

// WHY: A labelled divider stays readable without becoming an action.
// WHAT: The desktop distinguishes the vertical dashed divider and keeps its text.
#[valtron_test]
async fn separator_preserves_the_label_without_an_activation() {
    let (_, view) = mount(separator_fixture()).await;
    let divider = named(view.root(), "between").unwrap();
    assert_eq!(
        divider.classes(),
        "separator separator-vertical separator-dashed"
    );
    assert_eq!(divider.children()[0].text(), Some("or"));
    assert!(divider.tap_action().is_none());
}

fn shell_fixture() -> Html {
    let choices = [NavigationTab::new(
        "feed",
        Tab::new("feed-tab", "Feed", "host:visual_fixture_open_inbox"),
    )];
    let mut tabs = Tabs::new("workspace-tabs", "summary");
    assert!(tabs.select(&choices, "feed"));
    assert!(!tabs.select(&choices, "feed"));
    Shell::new("shell").render(
        &tabs,
        &choices,
        &[
            ("feed", html! { <Text id="feed-content">Feed</Text> }),
            (
                "summary",
                html! { <Text id="summary-content">Summary</Text> },
            ),
        ],
    )
}

// WHY: A shell switches the active feed without duplicating its view.
// WHAT: The desktop sees one active feed and its selected named Tab.
#[valtron_test]
async fn shell_exposes_one_active_feed_and_a_selected_tab() {
    let (_, view) = mount(shell_fixture()).await;
    let root = view.root();
    assert_eq!(
        named(root, "feed-tab")
            .expect("Find the selected feed tab")
            .tab_selected(),
        Some(true)
    );
    assert_eq!(
        root.children()
            .iter()
            .filter(|node| node.name() == Some("feed-content"))
            .count(),
        1
    );
}

fn sidebar_fixture() -> Html {
    let sidebar = Sidebar::new(
        "sidebar",
        SidebarMode::Compact,
        Button::new(
            "sidebar-toggle",
            "Expand sidebar",
            "host:visual_fixture_open_inbox",
        ),
    );
    let routes = [NavigationTab::new(
        "notes",
        Tab::new("notes-route", "Notes", "host:visual_fixture_open_inbox"),
    )];
    sidebar.render(true, "notes", &routes)
}

// WHY: A compact sidebar must keep selected nested routes reachable by name.
// WHAT: The desktop receives Notes as the selected named command and a collapse control.
#[valtron_test]
async fn sidebar_compacts_while_preserving_the_selected_nested_route() {
    let (_, view) = mount(sidebar_fixture()).await;
    let root = view.root();
    let route = named(root, "notes-route").unwrap();
    assert_eq!(route.label(), Some("Notes"));
    assert_eq!(route.tab_selected(), Some(true));
    assert!(named(root, "sidebar-toggle")
        .unwrap()
        .tap_action()
        .is_some());
}

fn status_bar_fixture() -> Html {
    StatusBar::new("status-bar").render(
        Some(html! { <Text id="line">Line 5</Text> }),
        Some(html! { <Text id="saved">Saved</Text> }),
        Some(html! { <Text id="language">English</Text> }),
    )
}

// WHY: Status items keep logical relationships independently of text direction.
// WHAT: The desktop preserves the start, center, and end names and their reading order.
#[valtron_test]
async fn status_bar_keeps_named_start_center_and_end_slots() {
    let (_, view) = mount(status_bar_fixture()).await;
    let root = named(view.root(), "status-bar").unwrap();
    assert_eq!(root.axis(), Axis::Horizontal);
    assert_eq!(
        root.children()
            .iter()
            .map(|child| child.name())
            .collect::<Vec<_>>(),
        [Some("line"), Some("saved"), Some("language")]
    );
    assert_eq!(root.classes(), "status-bar status-bar-both-ends");
}

fn tabs_fixture(selected: &str) -> Html {
    let action = "host:desktop_navigation_tab_select";
    let tabs = [
        NavigationTab::new("home", Tab::new("home", "Home", action)),
        NavigationTab::new("notes", Tab::new("notes-in-overflow", "Notes", action)),
        NavigationTab::new("profile", Tab::new("profile", "Profile", action)).with_enabled(false),
    ];
    let more = Button::new("more-tabs", "More tabs", action);
    let mut strip = Tabs::new("tabs", "home");
    assert!(!strip.select(&tabs, "profile"));
    strip.select(&tabs, selected);
    strip.render(&tabs, 1, Some((&more, true)))
}

// WHY: A narrow tab list keeps the selected tab available and excludes disabled choices.
// WHAT: The desktop decodes the selected overflow action and an inactive Profile tab.
#[valtron_test]
async fn tabs_retains_the_selected_named_overflow_action() {
    let (core, view) = mount(tabs_fixture("home")).await;
    let root = view.root();
    let notes = named(root, "notes-in-overflow").unwrap();
    assert_eq!(notes.tab_selected(), Some(false));
    let (action, event) = notes.tap_action().unwrap();
    let response = core
        .trigger(action.into(), event)
        .await
        .expect("Select the overflow tab");
    let selected = decode(response.expect("Read the selected overflow tab"));
    assert_eq!(
        named(selected.root(), "notes-in-overflow")
            .unwrap()
            .tab_selected(),
        Some(true)
    );
    assert!(named(root, "profile").unwrap().tap_action().is_none());
}

fn welcome_fixture() -> Html {
    Welcome::new("welcome", "welcome-scroll")
        .render(html! { <Text id="introduction">Use the workspace</Text> })
}

// WHY: A welcome page is one named document with space to read longer content.
// WHAT: The desktop receives one scroll region and preserves its introduction text.
#[valtron_test]
async fn welcome_exposes_one_named_scrollable_introduction() {
    let (_, view) = mount(welcome_fixture()).await;
    let root = named(view.root(), "welcome").unwrap();
    let scroll = named(root, "welcome-scroll").expect("Find the scrollable introduction");
    assert_eq!(scroll.kind(), NodeKind::SCROLL);
    assert_eq!(
        named(scroll, "introduction").unwrap().text(),
        Some("Use the workspace")
    );
}

fn reveal_fixture() -> Html {
    let fields = (1..=14)
        .map(|index| {
            let id = format!("field-{index}");
            html! { <TextInput id={id} /> }
        })
        .collect();
    RevealTabFocus::new("focus-scroll").render(fields)
}

// WHY: A long form needs one stable focus target for each field in both directions.
// WHAT: The desktop frame keeps all 14 field names in traversal order inside one scroll region.
#[valtron_test]
async fn reveal_tab_focus_keeps_fourteen_named_fields_in_scroll_order() {
    let (_, view) = mount(reveal_fixture()).await;
    let root = named(view.root(), "focus-scroll").unwrap();
    assert_eq!(root.kind(), NodeKind::SCROLL);
    let expected = (1..=14)
        .map(|index| format!("field-{index}"))
        .collect::<Vec<_>>();
    let fields = root
        .children()
        .iter()
        .map(|field| field.name().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(fields, expected);

    let indexes = root
        .children()
        .iter()
        .map(|field| {
            let (region, index) = view
                .focus_reveal_target(field.id())
                .expect("Find the forward scroll target");
            assert_eq!(region.name(), Some("focus-scroll"));
            index
        })
        .collect::<Vec<_>>();
    assert_eq!(indexes, (0..14).collect::<Vec<_>>());

    let reverse = root
        .children()
        .iter()
        .rev()
        .map(|field| {
            view.focus_reveal_target(field.id())
                .expect("Find the reverse scroll target")
                .1
        })
        .collect::<Vec<_>>();
    assert_eq!(reverse, (0..14).rev().collect::<Vec<_>>());
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn breadcrumb_links_follow_logical_order_and_keep_the_last_location_current() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
    for rtl in [false, true] {
        let route = |id, label| {
            BreadcrumbItem::Route(
                Button::new(id, label, "host:desktop_navigation_open_documents"),
                true,
            )
        };
        let path = Breadcrumb::new("path", rtl)
            .with_chevrons("left.svg", "right.svg")
            .render(&[
                BreadcrumbItem::Location("home".into(), "Home".into()),
                route("documents", "Documents"),
                route("current", "Current"),
            ]);
        let (core, view) = mount(path).await;
        let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(500.), px(160.)));
        let tree = host.current_accessibility_tree().unwrap();
        assert!(
            tree.contains("Navigation") && tree.contains("ListItem"),
            "{tree}"
        );
        assert_eq!(tree.matches("Link").count(), 2, "{tree}");
        assert!(!host.focus_named("home"));
        let ids = [
            "home",
            "path-separator-0",
            "documents",
            "path-separator-1",
            "current",
        ];
        let bounds = ids.map(|id| host.named_bounds(id).unwrap());
        for pair in bounds.windows(2) {
            let gap = if rtl {
                pair[0].left() - pair[1].right()
            } else {
                pair[1].left() - pair[0].right()
            };
            assert_eq!(gap, px(6.), "Bounds {bounds:?}");
        }
        for index in [1, 3] {
            assert_eq!(bounds[index].size, size(px(14.), px(14.)));
            assert_eq!(
                host.image_source(ids[index]).as_deref(),
                Some(if rtl { "left.svg" } else { "right.svg" })
            );
        }
        assert!(host.focus_named("documents"));
        host.press_key("tab");
        assert_eq!(host.focused_name().as_deref(), Some("current"));
        host.press_key("enter");
        host.redraw();
        assert_eq!(
            host.named_text("route-result").as_deref(),
            Some("Selected: Documents")
        );
    }
}
