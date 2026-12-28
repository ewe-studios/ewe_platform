//! Select text using the positions from the desktop text layout.

use std::ops::Range;

use foundation_ui_wire::NodeKind;
use gpui::{
    AnyElement, ClipboardItem, Context, Div, HighlightStyle, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, Stateful, StatefulInteractiveElement, Styled, StyledText, TextLayout,
};

use super::{ButtonFocusKey, DesktopNode, Surface};
use crate::desktop::keyboard::has_class;

pub(super) struct Selection {
    key: ButtonFocusKey,
    text: String,
    anchor: usize,
    end: usize,
    dragging: bool,
}

impl Selection {
    fn range(&self, key: &ButtonFocusKey, content: &str) -> Option<Range<usize>> {
        (self.key == *key && self.text == content && self.anchor != self.end)
            .then(|| self.anchor.min(self.end)..self.anchor.max(self.end))
    }
}

pub(super) fn document(node: &DesktopNode) -> bool {
    has_class(node, "welcome-document")
        || has_class(
            node,
            foundation_ui::components::messages::SELECTABLE_DOCUMENT_CLASS,
        )
}

pub(super) fn is_text(node: &DesktopNode) -> bool {
    node.kind() == NodeKind::TEXT
        && node.name().is_some()
        && node.is_enabled()
        && node.text().is_some_and(|text| !text.is_empty())
}

fn selected_text(
    surface: &Surface,
    key: &ButtonFocusKey,
    text: &str,
    styled: StyledText,
) -> StyledText {
    if let Some(range) = surface
        .text_selection
        .as_ref()
        .and_then(|selection| selection.range(key, text))
    {
        StyledText::new(text.to_owned()).with_highlights([(
            range,
            HighlightStyle {
                background_color: Some(gpui::rgb(0x0024_57C5).into()),
                color: Some(gpui::white()),
                ..Default::default()
            },
        )])
    } else {
        styled
    }
}

pub(super) fn render(
    view: Stateful<Div>,
    node: &DesktopNode,
    text: &str,
    surface: &Surface,
    dark: bool,
    cx: &Context<Surface>,
) -> AnyElement {
    let code = has_class(node, foundation_ui::components::editor::CODE_LINE_CLASS);
    let view = if code { source_line(view) } else { view };
    let styled = if code {
        super::code_editor::styled_line(text, dark)
    } else {
        StyledText::new(text.to_owned())
    };
    let key = ButtonFocusKey::from(node);
    let Some(handle) = surface.button_focus.get(&key) else {
        #[cfg(feature = "desktop-headless-tests")]
        if let Some(name) = node.name() {
            surface
                .label_layouts
                .borrow_mut()
                .insert(name.to_owned(), styled.layout().clone());
        }
        return view.child(styled).into_any_element();
    };
    let styled = selected_text(surface, &key, text, styled);
    let layout = styled.layout().clone();
    let press_layout = layout.clone();
    let press_key = key.clone();
    let press_text = text.to_owned();
    let drag_key = key.clone();
    let release_key = key.clone();
    let outside_key = key.clone();
    let keyboard_text = text.to_owned();

    let view = if code {
        // Leave room to select the final character without crossing into the gutter.
        view.child(gpui::div().flex_none().pr(gpui::px(6.)).child(styled))
    } else {
        view.flex_none().child(styled)
    };
    view.track_focus(handle)
        .cursor_text()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseDownEvent, _, cx| {
                let anchor = index(&press_layout, event.position, &press_text);
                surface.text_selection = Some(Selection {
                    key: press_key.clone(),
                    text: press_text.clone(),
                    anchor,
                    end: anchor,
                    dragging: true,
                });
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(move |surface, event: &MouseMoveEvent, _, cx| {
            if let Some(selection) = surface.text_selection.as_mut() {
                if selection.dragging && selection.key == drag_key && event.dragging() {
                    selection.end = index(&layout, event.position, &selection.text);
                    cx.notify();
                }
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |surface, _: &MouseUpEvent, _, _| {
                end_dragging(surface, &release_key);
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(move |surface, _: &MouseUpEvent, _, _| {
                end_dragging(surface, &outside_key);
            }),
        )
        .on_key_down(cx.listener(move |surface, event: &KeyDownEvent, _, cx| {
            let modifiers = event.keystroke.modifiers;
            if !modifiers.secondary(cx) || modifiers.alt || modifiers.shift {
                return;
            }
            match event.keystroke.key.as_str() {
                "a" => {
                    surface.text_selection = Some(Selection {
                        key: key.clone(),
                        text: keyboard_text.clone(),
                        anchor: 0,
                        end: keyboard_text.len(),
                        dragging: false,
                    });
                    cx.notify();
                }
                "c" => {
                    if let Some(selection) = surface.text_selection.as_ref() {
                        if let Some(range) = selection.range(&key, &keyboard_text) {
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                keyboard_text[range].to_owned(),
                            ));
                        }
                    }
                }
                _ => return,
            }
            cx.stop_propagation();
        }))
        .into_any_element()
}

// A read-only source line shares a row with fixed gutters.
// Give the line the remaining width and leave vertical wheel input to the comparison.
fn source_line(view: Stateful<Div>) -> Stateful<Div> {
    view.flex()
        .flex_row()
        .flex_1()
        .min_w_0()
        .whitespace_nowrap()
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
}

fn end_dragging(surface: &mut Surface, key: &ButtonFocusKey) {
    if let Some(selection) = surface.text_selection.as_mut() {
        if selection.key == *key {
            selection.dragging = false;
        }
    }
}

fn index(layout: &TextLayout, point: Point<Pixels>, content: &str) -> usize {
    let mut index = layout
        .index_for_position(point)
        .unwrap_or_else(|index| index)
        .min(content.len());
    while !content.is_char_boundary(index) {
        index -= 1;
    }
    index
}
