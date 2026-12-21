//! Check bar fills in the drawing emitted by the public component.

// The desktop exposes painted positions. Check the color and opacity in its public drawing input.
#[test]
fn chart_gradients_change_opacity_and_preserve_per_bar_color() {
    use foundation_ui::components::{
        charts::{BarFill, BarOrigin},
        visuals::{BarChart, BarValue},
    };
    use foundation_ui_wire::drawing::Drawing;
    let render = |fill| {
        let chart = BarChart::new("visits", "summary", "Visits")
            .with_style(BarOrigin::Bottom, fill, false)
            .render(&[
                BarValue::new("mon", "Monday", 4),
                BarValue::new("tue", "Tuesday", 7),
            ]);
        chart
            .children
            .iter()
            .flat_map(|child| child.attributes.iter())
            .find_map(|(key, value)| {
                (key.name() == Some("drawing"))
                    .then(|| Drawing::from_attribute(value))
                    .flatten()
            })
            .expect("Valid bar geometry")
    };
    for fill in [BarFill::Gradient, BarFill::PerBar, BarFill::Diagonal] {
        let drawing = render(fill);
        let color = |name: &str| {
            drawing
                .marks
                .iter()
                .find(|mark| mark.name == name)
                .unwrap()
                .color
        };
        assert!(color("mon-band-0") & 0xff < color("mon-band-15") & 0xff);
        assert_eq!(
            color("mon-band-1") >> 8 != color("tue-band-1") >> 8,
            matches!(fill, BarFill::PerBar)
        );
    }
}
