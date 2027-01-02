//! Verify `StatusBar` layout slots, regions, commands, passive items, and progress items.

use foundation_ui::components::navigation::StatusBar;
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

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

fn text_content(node: &Html) -> String {
    let mut out = String::new();
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        out.push_str(&text_content(child));
    }
    out
}

fn label_node(id: &str, text: &str) -> Html {
    let mut node = Html::view_element("Text", vec![("id".into(), id.to_owned().into())], false);
    node.children.push(Html {
        text: Some(text.to_owned().into()),
        ..Html::new()
    });
    node
}

#[test]
fn status_bar_render_emits_alignment_classes_and_logical_slot_order() {
    let cases = [
        (true, true, true, "status-bar-both-ends", 3),
        (true, false, true, "status-bar-both-ends", 2),
        (true, true, false, "status-bar-start", 2),
        (false, true, true, "status-bar-end", 2),
        (false, true, false, "status-bar-center", 1),
        (false, false, false, "status-bar-center", 0),
    ];

    for (has_start, has_center, has_end, expected_align, expected_children) in cases {
        let bar = StatusBar::new("sb-case")
            .with_utility_classes("custom-status-bar")
            .render(
                has_start.then(|| label_node("slot-start", "Left")),
                has_center.then(|| label_node("slot-center", "Center")),
                has_end.then(|| label_node("slot-end", "Right")),
            );

        assert_eq!(attr(&bar, "id"), Some("sb-case"));
        assert_eq!(attr(&bar, "axis"), Some("horizontal"));
        assert!(has_class(&bar, "status-bar"));
        assert!(has_class(&bar, expected_align));
        assert!(has_class(&bar, "custom-status-bar"));
        assert_eq!(bar.children.len(), expected_children);

        let child_ids: Vec<Option<&str>> = bar.children.iter().map(|c| attr(c, "id")).collect();
        let mut expected_ids = Vec::new();
        if has_start {
            expected_ids.push(Some("slot-start"));
        }
        if has_center {
            expected_ids.push(Some("slot-center"));
        }
        if has_end {
            expected_ids.push(Some("slot-end"));
        }
        assert_eq!(child_ids, expected_ids);
    }
}

#[test]
fn status_bar_region_wraps_items_with_horizontal_center_alignment() {
    let with_class = StatusBar::region(
        "sb-region",
        "kit-status-region",
        vec![label_node("a", "One"), label_node("b", "Two")],
    );
    assert_eq!(attr(&with_class, "id"), Some("sb-region"));
    assert_eq!(attr(&with_class, "axis"), Some("horizontal"));
    assert_eq!(attr(&with_class, "align"), Some("center"));
    assert!(has_class(&with_class, "kit-status-region"));
    assert_eq!(with_class.children.len(), 2);

    let without_class = StatusBar::region("sb-plain", "", Vec::new());
    assert_eq!(attr(&without_class, "id"), Some("sb-plain"));
    assert_eq!(attr(&without_class, "class"), None);
}

#[test]
fn status_bar_command_emits_icon_label_tooltip_and_action_state() {
    let with_icon_and_tip = StatusBar::command(
        "sb-branch",
        "main",
        Some(("sb-branch-icon", "/media/github.svg", "icon-cls")),
        "change_status",
        "branch",
        Some(("sb-branch-tip".into(), "Git branch".into())),
        "cmd-btn",
        "cmd-face",
        "cmd-label",
        true,
    );

    let tip = find_by_id(&with_icon_and_tip, "sb-branch-tip").expect("tooltip node");
    assert_eq!(text_content(tip), "Git branch");

    let button = find_by_id(&with_icon_and_tip, "sb-branch").expect("command button");
    assert!(has_class(button, "cmd-btn"));
    assert_eq!(button.parts.len(), 1);

    let icon = find_by_id(&with_icon_and_tip, "sb-branch-icon").expect("command icon");
    assert_eq!(attr(icon, "width"), Some("12"));
    assert_eq!(attr(icon, "height"), Some("12"));
    assert!(has_class(icon, "icon-tint"));
    assert!(has_class(icon, "icon-cls"));

    let label = find_by_id(&with_icon_and_tip, "sb-branch-label").expect("command label");
    assert_eq!(text_content(label), "main");
    assert!(has_class(label, "cmd-label"));

    let plain = StatusBar::command(
        "sb-encoding",
        "UTF-8",
        None,
        "change_status",
        "encoding",
        None,
        "cmd-btn",
        "cmd-face",
        "cmd-label",
        false,
    );
    assert_eq!(attr(&plain, "id"), Some("sb-encoding"));
    assert_eq!(text_content(&plain), "UTF-8");
    assert_eq!(plain.parts.len(), 0);
}

#[test]
fn status_bar_passive_and_progress_items_emit_metrics_and_clamped_ring() {
    let metric = StatusBar::passive_item(
        "sb-ok",
        Some(("sb-ok-icon", "/media/check.svg", "green-icon")),
        "sb-ok-count",
        "0",
        "metric-row",
        "metric-text",
    );
    assert_eq!(attr(&metric, "id"), Some("sb-ok"));
    assert!(has_class(&metric, "metric-row"));
    let icon = find_by_id(&metric, "sb-ok-icon").expect("passive icon");
    assert_eq!(attr(icon, "width"), Some("12"));
    assert_eq!(attr(icon, "height"), Some("12"));
    assert!(has_class(icon, "icon-tint"));
    assert!(has_class(icon, "green-icon"));
    let count = find_by_id(&metric, "sb-ok-count").expect("passive count");
    assert_eq!(text_content(count), "0");
    assert!(has_class(count, "metric-text"));

    let text_only = StatusBar::passive_item(
        "sb-saved",
        None,
        "sb-saved-text",
        "All changes saved",
        "metric-row",
        "metric-text",
    );
    assert_eq!(text_only.children.len(), 1);
    assert_eq!(
        text_content(find_by_id(&text_only, "sb-saved-text").expect("saved text")),
        "All changes saved"
    );

    let progress = StatusBar::progress_item(
        "sb-sync",
        "sb-sync-ring",
        145,
        "sb-sync-label",
        "Syncing…",
        "sync-row",
        "sync-ring-cls",
        "sync-text",
    );
    assert_eq!(attr(&progress, "id"), Some("sb-sync"));
    let ring = find_by_id(&progress, "sb-sync-ring").expect("progress ring");
    assert_eq!(attr(ring, "width"), Some("16"));
    assert_eq!(attr(ring, "height"), Some("16"));
    assert_eq!(attr(ring, "value"), Some("100"));
    assert!(has_class(ring, "progress-track"));
    assert!(has_class(ring, "progress-radial"));
    assert!(has_class(ring, "progress-ring"));
    assert!(has_class(ring, "sync-ring-cls"));
    let sync_label = find_by_id(&progress, "sb-sync-label").expect("progress label");
    assert_eq!(text_content(sync_label), "Syncing…");
}

#[test]
fn status_bar_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let rendered = StatusBar::new("dir-sb").render(
            Some(label_node("dir-start", "Left")),
            None,
            Some(label_node("dir-end", "Right")),
        );
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(rendered);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let bar = find_by_id(&container, "dir-sb").expect("status bar");
        assert_eq!(attr(bar, "dir"), None);
    }
}
