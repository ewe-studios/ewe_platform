//! Check native pointer and keyboard triggers for anchored supporting content.

use std::{sync::Mutex, time::Duration};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    overlays::{HoverCard, Popover, Tooltip},
    pickers::{Combobox, ComboboxOption, ComboboxState},
    Button, ToolbarOption, ToolbarSelect,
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
    desktop.advance_animation(Duration::from_millis(600));
    let card = desktop
        .named_bounds("help-card")
        .expect("Hover enters the card");
    desktop.pointer_hover(card.center());
    desktop.redraw();
    assert!(desktop.named_bounds("help-card").is_some());
    desktop.pointer_hover(outside);
    desktop.advance_animation(Duration::from_millis(300));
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

// WHY: A long hover card owns its scrolling while the current page remains in place.
#[valtron_test]
async fn catalog_last_column_hover_card_scrolls_to_its_final_line() {
    let trigger = Button::new("long-help-trigger", "Help", FEEDBACK).render(true);
    let rows = (1..=16).map(|line| {
        let name = format!("long-help-{line}");
        html! { <Stack id={name} height="24"><Text>{format!("Line {line}")}</Text></Stack> }
    });
    let card = HoverCard::new("long-help-card", "Long help")
        .with_desktop_trigger("long-help-trigger")
        .render(html! { <Stack width="160" height="96"><Scroll id="long-help-scroll">{rows}</Scroll></Stack> });
    let (_, view, _) = mount(html! {
        <Stack>
            <Stack id="parent-reading-line" height="24"><Text>Keep reading</Text></Stack>
            {trigger}{card}
        </Stack>
    })
    .await;
    let mut host = HeadlessDesktop::open(view, size(px(420.), px(300.)));
    let parent = host.named_bounds("parent-reading-line").unwrap();
    host.pointer_hover(host.named_bounds("long-help-trigger").unwrap().center());
    host.advance_animation(Duration::from_millis(600));
    let viewport = host.named_bounds("long-help-scroll").unwrap();
    let last_before = host.named_bounds("long-help-16").unwrap();
    assert!(
        last_before.bottom() > viewport.bottom(),
        "{last_before:?} in {viewport:?}"
    );
    host.scroll_event(gpui::ScrollEvent {
        position: viewport.center(),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-500.))),
        touch_phase: gpui::TouchPhase::Moved,
        modifiers: gpui::Modifiers::default(),
        source: gpui::ScrollSource::Pointer,
    });
    host.redraw();
    let last = host.named_bounds("long-help-16").unwrap();
    assert!(last.top() >= viewport.top() && last.bottom() <= viewport.bottom());
    host.pointer_hover(point(px(410.), px(290.)));
    host.advance_animation(Duration::from_millis(300));
    assert!(host.named_bounds("long-help-card").is_none());
    assert_eq!(host.named_bounds("parent-reading-line"), Some(parent));
}

// WHY: Non-dropdown popovers must share the popover_style surface, 4px gap, and bounded offset.
#[valtron_test]
async fn desktop_popup_frame_uses_popover_style_gap_and_bounded_offset() {
    let mut popover = Popover::new("plain-popup", "Details")
        .with_anchor("plain-trigger")
        .with_utility_classes("popup-bounded");
    popover.open();
    let panel = popover
        .render(html! { <Stack width="120" height="48"><Text>Body</Text></Stack> })
        .unwrap();
    let trigger = Button::new("plain-trigger", "Open", FEEDBACK).render(true);
    let (_, view, _) = mount(html! {
        <Stack class="popup-boundary" width="320" height="240">{trigger}{panel}</Stack>
    })
    .await;
    let mut desktop = HeadlessDesktop::open(view, size(px(320.), px(240.)));
    let opener = desktop.named_bounds("plain-trigger").expect("Trigger bounds");
    let popup = desktop.named_bounds("plain-popup").expect("Popup bounds");
    assert_eq!(popup.top() - opener.bottom(), px(4.));

    let scale = desktop.scale_factor();
    let scaled_popup = popup.scale(scale);
    let has_muddy_border = desktop
        .painted_quads()
        .into_iter()
        .filter(|q| q.bounds == scaled_popup)
        .any(|q| q.border_color.to_rgb() == gpui::rgb(0x0077_6985));
    assert!(!has_muddy_border);

    let shadows = desktop.painted_shadows();
    assert!(shadows.iter().any(|s| scaled_popup.contains(&s.shape_bounds.center())));
}

struct MultiPopupFixture {
    popover: Popover,
    combobox: ComboboxState,
    toolbar_open: bool,
    mount: Option<MountedView>,
}

fn multi_popup_view(state: &MultiPopupFixture) -> Html {
    let pop_trigger =
        Button::new("multi-pop-trigger", "Popover", "host:desktop_multi_pop_toggle").render(true);
    let pop_panel = state
        .popover
        .render(html! { <Stack width="120" height="40"><Text>Inside</Text></Stack> });
    let combo = Combobox::new(
        "multi-combo",
        "Framework",
        "Select...",
        "host:desktop_multi_combo",
        vec![ComboboxOption::new("Rust"), ComboboxOption::new("Zig")],
    )
    .render(&state.combobox);
    let select = ToolbarSelect::new(
        "multi-select",
        "Size",
        "Medium",
        "host:desktop_multi_select",
        vec![ToolbarOption::new("md", "Medium")],
    )
    .render(Some("md"), state.toolbar_open, true);
    html! {
        <Stack id="multi-popup-root" width="480" height="640">
            <Stack id="multi-bg" height="24"><Text>Background</Text></Stack>
            {pop_trigger}{pop_panel}{combo}{select}
        </Stack>
    }
}

#[action(host)]
async fn desktop_multi_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<MultiPopupFixture>>().expect("Multi fixture");
    let mut state = state.lock().unwrap();
    let view = multi_popup_view(&state);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &view, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_multi_pop_toggle(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<MultiPopupFixture>>().expect("Multi fixture");
    let mut state = state.lock().unwrap();
    if !state.popover.open() {
        let _ = state.popover.dismiss();
    }
    let root = multi_popup_view(&state);
    let mount = state.mount.as_mut().expect("Mounted fixture");
    mount.replace_named(ctx, ctx.receiver(), "multi-popup-root", &root, None::<&()>)
}

#[action(host)]
async fn desktop_multi_combo(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<MultiPopupFixture>>().expect("Multi fixture");
    let mut state = state.lock().unwrap();
    let control = Combobox::new(
        "multi-combo",
        "Framework",
        "Select...",
        "host:desktop_multi_combo",
        vec![ComboboxOption::new("Rust"), ComboboxOption::new("Zig")],
    );
    let suffix = event.input_value.strip_prefix("multi-combo-").unwrap_or("");
    let _ = control.apply(&mut state.combobox, suffix);
    let root = multi_popup_view(&state);
    let mount = state.mount.as_mut().expect("Mounted fixture");
    mount.replace_named(ctx, ctx.receiver(), "multi-popup-root", &root, None::<&()>)
}

#[action(host)]
async fn desktop_multi_select(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<MultiPopupFixture>>().expect("Multi fixture");
    let mut state = state.lock().unwrap();
    state.toolbar_open = event.input_value == "open";
    let root = multi_popup_view(&state);
    let mount = state.mount.as_mut().expect("Mounted fixture");
    mount.replace_named(ctx, ctx.receiver(), "multi-popup-root", &root, None::<&()>)
}

// WHY: Clicking outside any open desktop popup must dismiss it cleanly without double-toggling its trigger.
#[valtron_test]
async fn desktop_all_popups_dismiss_on_outside_click() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(MultiPopupFixture {
        popover: Popover::new("multi-pop-pane", "Popover").with_anchor("multi-pop-trigger"),
        combobox: ComboboxState::new(),
        toolbar_open: false,
        mount: None,
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_multi_index).unwrap();
    actions.register(desktop_multi_pop_toggle).unwrap();
    actions.register(desktop_multi_combo).unwrap();
    actions.register(desktop_multi_select).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_multi_index".into())
        .await
        .unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(480.), px(640.)));
    let bg = desktop.named_bounds("multi-bg").unwrap().center();

    // Plain Popover without dismiss-on-trigger closes on outside click.
    let pop_trigger = desktop.named_bounds("multi-pop-trigger").unwrap().center();
    desktop.pointer_press(pop_trigger);
    desktop.pointer_release(pop_trigger);
    desktop.redraw();
    assert!(desktop.named_bounds("multi-pop-pane").is_some());
    desktop.pointer_press(bg);
    desktop.pointer_release(bg);
    desktop.redraw();
    assert!(desktop.named_bounds("multi-pop-pane").is_none());

    // Combobox closes on outside click and on clicking its own trigger again.
    let combo_trigger = desktop.named_bounds("multi-combo-trigger").unwrap().center();
    desktop.pointer_press(combo_trigger);
    desktop.pointer_release(combo_trigger);
    desktop.redraw();
    assert!(desktop.named_bounds("multi-combo-popup").is_some());
    desktop.pointer_press(bg);
    desktop.pointer_release(bg);
    desktop.redraw();
    assert!(desktop.named_bounds("multi-combo-popup").is_none());

    desktop.pointer_press(combo_trigger);
    desktop.pointer_release(combo_trigger);
    desktop.redraw();
    assert!(desktop.named_bounds("multi-combo-popup").is_some());
    desktop.pointer_press(combo_trigger);
    desktop.pointer_release(combo_trigger);
    desktop.redraw();
    assert!(desktop.named_bounds("multi-combo-popup").is_none());

    // ToolbarSelect dropdown closes on outside click.
    let select_trigger = desktop.named_bounds("multi-select-trigger").unwrap().center();
    desktop.pointer_press(select_trigger);
    desktop.pointer_release(select_trigger);
    desktop.redraw();
    assert!(desktop.named_bounds("multi-select-menu").is_some());
    desktop.pointer_press(bg);
    desktop.pointer_release(bg);
    desktop.redraw();
    assert!(desktop.named_bounds("multi-select-menu").is_none());
}
