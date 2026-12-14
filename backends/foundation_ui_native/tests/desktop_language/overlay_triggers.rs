//! Check native pointer and keyboard triggers for anchored supporting content.

use std::sync::Mutex;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    overlays::{HoverCard, Popover, Tooltip},
    Button,
};
use foundation_ui_native::{
    desktop::{point, px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{full_view_with_mount, template_types::Html, MountedView, ViewIds},
};

use super::content::{mount, FEEDBACK};

// WHY: Pointer movement from a trigger to its supporting content must keep the card open.
// WHAT: Enter the named trigger, cross to its card, and leave both bounds.
#[valtron_test]
async fn overlay_triggers_hover_card_stays_open_during_pointer_crossover() {
    let trigger = Button::new("help-trigger", "Help", FEEDBACK).render(true);
    let card = HoverCard::new("help-card", "Help card").with_desktop_trigger("help-trigger");
    let content = card.render(html! { <Stack height="64"><Text>Details</Text></Stack> });
    let (_, view, _) = mount(html! { <Stack>{trigger}{content}</Stack> }).await;
    let mut desktop = HeadlessDesktop::open(view, size(px(420.), px(300.)));

    let outside = point(px(410.), px(290.));
    desktop.pointer_hover(outside);
    assert!(desktop.named_bounds("help-card").is_none());
    let trigger = desktop.named_bounds("help-trigger").unwrap();
    desktop.pointer_hover(trigger.center());
    desktop.redraw();
    let card = desktop
        .named_bounds("help-card")
        .expect("Hover enters the card");
    desktop.pointer_hover(card.center());
    desktop.redraw();
    assert!(desktop.named_bounds("help-card").is_some());
    desktop.pointer_hover(outside);
    desktop.redraw();
    assert!(desktop.named_bounds("help-card").is_none());
}

// WHY: Keyboard users must receive the same hint as pointer users.
// WHAT: Focus a named trigger, dismiss its tooltip, and leave the trigger.
#[valtron_test]
async fn overlay_triggers_tooltip_follows_keyboard_focus_and_dismisses() {
    let first = Button::new("before-help", "Before", FEEDBACK).render(true);
    let trigger = Button::new("tooltip-trigger", "Field help", FEEDBACK).render(true);
    let last = Button::new("after-help", "After", FEEDBACK).render(true);
    let hint = Tooltip::new("field-hint", "Enter one project name")
        .with_desktop_trigger()
        .render(Some(trigger));
    let (_, view, _) = mount(html! { <Stack>{first}{hint}{last}</Stack> }).await;
    let mut desktop = HeadlessDesktop::open(view, size(px(420.), px(300.)));

    desktop.pointer_hover(point(px(410.), px(290.)));
    assert!(desktop.focus_named("before-help"));
    desktop.press_key("tab");
    assert_eq!(desktop.focused_name().as_deref(), Some("tooltip-trigger"));
    desktop.redraw();
    assert!(desktop.named_bounds("field-hint").is_some());
    desktop.press_key("escape");
    assert!(desktop.named_bounds("field-hint").is_none());
    assert_eq!(desktop.focused_name().as_deref(), Some("tooltip-trigger"));
    desktop.press_key("tab");
    assert_eq!(desktop.focused_name().as_deref(), Some("after-help"));
    assert!(desktop.named_bounds("field-hint").is_none());
}

struct PopoverDocument {
    pane: Popover,
    mount: Option<MountedView>,
    closes: usize,
}

fn popover_view(pane: &Popover) -> Html {
    let trigger = Button::new("format-trigger", "Format", "host:desktop_show_format").render(true);
    let contents = pane.render(html! {
        <Stack>
            <Text>Formatting options</Text>
            <CancelButton id="format-dismiss" on:tap={desktop_hide_format}>Close</CancelButton>
        </Stack>
    });
    html! { <Stack id="format-fixture">{trigger}{contents}</Stack> }
}

#[action(host)]
async fn desktop_format_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<PopoverDocument>>()
        .expect("Popover fixture");
    let mut state = state.lock().unwrap();
    let view = popover_view(&state.pane);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &view, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_show_format(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<PopoverDocument>>()
        .expect("Popover fixture");
    let mut state = state.lock().unwrap();
    assert!(state.pane.open());
    let root = popover_view(&state.pane);
    let mount = state.mount.as_mut().expect("Mounted format control");
    assert!(mount.owns_event("format-trigger", &event));
    mount.replace_named(ctx, ctx.receiver(), "format-fixture", &root, None::<&()>)
}

#[action(host)]
async fn desktop_hide_format(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<PopoverDocument>>()
        .expect("Popover fixture");
    let mut state = state.lock().unwrap();
    assert!(state.pane.dismiss());
    state.closes += 1;
    let root = popover_view(&state.pane);
    let mount = state.mount.as_mut().expect("Mounted format control");
    assert!(mount.owns_event("format-dismiss", &event));
    mount.replace_named(ctx, ctx.receiver(), "format-fixture", &root, None::<&()>)
}

// WHY: Closing a named popover must return keyboard focus to its trigger.
// WHAT: Open the popup, move focus inside it, and dismiss it once with Escape.
#[valtron_test]
async fn overlay_triggers_popover_escape_dispatches_once_and_returns_focus() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(PopoverDocument {
        pane: Popover::new("format-popup", "Format").with_anchor("format-trigger"),
        mount: None,
        closes: 0,
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_format_index).unwrap();
    actions.register(desktop_show_format).unwrap();
    actions.register(desktop_hide_format).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_format_index".into())
        .await
        .unwrap();
    let state = core.host_context().get::<Mutex<PopoverDocument>>().unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(300.)));

    assert!(desktop.focus_named("format-trigger"));
    desktop.press_key("enter");
    assert!(desktop.named_bounds("format-popup").is_some());
    assert!(desktop.focus_named("format-dismiss"));
    desktop.press_key("escape");
    assert!(desktop.named_bounds("format-popup").is_none());
    assert_eq!(desktop.focused_name().as_deref(), Some("format-trigger"));
    desktop.press_key("escape");
    assert_eq!(state.lock().unwrap().closes, 1);
}
