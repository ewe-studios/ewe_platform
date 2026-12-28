//! Verify native system notification permission prompting, delivery, and headless isolation.

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use foundation_ui::components::Button;
use foundation_ui_native::{
    desktop::{
        DesktopView, NotificationAuthorization, NotificationDeliveryOutcome,
        RecordingNotificationBackend, SystemNotificationController, SystemNotificationRequest,
        SYSTEM_NOTIFICATION_BODY_CLASS, SYSTEM_NOTIFICATION_REQUEST_CLASS,
        SYSTEM_NOTIFICATION_TITLE_CLASS,
    },
    EventInput, NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

struct SystemOnlyFixture {
    clicks: Arc<AtomicUsize>,
}

impl SystemOnlyFixture {
    fn render(&self) -> foundation_ui_runtime::view::template_types::Html {
        let count = self.clicks.load(Ordering::Relaxed);
        let trigger = Button::new(
            "notif-sys-only",
            "System only",
            "host:system_notification_fixture",
        )
        .with_value("sys-only")
        .render(true);
        let requests: Vec<_> = (1..=count)
            .map(|index| {
                html! {
                    <Stack
                        id={format!("notif-system-delivery-{index}")}
                        class={SYSTEM_NOTIFICATION_REQUEST_CLASS}
                        hidden="true"
                    >
                        <Text class={SYSTEM_NOTIFICATION_TITLE_CLASS} hidden="true">
                            {"Build finished"}
                        </Text>
                        <Text class={SYSTEM_NOTIFICATION_BODY_CLASS} hidden="true">
                            {"Delivered straight to the notification center."}
                        </Text>
                    </Stack>
                }
            })
            .collect();
        html! {
            <Stack id="sys-notif-root" padding="16" spacing="12">
                {trigger}
                {requests}
            </Stack>
        }
    }
}

#[foundation_ui_runtime::view_defaults(name = "system_notification_fixture")]
impl RenderPlatform for SystemOnlyFixture {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        if event.event_name == "tap" && event.input_value == "sys-only" {
            self.clicks.fetch_add(1, Ordering::Relaxed);
        }
        index_content(ctx, self.render()).await
    }
}

fn build_fixture() -> (Arc<NativeCore>, DesktopView) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions
        .register(SystemOnlyFixture {
            clicks: Arc::new(AtomicUsize::new(0)),
        })
        .expect("Register system notification fixture");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes =
        foundation_core::valtron::block_on_future_scoped(core.open_index::<SystemOnlyFixture>())
            .expect("Open system notification fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify system notification frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount system notification view");
    (core, view)
}

fn trigger_sys_only(core: &Arc<NativeCore>, view: &mut DesktopView) {
    let (reference, event) = find_tap_action(view.root(), "notif-sys-only")
        .expect("Locate notif-sys-only button action");
    let bytes = foundation_core::valtron::block_on_future_scoped(core.trigger(reference, event))
        .expect("Trigger sys-only action")
        .expect("Receive sys-only frame");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify sys-only reply frame");
    view.apply_frame(&frame, &limits)
        .expect("Apply sys-only reply frame");
}

fn find_tap_action(
    node: &foundation_ui_native::desktop::DesktopNode,
    name: &str,
) -> Option<(String, EventInput)> {
    if node.name() == Some(name) {
        return node
            .tap_action()
            .map(|(reference, event)| (reference.to_owned(), event));
    }
    for child in node.children() {
        if let Some(found) = find_tap_action(child, name) {
            return Some(found);
        }
    }
    None
}

// WHY: First SystemOnly click must prompt when permission is undetermined, then deliver on grant.
#[test]
fn system_notification_first_click_requests_permission_then_delivers_on_grant() {
    let (core, mut view) = build_fixture();
    let backend = Arc::new(RecordingNotificationBackend::new(
        NotificationAuthorization::NotDetermined,
        NotificationAuthorization::Authorized,
    ));
    let mut controller = SystemNotificationController::new(Arc::clone(&backend) as _);

    assert_eq!(controller.reconcile(view.root()).len(), 0);
    assert_eq!(backend.status_checks(), 0);
    assert_eq!(backend.permission_requests(), 0);

    trigger_sys_only(&core, &mut view);
    let results = controller.reconcile(view.root());
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].1, Ok(NotificationDeliveryOutcome::Delivered));
    assert_eq!(backend.status_checks(), 1);
    assert_eq!(backend.permission_requests(), 1);
    assert_eq!(backend.authorization(), NotificationAuthorization::Authorized);
    assert_eq!(
        backend.delivered(),
        vec![SystemNotificationRequest {
            id: "notif-system-delivery-1".into(),
            title: "Build finished".into(),
            body: "Delivered straight to the notification center.".into(),
        }]
    );
}

// WHY: Subsequent SystemOnly clicks must deliver immediately without re-prompting or duplicating.
#[test]
fn system_notification_subsequent_clicks_deliver_without_reprompting() {
    let (core, mut view) = build_fixture();
    let backend = Arc::new(RecordingNotificationBackend::new(
        NotificationAuthorization::NotDetermined,
        NotificationAuthorization::Authorized,
    ));
    let mut controller = SystemNotificationController::new(Arc::clone(&backend) as _);

    trigger_sys_only(&core, &mut view);
    let first = controller.reconcile(view.root());
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].1, Ok(NotificationDeliveryOutcome::Delivered));
    assert_eq!(backend.permission_requests(), 1);

    // Reconciling the same frame again must not duplicate delivery.
    assert_eq!(controller.reconcile(view.root()).len(), 0);
    assert_eq!(backend.delivered().len(), 1);

    // Second and third clicks deliver immediately without prompting again.
    trigger_sys_only(&core, &mut view);
    let second = controller.reconcile(view.root());
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].1, Ok(NotificationDeliveryOutcome::Delivered));

    trigger_sys_only(&core, &mut view);
    let third = controller.reconcile(view.root());
    assert_eq!(third.len(), 1);
    assert_eq!(third[0].1, Ok(NotificationDeliveryOutcome::Delivered));

    assert_eq!(backend.status_checks(), 1);
    assert_eq!(backend.permission_requests(), 1);
    assert_eq!(backend.delivered().len(), 3);
    assert_eq!(backend.delivered()[1].id, "notif-system-delivery-2");
    assert_eq!(backend.delivered()[2].id, "notif-system-delivery-3");
}

// WHY: Denied permission must report cleanly without crashing or delivering notifications.
#[test]
fn system_notification_denied_permission_reports_cleanly_without_crashing() {
    let (core, mut view) = build_fixture();
    let backend = Arc::new(RecordingNotificationBackend::new(
        NotificationAuthorization::NotDetermined,
        NotificationAuthorization::Denied,
    ));
    let mut controller = SystemNotificationController::new(Arc::clone(&backend) as _);

    trigger_sys_only(&core, &mut view);
    let first = controller.reconcile(view.root());
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].1, Ok(NotificationDeliveryOutcome::Denied));
    assert_eq!(backend.permission_requests(), 1);
    assert_eq!(backend.delivered().len(), 0);

    // A second click sees Denied status and does not re-prompt or deliver.
    trigger_sys_only(&core, &mut view);
    let second = controller.reconcile(view.root());
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].1, Ok(NotificationDeliveryOutcome::Denied));
    assert_eq!(backend.permission_requests(), 1);
    assert_eq!(backend.delivered().len(), 0);
}

// WHY: HeadlessDesktop must use its in-memory notification backend and never spawn OS popups.
#[cfg(feature = "desktop-headless-tests")]
#[test]
fn system_notification_headless_desktop_never_spawns_os_dialog() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

    let (core, view) = build_fixture();
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(640.0), px(480.0)));

    assert!(host.invoke_named("notif-sys-only"));
    host.redraw();
    assert!(host.surface_error().is_none());

    assert!(host.invoke_named("notif-sys-only"));
    host.redraw();
    assert!(host.surface_error().is_none());
}
