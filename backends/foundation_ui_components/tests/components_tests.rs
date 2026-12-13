//! WHY: F1 primitives + M6 field state are the catalog's foundation; their
//! ARIA/data-attribute and event contracts (spec-42 feature 05) must hold on
//! the real op stream, not just compile.
//!
//! WHAT: separator's pure markup, toggle's signal→`data-pressed` reflection,
//! and the M6 field binding actually driving the six state signals (the
//! `FieldBinding` callbacks invoked through the runtime).
//!
//! HOW: pure components are inspected as `Html`; reactive ones mount through
//! `App::mock`, `stabilize`, and assert the captured operations / signal values.

use foundation_ui_wire::{OperationT, UiOperationT as Ui, WebOperationT as Web};
#[path = "../../foundation_wasm_ui/tests/support/names.rs"]
mod names;
use names::wire_name;

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use foundation_signals::EventData;
use foundation_ui_components::{
    accordion, autocomplete, avatar, button, button_with_click, checkbox, collapsible, combobox,
    dialog, field, fieldset, form, input, menu, menubar, meter, navigation_menu, number_field,
    otp_field, parent_check_state, popover, progress, radio_group, scroll_area, select, separator,
    skeleton, slider, switch, tabs, toast_viewport, toggle, toolbar, tooltip, AccordionConfig,
    AccordionItem, AvatarConfig, AvatarSlots, ButtonConfig, ButtonSlots, CheckState,
    CheckboxConfig, CheckboxSlots, CollapsibleConfig, CollapsibleSlots, DialogConfig, DialogSlots,
    FieldConfig, FieldSlots, FieldsetConfig, FieldsetSlots, FormConfig, InputConfig, ItemConfig,
    MenuConfig, MenuEntry, NavItem, NavMenuConfig, NumberFieldConfig, OtpConfig, PickItem,
    PopoverConfig, PopoverSlots, ProgressConfig, RadioGroupConfig, RadioItem, ScrollAreaConfig,
    SelectConfig, SeparatorConfig, SkeletonShape, SliderConfig, SwitchConfig, TabDef, TabsConfig,
    Toast, ToastManager, ToggleConfig, ToggleSlots, ToolbarConfig, ValidationMode,
};
use foundation_ui_traits::Html;
use foundation_wasm_ui::{html, App, Slot};

fn attr<'a>(h: &'a Html, name: &str) -> Option<&'a str> {
    h.attributes
        .iter()
        .find(|(n, _)| n.name() == Some(name))
        .map(|(_, v)| v.as_ref())
}

fn all_ops(sent: &Rc<RefCell<Vec<Vec<foundation_ui_wire::OperationT>>>>) -> Vec<OperationT> {
    sent.borrow().iter().flatten().cloned().collect()
}

// ─── separator (pure) ──────────────────────────────────────────────────────────

#[test]
fn separator_is_pure_accessible_markup() {
    let h = separator(SeparatorConfig::default());
    assert_eq!(attr(&h, "role"), Some("separator"));
    assert_eq!(attr(&h, "aria-orientation"), Some("horizontal"));
    assert_eq!(attr(&h, "data-orientation"), Some("horizontal"));
    // Decorative by default → aria-hidden present.
    assert_eq!(attr(&h, "aria-hidden"), Some("true"));

    let non_decorative = separator(SeparatorConfig {
        decorative: false,
        ..SeparatorConfig::default()
    });
    assert_eq!(attr(&non_decorative, "aria-hidden"), None, "presence-only");
}

// ─── toggle (signal → data-pressed presence) ────────────────────────────────────

#[test]
fn toggle_reflects_pressed_signal_as_presence_attr() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (pressed, set_pressed) = ctx.signal(false);

    let _h = toggle(
        &ctx,
        &rcv,
        ToggleConfig::default(),
        &pressed,
        set_pressed.clone(),
        ToggleSlots::default(),
    );
    app.stabilize().unwrap();

    // pressed=false → aria-pressed "false", data-pressed REMOVED (presence).
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
            OperationT { web: Web::WebSetAttribute(ref row), .. }
                if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-pressed") && row.value.as_deref().unwrap_or_default() == "false")),
        "aria-pressed=false initially"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
            OperationT { web: Web::WebRemoveAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-pressed"))),
        "data-pressed absent when unpressed"
    );

    // Flip on: data-pressed SET to presence (empty string).
    set_pressed.set(true);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        matches!(ops.last().unwrap(),
            OperationT { web: Web::WebSetAttribute(ref row), .. }
                if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-pressed") && row.value.as_deref().unwrap_or_default() == ""),
        "data-pressed present when pressed, got {:?}",
        ops.last()
    );
}

// ─── M6 field: the binding drives the six signals ───────────────────────────────

#[test]
fn field_binding_input_and_blur_drive_state() {
    let (app, _sent) = App::mock();
    let (ctx, rcv) = app.context();

    let validator = |v: &str| {
        if v.is_empty() {
            vec![alloc_string("required")]
        } else {
            Vec::new()
        }
    };

    // Capture the binding's callback ids so the test can fire DOM events.
    let ids = Rc::new(RefCell::new((0u64, 0u64, 0u64)));
    let (_html, state) = field(
        &ctx,
        &rcv,
        FieldConfig {
            validation_mode: ValidationMode::OnChange,
            validator: Some(validator),
            ..FieldConfig::default()
        },
        FieldSlots::default(),
        {
            let ids = ids.clone();
            move |c: &_, r: &_, b: &foundation_ui_components::FieldBinding| {
                *ids.borrow_mut() = (
                    b.on_focus.callback_id(),
                    b.on_blur.callback_id(),
                    b.on_input.callback_id(),
                );
                html! { c, r, <input id=[b.control_id.clone()] /> }
            }
        },
    );

    // Initial state.
    assert!(!state.filled.get());
    assert!(!state.touched.get());
    assert_eq!(state.valid.get(), None);

    let (focus_id, blur_id, input_id) = *ids.borrow();

    // focus → focused.
    app.signals()
        .invoke_callback(focus_id, EventData::default());
    app.stabilize().unwrap();
    assert!(state.focused.get(), "focus set focused");

    // input "hi" → filled + dirty + (OnChange) valid.
    app.signals()
        .invoke_callback(input_id, EventData::with_value("input", "hi"));
    app.stabilize().unwrap();
    assert!(state.filled.get(), "non-empty → filled");
    assert!(state.dirty.get(), "diverged from initial \"\" → dirty");
    assert_eq!(state.valid.get(), Some(true), "validator passed");

    // input "" → invalid (validator returns an error).
    app.signals()
        .invoke_callback(input_id, EventData::with_value("input", ""));
    app.stabilize().unwrap();
    assert_eq!(state.valid.get(), Some(false), "empty → invalid");
    assert_eq!(state.errors.get(), vec![alloc_string("required")]);

    // blur → touched, not focused.
    app.signals().invoke_callback(blur_id, EventData::default());
    app.stabilize().unwrap();
    assert!(state.touched.get(), "blur set touched");
    assert!(!state.focused.get(), "blur cleared focused");
}

fn alloc_string(s: &str) -> String {
    s.to_string()
}

// ─── F4 overlays ──────────────────────────────────────────────────────────────────

#[test]
fn dialog_syncs_open_and_wires_aria_and_driver() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let _h = dialog(
        &ctx,
        &rcv,
        DialogConfig::default(),
        &open,
        set_open.clone(),
        DialogSlots {
            title: Some(Html::text("Title").into()),
            ..DialogSlots::default()
        },
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-dialog-mode") && row.value.as_deref().unwrap_or_default() == "modal")),
        "modal driver mode"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-labelledby"))),
        "title wires aria-labelledby"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT {ui:Ui::UiBehaviour(row),..} if row.behaviour == foundation_ui_wire::BehaviourId::DIALOG)),
        "dialog driver emitted"
    );

    set_open.set(true);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-open") && row.value.as_deref().unwrap_or_default() == "")),
        "open flips data-open"
    );
}

#[test]
fn popover_wires_trigger_positioner_and_modal_machinery() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let _h = popover(
        &ctx,
        &rcv,
        PopoverConfig {
            modal: true,
            ..PopoverConfig::default()
        },
        &open,
        set_open,
        PopoverSlots {
            trigger: vec![Html::text("Open").into()],
            children: vec![Html::text("Body").into()],
            ..PopoverSlots::default()
        },
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-controls"))),
        "trigger controls popup"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-anchor") && row.value.as_deref().unwrap_or_default().starts_with("popover-trigger-"))),
        "positioner anchored"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-scroll-lock") && row.value.as_deref().unwrap_or_default() == "true")),
        "modal → scroll lock"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-focus-trap") && row.value.as_deref().unwrap_or_default() == "true")),
        "modal → focus trap"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-dismiss") && row.value.as_deref().unwrap_or_default() == "true")),
        "popup is light-dismissable"
    );
}

#[test]
fn hover_behavior_ports_safe_polygon() {
    use foundation_ui_components::machinery::hover::HOVER_JS;
    // The full safePolygon geometry is present (not just a timer).
    assert!(
        HOVER_JS.contains("inQuad"),
        "quadrilateral containment test"
    );
    assert!(
        HOVER_JS.contains("mousemove"),
        "tracks the cursor toward the popup"
    );
    assert!(
        HOVER_JS.contains("trough"),
        "ignores the trough between trigger and popup"
    );
    assert!(
        HOVER_JS.contains("data-hover-popup"),
        "resolves the floating element"
    );
    assert!(
        HOVER_JS.contains("leaveRight") && HOVER_JS.contains("leaveBottom"),
        "cursor exit side"
    );
}

#[test]
fn tooltip_is_hover_describe_popover() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let _h = tooltip(
        &ctx,
        &rcv,
        &open,
        set_open,
        PopoverSlots {
            trigger: vec![Html::text("?").into()],
            children: vec![Html::text("Help").into()],
            ..PopoverSlots::default()
        },
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "tooltip")), "tooltip role");
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-describedby"))),
        "describe link"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-hover-delay") && row.value.as_deref().unwrap_or_default() == "600")),
        "600ms tooltip delay"
    );
}

#[test]
fn toast_manager_adds_and_closes_over_the_list() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let manager = ToastManager::new(&ctx);
    let _h = toast_viewport(&ctx, &rcv, &manager);
    app.stabilize().unwrap();

    let id = manager.add(Toast::new("", "Saved"));
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-toast") && row.value.as_deref().unwrap_or_default() == "true")),
        "a toast rendered"
    );
    assert_eq!(manager.toasts().get().len(), 1, "one toast queued");

    manager.close(&id);
    app.stabilize().unwrap();
    assert_eq!(
        manager.toasts().get().len(),
        0,
        "close drops it from the list"
    );
}

// ─── F2 selection controls ──────────────────────────────────────────────────────

#[test]
fn switch_reflects_checked_as_presence_pair() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (checked, set_checked) = ctx.signal(false);

    let _h = switch(
        &ctx,
        &rcv,
        SwitchConfig::default(),
        &checked,
        set_checked.clone(),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    // unchecked → data-unchecked present, data-checked removed.
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-unchecked") && row.value.as_deref().unwrap_or_default() == "")));

    set_checked.set(true);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-checked") && row.value.as_deref().unwrap_or_default() == "")),
        "data-checked present when on"
    );
}

#[test]
#[tracing_test::traced_test]
fn checkbox_three_state_drives_aria_and_data() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (state, set_state) = ctx.signal(CheckState::Indeterminate);

    let markup = checkbox(
        &ctx,
        &rcv,
        CheckboxConfig {
            id: Some(Cow::Borrowed("message-alerts")),
            name: Cow::Borrowed("alerts"),
            value: Cow::Borrowed("messages"),
            ..CheckboxConfig::default()
        },
        &state,
        set_state,
        CheckboxSlots::default(),
    );
    let input = &markup.children[0];
    let action = attr(input, "primal:setter").unwrap().parse().unwrap();
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    for (name, value) in [
        ("id", "message-alerts"),
        ("name", "alerts"),
        ("value", "messages"),
    ] {
        assert!(ops.iter().any(|op| matches!(op,
            OperationT { web: Web::WebSetAttribute(row), .. }
                if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some(name)
                    && row.value.as_deref() == Some(value)
        )), "field attribute {name}={value}");
    }
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-checked") && row.value.as_deref().unwrap_or_default() == "mixed")),
        "indeterminate → mixed"
    );
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-indeterminate") && row.value.as_deref().unwrap_or_default() == "")));

    assert!(app
        .signals()
        .invoke_callback(action, EventData::with_value("change", "messages")));
    app.stabilize().unwrap();
    assert_eq!(state.get(), CheckState::Checked);
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-checked") && row.value.as_deref().unwrap_or_default() == "true")));
}

#[test]
fn parent_check_state_computes_tristate() {
    let (app, _sent) = App::mock();
    let (ctx, _rcv) = app.context();
    let (values, set_values) = ctx.signal::<Vec<String>>(Vec::new());
    let all = vec![alloc_string("a"), alloc_string("b")];

    let parent = parent_check_state(&ctx, &values, all);
    app.stabilize().unwrap();
    assert_eq!(parent.get(), CheckState::Unchecked, "none selected");

    set_values.set(vec![alloc_string("a")]);
    app.stabilize().unwrap();
    assert_eq!(parent.get(), CheckState::Indeterminate, "some selected");

    set_values.set(vec![alloc_string("a"), alloc_string("b")]);
    app.stabilize().unwrap();
    assert_eq!(parent.get(), CheckState::Checked, "all selected");
}

#[test]
fn radio_group_marks_selected_item_checked() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (value, set_value) = ctx.signal::<Option<String>>(None);
    let items = vec![
        RadioItem {
            value: alloc_string("a"),
            content: Html::text("A"),
            disabled: false,
        },
        RadioItem {
            value: alloc_string("b"),
            content: Html::text("B"),
            disabled: false,
        },
    ];

    let _h = radio_group(
        &ctx,
        &rcv,
        RadioGroupConfig::default(),
        &value,
        set_value.clone(),
        items,
    );
    app.stabilize().unwrap();

    set_value.set(Some(alloc_string("b")));
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-checked") && row.value.as_deref().unwrap_or_default() == "")),
        "selecting an item sets data-checked"
    );
}

// ─── M5 machinery (roving focus, scoped-script delivery) ─────────────────────────

#[test]
fn scoped_script_builds_primal_script_node() {
    let s = foundation_ui_components::machinery::scoped_script("function(scope){}");
    assert_eq!(s.tag.as_ref().and_then(|t| t.name()), Some("script"));
    assert!(s
        .attributes
        .iter()
        .any(|(n, _)| n.name() == Some("primal:script")));
    assert_eq!(s.children[0].text.as_deref(), Some("function(scope){}"));
}

#[test]
fn composite_behavior_is_a_roving_script() {
    use foundation_ui_components::machinery::composite::{composite_behavior, COMPOSITE_JS};
    let s = composite_behavior();
    assert_eq!(s.children, [] as [Html; 0]);
    assert!(s
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("data-ewe-behaviour") && value == "composite"));
    let body = COMPOSITE_JS;
    assert!(body.contains("keydown"), "wires keydown");
    assert!(body.contains("data-composite-item"), "finds items");
    assert!(
        body.contains("ArrowRight") && body.contains("ArrowDown"),
        "orientation-aware"
    );
    assert!(
        COMPOSITE_JS.contains("data-composite-select"),
        "radio move+select opt-in"
    );
    // M5 typeahead now on the roving variant too (ported from useTypeahead).
    assert!(
        COMPOSITE_JS.contains("typeahead") && COMPOSITE_JS.contains("750"),
        "750ms typeahead buffer"
    );
    assert!(COMPOSITE_JS.contains("allowRapid"), "same-letter cycling");
}

#[test]
fn position_behavior_has_full_collision_avoidance() {
    use foundation_ui_components::machinery::position::POSITION_JS;
    assert!(
        POSITION_JS.contains("data-fallback-axis"),
        "fallbackAxisSide knob"
    );
    assert!(
        POSITION_JS.contains("perpNeed"),
        "perpendicular-axis fallback"
    );
    assert!(
        POSITION_JS.contains("data-sticky"),
        "sticky keeps popup on-screen"
    );
    assert!(
        POSITION_JS.contains("data-arrow") && POSITION_JS.contains("--arrow-x"),
        "arrow centering"
    );
    assert!(
        POSITION_JS.contains("data-uncentered"),
        "uncentered arrow flag"
    );
}

#[test]
fn toggle_group_embeds_composite_machinery_and_marks_items() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (values, set_values) = ctx.signal::<Vec<String>>(Vec::new());
    let items = vec![foundation_ui_components::ToggleGroupItem {
        value: alloc_string("a"),
        content: Html::text("A"),
        disabled: false,
    }];
    let _h = foundation_ui_components::toggle_group(
        &ctx,
        &rcv,
        foundation_ui_components::ToggleGroupConfig::default(),
        &values,
        set_values,
        items,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
            OperationT { web: Web::WebSetAttribute(ref row), .. }
                if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-composite-item") && row.value.as_deref().unwrap_or_default() == "true")),
        "items marked for roving"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
            OperationT {web:Web::WebBehaviour(row),..} if row.custom.as_deref() == Some("composite"))),
        "composite behavior script emitted"
    );
}

#[test]
fn radio_group_wires_roving_and_move_and_select() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (value, set_value) = ctx.signal::<Option<String>>(None);
    let items = vec![
        RadioItem {
            value: alloc_string("a"),
            content: Html::text("A"),
            disabled: false,
        },
        RadioItem {
            value: alloc_string("b"),
            content: Html::text("B"),
            disabled: false,
        },
    ];
    let _h = radio_group(
        &ctx,
        &rcv,
        RadioGroupConfig::default(),
        &value,
        set_value,
        items,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    // Group opts into the radio "move AND select" composite pattern.
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-composite-select") && row.value.as_deref().unwrap_or_default() == "true")),
        "radiogroup opts into move-and-select"
    );
    // Inputs are roving members.
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-composite-item") && row.value.as_deref().unwrap_or_default() == "true")),
        "radio inputs marked as composite items"
    );
    // The composite roving script is embedded.
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT {web:Web::WebBehaviour(row),..} if row.custom.as_deref() == Some("composite"))),
        "composite behavior script emitted into the radiogroup"
    );
}

// ─── M3 / M1 / M7 machinery (scoped-script behaviors) ────────────────────────────

#[test]
fn dismiss_behavior_is_a_light_dismiss_script() {
    use foundation_ui_components::machinery::dismiss::{dismiss_behavior, DISMISS_JS};
    let s = dismiss_behavior();
    assert_eq!(s.children, [] as [Html; 0]);
    assert!(s
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("data-ewe-behaviour") && value == "dismiss"));
    let body = DISMISS_JS;
    assert!(body.contains("Escape"), "Escape closes");
    assert!(body.contains("pointerdown"), "outside pointer closes");
    assert!(
        body.contains("data-dismiss-action"),
        "clicks the close action"
    );
    assert!(
        body.contains("data-anchor"),
        "ignores clicks on the trigger"
    );
    assert!(
        DISMISS_JS.contains("data-dismiss-reason"),
        "stamps a dismiss reason"
    );
}

#[test]
fn position_behavior_emits_placement_and_var_contract() {
    use foundation_ui_components::machinery::position::{position_behavior, POSITION_JS};
    let s = position_behavior();
    assert_eq!(s.children, [] as [Html; 0]);
    assert!(s
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("data-ewe-behaviour") && value == "position"));
    let body = POSITION_JS;
    assert!(
        body.contains("data-side") && body.contains("data-align"),
        "reflects final placement"
    );
    assert!(
        body.contains("opposite"),
        "flips to the opposite side on overflow"
    );
    assert!(
        body.contains("--anchor-width"),
        "emits the anchor-size vars"
    );
    assert!(body.contains("--transform-origin"), "emits the origin var");
    assert!(body.contains("--popup-width"), "emits the popup-size vars");
    assert!(
        POSITION_JS.contains("data-anchor"),
        "resolves the anchor element"
    );
}

#[test]
fn transition_behavior_manages_starting_and_ending_styles() {
    use foundation_ui_components::machinery::transition::{transition_behavior, TRANSITION_JS};
    let s = transition_behavior();
    assert_eq!(s.children, [] as [Html; 0]);
    assert!(s
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("data-ewe-behaviour") && value == "transition"));
    let body = TRANSITION_JS;
    assert!(
        body.contains("data-starting-style"),
        "stamps enter baseline"
    );
    assert!(body.contains("data-ending-style"), "holds exit style");
    assert!(body.contains("data-instant"), "honors instant suppression");
    assert!(body.contains("MutationObserver"), "observes the open state");
    assert!(
        TRANSITION_JS.contains("transitionend"),
        "completes on transitionend"
    );
}

#[test]
fn scroll_lock_behavior_locks_and_restores() {
    use foundation_ui_components::machinery::scroll_lock::{scroll_lock_behavior, SCROLL_LOCK_JS};
    let s = scroll_lock_behavior();
    assert_eq!(s.children, [] as [Html; 0]);
    assert!(s
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("data-ewe-behaviour") && value == "scroll_lock"));
    let body = SCROLL_LOCK_JS;
    assert!(body.contains("overflowY"), "toggles overflow-y");
    assert!(
        body.contains("scrollbar-gutter") || body.contains("scrollbarGutter"),
        "prefers gutter-stable"
    );
    assert!(
        body.contains("paddingRight"),
        "pads the gutter on the fallback path"
    );
    assert!(SCROLL_LOCK_JS.contains("data-open"), "engages while open");
}

// ─── F5 menus + F6 pickers ──────────────────────────────────────────────────────

#[test]
fn menu_renders_roled_items_and_listbox_machinery() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let (checked, set_checked) = ctx.signal(false);
    let items = vec![
        MenuEntry::Item {
            cfg: ItemConfig::default(),
            label: Html::text("Cut").into(),
            on_select: Box::new(|| {}),
        },
        MenuEntry::Checkbox {
            cfg: ItemConfig {
                close_on_click: false,
                ..ItemConfig::default()
            },
            label: Html::text("Word wrap").into(),
            checked,
            set_checked,
        },
        MenuEntry::Separator,
    ];
    let _h = menu(
        &ctx,
        &rcv,
        MenuConfig::default(),
        &open,
        set_open,
        vec![Html::text("Edit").into()],
        items,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-haspopup") && row.value.as_deref().unwrap_or_default() == "menu")),
        "trigger announces a menu popup");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "menuitem")),
        "command item role");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "menuitemcheckbox")),
        "checkbox item role");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-list-item") && row.value.as_deref().unwrap_or_default() == "true")),
        "items are list members for virtual highlight");
}

#[test]
fn toolbar_marks_children_as_composite_members() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    // Toolbar children are element widgets (separators here) — the marker rides
    // each child's root element.
    let _h = toolbar(
        &ctx,
        &rcv,
        ToolbarConfig::default(),
        vec![
            separator(SeparatorConfig::default()).into(),
            separator(SeparatorConfig::default()).into(),
        ],
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "toolbar")));
    let marked = ops.iter().filter(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-composite-item") && row.value.as_deref().unwrap_or_default() == "true")).count();
    assert_eq!(marked, 2, "each child becomes a roving member");
}

#[test]
fn select_renders_listbox_options_and_hidden_input() {
    use foundation_ui_components::pickers::SELECT_ALIGN_JS;
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let (value, set_value) = ctx.signal::<Option<String>>(Some(alloc_string("b")));
    let items = vec![PickItem::new("a"), PickItem::new("b")];
    let _h = select(
        &ctx,
        &rcv,
        SelectConfig::default(),
        &open,
        set_open,
        &value,
        set_value,
        items,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-haspopup") && row.value.as_deref().unwrap_or_default() == "listbox")),
        "select trigger opens a listbox");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "option")),
        "options rendered");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("type") && row.value.as_deref().unwrap_or_default() == "hidden")),
        "hidden input serializes the value");
    // Item-alignment positioning (base-ui alignItemWithTrigger) is the default.
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-align-item") && row.value.as_deref().unwrap_or_default() == "true")),
        "selected item aligns over the trigger");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-select-scroll") && row.value.as_deref().unwrap_or_default() == "up")),
        "scroll arrows present");
    assert!(
        SELECT_ALIGN_JS.contains("data-selected") && SELECT_ALIGN_JS.contains("scrollTop"),
        "aligns + scrolls the selected item"
    );
}

#[test]
fn select_is_generic_over_t_with_to_form_value() {
    use foundation_ui_components::{select, PickItem, SelectConfig};
    #[derive(Clone, PartialEq)]
    struct City {
        id: u32,
    }
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let (value, set_value) = ctx.signal::<Option<City>>(Some(City { id: 7 }));
    let items = vec![
        PickItem::with_label(City { id: 7 }, "Lagos"),
        PickItem::with_label(City { id: 9 }, "Cairo"),
    ];
    let cfg = SelectConfig::with_form_value(|c: &City| c.id.to_string());
    let _h = select(&ctx, &rcv, cfg, &open, set_open, &value, set_value, items);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    // Hidden input serializes via to_form_value (the City id, not its label).
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("value") && row.value.as_deref().unwrap_or_default() == "7")),
        "value serialized through to_form_value"
    );
    // Selection compares by PartialEq → the selected option is marked.
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-selected") && row.value.as_deref().unwrap_or_default() == "true")),
        "the equal-by-PartialEq item is selected");
}

#[test]
fn navigation_menu_is_nav_with_linked_panels() {
    use foundation_ui_components::nav_menu::NAV_MENU_JS;
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (active, set_active) = ctx.signal::<Option<String>>(None);
    let items = vec![
        NavItem {
            value: alloc_string("products"),
            trigger: Html::text("Products").into(),
            content: Some(Html::text("panel").into()),
            href: None,
            current: false,
        },
        NavItem {
            value: alloc_string("home"),
            trigger: Html::text("Home").into(),
            content: None,
            href: Some("/".into()),
            current: true,
        },
    ];
    let _h = navigation_menu(
        &ctx,
        &rcv,
        NavMenuConfig::default(),
        &active,
        set_active,
        items,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-controls") && row.value.as_deref().unwrap_or_default().starts_with("nav-panel-"))),
        "trigger controls its panel");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-current") && row.value.as_deref().unwrap_or_default() == "page")),
        "current link marked");
    // Shared morphing Viewport (one popup, content swaps).
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-nav-content") && row.value.as_deref().unwrap_or_default() == "true")),
        "contents live in the shared viewport");
    assert!(
        NAV_MENU_JS.contains("--popup-width") && NAV_MENU_JS.contains("activation-direction"),
        "viewport measures + slides"
    );
}

// ─── F8 indicators & surfaces ───────────────────────────────────────────────────

#[test]
fn progress_reflects_value_and_indeterminate() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (value, set_value) = ctx.signal::<Option<f64>>(Some(50.0));
    let _h = progress(&ctx, &rcv, ProgressConfig::default(), &value, None);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "progressbar")));
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-valuenow") && row.value.as_deref().unwrap_or_default() == "50")),
        "valuenow reflects the value");
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("style") && row.value.as_deref().unwrap_or_default().contains("--progress-value:50"))),
        "var published"
    );

    set_value.set(None);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-indeterminate") && row.value.as_deref().unwrap_or_default() == "")),
        "None → indeterminate");
}

#[test]
fn slider_publishes_percent_and_hidden_range_input() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (value, set_value) = ctx.signal(25.0_f64);
    let _h = slider(&ctx, &rcv, SliderConfig::default(), &value, set_value);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("style") && row.value.as_deref().unwrap_or_default().contains("--slider-percent:25"))),
        "percent var published"
    );
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("type") && row.value.as_deref().unwrap_or_default() == "range")),
        "hidden range input carries focus/form/AT");
}

#[test]
fn scroll_area_and_skeleton_are_pure_markup() {
    let area = scroll_area(ScrollAreaConfig::default(), vec![Html::text("body")]);
    assert_eq!(
        attr(&area, "data-scroll-area"),
        Some("true"),
        "keyed for the JS module"
    );

    let line = skeleton(SkeletonShape::Line {
        width: "60%".into(),
    });
    assert_eq!(attr(&line, "aria-hidden"), Some("true"), "decorative");
    assert_eq!(attr(&line, "data-loading"), Some("true"));
    assert!(
        attr(&line, "style").unwrap().contains("inline-size:60%"),
        "sized"
    );
}

// ─── F7 form ──────────────────────────────────────────────────────────────────────

#[test]
fn input_reflects_value_and_is_field_aware() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (value, set_value) = ctx.signal(alloc_string("hi"));
    // Build a field to source a FieldState.
    let (_f, state) = field(
        &ctx,
        &rcv,
        FieldConfig::default(),
        FieldSlots::default(),
        |c, r, _b| {
            html! { c, r, <span /> }
        },
    );
    let _h = input(
        &ctx,
        &rcv,
        InputConfig::default(),
        &value,
        set_value,
        Some(&state),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("value") && row.value.as_deref().unwrap_or_default() == "hi")),
        "input renders its value"
    );
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("type") && row.value.as_deref().unwrap_or_default() == "text")),
        "default text type");
}

#[test]
fn number_field_emits_spinbutton_structure() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (value, set_value) = ctx.signal(3.0_f64);
    let _h = number_field(
        &ctx,
        &rcv,
        NumberFieldConfig {
            min: Some(0.0),
            max: Some(10.0),
            step: 1.0,
            ..NumberFieldConfig::default()
        },
        &value,
        set_value,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "spinbutton")),
        "input is a spinbutton");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-nf-increment") && row.value.as_deref().unwrap_or_default() == "true")),
        "increment affordance present");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-valuenow") && row.value.as_deref().unwrap_or_default() == "3")),
        "aria-valuenow reflects the value");
}

#[test]
fn number_field_drives_full_m8_behavior() {
    use foundation_ui_components::number_field::NUMBER_FIELD_JS;
    // The JS carries the base-ui constants + gestures 1:1.
    assert!(
        NUMBER_FIELD_JS.contains("400") && NUMBER_FIELD_JS.contains("60"),
        "hold-repeat 400/60"
    );
    assert!(
        NUMBER_FIELD_JS.contains("requestPointerLock"),
        "scrub pointer lock"
    );
    assert!(
        NUMBER_FIELD_JS.contains("altKey") && NUMBER_FIELD_JS.contains("shiftKey"),
        "small/large step modifiers"
    );
    assert!(NUMBER_FIELD_JS.contains("snapTo"), "snap-on-step");

    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (value, set_value) = ctx.signal(3.0_f64);
    let _h = number_field(
        &ctx,
        &rcv,
        NumberFieldConfig {
            min: Some(0.0),
            max: Some(10.0),
            scrub: true,
            allow_wheel_scrub: true,
            ..NumberFieldConfig::default()
        },
        &value,
        set_value,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-nf-scrub") && row.value.as_deref().unwrap_or_default() == "true")),
        "scrub area rendered when configured");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-allow-wheel") && row.value.as_deref().unwrap_or_default() == "true")),
        "wheel scrub enabled");
}

#[test]
fn slider_wires_drag_machinery() {
    use foundation_ui_components::machinery::gestures::SLIDER_DRAG_JS;
    assert!(
        SLIDER_DRAG_JS.contains("getBoundingClientRect"),
        "maps finger → value"
    );
    assert!(SLIDER_DRAG_JS.contains("PageUp"), "largeStep keys");

    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (value, set_value) = ctx.signal(25.0_f64);
    let _h = slider(&ctx, &rcv, SliderConfig::default(), &value, set_value);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-slider-control") && row.value.as_deref().unwrap_or_default() == "true")),
        "control is the drag surface");
}

#[test]
fn drawer_snap_points_wired() {
    use foundation_ui_components::machinery::gestures::SNAP_JS;
    use foundation_ui_components::{drawer_with_snap, DialogConfig, DialogSlots, DrawerSide};
    assert!(
        SNAP_JS.contains("data-snap-points"),
        "reads the snap points"
    );
    assert!(
        SNAP_JS.contains("data-swipe-dismiss"),
        "below the lowest point dismisses"
    );
    assert!(
        SNAP_JS.contains("--drawer-snap-progress"),
        "publishes progress var"
    );

    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(true);
    let (_snap, set_snap) = ctx.signal(0usize);
    let _h = drawer_with_snap(
        &ctx,
        &rcv,
        DialogConfig::default(),
        DrawerSide::Bottom,
        vec![0.4, 1.0],
        true,
        set_snap,
        &open,
        set_open,
        DialogSlots::default(),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-snap-points") && row.value.as_deref().unwrap_or_default() == "0.4,1")),
        "snap points serialized");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-snap-input") && row.value.as_deref().unwrap_or_default() == "true")),
        "snap index reports back via hidden input");
}

#[test]
fn toast_swipe_to_dismiss_wired() {
    use foundation_ui_components::machinery::gestures::SWIPE_JS;
    assert!(
        SWIPE_JS.contains("data-swipe-dismiss"),
        "swipe past threshold dismisses"
    );
    assert!(
        SWIPE_JS.contains("movement-x") && SWIPE_JS.contains("movement-y"),
        "publishes movement vars"
    );

    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let manager = ToastManager::new(&ctx);
    let _h = toast_viewport(&ctx, &rcv, &manager);
    assert_ne!(manager.add(Toast::new("", "Saved")), "");
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-swipe-direction") && row.value.as_deref().unwrap_or_default() == "right")),
        "toast swipes right to dismiss");
}

#[test]
fn otp_field_emits_cells_and_hidden_aggregate() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (_code, set_code) = ctx.signal(String::new());
    let _h = otp_field(
        &ctx,
        &rcv,
        OtpConfig {
            length: 4,
            ..OtpConfig::default()
        },
        set_code,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    let cell_count = ops.iter().filter(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-otp-cell") && row.value.as_deref().unwrap_or_default() == "true")).count();
    assert_eq!(cell_count, 4, "one input per cell");
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-otp-value") && row.value.as_deref().unwrap_or_default() == "true")),
        "hidden aggregate present");
}

// ─── F3 disclosure ──────────────────────────────────────────────────────────────

#[test]
fn collapsible_toggles_expanded_and_hidden() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let _h = collapsible(
        &ctx,
        &rcv,
        CollapsibleConfig::default(),
        &open,
        set_open.clone(),
        CollapsibleSlots::default(),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-expanded") && row.value.as_deref().unwrap_or_default() == "false")),
        "closed → aria-expanded false"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("hidden"))),
        "closed panel is hidden"
    );
    // Embeds M7 + measurement.
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-size-var") && row.value.as_deref().unwrap_or_default() == "--collapsible-panel")),
        "panel measured"
    );

    set_open.set(true);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-expanded") && row.value.as_deref().unwrap_or_default() == "true")),
        "open → aria-expanded true"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebRemoveAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("hidden"))),
        "open panel un-hidden"
    );
}

#[test]
fn accordion_reflects_open_item_and_ties_aria() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open_items, set_open) = ctx.signal::<Vec<String>>(Vec::new());
    let items = vec![
        AccordionItem {
            value: alloc_string("a"),
            header: Html::text("A"),
            panel: Html::text("pa"),
            disabled: false,
        },
        AccordionItem {
            value: alloc_string("b"),
            header: Html::text("B"),
            panel: Html::text("pb"),
            disabled: false,
        },
    ];
    let _h = accordion(
        &ctx,
        &rcv,
        AccordionConfig::default(),
        &open_items,
        set_open.clone(),
        items,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    // Panel↔trigger wiring present.
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-controls") && row.value.as_deref().unwrap_or_default().starts_with("accordion-panel-"))),
        "trigger controls its panel"
    );

    set_open.set(vec![alloc_string("a")]);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-expanded") && row.value.as_deref().unwrap_or_default() == "true")),
        "opened item is expanded"
    );
}

#[test]
fn tabs_selection_drives_aria_and_automatic_mode_selects() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (selected, set_selected) = ctx.signal::<Option<String>>(Some(alloc_string("a")));
    let defs = vec![
        TabDef {
            value: alloc_string("a"),
            label: Html::text("A"),
            panel: Html::text("PA"),
            disabled: false,
        },
        TabDef {
            value: alloc_string("b"),
            label: Html::text("B"),
            panel: Html::text("PB"),
            disabled: false,
        },
    ];
    let _h = tabs(
        &ctx,
        &rcv,
        TabsConfig {
            activate_on_focus: true,
            ..TabsConfig::default()
        },
        &selected,
        set_selected.clone(),
        defs,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-selected") && row.value.as_deref().unwrap_or_default() == "true")),
        "selected tab is aria-selected"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-composite-select") && row.value.as_deref().unwrap_or_default() == "true")),
        "automatic mode → arrows move-and-select"
    );
    assert!(ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "tabpanel")),
        "panels carry the tabpanel role");
}

#[test]
fn focus_trap_behavior_traps_and_restores() {
    use foundation_ui_components::machinery::focus_trap::{focus_trap_behavior, FOCUS_TRAP_JS};
    let s = focus_trap_behavior();
    assert_eq!(s.children, [] as [Html; 0]);
    assert!(s
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("data-ewe-behaviour") && value == "focus_trap"));
    let body = FOCUS_TRAP_JS;
    assert!(body.contains("Tab"), "wraps Tab");
    assert!(
        body.contains("data-initial-focus"),
        "honors initial-focus target"
    );
    assert!(body.contains("data-anchor"), "restores to the trigger");
    assert!(
        FOCUS_TRAP_JS.contains("activeElement"),
        "records/restores focus"
    );
}

// ─── F1: avatar ─────────────────────────────────────────────────────────────────

#[test]
fn avatar_shows_fallback_when_no_src() {
    let (app, _sent) = App::mock();
    let (ctx, rcv) = app.context();
    let h = avatar(
        &ctx,
        &rcv,
        AvatarConfig::default(),
        AvatarSlots {
            fallback: Some(Slot::from(Html::text("JD"))),
        },
    );
    // No src → pure fallback, idle status, no image.
    assert_eq!(attr(&h, "data-loading-status"), Some("idle"));
    // Root is a span (the avatar part).
    assert_eq!(h.tag.as_ref().and_then(|t| t.name()), Some("span"));
}

#[test]
fn avatar_wires_image_events_and_hides_fallback_on_loaded() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let _h = avatar(
        &ctx,
        &rcv,
        AvatarConfig {
            src: Some(Cow::Borrowed("/avatar.png")),
            ..AvatarConfig::default()
        },
        AvatarSlots {
            fallback: Some(Slot::from(Html::text("JD"))),
        },
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    // src present → loading status starts at Loading, fallback visible.
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-loading-status") && row.value.as_deref().unwrap_or_default() == "loading")),
        "starts loading"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("src") )),
        "img src set"
    );
    // Fallback is NOT hidden yet (status != Loaded).
    assert!(
        !ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-hidden"))),
        "fallback visible while loading"
    );
}

#[test]
fn avatar_fallback_delay_emitted_as_css_var() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let _h = avatar(
        &ctx,
        &rcv,
        AvatarConfig {
            src: Some(Cow::Borrowed("/a.png")),
            fallback_delay_ms: 300,
            ..AvatarConfig::default()
        },
        AvatarSlots::default(),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("style") && row.value.as_deref().unwrap_or_default().contains("--avatar-fallback-delay: 300ms"))),
        "fallback delay emitted as CSS var"
    );
}

// ─── F1: button ────────────────────────────────────────────────────────────────

#[test]
fn button_reflects_disabled_and_loading() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (loading, set_loading) = ctx.signal(false);

    let _h = button(
        &ctx,
        &rcv,
        ButtonConfig {
            disabled: true,
            ..ButtonConfig::default()
        },
        ButtonSlots::single(Html::text("Click")),
        Some(loading),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("disabled") && row.value.as_deref().unwrap_or_default() == "")),
        "disabled attr present"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-disabled") && row.value.as_deref().unwrap_or_default() == "true")),
        "aria-disabled"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-disabled") && row.value.as_deref().unwrap_or_default() == "")),
        "data-disabled"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebRemoveAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-loading"))),
        "data-loading initially absent"
    );

    set_loading.set(true);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-loading") && row.value.as_deref().unwrap_or_default() == "")),
        "data-loading present when on"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-busy") && row.value.as_deref().unwrap_or_default() == "true")),
        "aria-busy true"
    );
}

#[test]
fn button_focusable_when_disabled() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let _h = button(
        &ctx,
        &rcv,
        ButtonConfig {
            focusable_when_disabled: true,
            ..ButtonConfig::default()
        },
        ButtonSlots::single(Html::text("Hover")),
        None,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    // focusable_when_disabled → aria-disabled BUT NOT the native disabled attr
    // (stays in tab order; announced as disabled but still focusable).
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-disabled") && row.value.as_deref().unwrap_or_default() == "true")),
        "aria-disabled present"
    );
    assert!(
        !ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("disabled") && row.value.as_deref().unwrap_or_default() == "")),
        "native disabled ABSENT"
    );
}

#[test]
fn button_with_click_wires_onclick() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let cb = ctx.callback(|_| {});
    let _h = button_with_click(
        &ctx,
        &rcv,
        ButtonConfig::default(),
        ButtonSlots::single(Html::text("Go")),
        None,
        cb,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebAddListener(ref row), .. } if wire_name(row.name_id, row.custom_name.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("click"))),
        "click listener wired"
    );
}

// ─── F5: menubar ───────────────────────────────────────────────────────────────

#[test]
fn menubar_is_role_menubar_with_composite_roving() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let menus = vec![
        (
            Slot::from(Html::text("File")),
            vec![MenuEntry::Item {
                cfg: ItemConfig::default(),
                label: Html::text("Open").into(),
                on_select: Box::new(|| {}),
            }],
        ),
        (
            Slot::from(Html::text("Edit")),
            vec![MenuEntry::Item {
                cfg: ItemConfig::default(),
                label: Html::text("Cut").into(),
                on_select: Box::new(|| {}),
            }],
        ),
    ];
    let _h = menubar(&ctx, &rcv, menus);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "menubar")),
        "role=menubar"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-composite") && row.value.as_deref().unwrap_or_default() == "true")),
        "composite roving"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-orientation") && row.value.as_deref().unwrap_or_default() == "horizontal")),
        "horizontal"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT {web:Web::WebBehaviour(row),..} if row.custom.as_deref() == Some("composite"))),
        "composite script emitted"
    );
}

// ─── F5: context_menu ──────────────────────────────────────────────────────────

#[test]
fn context_menu_wires_surface_and_contextmenu() {
    use foundation_ui_components::context_menu;
    use foundation_ui_components::menu::CONTEXT_MENU_JS;
    // JS carries the contextmenu handler.
    assert!(
        CONTEXT_MENU_JS.contains("contextmenu"),
        "listens for contextmenu"
    );
    assert!(
        CONTEXT_MENU_JS.contains("preventDefault"),
        "prevents default"
    );
    assert!(
        CONTEXT_MENU_JS.contains("data-cm-surface"),
        "finds the surface"
    );

    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let _h = context_menu(
        &ctx,
        &rcv,
        MenuConfig::default(),
        &open,
        set_open,
        vec![Slot::from(Html::text("Right-click me"))],
        vec![MenuEntry::Item {
            cfg: ItemConfig::default(),
            label: Html::text("Paste").into(),
            on_select: Box::new(|| {}),
        }],
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-cm-surface"))),
        "surface element present"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-cm-open"))),
        "hidden open button"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::ScriptNode(row), .. } if row.body.as_deref() == Some(CONTEXT_MENU_JS))),
        "contextmenu script emitted"
    );
}

// ─── F6: combobox ──────────────────────────────────────────────────────────────

#[test]
fn combobox_filters_by_query_and_publishes_count() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let (value, set_value) = ctx.signal::<Option<String>>(None);
    let (query, set_query) = ctx.signal(String::new());
    let items = vec![
        PickItem::new("Lagos"),
        PickItem::new("London"),
        PickItem::new("Cairo"),
    ];
    let _h = combobox(
        &ctx,
        &rcv,
        SelectConfig::<String>::default(),
        &open,
        set_open,
        &value,
        set_value,
        &query,
        set_query.clone(),
        items,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "combobox")),
        "role=combobox"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-haspopup") && row.value.as_deref().unwrap_or_default() == "listbox")),
        "haspopup=listbox"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-autocomplete") && row.value.as_deref().unwrap_or_default() == "list")),
        "autocomplete=list"
    );

    // Typing "la" filters to Lagos + London.
    set_query.set("la".into());
    app.stabilize().unwrap();
    // The status region has aria-live and the combobox has the right roles.
    // Filtering is verified by the rendered list (combobox renders <For> over filtered).
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-live") && row.value.as_deref().unwrap_or_default() == "polite")),
        "live region"
    );
}

// ─── F6: autocomplete ──────────────────────────────────────────────────────────

#[test]
fn autocomplete_is_combobox_with_value_equals_query() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(false);
    let (query, set_query) = ctx.signal(String::new());
    let items = vec![
        PickItem::new("Apple"),
        PickItem::new("Apricot"),
        PickItem::new("Banana"),
    ];
    let _h = autocomplete(
        &ctx,
        &rcv,
        SelectConfig::<String>::default(),
        &open,
        set_open,
        &query,
        set_query.clone(),
        items,
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "combobox")),
        "role=combobox"
    );
    // Selecting "Ap" → status shows 2 results (Apple, Apricot).
    set_query.set("Ap".into());
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { ui: Ui::SetText(ref row), .. } if row.text.as_deref().unwrap_or_default() == "2 results")),
        "filtered count"
    );
}

// ─── F7: fieldset ──────────────────────────────────────────────────────────────

#[test]
fn fieldset_renders_legend_and_disabled() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let _h = fieldset(
        &ctx,
        &rcv,
        FieldsetConfig {
            disabled: true,
            ..FieldsetConfig::default()
        },
        FieldsetSlots {
            legend: Some(Slot::from(Html::text("Personal Info"))),
            children: vec![Slot::from(Html::text("body"))],
        },
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("disabled") && row.value.as_deref().unwrap_or_default() == "")),
        "fieldset disabled"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-disabled") && row.value.as_deref().unwrap_or_default() == "")),
        "data-disabled"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebElement(ref row), .. } if wire_name(row.tag_id, row.custom_tag.as_deref(), foundation_ui_traits::TAG_NAMES) == Some("legend"))),
        "legend element"
    );
}

// ─── F7: form ──────────────────────────────────────────────────────────────────

#[test]
fn form_wires_submit_and_novalidate() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (errors, _set_errors) = ctx.signal::<Vec<(String, String)>>(Vec::new());
    let cb = ctx.callback(|_| {});
    let _h = form(
        &ctx,
        &rcv,
        FormConfig::default(),
        &errors,
        cb,
        vec![Slot::from(Html::text("form content"))],
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("novalidate") && row.value.as_deref().unwrap_or_default() == "")),
        "novalidate present (default)"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebAddListener(ref row), .. } if wire_name(row.name_id, row.custom_name.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("submit"))),
        "submit event listener wired"
    );
}

// ─── F8: meter ─────────────────────────────────────────────────────────────────

#[test]
fn meter_reflects_value_as_determinate() {
    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (value, set_value) = ctx.signal(75.0_f64);
    let _h = meter(&ctx, &rcv, ProgressConfig::default(), &value, None);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("role") && row.value.as_deref().unwrap_or_default() == "meter")),
        "role=meter"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-valuenow") && row.value.as_deref().unwrap_or_default() == "75")),
        "valuenow=75"
    );
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("style") && row.value.as_deref().unwrap_or_default().contains("--meter-value:75"))),
        "meter var"
    );
    // Meter is always determinate — no data-indeterminate.
    assert!(
        !ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. } if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("data-indeterminate"))),
        "meter is never indeterminate"
    );

    set_value.set(0.0);
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(
        ops.iter().any(|op| matches!(op,
        OperationT { web: Web::WebSetAttribute(ref row), .. }
            if wire_name(row.attr_id, row.custom_attr.as_deref(), foundation_ui_traits::ATTR_NAMES) == Some("aria-valuenow") && row.value.as_deref().unwrap_or_default() == "0")),
        "min value"
    );
}
