//! Unit tests for overlay components (`Alert`, `AlertDialog`, `Progress`, `Popover`).

use foundation_ui::components::{
    overlays::{
        Alert, AlertDensity, AlertDialog, AlertDialogFooterLayout, AlertDialogIconPlacement,
        AlertLayout, CloseReason, HoverCard, Notification, NotificationItem, NotificationKind,
        NotificationPlacement, Popover, PopoverPlacement, Progress, ProgressFormat, Severity,
        Sheet, SheetEdge, Shimmer, ShimmerColor, ShimmerDirection, ShimmerSpread, ShimmerStyle,
        Skeleton, SkeletonVariant, Spinner, SpinnerEasing, SpinnerIcon, SpinnerSize,
        TooltipPlacement,
    },
    visuals::Icon,
    Button,
};
use foundation_ui_traits::{
    drawing::{DrawingCommand, DrawingMark},
    Html,
};

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
}

fn text_node(id: &str, content: &str) -> Html {
    let mut node = Html::view_element("Text", vec![("id".into(), String::from(id).into())], false);
    let mut text = Html::new();
    text.text = Some(String::from(content).into());
    node.children.push(text);
    node
}

#[test]
fn alert_preserves_simple_render_and_supports_framed_rich_layout() {
    let simple = Alert::new("upload-alert", Severity::Warning, "Upload interrupted")
        .with_dismiss("Dismiss warning", "host:dismiss")
        .render();
    assert_eq!(simple.tag, Some("Stack".into()));
    assert_eq!(attr(&simple, "id"), Some("upload-alert"));
    assert_eq!(attr(&simple, "a11y_label"), Some("Upload interrupted"));
    assert_eq!(attr(&simple, "class"), Some("alert alert-warning"));
    assert_eq!(simple.children.len(), 2);
    assert_eq!(text_content(&simple.children[0]), Some("Upload interrupted"));
    assert_eq!(attr(&simple.children[1], "id"), Some("upload-alert-dismiss"));

    let dismiss = Button::new("notice-dismiss", "Close", "host:close").with_utility_classes("kit-dismiss");
    let framed = Alert::new("notice", Severity::Success, "All records imported.")
        .with_title("Import complete")
        .with_layout(AlertLayout::Banner)
        .with_density(AlertDensity::Small)
        .with_severity_icon()
        .with_icon_utility_classes("kit-alert-icon")
        .with_frame_utility_classes("example-notice")
        .with_body_utility_classes("example-notice-body")
        .with_title_utility_classes("kit-title")
        .with_message_utility_classes("kit-copy")
        .with_bullet_utility_classes("kit-bullet", "kit-marker", "kit-bullet-copy")
        .with_bullet("notice-item", "1,284 rows created")
        .with_bullet_content(text_node("notice-extra", "No errors"))
        .with_dismiss_button(dismiss)
        .render();

    assert_eq!(framed.tag, Some("Stack".into()));
    assert_eq!(attr(&framed, "id"), Some("notice-frame"));
    assert_eq!(attr(&framed, "axis"), Some("horizontal"));
    assert_eq!(attr(&framed, "align"), Some("center"));
    assert_eq!(attr(&framed, "spacing"), Some("6"));
    assert_eq!(
        attr(&framed, "class"),
        Some("alert-frame alert-banner alert-small example-notice")
    );
    assert_eq!(framed.children.len(), 3);

    let icon = &framed.children[0];
    assert_eq!(attr(icon, "id"), Some("notice-icon"));
    assert_eq!(attr(icon, "a11y_label"), Some("CircleCheck"));
    assert_eq!(attr(icon, "class"), Some("icon alert-icon-success kit-alert-icon"));

    let body = &framed.children[1];
    assert_eq!(attr(body, "id"), Some("notice"));
    assert_eq!(
        attr(body, "class"),
        Some("alert alert-success example-notice-body")
    );
    assert_eq!(body.children.len(), 4);
    assert_eq!(attr(&body.children[0], "id"), Some("notice-title"));
    assert_eq!(attr(&body.children[0], "class"), Some("alert-title kit-title"));
    assert_eq!(text_content(&body.children[0]), Some("Import complete"));
    assert_eq!(attr(&body.children[1], "id"), Some("notice-message"));
    assert_eq!(attr(&body.children[1], "class"), Some("alert-message kit-copy"));
    assert_eq!(text_content(&body.children[1]), Some("All records imported."));
    assert_eq!(attr(&body.children[2], "class"), Some("alert-bullet kit-bullet"));
    assert_eq!(
        attr(&body.children[2].children[1], "class"),
        Some("kit-bullet-copy")
    );
    assert_eq!(
        attr(&body.children[3].children[1], "id"),
        Some("notice-extra")
    );
    assert_eq!(attr(&framed.children[2], "id"), Some("notice-dismiss"));
}

#[test]
fn alert_supports_custom_icon_and_card_density_spacing() {
    let custom = Icon::new("custom-alert-icon", "Calendar")
        .render_inline(vec![DrawingMark {
            name: "cal".into(),
            color: 0x7676_76FF,
            stroke_width: 0.075,
            commands: vec![
                DrawingCommand::Move([0.1, 0.2]),
                DrawingCommand::Line([0.9, 0.2]),
            ],
        }])
        .expect("finite icon");
    let card = Alert::new("custom-alert", Severity::Information, "Conflict detected")
        .with_layout(AlertLayout::Card)
        .with_density(AlertDensity::Large)
        .with_icon(custom)
        .render();

    assert_eq!(attr(&card, "align"), Some("start"));
    assert_eq!(attr(&card, "spacing"), Some("12"));
    assert_eq!(
        attr(&card, "class"),
        Some("alert-frame alert-card alert-large")
    );
    assert_eq!(attr(&card.children[0], "id"), Some("custom-alert-icon"));
}

#[test]
fn alert_dialog_renders_header_variants_and_footer_layouts() {
    let copy = text_node("alert-dialog-message", "Proceed?");
    let confirm = Button::new("alert-dialog-confirm", "Allow", "host:allow").render(true);
    let cancel = Button::cancel("alert-dialog-cancel", "Deny", "host:deny").render(true);

    let mut dialog = AlertDialog::new("alert-dialog-modal", "Permission")
        .with_utility_classes("kit-confirm-modal")
        .with_content_utility_classes("kit-confirm-wide")
        .with_body_utility_classes("kit-confirm-body")
        .with_header_icon(
            text_node("alert-dialog-icon", "!"),
            AlertDialogIconPlacement::TopCentered,
        )
        .with_header_utility_classes("kit-confirm-wide")
        .with_footer_layout(AlertDialogFooterLayout::Vertical)
        .with_footer_utility_classes("kit-confirm-actions");

    assert!(dialog.render_layout(copy.clone(), confirm.clone(), Some(cancel.clone())).is_none());
    dialog.open();
    assert!(!dialog.close(CloseReason::Backdrop, |_| true));

    let vertical = dialog
        .render_layout(copy.clone(), confirm.clone(), Some(cancel.clone()))
        .expect("open vertical dialog");
    assert_eq!(
        attr(&vertical, "class"),
        Some("alert-dialog kit-confirm-modal")
    );
    let content = &vertical.children[0];
    let body = &content.children[0];
    let footer = &content.children[1];
    assert_eq!(attr(body, "id"), Some("alert-dialog-body"));
    assert_eq!(
        attr(body, "class"),
        Some("alert-dialog-body kit-confirm-body")
    );
    let header = &body.children[0];
    assert_eq!(attr(header, "align"), Some("center"));
    assert!(attr(header, "axis").is_none());
    assert_eq!(attr(&header.children[0], "id"), Some("alert-dialog-icon"));
    assert_eq!(attr(&header.children[1], "id"), Some("alert-dialog-message"));

    assert_eq!(attr(footer, "id"), Some("alert-dialog-footer"));
    assert!(attr(footer, "axis").is_none());
    assert_eq!(
        attr(&footer.children[0], "id"),
        Some("alert-dialog-confirm")
    );
    assert_eq!(attr(&footer.children[1], "id"), Some("alert-dialog-cancel"));

    let mut sync_dialog = AlertDialog::new("sync-dialog", "Syncing")
        .with_close_button(
            Button::new("sync-cross", "Close", "host:close").with_utility_classes("kit-cross"),
            Some(text_node("sync-cross-icon", "x")),
        )
        .with_footer_layout(AlertDialogFooterLayout::Horizontal);
    sync_dialog.open();
    let horizontal = sync_dialog
        .render_layout(copy, confirm, Some(cancel))
        .expect("open horizontal dialog");
    let sync_header = &horizontal.children[0].children[0].children[0];
    assert_eq!(attr(sync_header, "axis"), Some("horizontal"));
    assert_eq!(attr(&sync_header.children[0], "id"), Some("alert-dialog-message"));
    assert_eq!(
        attr(&sync_header.children[1], "class"),
        Some("button-with-content")
    );
    let sync_footer = &horizontal.children[0].children[1];
    assert_eq!(attr(sync_footer, "id"), Some("sync-dialog-footer"));
    assert_eq!(attr(sync_footer, "axis"), Some("horizontal"));
    assert_eq!(
        attr(&sync_footer.children[0], "id"),
        Some("alert-dialog-cancel")
    );
    assert_eq!(
        attr(&sync_footer.children[1], "id"),
        Some("alert-dialog-confirm")
    );
}

#[test]
fn progress_renders_linear_and_radial_drawing_surfaces() {
    let mut progress = Progress::new("upload", "Upload")
        .with_value(75, 100)
        .with_track_colors(0x1122_33FF, 0x4455_66FF);

    let bar = progress.render_track("progress-bar", ProgressFormat::Linear);
    assert_eq!(bar.tag, Some("DrawingSurface".into()));
    assert_eq!(attr(&bar, "id"), Some("progress-bar"));
    assert_eq!(attr(&bar, "width"), Some("100%"));
    assert_eq!(attr(&bar, "height"), Some("8"));
    let bar_drawing = attr(&bar, "drawing").expect("bar drawing attribute");
    assert!(bar_drawing.contains("track"));
    assert!(bar_drawing.contains("fill"));
    assert!(bar_drawing.contains("445566ff"));

    let ring = progress.render_track("progress-ring", ProgressFormat::Radial);
    assert_eq!(ring.tag, Some("DrawingSurface".into()));
    assert_eq!(attr(&ring, "id"), Some("progress-ring"));
    assert_eq!(attr(&ring, "width"), Some("80"));
    assert_eq!(attr(&ring, "height"), Some("80"));
    let ring_drawing = attr(&ring, "drawing").expect("ring drawing attribute");
    assert!(ring_drawing.contains("track"));
    assert!(ring_drawing.contains("fill"));

    progress.cancel();
    let cancelled = progress.render_track("progress-bar", ProgressFormat::Linear);
    let cancelled_drawing = attr(&cancelled, "drawing").expect("cancelled drawing");
    assert!(cancelled_drawing.contains("track"));
    assert!(!cancelled_drawing.contains("fill"));
}

#[test]
fn popover_supports_placement_utility_classes_and_directional_tip() {
    let mut popover = Popover::new("popover-form", "Popover")
        .with_anchor("popover-trigger")
        .with_placement(PopoverPlacement::BottomRight)
        .with_arrow(true)
        .with_arrow_id("popover-tip")
        .with_utility_classes("popup-bounded");
    assert!(popover.open());

    let content = Html::view_element(
        "Stack",
        vec![("id".into(), "popover-content".into())],
        false,
    );
    let rendered = popover.render(content).expect("open popover");
    assert_eq!(attr(&rendered, "id"), Some("popover-form"));
    assert_eq!(
        attr(&rendered, "class"),
        Some("popover popup-anchor-popover-trigger popup-bottom-right popup-bounded")
    );

    let inner = &rendered.children[0];
    assert_eq!(attr(inner, "id"), Some("popover-content"));
    let tip = &inner.children[0];
    assert_eq!(attr(tip, "id"), Some("popover-tip"));
    assert_eq!(attr(tip, "class"), Some("popup-tip popup-bottom-right"));
    assert_eq!(text_content(&tip.children[0]), Some("▼"));

    let no_arrow = Popover::new("plain", "Plain")
        .with_placement(PopoverPlacement::LeftCenter)
        .with_arrow(false);
    assert!(no_arrow.tip().is_none());

    let left_tip = Popover::new("left", "Left")
        .with_placement(PopoverPlacement::LeftCenter)
        .with_arrow(true)
        .tip()
        .expect("left arrow tip");
    assert_eq!(attr(&left_tip, "id"), Some("left-tip"));
    assert_eq!(text_content(&left_tip.children[0]), Some("◀"));
}

#[test]
fn hover_card_supports_desktop_trigger_delays_and_placements() {
    let card = HoverCard::new("hc-slow", "Slow card")
        .with_desktop_trigger("hc-slow-trigger")
        .with_placement(TooltipPlacement::BottomRight)
        .with_open_delay_ms(1000)
        .with_close_delay_ms(500)
        .with_utility_classes("hc-surface")
        .render(text_node("hc-body", "Opened"))
        .expect("desktop trigger renders anchored hover card");
    let class = attr(&card, "class").expect("classes");
    assert!(class.contains("hover-card"));
    assert!(class.contains("desktop-overlay-trigger"));
    assert!(class.contains("popup-anchor-hc-slow-trigger"));
    assert!(class.contains("tooltip-delay-1000"));
    assert!(class.contains("hover-close-delay-500"));
    assert!(class.contains("popup-gap-4"));
    assert!(class.contains("popup-bottom-right"));
    assert!(class.contains("hc-surface"));
}

#[test]
fn notification_manages_keys_kinds_limits_manual_and_placements() {
    let mut stack = Notification::new("notices")
        .with_placement(NotificationPlacement::TopRight)
        .with_max_items(2);
    stack.upsert_item(
        NotificationItem::new("key-a", NotificationKind::Info)
            .with_message("This is A unique notification."),
    );
    stack.upsert_item(
        NotificationItem::new("key-b", NotificationKind::Info)
            .with_message("This is B unique notification."),
    );
    stack.upsert_item(
        NotificationItem::new("key-a", NotificationKind::Info)
            .with_message("This is A unique notification."),
    );
    let visible: Vec<&str> = stack
        .visible_items()
        .into_iter()
        .map(NotificationItem::key)
        .collect();
    assert_eq!(visible, ["key-a", "key-b"]);

    stack.set_max_items(1);
    let visible_one: Vec<&str> = stack
        .visible_items()
        .into_iter()
        .map(NotificationItem::key)
        .collect();
    assert_eq!(visible_one, ["key-a"]);

    stack.set_max_items(10);
    stack.upsert_item(
        NotificationItem::new("manual-1", NotificationKind::Plain)
            .with_message("Manual")
            .with_manual(true),
    );
    stack.upsert_item(
        NotificationItem::new("lifecycle-1", NotificationKind::Info)
            .with_title("on_click vs on_close")
            .with_auto_dismiss_ms(None)
            .with_placement(NotificationPlacement::BottomLeft),
    );
    assert_eq!(stack.dismiss_manual(), 1);
    assert!(!stack.has_item("manual-1"));
    assert!(stack.has_item("lifecycle-1"));

    let rendered = stack.render_stacks();
    assert_eq!(rendered.children.len(), 2);
    assert_eq!(
        attr(&rendered.children[0], "class"),
        Some("notification-stack toast-top-right")
    );
    assert_eq!(
        attr(&rendered.children[1], "class"),
        Some("notification-stack toast-bottom-left")
    );
}

#[test]
fn sheet_supports_physical_and_logical_edges_overlay_options_and_layout() {
    let mut sheet = Sheet::new("sheet-panel", "Sheet Title", SheetEdge::Right)
        .with_overlay(false)
        .with_overlay_closable(false)
        .with_utility_classes("kit-sheet-panel")
        .with_header_utility_classes("kit-sheet-header")
        .with_body_utility_classes("kit-sheet-body")
        .with_footer_utility_classes("kit-sheet-footer");

    assert!(!sheet.is_open());
    assert_eq!(sheet.edge(), SheetEdge::Right);
    assert!(!sheet.has_overlay());
    assert!(!sheet.is_overlay_closable());
    assert!(sheet.render(text_node("body", "Hi")).is_none());

    assert!(sheet.open());
    assert!(!sheet.close(CloseReason::Backdrop));
    assert!(sheet.is_open());

    let header = text_node("sheet-title", "Sheet Title");
    let body = text_node("sheet-body-text", "Form");
    let footer = text_node("sheet-footer-row", "Actions");
    let rendered = sheet
        .render_layout(Some(header), body, Some(footer))
        .expect("open sheet");
    assert_eq!(attr(&rendered, "id"), Some("sheet-panel"));
    assert_eq!(
        attr(&rendered, "class"),
        Some("sheet sheet-right sheet-no-overlay sheet-overlay-locked kit-sheet-panel")
    );
    let content = &rendered.children[0];
    assert_eq!(attr(content, "id"), Some("sheet-content"));
    assert_eq!(attr(&content.children[0], "id"), Some("sheet-title"));
    assert_eq!(attr(&content.children[1], "id"), Some("sheet-body"));
    assert_eq!(
        attr(&content.children[1], "class"),
        Some("sheet-body kit-sheet-body")
    );
    assert_eq!(attr(&content.children[2], "id"), Some("sheet-footer-row"));

    assert!(sheet.close(CloseReason::Cancel));
    assert!(!sheet.is_open());

    sheet.set_edge(SheetEdge::Top);
    sheet.set_overlay(true);
    sheet.set_overlay_closable(true);
    sheet.open();
    let top = sheet.render(text_node("top-body", "Top")).expect("top sheet");
    assert_eq!(
        attr(&top, "class"),
        Some("sheet sheet-top sheet-overlay sheet-overlay-closable kit-sheet-panel")
    );
    assert!(sheet.close(CloseReason::Backdrop));
    assert!(!sheet.is_open());
}

#[test]
fn shimmer_supports_shared_style_timing_spread_direction_and_one_shot_restart() {
    let style = ShimmerStyle::new()
        .with_duration_ms(3000)
        .with_color(ShimmerColor::Primary)
        .with_spread(ShimmerSpread::Relative(0.42))
        .with_direction(ShimmerDirection::Reverse)
        .with_once(true);

    let mut shimmer = Shimmer::new("shimmer-once", "A single sweep completes and then stops")
        .with_style(style)
        .with_utility_classes("kit-shimmer-row");
    assert!(!shimmer.is_running());
    assert_eq!(shimmer.replay_count(), 0);
    assert!(shimmer.restart());
    assert!(shimmer.is_running());
    assert_eq!(shimmer.replay_count(), 1);

    let running = shimmer.render();
    assert_eq!(attr(&running, "id"), Some("shimmer-once"));
    assert_eq!(
        attr(&running, "class"),
        Some("shimmer shimmer-running shimmer-color-primary shimmer-spread-rel-420 shimmer-reverse shimmer-duration-ms-3000 shimmer-once shimmer-gen-1 kit-shimmer-row")
    );

    shimmer.set_reduced_motion(true);
    assert!(!shimmer.is_running());
    assert!(!shimmer.restart());
    let static_node = shimmer.render();
    assert!(attr(&static_node, "class")
        .expect("shimmer classes")
        .contains("shimmer-static"));

    let fixed = Shimmer::new("shimmer-fixed", "Fixed highlight · 48px")
        .with_spread(ShimmerSpread::Pixels(48.0))
        .with_color(ShimmerColor::Success)
        .with_running(true)
        .render();
    let fixed_class = attr(&fixed, "class").expect("fixed classes");
    assert!(fixed_class.contains("shimmer-color-success"));
    assert!(fixed_class.contains("shimmer-spread-px-48"));
}

#[test]
fn skeleton_supports_shape_variants_dimensions_and_loaded_replacement() {
    let simple = Skeleton::new("skeleton-slot", "Loading profile").render(None);
    assert_eq!(simple.tag, Some("Text".into()));
    assert_eq!(attr(&simple, "class"), Some("skeleton"));

    let circle = Skeleton::new("skeleton-avatar", "")
        .with_variant(SkeletonVariant::Circle)
        .with_size("48", "48")
        .with_utility_classes("kit-skeleton-avatar")
        .render(None);
    assert_eq!(circle.tag, Some("Stack".into()));
    assert_eq!(attr(&circle, "width"), Some("48"));
    assert_eq!(attr(&circle, "height"), Some("48"));
    assert_eq!(
        attr(&circle, "class"),
        Some("skeleton skeleton-circle skeleton-pulse kit-skeleton-avatar")
    );

    let bar = Skeleton::new("skeleton-bar", "Loading line")
        .with_variant(SkeletonVariant::Text)
        .with_width("200")
        .with_height("16")
        .with_pulse(false)
        .render(None);
    assert_eq!(
        attr(&bar, "class"),
        Some("skeleton skeleton-text")
    );

    let loaded = Skeleton::new("skeleton-avatar", "")
        .with_variant(SkeletonVariant::Circle)
        .render(Some(text_node("loaded-name", "Morgan Lee")));
    assert_eq!(attr(&loaded, "id"), Some("skeleton-avatar"));
    assert_eq!(attr(&loaded.children[0], "id"), Some("loaded-name"));
}

#[test]
fn spinner_supports_sizes_icons_colors_and_easing_curves() {
    let legacy = Spinner::new("spinner-status", "Checking sample file")
        .compact()
        .render();
    assert_eq!(legacy.tag, Some("Text".into()));
    assert_eq!(attr(&legacy, "class"), Some("spinner spinner-compact"));

    let ring = Spinner::new("spinner-icon-1", "Loading")
        .with_size(SpinnerSize::Custom(64))
        .with_icon(SpinnerIcon::LoaderCircle)
        .with_easing(SpinnerEasing::EaseOutQuint)
        .with_color_class("kit-spinner-cyan")
        .render();
    assert_eq!(ring.tag, Some("Image".into()));
    assert_eq!(attr(&ring, "id"), Some("spinner-icon-1"));
    assert_eq!(attr(&ring, "width"), Some("64"));
    assert_eq!(attr(&ring, "height"), Some("64"));
    assert_eq!(
        attr(&ring, "source"),
        Some("/explorer-media/loader-circle.svg")
    );
    assert_eq!(
        attr(&ring, "class"),
        Some("icon icon-tint decorative-icon spinner spinner-ring spinner-custom spinner-icon-loader-circle spinner-ease-out-quint kit-spinner-cyan")
    );
}
