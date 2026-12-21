//! Verify the desktop path layout, keyboard actions and accessibility tree.
use crate::{breadcrumb::protocol::Breadcrumb, simulated_breadcrumb::DesktopBreadcrumb};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

#[valtron_test]
fn both_frames_match_the_reference() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let panel = DesktopBreadcrumb::open(server).await;
            let description = panel.app.named_bounds("panel-description").unwrap();
            assert_eq!(
                description.size.height,
                px(21.),
                "Keep the introduction on one line at 1141. {description:?}"
            );
            for (section, y) in [("default", 203.), ("interactive", 359.)] {
                let frame = panel
                    .app
                    .named_bounds(&format!("breadcrumb-{section}-frame"))
                    .unwrap();
                assert!(
                    (frame.left() - px(271.)).abs() <= px(2.)
                        && (frame.top() - px(y)).abs() <= px(3.)
                        && (frame.size.width - px(854.)).abs() <= px(2.)
                        && (frame.size.height - px(57.)).abs() <= px(2.),
                    "{section} frame {frame:?}"
                );
            }
        }
    });
}
#[valtron_test]
fn both_paths_fit_the_narrow_view() {
    block_on_future_scoped(async {
        for server in [false, true] {
            // Open the card in the mounted window so Back has a real focus target.
            let mut panel = DesktopBreadcrumb::preview(server).await;
            panel.app.resize(size(px(390.), px(844.)));
            assert!(panel.app.enter_named("Breadcrumb"));
            panel.app.redraw();
            let description = panel.app.named_bounds("panel-description").unwrap();
            let heading = panel.app.named_bounds("breadcrumb-default-title").unwrap();
            let back = panel.app.named_bounds("panel-back").unwrap();
            assert!(
                description.left() >= px(0.)
                    && description.right() <= px(390.)
                    && description.size.height >= px(42.)
                    && description.bottom() <= heading.top()
                    && back.right() <= px(390.)
                    && back.intersect(&description).is_empty(),
                "Wrap {description:?} before {heading:?} without covering Back {back:?}"
            );
            for trail in panel.trails().await {
                let (start, end) = trail.margins;
                assert!(
                    start >= 0. && end >= 0. && (start - end).abs() <= 2. && trail.spaced,
                    "{} margins {start}, {end}",
                    trail.heading
                );
            }
            for section in ["default", "interactive"] {
                let frame = panel
                    .app
                    .named_bounds(&format!("breadcrumb-{section}-frame"))
                    .unwrap();
                assert!(
                    frame.left() >= px(0.) && frame.right() <= px(390.),
                    "{frame:?}"
                );
            }
            assert!(panel.app.enter_named("breadcrumb-documents"));
            panel.app.redraw();
            check_report(&mut panel.app, "Documents");
            assert!(panel.app.enter_named("panel-back"));
            panel.app.redraw();
            assert_eq!(panel.app.focused_name().as_deref(), Some("Breadcrumb"));
        }
    });
}

fn check_report(app: &mut HeadlessDesktop, label: &str) {
    let result = app
        .named_bounds("breadcrumb-result")
        .expect("Display the latest selection");
    let path = app.named_bounds("breadcrumb-interactive").unwrap();
    let gap = result.top() - path.bottom();
    assert!(
        (gap - px(16.)).abs() <= px(1.),
        "Gap {gap:?} between {result:?} and {path:?}"
    );
    let expected = format!("Selected: {label}");
    assert_eq!(
        app.named_text("breadcrumb-result").as_ref(),
        Some(&expected)
    );
    let foreground = app
        .named_text_color("breadcrumb-current")
        .expect("Read the foreground");
    assert_eq!(app.named_text_color("breadcrumb-result"), Some(foreground));
    let tree: serde_json::Value =
        serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
    let reports: Vec<_> = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .filter_map(|node| node["aria"]["label"].as_str())
        .filter(|text| text.starts_with("Selected: "))
        .collect();
    assert_eq!(reports, [expected.as_str()]);
}

#[valtron_test]
fn keyboard_updates_one_report_and_keeps_focus() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut panel = DesktopBreadcrumb::open(server).await;
            for label in ["Documents", "Projects", "Current", "Documents"] {
                let id = format!("breadcrumb-{}", label.to_lowercase());
                assert!(panel.app.focus_named(&id), "Focus {id}");
                panel.app.press_key("enter");
                panel.app.redraw();
                check_report(&mut panel.app, label);
                assert_eq!(panel.app.focused_name().as_deref(), Some(id.as_str()));
                for section in panel.trails().await {
                    assert!(section.last_emphasized, "{}", section.heading);
                }
            }
        }
    });
}

#[valtron_test]
async fn both_paths_are_navigation_landmarks() {
    for server in [false, true] {
        let panel = DesktopBreadcrumb::open(server).await;
        let tree: serde_json::Value =
            serde_json::from_str(&panel.app.current_accessibility_tree().unwrap()).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        let aria = nodes
            .values()
            .map(|node| &node["aria"])
            .filter(|item| {
                matches!(
                    item["role"].as_str(),
                    Some("Navigation" | "ListItem" | "Link")
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            aria.iter()
                .filter(|item| item["role"] == "Navigation")
                .count(),
            2,
            "{aria:?}"
        );
        for (label, count) in [("Home", 2), ("Documents", 1), ("Projects", 1)] {
            assert_eq!(
                aria.iter()
                    .filter(|item| item["role"] == "ListItem" && item["label"] == label)
                    .count(),
                count,
                "{aria:?}"
            );
        }
    }
}

#[valtron_test]
async fn editable_preview_keeps_its_own_selection_after_return() {
    for server in [false, true] {
        let mut app = DesktopBreadcrumb::preview(server).await.app;
        assert_eq!(
            app.named_text("gallery-breadcrumb-result").as_deref(),
            Some("Selected: Home")
        );
        assert!(app.enter_named("gallery-breadcrumb-documents"));
        app.redraw();
        assert_eq!(
            app.named_text("gallery-breadcrumb-result").as_deref(),
            Some("Selected: Documents")
        );
        assert!(app.enter_named("Breadcrumb"));
        app.redraw();
        assert!(app.named_bounds("breadcrumb-result").is_none());
        assert!(app.enter_named("breadcrumb-current"));
        app.redraw();
        check_report(&mut app, "Current");
        assert!(app.enter_named("panel-back"));
        app.redraw();
        assert_eq!(app.focused_name().as_deref(), Some("Breadcrumb"));
        assert_eq!(
            app.named_text("gallery-breadcrumb-result").as_deref(),
            Some("Selected: Documents")
        );
        assert!(app.enter_named("gallery-breadcrumb-home"));
        app.redraw();
        assert_eq!(
            app.named_text("gallery-breadcrumb-result").as_deref(),
            Some("Selected: Home")
        );
    }
}
