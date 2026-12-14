use std::num::{NonZeroU32, NonZeroUsize};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::visuals::{
    Avatar, AvatarGroup, BarChart, BarValue, DescriptionEntry, DescriptionList, Icon, Marker,
    RadarAxis, RadarChart, RadarSeries,
};
use foundation_ui::components::Button;
use foundation_ui_runtime::{
    action::{ActionResult, Context, Interaction},
    html,
    view::{index_content, template_types::Html, RenderPlatform},
};
use foundation_ui_wire::{NodeKind, OwnedFrame, WireLimits};

use super::{mount, named};

pub(super) struct ChartUpdate;

#[foundation_ui_runtime::view_defaults(name = "desktop_chart_fixture_update")]
impl RenderPlatform for ChartUpdate {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(ctx, chart_fixture(9)).await
    }
}

fn avatar_fixture() -> Html {
    AvatarGroup::new("avatars", NonZeroUsize::new(2).unwrap())
        .with_overflow("avatar-overflow")
        .render(&[
            (Avatar::new("jason", "Jason Lee"), None),
            (
                Avatar::new("ava", "Ava Morgan"),
                Some("avatars/ava.png".into()),
            ),
            (Avatar::new("sam", "Sam King"), None),
        ])
}

// WHY: An unavailable portrait should leave the person's name and fallback readable.
// WHAT: The desktop keeps JL as the fallback and reports the size of the collapsed group.
#[valtron_test]
async fn avatar_uses_initials_and_limits_a_group_without_losing_names() {
    let (_, view) = mount(avatar_fixture()).await;
    let root = view.root();
    let jason = named(root, "jason").unwrap();
    assert_eq!(jason.label(), Some("Jason Lee"));
    assert_eq!(jason.text(), Some("JL"));
    assert_eq!(named(root, "avatar-overflow").unwrap().text(), Some("+1"));
    assert!(named(root, "sam").is_none());
}

fn icon_fixture(source: &'static str) -> Html {
    let glyph = Icon::new("search-glyph", "Search symbol").render(source);
    let search =
        Button::new("search-action", "Search", "host:visual_fixture_open_inbox").render(true);
    html! { <Stack id="search">
        {glyph}{search}
    </Stack> }
}

// WHY: An icon adds a glyph while the enclosing action keeps its accessible name.
// WHAT: The desktop resolves the named source and exposes the separate Search action.
#[valtron_test]
async fn icon_keeps_the_named_action_when_the_glyph_changes() {
    let (_, view) = mount(icon_fixture("icons/search.svg")).await;
    let root = view.root();
    let icon = named(root, "search-glyph").expect("Find the glyph");
    assert_eq!(icon.kind(), NodeKind::IMAGE);
    assert_eq!(icon.image_source(), Some("icons/search.svg"));
    let button = named(root, "search-action").unwrap();
    assert_eq!(button.label(), Some("Search"));
    let (reference, _) = button.tap_action().unwrap();
    let (_, changed) = mount(icon_fixture("icons/search-filled.svg")).await;
    assert_eq!(
        named(changed.root(), "search-glyph")
            .unwrap()
            .image_source(),
        Some("icons/search-filled.svg")
    );
    let changed_button = named(changed.root(), "search-action").unwrap();
    assert_eq!(changed_button.label(), Some("Search"));
    assert_eq!(changed_button.tap_action().unwrap().0, reference);
}

fn description_fixture() -> Html {
    let columns = NonZeroUsize::new(3).unwrap();
    DescriptionList::new("description-list", columns)
        .with_appearance(true, true)
        .render(&[
            DescriptionEntry::Pair {
                name: "owner-pair".into(),
                label: "Owner".into(),
                value: "Research group".into(),
                span: columns,
            },
            DescriptionEntry::Separator(
                html! { <Text id="description-divider">File details</Text> },
            ),
            DescriptionEntry::Pair {
                name: "size-pair".into(),
                label: "Size".into(),
                value: "3 MB".into(),
                span: NonZeroUsize::MIN,
            },
        ])
}

// WHY: Layout changes must keep each description label with its value.
// WHAT: The desktop reads the same pairs in order and begins a new row after a separator.
#[valtron_test]
async fn description_list_preserves_named_pairs_and_separator_order() {
    let (_, view) = mount(description_fixture()).await;
    let root = named(view.root(), "description-list").unwrap();
    let [first, separator, second] = root.children() else {
        panic!("Expected a first row, separator and second row");
    };
    assert_eq!(first.children()[0].name(), Some("owner-pair"));
    assert_eq!(separator.name(), Some("description-divider"));
    let size = &second.children()[0];
    assert_eq!(size.name(), Some("size-pair"));
    assert_eq!(size.children()[0].text(), Some("Size"));
    assert_eq!(size.children()[1].text(), Some("3 MB"));
}

fn marker_fixture() -> Html {
    let icon = Icon::new("marker-icon", "Download").render("icons/download.svg");
    Marker::new("loading-marker", "marker-status").render(
        "Downloading",
        Some(icon),
        Some(html! { <Text id="marker-spinner">Loading</Text> }),
    )
}

// WHY: A loading marker needs its status text even when a caller supplies the icon.
// WHAT: The desktop receives the status and caller icon with no extra spinner.
#[valtron_test]
async fn marker_keeps_its_status_and_uses_only_the_supplied_icon() {
    let (_, view) = mount(marker_fixture()).await;
    let root = named(view.root(), "loading-marker").unwrap();
    assert_eq!(
        named(root, "marker-status")
            .expect("Find the loading status")
            .text(),
        Some("Downloading")
    );
    assert_eq!(
        named(root, "marker-icon").unwrap().image_source(),
        Some("icons/download.svg")
    );
    assert!(named(root, "marker-spinner").is_none());
}

fn chart_fixture(tuesday: u32) -> Html {
    let bars = BarChart::new("chart", "chart-summary", "Visits by day").render(&[
        BarValue::new("chart-monday", "Monday", 4),
        BarValue::new("chart-tuesday", "Tuesday", i64::from(tuesday)),
        BarValue::new("chart-wednesday", "Wednesday", 5),
        BarValue::new("chart-adjustment", "Adjustment", -3),
    ]);
    let maximum = NonZeroU32::new(10).unwrap();
    let radar = RadarChart::new(
        "radar",
        vec![
            RadarAxis::new("monday", "Monday", [0.0, -1.0], maximum).unwrap(),
            RadarAxis::new("tuesday", "Tuesday", [1.0, 0.0], maximum).unwrap(),
            RadarAxis::new("wednesday", "Wednesday", [-1.0, 0.0], maximum).unwrap(),
        ],
    );
    let current = RadarSeries::new("current", "Current", vec![4, tuesday, 5]);
    let prior = RadarSeries::new("prior", "Prior", vec![3, 5, 4]);
    assert_eq!(
        radar.vertices(&current)[1],
        [f64::from(tuesday) / 10.0, 0.0]
    );
    assert_eq!(radar.vertices(&prior)[1], [0.5, 0.0]);
    let radar = radar.render(&[current, prior]);
    html! { <Stack id="charts">
        {bars}{radar}
        <Button id="update-visits" on:tap={ChartUpdate}>Increase Tuesday visits</Button>
    </Stack> }
}

// WHY: A chart needs readable values for people who do not hover over the plot.
// WHAT: The desktop receives a named summary and a value for the changed series point.
#[valtron_test]
async fn chart_exposes_the_updated_series_value_without_hover() {
    let (core, before) = mount(chart_fixture(7)).await;
    assert_eq!(
        named(before.root(), "chart-tuesday").unwrap().text(),
        Some("Tuesday: 7")
    );
    assert_eq!(
        named(before.root(), "current-tuesday").unwrap().text(),
        Some("Tuesday: 7")
    );
    let update = named(before.root(), "update-visits").unwrap();
    let (action, event) = update.tap_action().unwrap();
    let bytes = core.trigger(action.into(), event).await.unwrap().unwrap();
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).unwrap();
    let view = foundation_ui_native::desktop::DesktopView::from_frame(&frame, &limits).unwrap();
    let root = named(view.root(), "chart").unwrap();
    assert_eq!(
        named(root, "chart-summary")
            .expect("Find the data summary")
            .text(),
        Some("Visits by day")
    );
    assert_eq!(
        named(root, "chart-tuesday").unwrap().text(),
        Some("Tuesday: 9")
    );
    assert_eq!(
        named(view.root(), "current-tuesday").unwrap().text(),
        Some("Tuesday: 9")
    );
    assert_eq!(
        named(view.root(), "prior-tuesday").unwrap().text(),
        Some("Tuesday: 5")
    );

    let bar_geometry = |name| {
        let row = root
            .children()
            .iter()
            .find(|row| row.children().first().and_then(|child| child.name()) == Some(name))
            .unwrap();
        let [_, track] = row.children() else {
            panic!("Expected the value and bar track");
        };
        let [inset, bar] = track.children() else {
            panic!("Expected the bar offset and width");
        };
        (inset.width().unwrap().value, bar.width().unwrap().value)
    };
    assert_eq!(bar_geometry("chart-adjustment"), (0.0, 25.0));
    assert_eq!(bar_geometry("chart-tuesday"), (25.0, 75.0));
}
