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

#[cfg(feature = "desktop-headless-tests")]
struct OpenAssetFixture;

#[cfg(feature = "desktop-headless-tests")]
struct RetryAssetFixture;

#[cfg(feature = "desktop-headless-tests")]
#[foundation_ui_runtime::view_defaults(name = "desktop_open_asset_fixture")]
impl RenderPlatform for OpenAssetFixture {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(ctx, asset_fixture("damaged")).await
    }
}

#[cfg(feature = "desktop-headless-tests")]
#[foundation_ui_runtime::view_defaults(name = "desktop_retry_asset_fixture")]
impl RenderPlatform for RetryAssetFixture {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(ctx, asset_fixture("valid")).await
    }
}

#[cfg(feature = "desktop-headless-tests")]
fn asset_fixture(source: &'static str) -> Html {
    use foundation_ui::components::Picture;

    let picture = Picture::new("satellite", "Satellite image of the coast").render(source);
    let avatar = Avatar::new("portrait", "Jason Lee").render(Some("damaged".into()));
    let retry = Button::new(
        "retry-image",
        "Retry image",
        "host:desktop_retry_asset_fixture",
    )
    .render(true);
    html! { <Stack id="image-fixture">{picture}{avatar}{retry}</Stack> }
}

// WHY: A real decode failure must leave a useful alternative and permit recovery.
// WHAT: Load a corrupt registered file, read both alternatives, and retry with a valid file.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn desktop_assets_use_picture_and_avatar_fallbacks_after_decode_failure() {
    use std::{path::Path, sync::Arc};

    use foundation_ui_native::{
        desktop::{px, size, HeadlessDesktop},
        NativeCore, NativePlatform,
    };
    use foundation_ui_runtime::action::ActionRegistry;

    let context = foundation_core::env::host();
    context.store(foundation_ui_runtime::view::ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions.register(OpenAssetFixture).unwrap();
    actions.register(RetryAssetFixture).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, context, actions).build();
    let bytes = core.open_index::<OpenAssetFixture>().await.unwrap();
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).unwrap();
    let view = foundation_ui_native::desktop::DesktopView::from_frame(&frame, &limits).unwrap();
    let mut host =
        HeadlessDesktop::open_with_image_paths(view, Some(core), size(px(500.), px(600.)), |key| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"));
            let relative = match key {
                "damaged" => "tests/desktop_visual_components/corrupt.png",
                "valid" => "tests/acceptance/hello/app/public/splash.png",
                _ => return None,
            };
            Some(Arc::from(root.join(relative)))
        });
    host.redraw();
    assert_eq!(
        host.image_fallback("satellite").as_deref(),
        Some("Satellite image of the coast")
    );
    assert_eq!(host.image_fallback("portrait").as_deref(), Some("JL"));

    assert!(host.focus_named("retry-image"));
    host.press_key("enter");
    host.redraw();
    assert_eq!(host.image_source("satellite").as_deref(), Some("valid"));
    assert!(host.image_fallback("satellite").is_none());
    assert_eq!(host.image_fallback("portrait").as_deref(), Some("JL"));
}

fn inline_search_fixture() -> Html {
    use foundation_ui_wire::drawing::{DrawingCommand, DrawingMark};

    let glyph = Icon::new("search-glyph", "")
        .render_inline(vec![DrawingMark {
            name: "lens".into(),
            color: 0x2835_4BFF,
            stroke_width: 0.08,
            commands: vec![
                DrawingCommand::Move([0.25, 0.25]),
                DrawingCommand::Line([0.75, 0.75]),
            ],
        }])
        .expect("Create a valid inline vector");
    Button::new("search-action", "Search", "host:visual_fixture_open_inbox")
        .render_with_content(glyph, true)
}

// WHY: Both desktop vocabulary versions require an enabled leaf button.
// WHAT: Gate the button and glyph for each peer, then run the original named action.
#[valtron_test]
async fn inline_icon_button_preserves_the_named_text_action_for_both_vocabularies() {
    use foundation_ui_native::desktop::DesktopView;
    use foundation_ui_wire::{
        read_frame,
        writer::{write_messages, ClientCaps, FrameHeader, WriterConfig},
        Platform,
    };

    let (core, _) = mount(inline_search_fixture()).await;
    let bytes = core.open_index::<super::FixtureIndex>().await.unwrap();
    let limits = WireLimits::default();
    let frame = read_frame(&bytes, &limits).unwrap();
    let messages: Vec<_> = frame
        .kind_as_frame_message()
        .unwrap()
        .messages()
        .unwrap()
        .iter()
        .map(|message| message.unpack())
        .collect();
    for vocabulary_version in [17, 18] {
        let caps = ClientCaps {
            vocabulary_version,
            ..ClientCaps::native_current(Platform::Desktop)
        };
        let (bytes, _) = write_messages(
            messages.clone(),
            &caps,
            FrameHeader {
                stream_id: frame.stream_id(),
                sequence_id: frame.sequence_id(),
                ack: 0,
            },
            &WriterConfig::default(),
        )
        .unwrap();
        let gated = OwnedFrame::new(bytes, &limits).unwrap();
        let view = DesktopView::from_frame(&gated, &limits).unwrap();
        let button = named(view.root(), "search-action").unwrap();
        assert!(
            button.children().is_empty(),
            "Vocabulary {vocabulary_version}"
        );
        assert_eq!(button.text(), Some("Search"));
        assert_eq!(button.label(), Some("Search"));
        let glyph = named(view.root(), "search-glyph").unwrap();
        let kind = if vocabulary_version == 18 {
            NodeKind::DRAWING_SURFACE
        } else {
            NodeKind::STACK
        };
        assert_eq!(glyph.kind(), kind);
        let (action, event) = button.tap_action().unwrap();
        let result = core.trigger(action.into(), event).await.unwrap().unwrap();
        let frame = OwnedFrame::new(result, &limits).unwrap();
        let result = DesktopView::from_frame(&frame, &limits).unwrap();
        assert_eq!(
            named(result.root(), "inbox-result").unwrap().text(),
            Some("Inbox open")
        );
    }
}

// WHY: An inline glyph can be the entire visible content of an action.
// WHAT: Paint the vector and activate the named Search button through the desktop host.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn inline_icon_paints_inside_an_accessibly_named_desktop_button() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

    let (core, view) = mount(inline_search_fixture()).await;
    let button = named(view.root(), "search-action").unwrap();
    assert_eq!(button.label(), Some("Search"));
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(360.), px(180.)));
    assert!(host.plot_mark_points("search-glyph", "lens").is_some());
    let glyph = host.named_bounds("search-glyph").unwrap();
    let button = host.named_bounds("search-action").unwrap();
    assert!(button.contains(&glyph.center()));
    assert!(host.focus_named("search-action"));
    host.press_key("enter");
    assert_eq!(
        host.named_text("inbox-result").as_deref(),
        Some("Inbox open")
    );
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

fn description_fixture(vertical: bool) -> Html {
    let columns = NonZeroUsize::new(3).unwrap();
    DescriptionList::new("description-list", columns)
        .with_appearance(vertical, true)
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
    let (_, view) = mount(description_fixture(true)).await;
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

// WHY: Adjacent description words need a readable gap in either orientation.
// WHAT: Read the spacing of the same named native value pair in both layouts.
#[valtron_test]
async fn description_list_separates_each_label_and_value() {
    for (vertical, spacing) in [(false, 8.), (true, 4.)] {
        let (_, view) = mount(description_fixture(vertical)).await;
        let pair = named(view.root(), "owner-pair").unwrap();
        assert_eq!(pair.spacing().map(|length| length.value), Some(spacing));
        assert_eq!(pair.children()[0].text(), Some("Owner"));
        assert_eq!(pair.children()[1].text(), Some("Research group"));
    }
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

// WHY: A chart value update must reach both the painted mark and its readable summary.
// WHAT: The signed bars share zero. An action changes one radar series and its summary.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn charts_paint_signed_bars_and_update_radar_through_the_desktop_host() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

    let (core, view) = mount(chart_fixture(7)).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(500.), px(720.)));
    let adjustment = host
        .plot_mark_points("chart-plot", "chart-adjustment")
        .expect("Paint the negative adjustment");
    let monday = host
        .plot_mark_points("chart-plot", "chart-monday")
        .expect("Paint the positive value");
    assert_eq!(adjustment.len(), 4);
    assert_eq!(monday.len(), 4);
    let zero = adjustment.iter().map(|point| point.x).max().unwrap();
    assert_eq!(zero, monday.iter().map(|point| point.x).min().unwrap());
    assert!(adjustment.iter().any(|point| point.x < zero));
    assert!(monday.iter().any(|point| point.x > zero));

    let current = host
        .plot_mark_points("radar-plot", "current")
        .expect("Paint the current radar series");
    let prior = host
        .plot_mark_points("radar-plot", "prior")
        .expect("Paint the prior radar series");
    assert_eq!(current.len(), 3);
    assert_eq!(prior.len(), 3);
    assert!(host
        .named_text("radar-summary")
        .unwrap()
        .contains("Tuesday: 7"));
    assert!(host.focus_named("update-visits"));
    host.press_key("enter");

    let updated = host.plot_mark_points("radar-plot", "current").unwrap();
    assert_eq!(updated[0], current[0]);
    assert!(updated[1].x > current[1].x);
    assert_eq!(updated[2], current[2]);
    assert_eq!(host.plot_mark_points("radar-plot", "prior"), Some(prior));
    assert!(host
        .named_text("radar-summary")
        .unwrap()
        .contains("Tuesday: 9"));
    assert_eq!(
        host.named_text("current-tuesday").as_deref(),
        Some("Tuesday: 9")
    );
    assert_eq!(
        host.named_text("prior-tuesday").as_deref(),
        Some("Tuesday: 5")
    );
}

// WHY: Each chart family needs the same verified desktop paint path.
// WHAT: The desktop paints at least one named mark from each public chart family.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn chart_families_paint_their_named_marks_on_the_desktop() {
    use foundation_ui::components::charts::{
        Candle, CandlestickChart, CartesianChart, ChartCategory, ChartSeries, LineShape, PieChart,
        PieSlice, SankeyChart, SankeyLink, SankeyNode,
    };
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

    let days = || {
        vec![
            ChartCategory::new("mon", "Monday"),
            ChartCategory::new("tue", "Tuesday"),
        ]
    };
    let line = CartesianChart::new("line", "Traffic", days())
        .line(
            &[ChartSeries::new("line-current", "Current", vec![4., 7.])],
            LineShape::Stepped,
        )
        .unwrap();
    let area = CartesianChart::new("area", "Traffic", days())
        .area(
            &[ChartSeries::new("area-current", "Current", vec![4., 7.])],
            true,
        )
        .unwrap();
    let stacked = CartesianChart::new("stacked", "Traffic", days())
        .stacked_bars(&[ChartSeries::new("stack-current", "Current", vec![4., -7.])])
        .unwrap();
    let pie = PieChart::new("pie", "Sources")
        .with_inner_radius(0.5)
        .unwrap()
        .render(&[
            PieSlice::new("direct", "Direct", 1.),
            PieSlice::new("referred", "Referred", 3.),
        ])
        .unwrap();
    let candles = CandlestickChart::new("candles", "Prices")
        .render(&[Candle::new("period", "Monday", 3., 9., 1., 7.).unwrap()])
        .unwrap();
    let sankey = SankeyChart::new("flows", "Traffic")
        .render(
            &[
                SankeyNode::new("inbound", "Inbound"),
                SankeyNode::new("outbound", "Outbound"),
            ],
            &[SankeyLink::new("transfer", "inbound", "outbound", 6.)],
        )
        .unwrap();
    let (_, view) = mount(
        html! { <Stack id="chart-families">{line}{area}{stacked}{pie}{candles}{sankey}</Stack> },
    )
    .await;
    let host = HeadlessDesktop::open(view, size(px(640.), px(2200.)));
    for (plot, mark) in [
        ("line-plot", "line-current"),
        ("area-plot", "area-current"),
        ("stacked-plot", "stack-current-tue"),
        ("pie-plot", "direct"),
        ("candles-plot", "period-wick"),
        ("flows-plot", "transfer"),
    ] {
        assert!(
            host.plot_mark_points(plot, mark).is_some(),
            "Paint {mark} in {plot}"
        );
    }
}

// WHY: Pointer and keyboard input must reach the same readable chart datum.
// WHAT: Hover selects a bar. The arrows reach the same guide, and Escape clears it.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn chart_guides_use_the_same_named_value_for_pointer_and_keyboard() {
    use foundation_ui_native::desktop::{point, px, size, HeadlessDesktop};

    let (_, view) = mount(chart_fixture(7)).await;
    let mut host = HeadlessDesktop::open(view, size(px(500.), px(720.)));
    let points = host
        .plot_mark_points("chart-plot", "chart-tuesday")
        .unwrap();
    let center = point(
        (points[0].x + points[2].x) * 0.5,
        (points[0].y + points[2].y) * 0.5,
    );
    host.pointer_hover(center);
    let pointer_guide = host
        .plot_mark_points("chart-plot", "$guide")
        .expect("Paint a guide for Tuesday");
    assert_eq!(pointer_guide.len(), 1);
    assert!((pointer_guide[0].x - center.x).abs() <= px(0.01));
    assert!((pointer_guide[0].y - center.y).abs() <= px(0.01));
    assert_eq!(
        host.plot_guide_label("chart-plot").as_deref(),
        Some("Tuesday: 7")
    );
    assert!(host.focus_named("chart-plot"));
    host.press_key("left");
    assert_ne!(
        host.plot_mark_points("chart-plot", "$guide"),
        Some(pointer_guide.clone())
    );
    host.press_key("right");
    assert_eq!(
        host.plot_mark_points("chart-plot", "$guide"),
        Some(pointer_guide)
    );
    assert_eq!(
        host.plot_guide_label("chart-plot").as_deref(),
        Some("Tuesday: 7")
    );
    host.press_key("escape");
    assert!(host.plot_mark_points("chart-plot", "$guide").is_none());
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
        Some("Visits by day. Monday: 4. Tuesday: 9. Wednesday: 5. Adjustment: -3")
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
