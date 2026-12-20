use foundation_ui::components::charts::{
    Candle, CandlestickChart, CartesianChart, ChartCategory, ChartSeries, LineShape, PieChart,
    PieSlice, SankeyChart, SankeyLink, SankeyNode,
};
use foundation_ui_traits::{
    drawing::{Drawing, DrawingCommand},
    Html,
};

fn drawing(chart: &Html) -> Drawing {
    chart
        .children
        .iter()
        .find_map(|node| {
            node.attributes.iter().find_map(|(key, data)| {
                (key.name() == Some("drawing"))
                    .then(|| Drawing::from_attribute(data))
                    .flatten()
            })
        })
        .expect("Find verified chart geometry")
}

fn summary_contains(chart: &Html, text: &str) -> bool {
    let Some(summary) = chart.children.first() else {
        return false;
    };
    summary
        .children
        .iter()
        .filter_map(|child| child.text.as_deref())
        .collect::<String>()
        .contains(text)
}

fn cartesian() -> (CartesianChart, [ChartSeries; 2]) {
    (
        CartesianChart::new(
            "traffic",
            "Traffic",
            vec![
                ChartCategory::new("monday", "Monday"),
                ChartCategory::new("tuesday", "Tuesday"),
                ChartCategory::new("wednesday", "Wednesday"),
            ],
        ),
        [
            ChartSeries::new("current", "Current", vec![4., 9., 5.]),
            ChartSeries::new("prior", "Prior", vec![3., 5., 4.]),
        ],
    )
}

#[test]
fn straight_and_stepped_lines_draw_the_same_values_with_different_segments() {
    let (chart, series) = cartesian();
    let straight = chart.line(&series, LineShape::Straight).unwrap();
    let steps = chart.line(&series, LineShape::Stepped).unwrap();
    let base = drawing(&straight);
    assert_eq!(
        base.marks
            .iter()
            .filter(|mark| mark.stroke_width > 0.0)
            .count(),
        2
    );
    let stepped = drawing(&steps);
    assert_eq!(base.marks[0].commands.len(), 3);
    assert_eq!(stepped.marks[0].commands.len(), 5);
    let [DrawingCommand::Move([_, first_y]), DrawingCommand::Line([step_x, step_y]), DrawingCommand::Line([second_x, second_y]), ..] =
        stepped.marks[0].commands.as_slice()
    else {
        panic!("Draw the stepped path");
    };
    assert_eq!(first_y, step_y);
    assert_eq!(step_x, second_x);
    assert_ne!(step_y, second_y);
    assert!(summary_contains(&steps, "Tuesday: 9"));
}

#[test]
fn stacked_areas_and_bars_use_the_preceding_series_boundary() {
    let (chart, series) = cartesian();
    let areas = chart.area(&series, true).unwrap();
    let marks = drawing(&areas).marks;
    let first = &marks[0].commands;
    let second = &marks[1].commands;
    assert_eq!(first.len(), 7);
    assert_eq!(first[1], second[4]);
    assert_eq!(second.last(), Some(&DrawingCommand::Close));
    assert!(summary_contains(&areas, "Prior"));

    let bars = chart.stacked_bars(&series).unwrap();
    let marks = drawing(&bars).marks;
    let first = marks
        .iter()
        .find(|mark| mark.name == "current-tuesday")
        .unwrap();
    let second = marks
        .iter()
        .find(|mark| mark.name == "prior-tuesday")
        .unwrap();
    let (DrawingCommand::Line([_, top]), DrawingCommand::Move([_, baseline])) =
        (first.commands[2], second.commands[0])
    else {
        panic!("Draw the stacked bars");
    };
    assert_eq!(top, baseline);
}

#[test]
fn pie_and_donut_draw_proportional_sectors_and_keep_the_slice_values() {
    let slices = [
        PieSlice::new("direct", "Direct", 1.),
        PieSlice::new("referral", "Referral", 3.),
    ];
    let pie = PieChart::new("visits", "Sources");
    let solid = pie.render(&slices).unwrap();
    let ring = pie.with_inner_radius(0.5).unwrap().render(&slices).unwrap();
    let solid_marks = drawing(&solid).marks;
    let ring_marks = drawing(&ring).marks;
    assert_eq!(solid_marks.len(), 2);
    assert_eq!(ring_marks.len(), 2);
    assert!(solid_marks[0]
        .commands
        .contains(&DrawingCommand::Line([0.5, 0.5])));
    assert!(!ring_marks[0]
        .commands
        .contains(&DrawingCommand::Line([0.5, 0.5])));
    assert!(ring_marks[1].commands.len() > ring_marks[0].commands.len());
    assert!(summary_contains(&ring, "Referral: 3"));
}

#[test]
fn candlestick_draws_a_wick_and_body_and_reports_all_four_values() {
    assert!(Candle::new("bad", "Bad", 4., 3., 1., 2.).is_none());
    let candle = Candle::new("monday", "Monday", 3., 9., 1., 7.).unwrap();
    let chart = CandlestickChart::new("price", "Price")
        .render(&[candle])
        .unwrap();
    let marks = drawing(&chart).marks;
    assert!(marks
        .iter()
        .any(|mark| mark.name == "monday-wick" && mark.stroke_width > 0.));
    assert!(marks
        .iter()
        .any(|mark| mark.name == "monday" && mark.stroke_width == 0.));
    assert!(summary_contains(&chart, "Open 3, High 9, Low 1, Close 7"));
}

#[test]
fn sankey_emits_named_nodes_and_weighted_links_and_rejects_cycles() {
    let nodes = [
        SankeyNode::new("source", "Source"),
        SankeyNode::new("target", "Target"),
    ];
    let link = SankeyLink::new("flow", "source", "target", 4.);
    let chart = SankeyChart::new("distribution", "Distribution");
    let output = chart.render(&nodes, std::slice::from_ref(&link)).unwrap();
    let drawing = drawing(&output);
    assert_eq!(
        drawing
            .marks
            .iter()
            .map(|mark| mark.name.as_str())
            .collect::<Vec<_>>(),
        ["flow", "source", "target"]
    );
    assert!(drawing.marks[0]
        .commands
        .iter()
        .any(|command| matches!(command, DrawingCommand::Cubic(..))));
    assert!(summary_contains(&output, "Source to Target: 4"));
    let back = SankeyLink::new("back", "target", "source", 1.);
    assert!(chart.render(&nodes, &[link, back]).is_none());
}
