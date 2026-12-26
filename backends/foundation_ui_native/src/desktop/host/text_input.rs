//! Render desktop text fields and their blinking caret with composable helpers.

use foundation_ui::shared::{
    input_format::{CLEAR_ON_ESCAPE, InputFormat, InputPurpose, READ_ONLY},
    phone_mask::{PHONE_MASK_CLASS, PhoneMask, SELECTABLE_INPUT_CLASS},
};
use foundation_ui_wire::NodeKind;
use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, Rgba, Role, Stateful,
    StatefulInteractiveElement, Styled, div, point, px, size,
};

use super::{
    DesktopNode, Surface, code_editor, editor_input, find_node_id, form_input, named_keys,
    render_context::RenderScope, style, tabs_focus,
};
use crate::desktop::keyboard::has_class;

/// Render a text field node with styling, accessibility metadata, caret, and input handlers.
pub(super) fn render(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    scope: RenderScope<'_>,
    cx: &Context<Surface>,
) -> AnyElement {
    let viewport = scope.viewport;
    let editor_name = node
        .name()
        .filter(|_| editor_input::accepts_selection(node));
    let masked = node.is_masked_input();
    let accessible_value = formatted_value(node, surface);
    let shown = if accessible_value.is_empty() {
        node.placeholder().unwrap_or_default().to_owned()
    } else {
        accessible_value.clone()
    };
    let selection = editor_name
        .and_then(|name| surface.editor_drafts.get(name))
        .and_then(|draft| {
            (!accessible_value.is_empty())
                .then(|| draft.visible_selection(&accessible_value))
                .flatten()
        });
    let source_buffer = editor_name.is_some() && has_class(node, "editor-code-surface");
    let is_single_line = node.kind() != NodeKind::TEXTAREA;
    let no_wrap = !is_single_line && has_class(node, "textarea-no-wrap");
    let (shown, text_layout) = build_text_element(
        node,
        &shown,
        &accessible_value,
        selection,
        masked,
        source_buffer,
        viewport.dark,
        surface,
        cx,
    );
    let has_search_icon = node.kind() == NodeKind::SEARCH_INPUT
        && (has_class(node, "input-search-icon")
            || style::flag(
                node,
                &surface.utilities,
                foundation_theme::compiled::KnownProp::SearchIcon,
                viewport.dark,
            ));
    let search_icon = has_search_icon.then(|| {
        let color = style::color(
            node,
            &surface.utilities,
            foundation_theme::compiled::KnownProp::PlaceholderColor,
            viewport.dark,
        )
        .unwrap_or_else(|| gpui::rgb(0x006e_7c94));
        render_search_icon(color)
    });
    let text_content = if source_buffer {
        shown
    } else {
        let caret = input_caret(
            node,
            surface,
            viewport.dark,
            &accessible_value,
            text_layout.as_ref(),
            cx,
        );
        let container = if is_single_line {
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
        } else if no_wrap {
            div().relative().min_w_full().whitespace_nowrap()
        } else {
            div().relative().w_full().min_w_0()
        };
        container.child(shown).children(caret).into_any_element()
    };

    let field = apply_field_chrome(
        view,
        node,
        surface,
        viewport,
        masked,
        &accessible_value,
        source_buffer,
        no_wrap,
        search_icon,
        text_content,
    );
    if !node.is_enabled() {
        return field.opacity(0.6).into_any_element();
    }
    bind_field_interactions(field, node, surface, editor_name, source_buffer, cx).into_any_element()
}

fn formatted_value(node: &DesktopNode, surface: &Surface) -> String {
    let raw = node.display_value(surface.inputs.get(&node.id()).map(String::as_str));
    if has_class(node, PHONE_MASK_CLASS) {
        PhoneMask::format(&raw)
    } else if let Some(format) = InputFormat::from_classes(node.classes()) {
        format.display(&raw).unwrap_or_else(|| raw.into_owned())
    } else {
        raw.into_owned()
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Text rendering depends on node styling, selection, and theme flags"
)]
fn build_text_element(
    node: &DesktopNode,
    shown: &str,
    accessible_value: &str,
    selection: Option<std::ops::Range<usize>>,
    masked: bool,
    source_buffer: bool,
    dark: bool,
    surface: &Surface,
    cx: &Context<Surface>,
) -> (AnyElement, Option<gpui::TextLayout>) {
    if source_buffer {
        return (
            code_editor::buffer(shown, node, selection.as_ref(), dark, surface, cx),
            None,
        );
    }
    let tokens = if masked {
        Vec::new()
    } else {
        foundation_ui::shared::input_format::atomic_ranges(node.classes(), accessible_value)
            .collect::<Vec<_>>()
    };
    let styled = if let Some(selection) = selection {
        gpui::StyledText::new(shown.to_owned()).with_highlights([(
            selection,
            gpui::HighlightStyle {
                background_color: Some(gpui::rgb(0x0024_57c5).into()),
                color: Some(gpui::white()),
                ..Default::default()
            },
        )])
    } else if !tokens.is_empty() {
        gpui::StyledText::new(shown.to_owned()).with_highlights(tokens.into_iter().map(|range| {
            (
                range,
                gpui::HighlightStyle {
                    background_color: Some(
                        gpui::rgb(if dark { 0x0031_4768 } else { 0x00d8_e8fb }).into(),
                    ),
                    ..Default::default()
                },
            )
        }))
    } else {
        gpui::StyledText::new(shown.to_owned())
    };
    let layout = styled.layout().clone();
    (styled.into_any_element(), Some(layout))
}

#[expect(
    clippy::too_many_arguments,
    reason = "Field styling combines accessibility, scroll, icon, and placeholder properties"
)]
fn apply_field_chrome(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    viewport: style::Viewport,
    masked: bool,
    accessible_value: &str,
    source_buffer: bool,
    no_wrap: bool,
    search_icon: Option<AnyElement>,
    text_content: AnyElement,
) -> Stateful<Div> {
    let has_search_icon = search_icon.is_some();
    let is_single_line = node.kind() != NodeKind::TEXTAREA;
    let mut field = style::apply(
        view.px_3()
            .py_2()
            .rounded_md()
            .overflow_hidden()
            .border_2()
            .border_color(gpui::rgb(0x0077_6985)),
        node,
        &surface.utilities,
        viewport,
    )
    .role(field_role(node, masked))
    .aria_label(node.label().unwrap_or("Text field").to_owned())
    .aria_disabled(!node.is_enabled())
    .aria_value(accessible_value.to_owned())
    .aria_description(if masked {
        String::new()
    } else {
        accessible_value.to_owned()
    })
    .children(
        search_icon
            .into_iter()
            .map(|icon| div().flex_none().child(icon)),
    )
    .child(text_content);
    if source_buffer {
        field = field.overflow_y_scroll().restrict_scroll_to_axis();
    } else if no_wrap {
        field = field
            .whitespace_nowrap()
            .overflow_x_scroll()
            .restrict_scroll_to_axis();
    }
    // Single-line inputs center placeholder and value text vertically to match web inputs and gpui-kit.
    if is_single_line {
        field = field.flex().items_center();
        if has_search_icon {
            field = field.gap_3();
        }
    }
    if accessible_value.is_empty() {
        if let Some(color) = style::color(
            node,
            &surface.utilities,
            foundation_theme::compiled::KnownProp::PlaceholderColor,
            viewport.dark,
        ) {
            field = field.text_color(color);
        }
    }
    field
}

fn field_role(node: &DesktopNode, masked: bool) -> Role {
    if masked {
        Role::PasswordInput
    } else if node.kind() == NodeKind::TEXTAREA {
        Role::MultilineTextInput
    } else {
        match InputPurpose::from_classes(node.classes()) {
            Some(InputPurpose::Email) => Role::EmailInput,
            Some(InputPurpose::Telephone) => Role::PhoneNumberInput,
            Some(InputPurpose::Url) => Role::UrlInput,
            _ if has_class(node, "input-search-icon") => Role::SearchInput,
            _ => Role::TextInput,
        }
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Keyboard editing handles OTP, editor drafts, clipboard paste, and plain text in one handler"
)]
fn bind_field_interactions(
    field: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    editor_name: Option<&str>,
    source_buffer: bool,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let id = node.id();
    let local_selection = has_class(node, SELECTABLE_INPUT_CLASS);
    let menu = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|class| class.strip_prefix("input-context-trigger-"))
        .and_then(|name| tabs_focus::find_control(surface.view.root(), name))
        .and_then(DesktopNode::tap_action)
        .map(|(action, event)| (action.to_owned(), event));
    let click_menu = menu.clone();
    let clear_on_escape = has_class(node, CLEAR_ON_ESCAPE);
    let read_only = has_class(node, READ_ONLY);
    let otp_input = node.otp_length().is_some();
    let is_textarea = node.kind() == NodeKind::TEXTAREA;
    let newline_on_enter = node.inserts_newline_on_enter();
    let editor_classes = editor_name.map(|_| node.classes().to_owned());
    let editor_name = editor_name.map(str::to_owned);
    let change = node.change_action().map(str::to_owned);
    let submit = node.submit_action().map(str::to_owned);
    let change_event = node.text_input_event("change");
    let submit_event = node.text_input_event("submit");

    surface
        .reveal
        .track(id, field)
        .cursor_text()
        .focusable()
        .track_focus(
            surface
                .focus
                .get(&id)
                .expect("track the text field focus handle"),
        )
        .on_mouse_down(
            gpui::MouseButton::Right,
            cx.listener(move |view, _, window, cx| {
                if let Some((action, event)) = &click_menu {
                    view.focus_node(id, window, cx);
                    view.activate(action.clone(), event.clone(), window, cx);
                    cx.stop_propagation();
                }
            }),
        )
        .on_click(cx.listener(move |view, _, window, cx| {
            if let Some(handle) = view.focus.get(&id) {
                window.focus(handle, cx);
            }
            view.caret_blink.reset_for(id, window, cx);
        }))
        .on_key_down(
            cx.listener(move |view, key: &gpui::KeyDownEvent, window, cx| {
                if key.is_held {
                    return;
                }
                let name = key.keystroke.key.as_str();
                if name == "f10"
                    && key.keystroke.modifiers.shift
                    && key.keystroke.modifiers.number_of_modifiers() == 1
                {
                    if let Some((action, event)) = &menu {
                        view.activate(action.clone(), event.clone(), window, cx);
                        cx.stop_propagation();
                        return;
                    }
                }
                let searching = editor_name
                    .as_ref()
                    .and_then(|name| view.editor_drafts.get(name))
                    .is_some_and(|draft| draft.find.is_some());
                if read_only
                    && !searching
                    && !(source_buffer
                        && (matches!(name, "left" | "right" | "up" | "down" | "home" | "end")
                            || (key.keystroke.modifiers.secondary(cx)
                                && matches!(name, "a" | "c" | "f"))))
                {
                    return;
                }
                if !searching && named_keys::dispatch(view, id, key, window, cx) {
                    if view.focused_node(window) == Some(id) {
                        view.caret_blink.reset_for(id, window, cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                if clear_on_escape
                    && name == "escape"
                    && !key.keystroke.modifiers.modified()
                    && !view.input_value(id).is_empty()
                {
                    if let Some(editor) = &editor_name {
                        view.editor_drafts.remove(editor);
                    }
                    view.edit_input(&change_event, String::new(), change.clone(), window, cx);
                    cx.stop_propagation();
                    return;
                }
                if otp_input {
                    handle_otp_key(view, id, name, key, &change_event, window, cx);
                    return;
                }
                if name == "enter" && key.keystroke.modifiers.secondary(cx) {
                    if let Some((action, event)) =
                        form_input::questionnaire_cmd_enter(view.view.root(), id)
                    {
                        view.activate(action, event, window, cx);
                        cx.stop_propagation();
                        return;
                    }
                }
                if local_selection && name == "enter" {
                    view.submit_input(&submit_event, submit.clone(), window, cx);
                    cx.stop_propagation();
                    return;
                }
                if let Some(editor) = &editor_name {
                    let current = view.input_value(id);
                    let draft = view.editor_drafts.entry(editor.clone()).or_default();
                    match draft.key(
                        &current,
                        editor_classes.as_deref().unwrap_or_default(),
                        key,
                        cx,
                    ) {
                        editor_input::KeyResult::Changed(value) => {
                            view.edit_input(&change_event, value, change.clone(), window, cx);
                            cx.stop_propagation();
                        }
                        editor_input::KeyResult::Handled => {
                            view.caret_blink.reset_for(id, window, cx);
                            cx.stop_propagation();
                        }
                        editor_input::KeyResult::Unhandled => {}
                    }
                    return;
                }
                handle_plain_key(
                    view,
                    id,
                    name,
                    key,
                    is_textarea,
                    newline_on_enter,
                    &change_event,
                    change.as_deref(),
                    &submit_event,
                    submit.as_deref(),
                    window,
                    cx,
                );
            }),
        )
}

fn handle_otp_key(
    view: &mut Surface,
    id: u32,
    name: &str,
    key: &gpui::KeyDownEvent,
    change_event: &crate::EventInput,
    window: &mut gpui::Window,
    cx: &mut Context<Surface>,
) {
    if name == "enter" || name == "backspace" || name == "space" {
        cx.stop_propagation();
        if name == "backspace" && !view.pending {
            let mut value = view.input_value(id);
            if value.pop().is_some() {
                view.edit_input(change_event, value, None, window, cx);
            }
        }
        return;
    }
    let modifiers = key.keystroke.modifiers;
    let paste = name == "v" && (modifiers.platform || modifiers.control);
    let input = if paste {
        cx.read_from_clipboard().and_then(|item| item.text())
    } else if modifiers.platform || modifiers.control {
        None
    } else {
        key.keystroke
            .key_char
            .clone()
            .or_else(|| (name.chars().count() == 1).then(|| name.to_owned()))
    };
    if paste || input.is_some() {
        cx.stop_propagation();
    }
    if let Some(input) = input.filter(|_| !view.pending) {
        let current = view.input_value(id);
        let edit = find_node_id(view.view.root(), id)
            .and_then(|node| node.append_otp_digits(&current, &input))
            .map(|(value, completion)| {
                (
                    value,
                    completion.map(|(action, event)| (action.to_owned(), event)),
                )
            });
        if let Some((value, completion)) = edit {
            view.edit_input(change_event, value, None, window, cx);
            if let Some((action, event)) = completion {
                view.activate(action, event, window, cx);
            }
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Plain text key dispatch carries field flags and change/submit events"
)]
fn handle_plain_key(
    view: &mut Surface,
    id: u32,
    name: &str,
    key: &gpui::KeyDownEvent,
    is_textarea: bool,
    newline_on_enter: bool,
    change_event: &crate::EventInput,
    change: Option<&str>,
    submit_event: &crate::EventInput,
    submit: Option<&str>,
    window: &mut gpui::Window,
    cx: &mut Context<Surface>,
) {
    let change = change.map(str::to_owned);
    let submit = submit.map(str::to_owned);
    match name {
        "enter" if newline_on_enter || (is_textarea && key.keystroke.modifiers.shift) => {
            let mut value = view.input_value(id);
            value.push('\n');
            view.edit_input(change_event, value, change, window, cx);
            cx.stop_propagation();
        }
        "enter" => {
            view.submit_input(submit_event, submit, window, cx);
            cx.stop_propagation();
        }
        "backspace" => {
            let mut value = view.input_value(id);
            value.pop();
            view.edit_input(change_event, value, change, window, cx);
        }
        "space" => {
            let mut value = view.input_value(id);
            value.push(' ');
            view.edit_input(change_event, value, change, window, cx);
        }
        _ if key.keystroke.modifiers.secondary(cx) && name == "v" => {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                let pasted = if is_textarea {
                    text
                } else {
                    text.chars()
                        .filter(|ch| !matches!(ch, '\r' | '\n'))
                        .collect()
                };
                if !pasted.is_empty() {
                    let mut value = view.input_value(id);
                    value.push_str(&pasted);
                    view.edit_input(change_event, value, change, window, cx);
                }
            }
            cx.stop_propagation();
        }
        _ if key.keystroke.modifiers.platform || key.keystroke.modifiers.control => {}
        _ => {
            let text = key
                .keystroke
                .key_char
                .clone()
                .filter(|text| !text.is_empty())
                .or_else(|| (name.chars().count() == 1).then(|| name.to_owned()));
            if let Some(text) = text {
                let mut value = view.input_value(id);
                value.push_str(&text);
                view.edit_input(change_event, value, change, window, cx);
            }
        }
    }
}

/// Paint a blinking caret inside the laid-out text box of a focused input.
fn input_caret(
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
    text: &str,
    layout: Option<&gpui::TextLayout>,
    cx: &Context<Surface>,
) -> Option<AnyElement> {
    if !node.is_enabled() || node.otp_length().is_some() || has_class(node, "kit-otp-hidden-input")
    {
        return None;
    }
    let id = node.id();
    if !surface
        .caret_blink
        .is_visible(id, cx.reduce_motion(), cx.background_executor().now())
    {
        return None;
    }
    let focus = surface.focus.get(&id)?.clone();
    let offset = caret_offset(node, surface, text)?;
    let color = caret_color(node, surface, dark);
    let caret_width = surface.caret_blink.width();
    let layout = layout.cloned();
    Some(
        gpui::canvas(
            |bounds, _, _| bounds,
            move |_, bounds, window, _| {
                if !focus.is_focused(window) {
                    return;
                }
                let style = window.text_style();
                let font_size = style.font_size.to_pixels(window.rem_size());
                let line_height = layout
                    .as_ref()
                    .map(gpui::TextLayout::line_height)
                    .filter(|height| *height > px(0.))
                    .unwrap_or_else(|| {
                        window.pixel_snap(
                            style
                                .line_height
                                .to_pixels(font_size.into(), window.rem_size()),
                        )
                    });
                let caret_height = font_size.min(line_height).max(px(1.));
                let line_width = layout
                    .as_ref()
                    .and_then(|layout| layout.line_layout_for_index(offset))
                    .map_or(px(0.), |line| line.width());
                let align_shift = match style.text_align {
                    gpui::TextAlign::Left => px(0.),
                    gpui::TextAlign::Center => ((bounds.size.width - line_width) / 2.).max(px(0.)),
                    gpui::TextAlign::Right => (bounds.size.width - line_width).max(px(0.)),
                };
                let pos = layout
                    .as_ref()
                    .and_then(|layout| layout.position_for_index(offset))
                    .unwrap_or(bounds.origin);
                let max_left = (bounds.right() - caret_width).max(bounds.left());
                let left = (pos.x + align_shift).clamp(bounds.left(), max_left);
                let top = pos.y + ((line_height - caret_height) / 2.).max(px(0.));
                let caret =
                    gpui::Bounds::new(point(left, top), gpui::size(caret_width, caret_height));
                window.paint_quad(gpui::fill(
                    snap_caret_to_device_pixels(caret, window.scale_factor()),
                    color,
                ));
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element(),
    )
}

fn caret_color(node: &DesktopNode, surface: &Surface, dark: bool) -> Rgba {
    style::color(
        node,
        &surface.utilities,
        foundation_theme::compiled::KnownProp::CaretColor,
        dark,
    )
    .or_else(|| {
        style::color(
            node,
            &surface.utilities,
            foundation_theme::compiled::KnownProp::Color,
            dark,
        )
    })
    .unwrap_or_else(|| {
        if dark {
            gpui::rgb(0x00fa_fafa)
        } else {
            gpui::rgb(0x000a_0a0a)
        }
    })
}

fn caret_offset(node: &DesktopNode, surface: &Surface, text: &str) -> Option<usize> {
    let draft = node.name().and_then(|name| surface.editor_drafts.get(name));
    if node.is_masked_input() {
        let raw = surface
            .inputs
            .get(&node.id())
            .map(String::as_str)
            .or_else(|| node.value())
            .unwrap_or_default();
        if draft
            .and_then(|draft| draft.visible_selection(raw))
            .is_some()
        {
            return None;
        }
        let raw_caret = draft
            .and_then(|draft| draft.caret(raw))
            .unwrap_or(raw.len())
            .min(raw.len());
        return Some(raw[..raw_caret].chars().count() * "•".len());
    }
    if draft
        .and_then(|draft| draft.visible_selection(text))
        .is_some()
    {
        return None;
    }
    Some(
        draft
            .and_then(|draft| draft.caret(text))
            .unwrap_or(text.len())
            .min(text.len()),
    )
}

/// Align a caret to whole device pixels so thin lines stay crisp.
fn snap_caret_to_device_pixels(
    bounds: gpui::Bounds<gpui::Pixels>,
    scale_factor: f32,
) -> gpui::Bounds<gpui::Pixels> {
    let x = (bounds.origin.x * scale_factor).round() / scale_factor;
    let width = (bounds.size.width * scale_factor).round().max(px(1.)) / scale_factor;
    gpui::Bounds::new(point(x, bounds.origin.y), size(width, bounds.size.height))
}

fn render_search_icon(color: Rgba) -> AnyElement {
    gpui::canvas(
        |bounds, _, _| bounds,
        move |_, bounds, window, _| {
            let at = |x, y| bounds.origin + point(px(x), px(y));
            let mut path = gpui::PathBuilder::stroke(px(1.5));
            path.move_to(at(12.0, 7.0));
            path.cubic_bezier_to(at(7.0, 12.0), at(12.0, 9.8), at(9.8, 12.0));
            path.cubic_bezier_to(at(2.0, 7.0), at(4.2, 12.0), at(2.0, 9.8));
            path.cubic_bezier_to(at(7.0, 2.0), at(2.0, 4.2), at(4.2, 2.0));
            path.cubic_bezier_to(at(12.0, 7.0), at(9.8, 2.0), at(12.0, 4.2));
            path.close();
            path.move_to(at(10.6, 10.6));
            path.line_to(at(15.0, 15.0));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(17.0))
    .flex_none()
    .into_any_element()
}
