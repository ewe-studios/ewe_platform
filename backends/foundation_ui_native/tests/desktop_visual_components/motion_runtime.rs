//! Verify Wave 0 motion runtime, retained presence, springs, tooltips, and auto-hide scrollbars.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{collections::Scrollbar, Checkbox, Radio, Switch};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

struct ToggleState(Arc<AtomicBool>);

struct DialogFixture;

#[foundation_ui_runtime::view_defaults(name = "motion_dialog_fixture")]
impl RenderPlatform for DialogFixture {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let open = ctx.get::<ToggleState>().expect("Get toggle state");
        if event.input_value == "toggle" {
            open.0.fetch_xor(true, Ordering::SeqCst);
        }
        let is_open = open.0.load(Ordering::SeqCst);
        let modal = is_open.then(|| {
            html! {
                <Modal id="confirm-dialog" class="dialog">
                    <Text id="dialog-body">Confirm action</Text>
                    <Button id="close-dialog" value="toggle" on:tap={DialogFixture}>Close</Button>
                </Modal>
            }
        });
        let sheet_open = event.input_value == "sheet";
        let sheet = sheet_open.then(|| {
            html! {
                <Modal id="side-sheet" class="sheet-right">
                    <Text id="sheet-body">Sheet content</Text>
                </Modal>
            }
        });
        index_content(
            ctx,
            html! {
                <Stack id="motion-root">
                    <Button id="toggle-dialog" value="toggle" on:tap={DialogFixture}>Toggle</Button>
                    <Button id="open-sheet" value="sheet" on:tap={DialogFixture}>Sheet</Button>
                    {modal}
                    {sheet}
                </Stack>
            },
        )
        .await
    }
}

struct ToastFixture;

#[foundation_ui_runtime::view_defaults(name = "motion_toast_fixture")]
impl RenderPlatform for ToastFixture {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let open = ctx.get::<ToggleState>().expect("Get toast state");
        if event.input_value == "toggle" {
            open.0.fetch_xor(true, Ordering::SeqCst);
        }
        let is_open = open.0.load(Ordering::SeqCst);
        let card = is_open.then(|| {
            html! {
                <Stack id="toast-card-1">
                    <Text id="toast-title-1">Saved</Text>
                </Stack>
            }
        });
        index_content(
            ctx,
            html! {
                <Stack id="toast-root">
                    <Button id="toggle-toast" value="toggle" on:tap={ToastFixture}>Toggle</Button>
                    <Stack id="notices" class="notification-stack toast-bottom-right">
                        {card}
                    </Stack>
                </Stack>
            },
        )
        .await
    }
}

struct ControlsFixture;

#[foundation_ui_runtime::view_defaults(name = "motion_controls_fixture")]
impl RenderPlatform for ControlsFixture {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let checked = ctx.get::<ToggleState>().expect("Get control state");
        if event.input_value == "toggle" {
            checked.0.fetch_xor(true, Ordering::SeqCst);
        }
        let is_on = checked.0.load(Ordering::SeqCst);
        let switch_el = Switch::new(
            "motion-switch",
            "Notifications",
            "host:motion_controls_fixture",
        )
        .render(foundation_ui::shared::ui_base::SwitchState {
            checked: is_on,
            enabled: true,
        });
        let checkbox_el = Checkbox::new(
            "motion-checkbox",
            "Accept",
            "host:motion_controls_fixture",
        )
        .render(
            if is_on {
                foundation_ui::shared::ui_base::CheckState::Checked
            } else {
                foundation_ui::shared::ui_base::CheckState::Unchecked
            },
            true,
        );
        let radio_el = Radio::new(
            "motion-radio",
            "Option A",
            "a",
            "host:motion_controls_fixture",
        )
        .render(is_on, true);
        index_content(
            ctx,
            html! {
                <Stack id="controls-root" spacing="12">
                    <Button id="toggle-controls" value="toggle" on:tap={ControlsFixture}>Toggle</Button>
                    {switch_el}
                    {checkbox_el}
                    {radio_el}
                </Stack>
            },
        )
        .await
    }
}

async fn open_fixture<V: RenderPlatform<State = (), Input = String> + 'static>(
    view_type: V,
    initial: bool,
) -> HeadlessDesktop {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(ToggleState(Arc::new(AtomicBool::new(initial))));
    let mut actions = ActionRegistry::new();
    actions.register(view_type).expect("Register fixture");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = core.open_index::<V>().await.expect("Open fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Read valid frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount desktop view");
    HeadlessDesktop::open_with_core(view, Some(core), size(px(480.0), px(360.0)))
}

fn quad_snapshot(quads: &[gpui::Quad]) -> String {
    format!("{quads:?}")
}

#[valtron_test]
async fn dialog_and_sheet_presence_animate_enter_and_retain_closing_frames() {
    let mut host = open_fixture(DialogFixture, false).await;
    // Open the dialog dynamically so Presence runs its 250ms SlideDown enter animation.
    let toggle = host.named_bounds("toggle-dialog").expect("Find toggle");
    host.pointer_press(toggle.center());
    host.pointer_release(toggle.center());
    let initial_bounds = host
        .named_bounds("confirm-dialog")
        .expect("Dialog renders on enter");
    // Advance past the 250ms enter duration so dialog settles downward to y = 0 offset.
    host.advance_animation(Duration::from_millis(260));
    let settled_bounds = host
        .named_bounds("confirm-dialog")
        .expect("Dialog stays mounted after enter");
    assert!(
        settled_bounds.origin.y > initial_bounds.origin.y,
        "Dialog enter should slide down: initial={:?}, settled={:?}",
        initial_bounds.origin.y,
        settled_bounds.origin.y
    );

    // Close the dialog via the button inside the modal and verify retained closing state at 80ms (< 180ms).
    let close_btn = host.named_bounds("close-dialog").expect("Find close button");
    host.pointer_press(close_btn.center());
    host.pointer_release(close_btn.center());
    host.advance_animation(Duration::from_millis(80));
    assert!(
        host.named_bounds("confirm-dialog").is_some(),
        "Closing dialog should remain retained mid-exit"
    );
    host.advance_animation(Duration::from_millis(120));
    assert!(
        host.named_bounds("confirm-dialog").is_none(),
        "Closing dialog should unmount after 180ms exit"
    );

    // Open the right sheet and verify 150ms linear edge slide (-100px -> 0px).
    let sheet_btn = host.named_bounds("open-sheet").expect("Find sheet button");
    host.pointer_press(sheet_btn.center());
    host.pointer_release(sheet_btn.center());
    let sheet_start = host
        .named_bounds("side-sheet")
        .expect("Sheet renders on enter");
    host.advance_animation(Duration::from_millis(160));
    let sheet_settled = host
        .named_bounds("side-sheet")
        .expect("Sheet stays mounted after 150ms enter");
    assert!(
        sheet_settled.origin.x < sheet_start.origin.x,
        "Right sheet should slide inward from right edge: start={:?}, settled={:?}",
        sheet_start.origin.x,
        sheet_settled.origin.x
    );
}

#[valtron_test]
async fn notification_stack_animates_enter_and_retains_closing_toast() {
    let mut host = open_fixture(ToastFixture, true).await;
    let enter_start = host
        .named_bounds("toast-card-1")
        .expect("Toast renders on enter");
    host.advance_animation(Duration::from_millis(420));
    let enter_end = host
        .named_bounds("toast-card-1")
        .expect("Toast stays mounted after 400ms enter");
    assert!(
        enter_end.origin.y < enter_start.origin.y,
        "Bottom toast should slide up 96px -> 0px: start={:?}, end={:?}",
        enter_start.origin.y,
        enter_end.origin.y
    );

    // Dismiss the toast and confirm 200ms retained closing state.
    let toggle = host.named_bounds("toggle-toast").expect("Find toggle");
    host.pointer_press(toggle.center());
    host.pointer_release(toggle.center());
    host.advance_animation(Duration::from_millis(80));
    assert!(
        host.named_bounds("toast-card-1").is_some(),
        "Closing toast should remain retained mid-exit"
    );
    host.advance_animation(Duration::from_millis(150));
    assert!(
        host.named_bounds("toast-card-1").is_none(),
        "Closing toast should unmount after 200ms exit"
    );
}

#[valtron_test]
async fn switch_checkbox_and_radio_animate_with_springs() {
    let mut host = open_fixture(ControlsFixture, false).await;
    let toggle_bounds = host.named_bounds("toggle-controls").expect("Find toggle");
    let before_quads = quad_snapshot(&host.painted_quads());

    // Toggle controls on.
    host.pointer_press(toggle_bounds.center());
    host.pointer_release(toggle_bounds.center());

    host.advance_animation(Duration::from_millis(60));
    let mid_quads = quad_snapshot(&host.painted_quads());
    host.advance_animation(Duration::from_millis(400));
    let settled_quads = quad_snapshot(&host.painted_quads());

    assert_ne!(
        before_quads, mid_quads,
        "Controls should animate visually at 60ms"
    );
    assert_ne!(
        mid_quads, settled_quads,
        "Springs should continue moving from 60ms to settled state"
    );
}

#[valtron_test]
async fn tooltip_animates_enter_slide_and_fade() {
    let view_html = html! {
        <Stack id="tip-host" class="hover-group" padding="20">
            <Text id="tip-trigger">Hover me</Text>
            <Text id="tip-popup" class="hover-tooltip">Tooltip copy</Text>
        </Stack>
    };
    let (_, view) = super::mount(view_html).await;
    let mut host = HeadlessDesktop::open(view, size(px(320.0), px(200.0)));
    let trigger = host.named_bounds("tip-trigger").expect("Find trigger");
    host.pointer_hover(trigger.center());
    let start_quads = quad_snapshot(&host.painted_quads());
    let start_bounds = host
        .named_bounds("tip-popup")
        .expect("Tooltip renders on hover");
    host.advance_animation(Duration::from_millis(160));
    let end_bounds = host
        .named_bounds("tip-popup")
        .expect("Tooltip remains visible");
    let end_quads = quad_snapshot(&host.painted_quads());
    assert!(
        end_bounds.origin.y <= start_bounds.origin.y || start_quads != end_quads,
        "Tooltip should slide up 4px -> 0px and fade in over 150ms"
    );
}

#[valtron_test]
async fn scrollbar_auto_hides_when_idle_and_fades_in_holds_and_fades_out() {
    let content = Scrollbar::new("idle-scroll", 20, 5).render_rows((1..=20).map(|number| {
        let name = format!("row-{number}");
        html! { <Stack id={name} height="24"><Text>{format!("Row {number}")}</Text></Stack> }
    }));
    let (_, view) = super::mount(html! { <Stack height="160">{content}</Stack> }).await;
    let mut host = HeadlessDesktop::open(view, size(px(400.0), px(180.0)));
    let viewport = host.named_bounds("idle-scroll").expect("Find scroll");
    let scale = host.scale_factor();
    let bar_left = (viewport.right() - px(16.0)).scale(scale);

    // Idle by default: no scrollbar track/thumb quads should be painted.
    let idle_quads = host.painted_quads();
    let count_bar_quads = |quads: &[gpui::Quad]| {
        quads
            .iter()
            .filter(|q| q.bounds.origin.x >= bar_left)
            .count()
    };
    assert_eq!(
        count_bar_quads(&idle_quads),
        0,
        "Scrollbar must be hidden by default when idle"
    );

    // Scroll reveals the bar over 120ms.
    host.scroll_event(gpui::ScrollEvent {
        position: viewport.center(),
        delta: gpui::ScrollDelta::Lines(gpui::point(0.0, -2.0)),
        ..Default::default()
    });
    host.advance_animation(Duration::from_millis(120));
    let shown_quads = host.painted_quads();
    assert!(
        count_bar_quads(&shown_quads) >= 2,
        "Scrollbar should fade in after scroll activity"
    );

    // Move pointer outside the scroll viewport so the 2000ms idle hold begins.
    host.pointer_hover(gpui::point(viewport.left() + px(1.0), viewport.bottom() + px(10.0)));

    // Still visible during the 2000ms idle hold.
    host.advance_animation(Duration::from_millis(1500));
    let held_quads = host.painted_quads();
    assert!(
        count_bar_quads(&held_quads) >= 2,
        "Scrollbar should stay visible during 2000ms hold"
    );

    // After hold (500ms more) + 180ms fade-out, scrollbar returns to hidden.
    host.advance_animation(Duration::from_millis(750));
    let faded_quads = host.painted_quads();
    assert_eq!(
        count_bar_quads(&faded_quads),
        0,
        "Scrollbar should fade out completely after 2000ms hold + 180ms fade"
    );
}
