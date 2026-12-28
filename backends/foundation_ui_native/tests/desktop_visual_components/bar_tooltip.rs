use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    charts::{CartesianChart, ChartCategory, ChartReplayState, ChartSeries},
    visuals::{BarChart, BarValue},
};
use foundation_ui_native::desktop::{px, size, GeneratedTheme, HeadlessDesktop};
use foundation_ui_runtime::html;
use gpui::{point, Bounds, Pixels, Point};

use super::mount;

fn rgb(color: gpui::Hsla) -> u32 {
    let c = color.to_rgb();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Clamped color channels are in [0, 255]"
    )]
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    (byte(c.r) << 16) | (byte(c.g) << 8) | byte(c.b)
}

fn find_tooltip_quad(
    host: &mut HeadlessDesktop,
    initial: &[gpui::Quad],
    bg_rgb: u32,
) -> Option<Bounds<Pixels>> {
    let scale = host.scale_factor();
    let mut combined: Option<Bounds<Pixels>> = None;
    for q in host.painted_quads() {
        let Some(fill) = q.background.as_solid() else {
            continue;
        };
        if fill.a < 0.99 || rgb(fill) != bg_rgb || q.content_mask.bounds.is_empty() {
            continue;
        }
        if initial
            .iter()
            .any(|old| old.bounds == q.bounds && old.background == q.background)
        {
            continue;
        }
        let b = Bounds::new(
            point(px(q.bounds.origin.x.0 / scale), px(q.bounds.origin.y.0 / scale)),
            size(
                px(q.bounds.size.width.0 / scale),
                px(q.bounds.size.height.0 / scale),
            ),
        );
        combined = Some(combined.map_or(b, |acc| acc.union(&b)));
    }
    combined
}

fn find_swatch_quad(
    host: &mut HeadlessDesktop,
    panel: Bounds<Pixels>,
    swatch_rgb: u32,
) -> Option<Bounds<Pixels>> {
    let scale = host.scale_factor();
    let mut combined: Option<Bounds<Pixels>> = None;
    let mut max_radius = 0_f32;
    for q in host.painted_quads() {
        let Some(fill) = q.background.as_solid() else {
            continue;
        };
        if fill.a < 0.99 || rgb(fill) != swatch_rgb || q.content_mask.bounds.is_empty() {
            continue;
        }
        let b = Bounds::new(
            point(px(q.bounds.origin.x.0 / scale), px(q.bounds.origin.y.0 / scale)),
            size(
                px(q.bounds.size.width.0 / scale),
                px(q.bounds.size.height.0 / scale),
            ),
        );
        if !panel.contains(&b.center()) {
            continue;
        }
        max_radius = max_radius.max(q.corner_radii.top_left.0 / scale);
        combined = Some(combined.map_or(b, |acc| acc.union(&b)));
    }
    let swatch = combined?;
    ((swatch.size.width - px(8.)).abs() <= px(0.5)
        && (swatch.size.height - px(8.)).abs() <= px(0.5)
        && (max_radius - 3.).abs() <= 0.5)
        .then_some(swatch)
}

fn bar_fixture() -> foundation_ui_runtime::view::template_types::Html {
    let mut tree = BarChart::new("chart-bar", "chart-bar-summary", "Monthly Revenue")
        .with_bar_palette(vec![0x3b82_f6ff])
        .with_axis_maximum(100_000)
        .render(&[
            BarValue::new("chart-bar-jan", "Jan", 38_400),
            BarValue::new("chart-bar-feb", "Feb", 40_100),
        ]);
    tree.children
        .push(html! { <Text id="chart-bar-jan-tooltip">{"Jan\nRevenue 38400"}</Text> });
    tree.children
        .push(html! { <Text id="chart-bar-feb-tooltip">{"Feb\nRevenue 40100"}</Text> });
    ChartReplayState::new().animate(&mut tree);
    tree
}

fn stacked_fixture() -> foundation_ui_runtime::view::template_types::Html {
    let dates = vec![
        ChartCategory::new("Apr-1", "Apr 1"),
        ChartCategory::new("Apr-2", "Apr 2"),
    ];
    let series = [
        ChartSeries::new("chart-stacked-desktop", "Desktop", vec![222., 97.]),
        ChartSeries::new("chart-stacked-mobile", "Mobile", vec![111., 48.]),
    ];
    let mut tree = CartesianChart::new("chart-stacked", "Visitors by Device", dates)
        .with_stack_palette(vec![0x1d4e_d8ff, 0x2563_ebff])
        .stacked_bars(&series)
        .expect("Build stacked chart");
    tree.children.push(html! {
        <Text id="chart-stacked-desktop-Apr-1-tooltip">{"Apr 1\ndesktop 222\nmobile 111\ntotal 333"}</Text>
    });
    tree.children.push(html! {
        <Text id="chart-stacked-desktop-Apr-2-tooltip">{"Apr 2\ndesktop 97\nmobile 48\ntotal 145"}</Text>
    });
    if let Some(plot) = tree
        .children
        .iter_mut()
        .find(|c| c.tag.as_ref().and_then(|t| t.name()) == Some("DrawingSurface"))
    {
        plot.attributes.push((
            "class".into(),
            "session-grid column-guide device-bands".into(),
        ));
    }
    tree
}

#[valtron_test]
async fn bar_tooltip_matches_popover_style_swatch_and_cursor_placement() {
    let (_, view) = mount(bar_fixture()).await;
    let mut host = HeadlessDesktop::open(view, size(px(500.), px(320.)));
    let plot = host.named_bounds("chart-bar-plot").expect("Find bar plot");
    let initial = host.painted_quads();

    let first_cursor: Point<Pixels> = point(plot.left() + px(60.), plot.top() + px(60.));
    host.pointer_hover(first_cursor);
    host.redraw();

    assert_eq!(
        host.painted_plot_tooltip("chart-bar-plot").as_deref(),
        Some("Jan\nRevenue 38400")
    );
    let panel = find_tooltip_quad(&mut host, &initial, 0x00FF_FFFF).expect("Find light tooltip box");
    assert!(panel.size.width >= px(150.), "width {:?}", panel.size.width);
    assert!(
        (panel.left() - (first_cursor.x + px(8.))).abs() <= px(1.5),
        "left {:?} vs cursor {:?}",
        panel.left(),
        first_cursor.x
    );
    assert!(
        (panel.top() - (first_cursor.y + px(8.))).abs() <= px(1.5),
        "top {:?} vs cursor {:?}",
        panel.top(),
        first_cursor.y
    );
    assert!(
        find_swatch_quad(&mut host, panel, 0x003B_82F6).is_some(),
        "Bar tooltip must paint an 8x8 rounded-3px swatch"
    );

    let second_cursor: Point<Pixels> = point(plot.right() - px(40.), plot.bottom() - px(40.));
    host.pointer_hover(second_cursor);
    host.redraw();

    assert_eq!(
        host.painted_plot_tooltip("chart-bar-plot").as_deref(),
        Some("Feb\nRevenue 40100")
    );
    let flipped =
        find_tooltip_quad(&mut host, &initial, 0x00FF_FFFF).expect("Find flipped tooltip");
    assert!(
        (flipped.right() - (second_cursor.x - px(8.))).abs() <= px(1.5),
        "right {:?} vs cursor {:?}",
        flipped.right(),
        second_cursor.x
    );
    assert!(
        (flipped.bottom() - (second_cursor.y - px(8.))).abs() <= px(1.5),
        "bottom {:?} vs cursor {:?}",
        flipped.bottom(),
        second_cursor.y
    );
}

#[valtron_test]
async fn stacked_bar_tooltip_matches_popover_style_and_cursor_placement() {
    let (_, view) = mount(stacked_fixture()).await;
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(r#"{"device-bands":{"stack-band-limit":["30","30"]}}"#)
        .expect("Parse device-bands theme manifest");
    let mut host = HeadlessDesktop::open_with_theme(view, None, size(px(500.), px(320.)), theme);
    let plot = host
        .named_bounds("chart-stacked-plot")
        .expect("Find stacked plot");
    let initial = host.painted_quads();

    let cursor: Point<Pixels> = point(plot.left() + px(70.), plot.top() + px(60.));
    host.pointer_hover(cursor);
    host.redraw();

    assert_eq!(
        host.painted_plot_tooltip("chart-stacked-plot").as_deref(),
        Some("Apr 1\ndesktop 222\nmobile 111\ntotal 333")
    );
    let panel = find_tooltip_quad(&mut host, &initial, 0x00FF_FFFF).expect("Find stacked tooltip");
    assert!(panel.size.width >= px(150.), "width {:?}", panel.size.width);
    assert!((panel.left() - (cursor.x + px(8.))).abs() <= px(1.5));
    assert!((panel.top() - (cursor.y + px(8.))).abs() <= px(1.5));
    assert!(find_swatch_quad(&mut host, panel, 0x001D_4ED8).is_some());
    assert!(find_swatch_quad(&mut host, panel, 0x0025_63EB).is_some());
}
