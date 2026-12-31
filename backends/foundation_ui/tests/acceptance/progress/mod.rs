//! Verify `Progress`, `ProgressFormat`, and `ProgressRing` rendering without a platform host.

use foundation_ui::components::overlays::{Progress, ProgressFormat, ProgressRing};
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

fn text_of(node: &Html) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

#[test]
fn new_progress_is_indeterminate_and_renders_label_for_both_formats() {
    let progress = Progress::new("upload-status", "Calculating…");
    assert_eq!(progress.percent(), None);

    let linear = progress.render(ProgressFormat::Linear);
    assert_eq!(linear.tag.as_ref().and_then(|t| t.name()), Some("Text"));
    assert_eq!(attr(&linear, "id"), Some("upload-status"));
    assert_eq!(attr(&linear, "a11y_label"), Some("Calculating…"));
    assert_eq!(attr(&linear, "class"), Some("progress progress-linear"));
    assert_eq!(text_of(&linear), "Calculating…");

    let radial = progress.render(ProgressFormat::Radial);
    assert_eq!(radial.tag.as_ref().and_then(|t| t.name()), Some("Text"));
    assert_eq!(attr(&radial, "id"), Some("upload-status"));
    assert_eq!(attr(&radial, "a11y_label"), Some("Calculating…"));
    assert_eq!(attr(&radial, "class"), Some("progress progress-radial"));
    assert_eq!(text_of(&radial), "Calculating…");
}

#[test]
fn value_updates_scale_clamp_and_report_changes() {
    let mut progress = Progress::new("upload-progress", "Sample upload");

    // Zero total is ignored and keeps the indeterminate state.
    assert!(!progress.update(50, 0));
    assert_eq!(progress.percent(), None);

    assert!(progress.update(0, 100));
    assert_eq!(progress.percent(), Some(0));
    assert_eq!(text_of(&progress.render(ProgressFormat::Linear)), "0%");

    // Same percentage reports no change.
    assert!(!progress.update(0, 100));

    assert!(progress.update(25, 100));
    assert_eq!(progress.percent(), Some(25));
    assert_eq!(text_of(&progress.render(ProgressFormat::Linear)), "25%");
    assert_eq!(text_of(&progress.render(ProgressFormat::Radial)), "25%");

    assert!(progress.update(75, 100));
    assert_eq!(progress.percent(), Some(75));

    // Values above total clamp to 100%.
    assert!(progress.update(250, 100));
    assert_eq!(progress.percent(), Some(100));
    assert_eq!(text_of(&progress.render(ProgressFormat::Linear)), "100%");

    // Large u64 values scale without overflow.
    let large = Progress::new("large-transfer", "Transfer").with_value(u64::MAX / 2, u64::MAX);
    assert_eq!(large.percent(), Some(49));
}

#[test]
fn cancel_discards_percentage_and_blocks_future_updates() {
    let mut progress = Progress::new("cancel-progress", "Sample upload").with_value(60, 100);
    assert_eq!(progress.percent(), Some(60));

    progress.cancel();
    assert_eq!(progress.percent(), None);
    assert_eq!(
        text_of(&progress.render(ProgressFormat::Linear)),
        "Cancelled"
    );
    assert_eq!(
        text_of(&progress.render(ProgressFormat::Radial)),
        "Cancelled"
    );

    // Updates after cancellation are rejected.
    assert!(!progress.update(80, 100));
    assert_eq!(progress.percent(), None);
}

#[test]
fn render_track_emits_linear_and_radial_drawing_surfaces() {
    let empty = Progress::new("p-empty", "Upload").with_value(0, 100);
    let empty_bar = empty.render_track("progress-bar", ProgressFormat::Linear);
    assert_eq!(
        empty_bar.tag.as_ref().and_then(|t| t.name()),
        Some("DrawingSurface")
    );
    assert_eq!(attr(&empty_bar, "id"), Some("progress-bar"));
    assert_eq!(attr(&empty_bar, "width"), Some("100%"));
    assert_eq!(attr(&empty_bar, "height"), Some("8"));
    assert_eq!(
        attr(&empty_bar, "class"),
        Some("icon progress-track progress-linear")
    );
    let empty_drawing = attr(&empty_bar, "drawing").expect("Linear drawing attribute");
    assert!(empty_drawing.contains("track"));
    assert!(!empty_drawing.contains("fill"));

    let quarter = Progress::new("p-quarter", "Upload").with_value(25, 100);
    let bar = quarter.render_track("progress-bar", ProgressFormat::Linear);
    let bar_drawing = attr(&bar, "drawing").expect("Quarter linear drawing attribute");
    assert!(bar_drawing.contains("track"));
    assert!(bar_drawing.contains("fill"));

    let ring = quarter.render_track("progress-ring", ProgressFormat::Radial);
    assert_eq!(
        ring.tag.as_ref().and_then(|t| t.name()),
        Some("DrawingSurface")
    );
    assert_eq!(attr(&ring, "id"), Some("progress-ring"));
    assert_eq!(attr(&ring, "width"), Some("80"));
    assert_eq!(attr(&ring, "height"), Some("80"));
    assert_eq!(
        attr(&ring, "class"),
        Some("icon progress-track progress-radial")
    );
    let ring_drawing = attr(&ring, "drawing").expect("Quarter radial drawing attribute");
    assert!(ring_drawing.contains("track"));
    assert!(ring_drawing.contains("fill"));

    // Cancelled progress omits the fill mark.
    let mut cancelled = Progress::new("p-cancel", "Upload").with_value(75, 100);
    cancelled.cancel();
    let cancelled_bar = cancelled.render_track("progress-bar", ProgressFormat::Linear);
    let cancelled_drawing = attr(&cancelled_bar, "drawing").expect("Cancelled drawing attribute");
    assert!(cancelled_drawing.contains("track"));
    assert!(!cancelled_drawing.contains("fill"));
}

#[test]
fn track_color_override_uses_custom_colors_and_plain_icon_class() {
    let custom = Progress::new("p-custom", "Upload")
        .with_value(50, 100)
        .with_track_colors(0x1122_3344, 0xAABB_CCFF);
    let surface = custom.render_track("custom-bar", ProgressFormat::Linear);
    assert_eq!(attr(&surface, "class"), Some("icon"));
    let drawing = attr(&surface, "drawing").expect("Custom drawing attribute");
    assert!(drawing.contains("track"));
    assert!(drawing.contains("fill"));
}

#[test]
fn progress_ring_clamps_values_and_renders_semantic_and_drawing_forms() {
    let clamped = ProgressRing::new("ring-clamped", 150)
        .with_label("Upload complete")
        .with_utility_classes("kit-progress-track");
    assert_eq!(clamped.percent(), 100);

    let semantic = clamped.render();
    assert_eq!(semantic.tag.as_ref().and_then(|t| t.name()), Some("Stack"));
    assert_eq!(attr(&semantic, "id"), Some("ring-clamped"));
    assert_eq!(attr(&semantic, "value"), Some("100"));
    assert_eq!(attr(&semantic, "a11y_label"), Some("Upload complete"));
    assert!(has_class(&semantic, "progress-ring"));
    assert!(has_class(&semantic, "kit-progress-track"));

    let zero = ProgressRing::new("ring-zero", 0);
    assert_eq!(zero.percent(), 0);
    let zero_semantic = zero.render();
    assert_eq!(attr(&zero_semantic, "value"), Some("0"));
    assert_eq!(attr(&zero_semantic, "a11y_label"), None);

    let drawing = ProgressRing::new("ring-colored", 40)
        .with_colors(0x2222_2233, 0x007A_FFFF)
        .with_utility_classes("custom-ring")
        .render_drawing();
    assert_eq!(
        drawing.tag.as_ref().and_then(|t| t.name()),
        Some("DrawingSurface")
    );
    assert_eq!(attr(&drawing, "id"), Some("ring-colored"));
    assert_eq!(attr(&drawing, "width"), Some("80"));
    assert_eq!(attr(&drawing, "height"), Some("80"));
    assert!(has_class(&drawing, "icon"));
    assert!(has_class(&drawing, "custom-ring"));
}

#[test]
fn ltr_and_rtl_labels_render_verbatim() {
    let ltr = Progress::new("progress-ltr", "Uploading archive").render(ProgressFormat::Linear);
    assert_eq!(attr(&ltr, "a11y_label"), Some("Uploading archive"));
    assert_eq!(text_of(&ltr), "Uploading archive");

    let rtl = Progress::new("progress-rtl", "جارٍ التحميل…").render(ProgressFormat::Radial);
    assert_eq!(attr(&rtl, "a11y_label"), Some("جارٍ التحميل…"));
    assert_eq!(text_of(&rtl), "جارٍ التحميل…");
}
