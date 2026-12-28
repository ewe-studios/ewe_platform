//! Render desktop buttons with small, composable element builders.

use foundation_theme::compiled::{KnownProp, StyleKeyword};
use foundation_ui::{
    gpui::tab_button,
    shared::{input_format::CLEAR_FIELD, phone_mask::SELECT_ALL_INPUT_CLASS},
};
use foundation_ui_wire::NodeKind;
use gpui::{
    AccessibleAction, AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement,
    Role, Stateful, StatefulInteractiveElement, Styled, Toggled, div, px,
};

use super::{
    ButtonFocusKey, DesktopDirection, DesktopNode, InputEdit, Surface, app_menu_bar, code_editor,
    collection_input, color_input, element, layout_input, named_keys, render_context::RenderScope,
    style,
};
use crate::desktop::keyboard::{has_class, menu_expanded};

/// Render a button, submit button, or cancel button using composable passes.
pub(super) fn render<'a>(
    view: Stateful<Div>,
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: RenderScope<'a>,
    cx: &Context<Surface>,
) -> AnyElement {
    let dark = scope.viewport.dark;
    let text = style::text(node, &surface.utilities, KnownProp::ButtonSymbol, dark)
        .or_else(|| node.text())
        .unwrap_or_default();
    let face = button_face(node, text, surface, scope, cx);
    let check = style::text(node, &surface.utilities, KnownProp::MenuCheckedSymbol, dark)
        .filter(|_| has_class(node, "menu-item"));

    let button = apply_menu_check(view, node, check, surface);
    let button = apply_button_base(button, node, text, face, check, surface, scope.viewport);
    let button = apply_speech_hover(button, node, cx);
    let button = apply_button_tab_style(button, node, check, surface, dark);
    let button = apply_button_role(button, node, check, surface, scope.direction, dark);
    let button = apply_disabled_palette(button, node, surface, dark);
    let button = apply_interaction_styles(button, node, surface, dark);
    let button = apply_button_focus(button, node, text, surface, scope);
    let button = bind_button_actions(button, node, surface, scope, cx);
    let button = app_menu_bar::button(button, node, cx);
    let button = layout_input::bind_drag_and_drop(button, node, surface, cx);
    apply_list_insertion(button, node, surface).into_any_element()
}

fn button_face<'a>(
    node: &'a DesktopNode,
    text: &str,
    surface: &'a Surface,
    scope: RenderScope<'a>,
    cx: &Context<Surface>,
) -> Option<AnyElement> {
    if has_class(node, "editor-completion-match") {
        code_editor::completion(text, node.classes(), scope.viewport.dark)
    } else if has_class(node, "button-with-content-trigger") {
        scope
            .ancestors
            .content_button_parent()
            .map(|(_, content)| content)
            .filter(|content| content.kind() != NodeKind::STACK || !has_class(content, "icon"))
            .and_then(|content| element(content, surface, scope, cx))
    } else {
        None
    }
}

fn apply_menu_check(
    view: Stateful<Div>,
    node: &DesktopNode,
    check: Option<&str>,
    #[cfg_attr(not(feature = "desktop-headless-tests"), expect(unused_variables))]
    surface: &Surface,
) -> Stateful<Div> {
    let Some(symbol) = check else {
        return view;
    };
    let mark = (node.tab_selected() == Some(true)).then(|| symbol.to_owned());
    #[cfg(feature = "desktop-headless-tests")]
    let mark = mark.map(|value| super::headless::menu_mark(surface, node, value));
    view.flex()
        .items_center()
        .gap_1()
        .child(div().w_4().children(mark))
}

fn apply_button_base(
    view: Stateful<Div>,
    node: &DesktopNode,
    text: &str,
    face: Option<AnyElement>,
    check: Option<&str>,
    surface: &Surface,
    viewport: style::Viewport,
) -> Stateful<Div> {
    let mut base = if has_class(node, foundation_ui::components::fields::TIME_SEGMENT_CLASS) {
        view.px(px(2.)).py(px(0.)).rounded(px(3.)).border_0()
    } else {
        view.px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(gpui::black())
    };
    let is_inline_or_list_role = check.is_some()
        || has_class(node, foundation_ui::components::fields::TIME_SEGMENT_CLASS)
        || has_class(node, "external-link")
        || has_class(node, "breadcrumb-route")
        || has_class(node, "menu-item")
        || has_class(node, "tree-item")
        || has_class(node, "data-table-header")
        || has_class(node, "data-table-row");
    if !is_inline_or_list_role {
        // Center button labels by default before utility classes apply explicit alignment overrides.
        base = match style::keyword(
            node,
            &surface.utilities,
            KnownProp::TextAlign,
            viewport.dark,
        ) {
            Some(StyleKeyword::Left | StyleKeyword::Start) => {
                base.flex().items_center().justify_start()
            }
            Some(StyleKeyword::Right | StyleKeyword::End) => {
                base.flex().items_center().justify_end()
            }
            _ => base.flex().items_center().justify_center(),
        };
    }
    let is_menu_or_disclosure = has_class(node, "menu-trigger")
        || has_class(node, "disclosure-trigger")
        || has_class(node, "app-menu-trigger");
    if !is_menu_or_disclosure {
        if let Some(selected) = node.tab_selected().filter(|_| check.is_none()) {
            if let Some(tab_style) =
                foundation_ui::shared::tabs::TabStyle::from_classes(node.classes())
            {
                // Apply tab defaults before utility classes so theme overrides stay intact.
                base = tab_style.apply(base, node.classes(), selected, viewport.dark);
            }
        }
    }
    let mut button = style::apply(base, node, &surface.utilities, viewport)
        .role(Role::Button)
        .aria_disabled(!node.is_enabled())
        .aria_label(node.label().unwrap_or(text).to_owned())
        .child(face.unwrap_or_else(|| text.to_owned().into_any_element()));
    if let Some(expanded) = node.expanded_state() {
        button = button.aria_expanded(expanded);
    }
    button
}

fn apply_speech_hover(
    button: Stateful<Div>,
    node: &DesktopNode,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    if !has_class(node, "speech-stop-button") {
        return button;
    }
    let button_id = node.id();
    button.on_hover(cx.listener(move |surface, entered: &bool, _, cx| {
        if *entered {
            surface.hovered_group = Some(button_id);
        } else if surface.hovered_group == Some(button_id) {
            surface.hovered_group = None;
        }
        cx.notify();
    }))
}

fn apply_button_tab_style(
    button: Stateful<Div>,
    node: &DesktopNode,
    check: Option<&str>,
    surface: &Surface,
    dark: bool,
) -> Stateful<Div> {
    // Menu and disclosure triggers use tab_selected for aria-expanded, not toggle state.
    if has_class(node, "menu-trigger")
        || has_class(node, "disclosure-trigger")
        || has_class(node, "app-menu-trigger")
    {
        return button;
    }
    let Some(selected) = node.tab_selected().filter(|_| check.is_none()) else {
        return button;
    };
    if foundation_ui::shared::tabs::TabStyle::from_classes(node.classes()).is_some() {
        button
    } else if style::flag(node, &surface.utilities, KnownProp::KeepButtonPalette, dark) {
        let button = button.aria_toggled(if selected {
            Toggled::True
        } else {
            Toggled::False
        });
        if selected && !has_class(node, "selected-face") {
            button
                .border_2()
                .border_color(gpui::rgb(if dark { 0x009a_b6ff } else { 0x0024_57c5 }))
        } else {
            button
        }
    } else if style::keyword(node, &surface.utilities, KnownProp::SectionStyle, dark)
        == Some(StyleKeyword::Underline)
    {
        style::underline_tab(button, node, &surface.utilities, dark, selected)
    } else {
        tab_button(button, selected)
    }
}

fn apply_button_role(
    mut button: Stateful<Div>,
    node: &DesktopNode,
    check: Option<&str>,
    surface: &Surface,
    direction: DesktopDirection,
    dark: bool,
) -> Stateful<Div> {
    if has_class(node, "external-link") {
        button = button.role(Role::Link).p_0().border(px(0.)).underline();
        let keep = style::flag(node, &surface.utilities, KnownProp::KeepButtonPalette, dark);
        let explicit = style::color(node, &surface.utilities, KnownProp::Color, dark);
        if !keep || explicit.is_none() {
            button = button.text_color(gpui::rgb(if dark { 0x009A_B6FF } else { 0x0024_57C5 }));
        }
    } else if has_class(node, "breadcrumb-route") {
        button = button.role(Role::Link);
        if has_class(node, "breadcrumb-muted") || has_class(node, "breadcrumb-current") {
            button = breadcrumb_item(button, node)
                .p_0()
                .border(px(0.))
                .focus_visible(gpui::Styled::underline);
        }
    } else if has_class(node, "tabs-responsive-more") {
        button = button.aria_expanded(node.tab_selected().unwrap_or_default());
    } else if has_class(node, "app-menu-trigger") {
        button = style_app_menu_trigger(button, node, surface, dark);
    } else if has_class(node, "disclosure-trigger") || has_class(node, "menu-trigger") {
        button = button.role(Role::Button).aria_expanded(menu_expanded(node));
    } else if has_class(node, "menu-item") {
        button = if check.is_some() {
            let selected = node.tab_selected().unwrap_or(false);
            button
                .role(Role::MenuItemRadio)
                .aria_selected(selected)
                .aria_toggled(if selected {
                    Toggled::True
                } else {
                    Toggled::False
                })
        } else {
            button.role(Role::MenuItem)
        };
    } else if has_class(node, "tree-item") {
        button = style_tree_item(button, node, surface, dark, direction);
    } else if has_class(node, "data-table-header") {
        button = button.role(Role::ColumnHeader);
        if has_class(node, "data-table-sort-ascending") {
            button = button.a11y_synthetic_children(|builder| {
                builder
                    .parent_node()
                    .set_sort_direction(accesskit::SortDirection::Ascending);
            });
        }
    } else if has_class(node, "data-table-row") {
        button = button
            .role(Role::Row)
            .aria_selected(node.tab_selected().unwrap_or(false));
    } else if has_class(node, "pagination-page") {
        button = button.role(Role::Button);
        if node.tab_selected() == Some(true) {
            button = button.a11y_synthetic_children(|builder| {
                builder
                    .parent_node()
                    .set_aria_current(accesskit::AriaCurrent::Page);
            });
        }
    }
    button
}

fn apply_disabled_palette(
    button: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
) -> Stateful<Div> {
    if node.is_enabled()
        || style::flag(node, &surface.utilities, KnownProp::KeepButtonPalette, dark)
    {
        return button;
    }
    let (fill, border, text) = if dark {
        (0x002a_3344, 0x0047_566d, 0x00af_bacc)
    } else {
        (0x00e4_eaf2, 0x00b8_c4d6, 0x0050_6078)
    };
    button
        .bg(gpui::rgb(fill))
        .border_color(gpui::rgb(border))
        .text_color(gpui::rgb(text))
}

fn apply_interaction_styles(
    mut button: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
) -> Stateful<Div> {
    button = style::joined_button(button, node);
    if has_class(node, "center-face") {
        button = button.flex().justify_center().items_center();
    }
    if node.is_enabled() {
        let active = style::color(node, &surface.utilities, KnownProp::ActiveBackground, dark);
        let shadow = style::flag(node, &surface.utilities, KnownProp::PressShadow, dark);
        if shadow {
            button = button.shadow_sm();
        }
        let loading = has_class(node, "loading-face");
        if !loading && (shadow || active.is_some()) {
            button = button.active(|style| {
                let style = if shadow { style.shadow_none() } else { style };
                if let Some(color) = active {
                    style.bg(color)
                } else {
                    style
                }
            });
        }
        if let Some(color) = (!loading)
            .then(|| style::color(node, &surface.utilities, KnownProp::HoverBackground, dark))
            .flatten()
        {
            button = button.hover(|style| style.bg(color));
        }
    }
    if style::flag(node, &surface.utilities, KnownProp::Underline, dark) {
        button = button.underline();
    }
    if let Some(icon) = style::text(node, &surface.utilities, KnownProp::ButtonIcon, dark) {
        if icon == "chevron.down" {
            button = button.flex().items_center().justify_between().child("⌄");
        } else if icon == "arrow.right" {
            button = button.flex().items_center().justify_center();
        }
    }
    button
}

fn apply_button_focus(
    mut button: Stateful<Div>,
    node: &DesktopNode,
    text: &str,
    surface: &Surface,
    scope: RenderScope<'_>,
) -> Stateful<Div> {
    let tab_group_stop = scope.ancestors.tab_group_tab_stop(node);
    if tab_group_stop.is_some() {
        button = button
            .role(Role::Tab)
            .aria_selected(node.tab_selected().unwrap_or_default());
    }
    if let Some(handle) = surface.button_focus.get(&ButtonFocusKey::from(node)) {
        let time_tab_stop = scope.ancestors.time_tab_stop(node);
        if time_tab_stop.is_some() {
            button = button.role(Role::SpinButton).aria_value(text.to_owned());
        }
        button = surface.reveal.track(node.id(), button);
        let tab_stop = node.is_enabled()
            && !has_class(node, "skip-tab")
            && time_tab_stop
                .or_else(|| scope.ancestors.calendar_tab_stop(node))
                .or(tab_group_stop)
                .or_else(|| scope.ancestors.tree_tab_stop(node))
                .unwrap_or(true);
        button = button.track_focus(&handle.clone().tab_stop(tab_stop));
        if time_tab_stop.is_some() {
            if surface.focused_draft == Some(node.id()) {
                button = button.bg(gpui::rgba(0x55a0_fc4d)).rounded(px(3.));
            }
        } else {
            button = button.focus_visible(|style| style.border_color(gpui::rgb(0x0041_69E1)));
        }
    }
    #[cfg(feature = "desktop-headless-tests")]
    if let Some(name) = node.name().filter(|_| node.tab_selected().is_some()) {
        let mut accessible = accesskit::Node::new(Role::Button);
        gpui::Element::write_a11y_info(&button, &mut accessible);
        surface
            .checked_control_disabled
            .borrow_mut()
            .insert(name.to_owned(), accessible.is_disabled());
    }
    button
}

fn bind_button_actions(
    button: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    scope: RenderScope<'_>,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let field = if node.kind() == NodeKind::SUBMIT_BUTTON && node.is_enabled() {
        scope.ancestors.submit_input()
    } else {
        None
    };
    if let Some(field) = field {
        let key_event = field.text_input_event("submit");
        let click_event = key_event.clone();
        let a11y_event = key_event.clone();
        let submit = field.submit_action().map(str::to_owned);
        let click_submit = submit.clone();
        let a11y_submit = submit.clone();
        let key_submit = submit;
        let surface = cx.entity().downgrade();
        return button
            .cursor_pointer()
            .focusable()
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                if let Some(surface) = surface.upgrade() {
                    surface.update(cx, |view, cx| {
                        view.submit_input(&a11y_event, a11y_submit.clone(), window, cx);
                    });
                }
            })
            .on_click(cx.listener(move |view, _, window, cx| {
                view.submit_input(&click_event, click_submit.clone(), window, cx);
            }))
            .on_key_down(
                cx.listener(move |view, key: &gpui::KeyDownEvent, window, cx| {
                    if !key.is_held && matches!(key.keystroke.key.as_str(), "enter" | "space") {
                        view.submit_input(&key_event, key_submit.clone(), window, cx);
                        cx.stop_propagation();
                    }
                }),
            );
    }
    if let Some(target) = node.value().filter(|_| {
        node.is_enabled()
            && (has_class(node, SELECT_ALL_INPUT_CLASS)
                || has_class(node, CLEAR_FIELD)
                || has_class(node, "input-paste-field"))
    }) {
        let edit = if has_class(node, CLEAR_FIELD) {
            Some(InputEdit::Clear)
        } else if has_class(node, "input-paste-field") {
            Some(InputEdit::Paste)
        } else {
            None
        };
        let target = target.to_owned();
        let click_target = target.clone();
        let a11y_target = target.clone();
        let surface = cx.entity().downgrade();
        return button
            .cursor_pointer()
            .focusable()
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                if let Some(surface) = surface.upgrade() {
                    surface.update(cx, |view, cx| {
                        view.input_addon(&a11y_target, edit, window, cx);
                    });
                }
            })
            .on_click(cx.listener(move |view, _, window, cx| {
                view.input_addon(&click_target, edit, window, cx);
            }))
            .on_key_down(
                cx.listener(move |view, key: &gpui::KeyDownEvent, window, cx| {
                    if !key.is_held && matches!(key.keystroke.key.as_str(), "enter" | "space") {
                        view.input_addon(&target, edit, window, cx);
                        cx.stop_propagation();
                    }
                }),
            );
    }
    if has_class(node, "menu-region") {
        return button.focusable();
    }
    let Some((reference, event)) =
        color_input::tap(node, scope.viewport.dark).filter(|_| surface.core.is_some())
    else {
        return button;
    };
    bind_tap_button_action(button, node, reference, event, cx)
}

fn bind_tap_button_action(
    mut button: Stateful<Div>,
    node: &DesktopNode,
    reference: &str,
    event: crate::EventInput,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let click_reference = reference.to_owned();
    let click_event = event.clone();
    let a11y_reference = reference.to_owned();
    let a11y_event = event.clone();
    let key_reference = reference.to_owned();
    let file_row = has_class(node, "tree-file-row");
    let selected = node.tab_selected() == Some(true);
    let on_press = has_class(node, "activate-on-press");
    let surface = cx.entity().downgrade();
    if on_press {
        let action = click_reference.clone();
        let input = click_event.clone();
        button = button.on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |view, _, window, cx| {
                view.focus_node(input.node_id, window, cx);
                view.activate(action.clone(), input.clone(), window, cx);
            }),
        );
    }
    button
        .cursor_pointer()
        .focusable()
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            if let Some(surface) = surface.upgrade() {
                surface.update(cx, |view, cx| {
                    view.activate(a11y_reference.clone(), a11y_event.clone(), window, cx);
                });
            }
        })
        .on_click(
            cx.listener(move |view, click: &gpui::ClickEvent, window, cx| {
                if !on_press || !matches!(click, gpui::ClickEvent::Mouse(_)) {
                    view.activate(click_reference.clone(), click_event.clone(), window, cx);
                }
            }),
        )
        .on_key_down(
            cx.listener(move |view, key: &gpui::KeyDownEvent, window, cx| {
                if key.is_held {
                    return;
                }
                if named_keys::dispatch(view, event.node_id, key, window, cx) {
                    cx.stop_propagation();
                    return;
                }
                if matches!(key.keystroke.key.as_str(), "enter" | "space") {
                    let mut input = event.clone();
                    if file_row {
                        let operation = if selected && key.keystroke.key == "enter" {
                            "rename"
                        } else {
                            "select"
                        };
                        input.value = format!("{operation}:{}", input.value);
                    }
                    view.activate(key_reference.clone(), input, window, cx);
                    cx.stop_propagation();
                }
            }),
        )
}

fn apply_list_insertion(
    button: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
) -> Stateful<Div> {
    let Some((target_id, after)) = surface.list_insertion else {
        return button;
    };
    if target_id != node.id() {
        return button;
    }
    let line = div()
        .absolute()
        .left_0()
        .right_0()
        .h(px(2.0))
        .bg(gpui::rgb(0x0024_57C5));
    let line = if after { line.bottom_0() } else { line.top_0() };
    button.relative().child(line)
}

pub(super) fn breadcrumb_item(view: Stateful<Div>, node: &DesktopNode) -> Stateful<Div> {
    let view = view.whitespace_nowrap().flex_shrink_0();
    if has_class(node, "breadcrumb-current") {
        view.a11y_synthetic_children(|builder| {
            builder
                .parent_node()
                .set_aria_current(accesskit::AriaCurrent::Page);
        })
    } else {
        view
    }
}

#[inline(never)]
fn style_app_menu_trigger(
    mut button: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
) -> Stateful<Div> {
    let active = surface
        .app_menu_bar
        .is_trigger_open(surface.view.root(), node);
    button = button.role(Role::Button).aria_expanded(active);
    if active {
        button
            .bg(gpui::rgb(if dark { 0x0027_272a } else { 0x00e4_e4e7 }))
            .border_1()
            .border_color(gpui::rgb(if dark { 0x00b7_aaff } else { 0x0058_44cc }))
            .text_color(gpui::rgb(if dark { 0x00fa_fafa } else { 0x0017_1717 }))
    } else {
        button
            .bg(gpui::transparent_black())
            .border_1()
            .border_color(gpui::transparent_black())
            .text_color(gpui::rgb(if dark { 0x00d4_d4d8 } else { 0x0027_272a }))
    }
}

#[inline(never)]
fn style_tree_item(
    mut button: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
    direction: DesktopDirection,
) -> Stateful<Div> {
    button = button
        .role(Role::TreeItem)
        .aria_selected(node.tab_selected().unwrap_or(false));
    if let Some(depth) = collection_input::file_row_depth(node) {
        let inset = px(12. + 16. * depth);
        button = button
            .w_full()
            .h(px(34.))
            .rounded_md()
            .border_0()
            .items_center()
            .justify_start();
        button = match direction {
            DesktopDirection::LeftToRight => button.pl(inset).pr(px(12.)),
            DesktopDirection::RightToLeft => button.pr(inset).pl(px(12.)),
        };
        if node.tab_selected() == Some(true) {
            button = button
                .bg(gpui::rgb(if dark { 0x0027_272a } else { 0x00f4_f4f5 }))
                .text_color(gpui::rgb(if dark { 0x00ff_ffff } else { 0x0018_181b }));
        } else {
            button = button.bg(gpui::transparent_black());
        }
        if node
            .name()
            .is_some_and(|name| surface.popups.contains_key(name))
        {
            button = button
                .bg(gpui::rgb(if dark { 0x0031_4874 } else { 0x00db_eafe }))
                .text_color(if dark { gpui::white() } else { gpui::black() })
                .border_color(gpui::rgb(0x003b_82f6));
        }
    }
    button
}
