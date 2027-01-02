//! Verify `Shimmer` and `ShimmerStyle` classes, timing, colors, playback, and accessibility.

use foundation_ui::components::overlays::{
    Shimmer, ShimmerColor, ShimmerDirection, ShimmerSpread, ShimmerStyle, ShimmerVariant,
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

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn node_text(node: &Html) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

#[test]
fn shimmer_default_style_and_initial_static_render() {
    let style = ShimmerStyle::new();
    assert_eq!(style.duration_ms(), 2000);
    assert_eq!(style.color(), ShimmerColor::Automatic);
    assert_eq!(style.spread(), ShimmerSpread::Relative(0.30));
    assert_eq!(style.direction(), ShimmerDirection::Forward);
    assert_eq!(style.variant(), ShimmerVariant::GpuiKit);
    assert!(!style.is_once());

    let shimmer = Shimmer::new("status-loading", "Thinking…");
    assert!(!shimmer.is_running());
    assert!(!shimmer.is_reduced_motion());
    assert_eq!(shimmer.replay_count(), 0);
    assert_eq!(shimmer.style(), style);

    let html = shimmer.render();
    assert_eq!(attr(&html, "id"), Some("status-loading"));
    assert_eq!(attr(&html, "a11y_label"), Some("Thinking…"));
    assert_eq!(node_text(&html), "Thinking…");
    assert_eq!(
        attr(&html, "class"),
        Some(
            "shimmer shimmer-static shimmer-color-auto shimmer-spread-rel-300 shimmer-forward shimmer-duration-ms-2000"
        )
    );
    assert_eq!(attr(&html, "ewe:on:tap"), None);
}

#[test]
fn shimmer_style_builders_and_colors_emit_expected_classes() {
    let primary = Shimmer::new("shimmer-primary", "Primary highlight")
        .with_color(ShimmerColor::Primary)
        .with_duration_ms(1000)
        .with_spread(ShimmerSpread::Relative(0.42))
        .with_direction(ShimmerDirection::Reverse)
        .with_variant(ShimmerVariant::ClassicGradient)
        .with_running(true)
        .render();

    assert!(has_class(&primary, "shimmer"));
    assert!(has_class(&primary, "shimmer-running"));
    assert!(has_class(&primary, "shimmer-color-primary"));
    assert!(has_class(&primary, "shimmer-spread-rel-420"));
    assert!(has_class(&primary, "shimmer-reverse"));
    assert!(has_class(&primary, "shimmer-duration-ms-1000"));
    assert!(has_class(&primary, "shimmer-gradient"));

    let success = Shimmer::new("shimmer-success", "Success highlight")
        .with_color(ShimmerColor::Success)
        .with_spread(ShimmerSpread::Pixels(48.0))
        .render();
    assert!(has_class(&success, "shimmer-color-success"));
    assert!(has_class(&success, "shimmer-spread-px-48"));
    assert!(!has_class(&success, "shimmer-gradient"));

    let custom = Shimmer::new("shimmer-custom", "Custom color")
        .with_color(ShimmerColor::Custom(0x1122_33ff))
        .with_spread(ShimmerSpread::Relative(2.0))
        .render();
    assert!(has_class(&custom, "shimmer-color-hex-112233ff"));
    assert!(has_class(&custom, "shimmer-spread-rel-1000"));

    let clamped = Shimmer::new("shimmer-clamped", "Clamped spread")
        .with_spread(ShimmerSpread::Pixels(-12.0))
        .render();
    assert!(has_class(&clamped, "shimmer-spread-px-0"));
}

#[test]
fn shimmer_running_replay_restart_and_finish_lifecycle() {
    let mut shimmer = Shimmer::new("one-shot", "Single sweep")
        .with_once(true)
        .with_replay_count(0);

    let initial = shimmer.render();
    assert!(has_class(&initial, "shimmer-static"));
    assert!(has_class(&initial, "shimmer-once"));
    assert!(has_class(&initial, "shimmer-gen-0"));

    assert!(shimmer.replay());
    assert!(shimmer.is_running());
    assert_eq!(shimmer.replay_count(), 0);
    assert!(!shimmer.replay());

    shimmer.finish();
    assert!(!shimmer.is_running());

    assert!(shimmer.restart());
    assert!(shimmer.is_running());
    assert_eq!(shimmer.replay_count(), 1);

    let after_restart = shimmer.render();
    assert!(has_class(&after_restart, "shimmer-running"));
    assert!(has_class(&after_restart, "shimmer-once"));
    assert!(has_class(&after_restart, "shimmer-gen-1"));
}

#[test]
fn shimmer_reduced_motion_halts_playback_and_blocks_restart() {
    let mut shimmer = Shimmer::new("motion-guarded", "Searching…").with_running(true);
    assert!(shimmer.is_running());

    shimmer.set_reduced_motion(true);
    assert!(shimmer.is_reduced_motion());
    assert!(!shimmer.is_running());
    assert!(!shimmer.replay());
    assert!(!shimmer.restart());
    assert_eq!(shimmer.replay_count(), 0);

    let still = shimmer.clone().with_running(true).render();
    assert!(has_class(&still, "shimmer-static"));
    assert!(!has_class(&still, "shimmer-running"));

    shimmer.set_reduced_motion(false);
    assert!(shimmer.restart());
    assert!(shimmer.is_running());
    assert_eq!(shimmer.replay_count(), 1);
}

#[test]
fn shimmer_utility_classes_and_reusable_style_sharing() {
    let shared = ShimmerStyle::new()
        .with_duration_ms(3000)
        .with_color(ShimmerColor::Primary)
        .with_spread(ShimmerSpread::Relative(0.42));

    let first = Shimmer::new("reusable-0", "Analyzing source files…")
        .with_style(shared)
        .with_running(true)
        .with_utility_classes("kit-shimmer-row static-preview")
        .render();
    let second = Shimmer::new("reusable-1", "Preparing a response…")
        .with_style(shared)
        .with_running(true)
        .with_utility_classes("")
        .render();

    assert!(has_class(&first, "shimmer-duration-ms-3000"));
    assert!(has_class(&first, "shimmer-color-primary"));
    assert!(has_class(&first, "shimmer-spread-rel-420"));
    assert!(has_class(&first, "kit-shimmer-row"));
    assert!(has_class(&first, "static-preview"));

    assert_eq!(
        attr(&second, "class"),
        Some(
            "shimmer shimmer-running shimmer-color-primary shimmer-spread-rel-420 shimmer-forward shimmer-duration-ms-3000"
        )
    );
}

#[test]
fn shimmer_preserves_direction_neutral_text_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let label = Shimmer::new("dir-shimmer", "Loading item")
            .with_running(true)
            .render();
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(label);

        assert_eq!(attr(&container, "dir"), Some(dir));
        assert_eq!(container.children.len(), 1);
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-shimmer"));
        assert_eq!(attr(child, "dir"), None);
        assert!(has_class(child, "shimmer"));
        assert!(has_class(child, "shimmer-running"));
    }
}
