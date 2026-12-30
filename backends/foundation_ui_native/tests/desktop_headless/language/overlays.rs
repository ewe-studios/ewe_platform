//! Check desktop dialog, feedback, and overlay behavior.

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    overlays::{
        Alert, AlertDialog, CloseReason, HoverCard, Notification, Popover, Progress,
        ProgressFormat, Severity, Sheet, SheetEdge, Shimmer, Skeleton, Spinner, Tooltip,
    },
    Button,
};
use foundation_ui_runtime::html;
use foundation_ui_wire::NodeKind;

use super::{
    content::mount,
    dialog::{find, tap},
};

const RESET: &str = "host:desktop_content_reset";
const OUTSIDE: &str = "outside";

async fn mount_with_opener(
    component: foundation_ui_runtime::view::template_types::Html,
) -> (
    std::sync::Arc<foundation_ui_native::NativeCore>,
    foundation_ui_native::desktop::DesktopView,
    foundation_ui_wire::WireLimits,
) {
    let opener = Button::new(OUTSIDE, "Outside action", RESET).render(true);
    mount(html! { <Stack>{opener}{component}</Stack> }).await
}

// WHY: A warning should be clear and independently dismissible.
// WHAT: A named alert exposes its severity and routes its dismiss action.
#[valtron_test]
async fn alert_exposes_the_warning_and_dismiss_action() {
    let alert = Alert::new("upload-alert", Severity::Warning, "Upload interrupted")
        .with_dismiss("Dismiss warning", RESET)
        .render();
    let (core, mut view, limits) = mount_with_opener(alert).await;
    let alert = find(view.root(), "upload-alert").expect("Named warning");
    assert_eq!(alert.label(), Some("Upload interrupted"));
    assert_eq!(alert.classes(), "alert alert-warning");
    tap(&core, &mut view, "upload-alert-dismiss", &limits).await;
    assert!(find(view.root(), "upload-alert").is_none());
}

// WHY: A destructive confirmation must keep cancellation distinct from approval.
// WHAT: Ignore backdrop and vetoed closes. Route the separate cancel action.
#[valtron_test]
async fn alert_dialog_keeps_a_vetoed_confirmation_open() {
    let mut dialog = AlertDialog::new("confirm-delete", "Delete project?");
    dialog.open();
    assert!(!dialog.close(CloseReason::Backdrop, |_| true));
    assert!(!dialog.close(CloseReason::Cancel, |_| false));
    let cancel = Button::new("delete-cancel", "Keep project", RESET).render(true);
    let confirm =
        Button::new("delete-confirm", "Delete project", "host:delete_project").render(true);
    let rendered = dialog
        .render(html! { <Stack>{cancel}{confirm}</Stack> })
        .expect("Veto keeps the dialog");
    let (_, view, _) = mount_with_opener(rendered).await;
    assert_ne!(
        find(view.root(), "delete-cancel")
            .unwrap()
            .tap_action()
            .unwrap()
            .0,
        find(view.root(), "delete-confirm")
            .unwrap()
            .tap_action()
            .unwrap()
            .0,
    );
    assert!(dialog.close(CloseReason::Cancel, |_| true));
    assert!(!dialog.close(CloseReason::Cancel, |_| true));
}

// WHY: Supporting content should remain available during pointer crossover.
// WHAT: An explicitly open card keeps its named scrollable content until dismissal.
#[valtron_test]
async fn hover_card_keeps_long_content_available_until_dismissal() {
    let mut card = HoverCard::new("help-card", "Read upload help");
    card.open();
    let content = html! { <Scroll id="help-scroll"><Text id="last-help-line">Try again later</Text></Scroll> };
    let (_, view, _) =
        mount_with_opener(card.render(content.clone()).expect("Open help card")).await;
    assert_eq!(
        find(view.root(), "help-scroll").unwrap().kind(),
        NodeKind::SCROLL
    );
    assert_eq!(
        find(view.root(), "last-help-line").unwrap().text(),
        Some("Try again later")
    );
    card.enter_content();
    card.leave_trigger();
    assert!(card.render(content.clone()).is_some());
    card.dismiss();
    assert!(card.render(content).is_none());
}

// WHY: Repeated delivery for one task must not create duplicate notifications.
// WHAT: Keep one entry for a repeated event key and preserve an unrelated command.
#[valtron_test]
async fn notification_deduplicates_a_task_event() {
    let mut notifications = Notification::new("notifications");
    assert!(notifications.push("saved", "Draft saved"));
    assert!(!notifications.push("saved", "Draft saved"));
    assert!(notifications.push("synced", "Draft synchronized"));
    let (_, view, _) = mount_with_opener(notifications.render()).await;
    let group = find(view.root(), "notifications").expect("Named notifications");
    assert_eq!(group.children().len(), 2);
    assert_eq!(find(group, "saved").unwrap().text(), Some("Draft saved"));
    assert_eq!(
        find(group, "synced").unwrap().text(),
        Some("Draft synchronized")
    );
    assert_eq!(
        find(view.root(), OUTSIDE).unwrap().tap_action().unwrap().0,
        RESET
    );
    assert!(notifications.dismiss("saved"));
    assert!(!notifications.dismiss("saved"));
}

// WHY: Closing a popover must preserve unrelated application actions.
// WHAT: Open named supporting form content and dismiss it through its own action.
#[valtron_test]
async fn popover_exposes_its_content_and_close_action() {
    let mut popover = Popover::new("format-options", "Formatting options");
    assert!(popover.open());
    assert!(!popover.open());
    let close = Button::new("close-format", "Done", RESET).render(true);
    let (core, mut view, limits) = mount_with_opener(
        popover
            .render(html! { <Stack>{close}</Stack> })
            .expect("Open popover"),
    )
    .await;
    assert_eq!(
        find(view.root(), "format-options").unwrap().label(),
        Some("Formatting options")
    );
    tap(&core, &mut view, "close-format", &limits).await;
    assert!(find(view.root(), "format-options").is_none());
    assert!(popover.dismiss());
}

// WHY: Linear and radial status must give users the same progress value.
// WHAT: Normalize both variants and preserve cancellation as a distinct status.
#[valtron_test]
async fn progress_variants_preserve_the_same_current_value() {
    let mut progress = Progress::new("transfer", "Upload");
    assert!(progress.update(62, 100));
    let linear = progress.render(ProgressFormat::Linear);
    let radial = Progress::new("transfer-radial", "Upload")
        .with_value(62, 100)
        .render(ProgressFormat::Radial);
    let (_, view, _) = mount(html! { <Stack>{linear}{radial}</Stack> }).await;
    for name in ["transfer", "transfer-radial"] {
        assert_eq!(find(view.root(), name).unwrap().text(), Some("62%"));
    }
    progress.cancel();
    assert_eq!(progress.percent(), None);
    assert!(!progress.update(100, 100));
}

// WHY: A sheet must keep its logical edge and dismissal action in either reading direction.
// WHAT: Decode the same End placement and named close in a right-to-left view.
#[valtron_test]
async fn sheet_preserves_end_placement_in_right_to_left_content() {
    let mut sheet = Sheet::new("preferences-sheet", "Preferences", SheetEdge::End);
    assert!(sheet.open());
    let close = Button::new("sheet-done", "Done", RESET).render(true);
    let sheet = sheet
        .render(html! { <Stack>{close}</Stack> })
        .expect("Open sheet");
    let (core, mut view, limits) = mount(html! { <Stack dir="rtl">{sheet}</Stack> }).await;
    let sheet = find(view.root(), "preferences-sheet").unwrap();
    assert_eq!(
        sheet.classes(),
        "sheet sheet-end sheet-overlay sheet-overlay-closable"
    );
    tap(&core, &mut view, "sheet-done", &limits).await;
    assert!(find(view.root(), "preferences-sheet").is_none());
}

// WHY: Reduced motion must leave the same loading information reachable.
// WHAT: Replay a sweep once and suppress its animation while reduced motion is active.
#[valtron_test]
async fn shimmer_replay_preserves_the_loading_label_in_reduced_motion() {
    let mut shimmer = Shimmer::new("orders-loading", "Loading orders");
    assert!(shimmer.replay());
    assert!(!shimmer.replay());
    shimmer.set_reduced_motion(true);
    let (_, view, _) = mount_with_opener(shimmer.render()).await;
    let loading = find(view.root(), "orders-loading").unwrap();
    assert_eq!(loading.label(), Some("Loading orders"));
    assert_eq!(
        loading.classes(),
        "shimmer shimmer-static shimmer-color-auto shimmer-spread-rel-300 shimmer-forward shimmer-duration-ms-2000"
    );
    assert!(!shimmer.replay());
}

// WHY: Content must replace placeholders when a request finishes.
// WHAT: Render accessible loading and then real content at the same named slot.
#[valtron_test]
async fn skeleton_replaces_the_placeholder_with_content() {
    let skeleton = Skeleton::new("profile", "Loading profile");
    let (_, loading, _) = mount_with_opener(skeleton.render(None)).await;
    assert_eq!(
        find(loading.root(), "profile").unwrap().label(),
        Some("Loading profile")
    );
    let (_, ready, _) =
        mount_with_opener(skeleton.render(Some(html! { <Text id="person-name">Maya Chen</Text> })))
            .await;
    let profile = find(ready.root(), "profile").unwrap();
    assert_eq!(profile.label(), None);
    assert_eq!(
        find(profile, "person-name").unwrap().text(),
        Some("Maya Chen")
    );
}

// WHY: Indeterminate variants must keep one readable status label.
// WHAT: The default and compact variants keep their status and cannot take focus.
#[valtron_test]
async fn spinner_variants_keep_the_same_indeterminate_status() {
    let normal = Spinner::new("loading", "Loading projects").render();
    let compact = Spinner::new("loading-compact", "Loading projects")
        .compact()
        .render();
    let (_, view, _) = mount(html! { <Stack>{normal}{compact}</Stack> }).await;
    for id in ["loading", "loading-compact"] {
        let status = find(view.root(), id).unwrap();
        assert_eq!(status.label(), Some("Loading projects"));
        assert!(status.tap_action().is_none());
    }
}

// WHY: Removing the source command must also remove its orphaned hint.
// WHAT: Show a hint when its trigger exists and remove it when the trigger disappears.
#[valtron_test]
async fn tooltip_removes_its_hint_with_the_trigger() {
    let mut tooltip = Tooltip::new("publish-tip", "Publish sends this draft");
    assert!(tooltip.show());
    let opener = Button::new("publish", "Publish", RESET).render(true);
    let (_, visible, _) = mount_with_opener(tooltip.render(Some(opener))).await;
    assert_eq!(
        find(visible.root(), "publish-tip").unwrap().text(),
        Some("Publish sends this draft")
    );
    let (_, removed, _) = mount_with_opener(tooltip.render(None)).await;
    assert!(find(removed.root(), "publish-tip").is_none());
    assert!(find(removed.root(), OUTSIDE)
        .unwrap()
        .tap_action()
        .is_some());
}

// WHY: A popup must follow its named trigger and disappear when the trigger leaves the view.
// WHAT: Resolve the same trigger as the desktop renderer after a sibling reorder and removal.
#[valtron_test]
async fn desktop_popup_resolves_the_named_trigger_and_drops_an_orphan() {
    let mut popover = Popover::new("format-options", "Formatting options").with_anchor("format");
    assert!(popover.open());
    let panel = popover.render(html! { <Text>Format text</Text> }).unwrap();
    let opener = Button::new("format", "Format", RESET).render(true);
    let before = html! { <Stack>{panel.clone()}{opener}<Text>Other content</Text></Stack> };
    let (_, view, _) = mount(before).await;
    let trigger = find(view.root(), "format").unwrap();
    let attached = view.anchored_popups(trigger.id());
    assert_eq!(attached.len(), 1);
    assert_eq!(attached[0].name(), Some("format-options"));

    let unrelated = Button::new("other", "Other command", RESET).render(true);
    let (_, orphan, _) = mount(html! { <Stack>{unrelated}{panel}</Stack> }).await;
    let trigger = find(orphan.root(), "other").unwrap();
    assert!(orphan.anchored_popups(trigger.id()).is_empty());
}

// WHY: Supporting content near a viewport edge must remain adjacent to its trigger and visible.
// WHAT: Observe both laid-out rectangles in a simulated window.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn desktop_popup_flips_above_a_trigger_near_the_bottom_edge() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

    let mut popover = Popover::new("popup", "Formatting options").with_anchor("format");
    popover.open();
    let panel = popover
        .render(html! { <Stack height="64"><Text>Format text</Text></Stack> })
        .unwrap();
    let trigger = Button::new("format", "Format", RESET).render(true);
    let (_, view, _) = mount(html! {
        <Stack><Stack height="110" />{trigger}{panel}</Stack>
    })
    .await;
    let desktop = HeadlessDesktop::open(view, size(px(280.), px(160.)));
    let opener = desktop.named_bounds("format").expect("Trigger bounds");
    let popup = desktop.named_bounds("popup").expect("Popup bounds");
    assert!(popup.top() >= px(0.));
    assert!(popup.bottom() <= opener.top());
    assert!(popup.left() >= px(0.));
    assert!(popup.right() <= px(280.));
}
