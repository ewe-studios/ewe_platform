//! Verify `AlertDialog` close prevention and `Notification` bounded card dismiss lifecycle.

use foundation_ui::components::overlays::{
    AlertDialog, CloseReason, Notification, NotificationItem, NotificationKind,
    NotificationPlacement,
};
use foundation_ui_traits::Html;

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    let matches_id = node
        .attributes
        .iter()
        .any(|(key, value)| key.name() == Some("id") && value.as_ref() == id);
    if matches_id {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    node.attributes.iter().any(|(key, value)| {
        key.name() == Some("class") && value.as_ref().split_whitespace().any(|c| c == expected)
    })
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

#[test]
fn alert_dialog_prevent_close_and_notification_card_lifecycle() {
    let mut dialog = AlertDialog::new("sync-alert", "Sync in progress");
    dialog.open();
    assert!(dialog.render(Html::new()).is_some());

    // A cancel callback that returns false keeps the dialog open.
    let closed_on_wait = dialog.close(CloseReason::Cancel, |_| false);
    assert!(!closed_on_wait);
    assert!(dialog.render(Html::new()).is_some());

    // A confirm callback that returns true closes the dialog so a feedback notification can show.
    let closed_on_confirm = dialog.close(CloseReason::Confirm, |_| true);
    assert!(closed_on_confirm);
    assert!(dialog.render(Html::new()).is_none());

    // A feedback notification renders inside a bounded card with a dismiss button and auto-dismiss delay.
    let mut notifications =
        Notification::new("alert-feedback").with_placement(NotificationPlacement::TopCenter);
    let item = NotificationItem::new("sync-cancelled", NotificationKind::Info)
        .with_title("Sync cancelled")
        .with_message("The background sync stopped before completion.")
        .with_auto_dismiss_ms(Some(4_000))
        .with_close_action("dismiss_notification", "sync-cancelled");
    assert!(!notifications.upsert_item(item));
    assert!(notifications.has_item("sync-cancelled"));

    let tree = notifications.render_stacks();
    let stack = find_by_id(&tree, "alert-feedback-top-center")
        .expect("Top-center notification stack must render");
    assert!(has_class(stack, "notification-stack"));

    let card = find_by_id(stack, "sync-cancelled").expect("Bounded notification card must render");
    assert!(has_class(card, "notification-card"));
    assert!(has_class(card, "toast-auto-ms-4000"));

    let close = find_by_id(card, "sync-cancelled-close")
        .expect("Notification card must include a close action");
    assert!(has_class(close, "notification-close"));

    let mut card_text = String::new();
    collect_text(card, &mut card_text);
    assert!(card_text.contains("Sync cancelled"));

    // Dismissing the notification removes it from the rendered stack.
    assert!(notifications.dismiss("sync-cancelled"));
    assert!(!notifications.has_item("sync-cancelled"));
    let cleared = notifications.render_stacks();
    assert!(find_by_id(&cleared, "sync-cancelled").is_none());
}
