//! Render opt-in source syntax, annotations, and line gutters.

use super::{DesktopNode, Surface};
use gpui::{
    canvas, fill, size, Bounds, Context, InteractiveElement, MouseButton, MouseDownEvent,
    MouseMoveEvent,
};
use std::ops::Range;

use foundation_ui::components::editor::{
    rust_folds, rust_syntax, Syntax, CODE_EDITOR_CLASS, FOLDED_LINE_CLASS_PREFIX,
};
use gpui::{
    div, px, AnyElement, FontStyle, FontWeight, HighlightStyle, IntoElement, ParentElement, Styled,
    StyledText, UnderlineStyle,
};

pub(super) fn styled_line(text: &str, dark: bool) -> StyledText {
    StyledText::new(text.to_owned()).with_highlights(syntax(text, dark))
}

// A hit reports the containing glyph. Place the caret at its nearest text boundary.
pub(super) fn boundary(
    layout: &gpui::TextLayout,
    point: gpui::Point<gpui::Pixels>,
    text: &str,
) -> usize {
    let index = layout
        .index_for_position(point)
        .unwrap_or_else(|index| index)
        .min(text.len());
    let Some(ch) = text.get(index..).and_then(|suffix| suffix.chars().next()) else {
        return index;
    };
    let next = index + ch.len_utf8();
    if let (Some(left), Some(right)) = (
        layout.position_for_index(index),
        layout.position_for_index(next),
    ) {
        if left.y == right.y && point.x >= left.x + (right.x - left.x) / 2. {
            return next;
        }
    }
    index
}

pub(super) fn buffer(
    text: String,
    node: &DesktopNode,
    selection: Option<Range<usize>>,
    dark: bool,
    surface: &Surface,
    cx: &Context<Surface>,
) -> AnyElement {
    let classes = node.classes();
    let name = node.name().expect("The source buffer has a name");
    let draft = surface.editor_drafts.get(name);
    let caret = draft.and_then(|draft| draft.caret(&text)).unwrap_or(0);
    let query = draft.and_then(|draft| draft.find.as_ref());
    let id = node.id();
    let rust = classes
        .split_ascii_whitespace()
        .any(|class| class == CODE_EDITOR_CLASS);
    let folds = if rust { rust_folds(&text) } else { Vec::new() };
    let annotations = spans(classes, "editor-mark-", &text, dark);
    let highlights = if rust {
        syntax(&text, dark)
    } else {
        annotations
    };
    let collapsed: Vec<_> = classes
        .split_ascii_whitespace()
        .filter_map(|class| class.strip_prefix(FOLDED_LINE_CLASS_PREFIX))
        .filter_map(|line| line.parse::<usize>().ok())
        .filter_map(|line| folds.iter().find(|fold| fold.first_line == line))
        .collect();
    let gutter_color = gpui::rgb(if dark { 0x0096_9AA4 } else { 0x006C_7079 });
    let mut offset = 0;
    let rows = text.split('\n').enumerate().filter_map(|(line, source)| {
        let start = offset;
        let end = start + source.len();
        offset = end + 1;
        if collapsed
            .iter()
            .any(|fold| line > fold.first_line && line < fold.last_line)
        {
            return None;
        }
        let folded = collapsed.iter().any(|fold| fold.first_line == line);
        let foldable = folds.iter().any(|fold| fold.first_line == line);
        let selected = selection
            .as_ref()
            .and_then(|range| relative_range(range, start, end));
        let mut row_highlights = Vec::new();
        for (range, style) in &highlights {
            let Some(local) = relative_range(range, start, end) else {
                continue;
            };
            if let Some(hit) = selected
                .as_ref()
                .filter(|hit| hit.end > local.start && hit.start < local.end)
            {
                if local.start < hit.start {
                    row_highlights.push((local.start..hit.start, *style));
                }
                if hit.end < local.end {
                    row_highlights.push((hit.end..local.end, *style));
                }
            } else {
                row_highlights.push((local, *style));
            }
        }
        if let Some(hit) = selected {
            row_highlights.push((hit, selection_style()));
            row_highlights.sort_by_key(|(range, _)| range.start);
        }
        let shown = if folded {
            format!("{source}  ⋯")
        } else {
            source.to_owned()
        };
        let active = (start..=end).contains(&caret);
        let number = div()
            .flex_none()
            .w(px(28.))
            .pr(px(8.))
            .text_right()
            .text_size(px(12.))
            .text_color(if active {
                gpui::rgb(if dark { 0xeeeeee } else { 0x252525 })
            } else {
                gutter_color
            })
            .child((line + 1).to_string());
        let mark = if folded {
            "▸"
        } else if foldable {
            "▾"
        } else {
            ""
        };
        let styled = StyledText::new(shown).with_highlights(row_highlights);
        let press = styled.layout().clone();
        #[cfg(feature = "desktop-headless-tests")]
        surface
            .editor_lines
            .borrow_mut()
            .entry(name.to_owned())
            .or_default()
            .push((start, end, press.clone()));
        let drag = press.clone();
        let key = name.to_owned();
        let drag_key = key.clone();
        let has_cursor = active && selection.is_none();
        let indentation = source.bytes().take_while(|byte| *byte == b' ').count();
        let cursor = if has_cursor || (rust && indentation >= 4) {
            let layout = press.clone();
            Some(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        if rust {
                            for index in (0..indentation).step_by(4) {
                                if let Some(origin) = layout.position_for_index(index) {
                                    window.paint_quad(fill(
                                        Bounds::new(origin, size(px(1.), bounds.size.height)),
                                        gpui::rgb(if dark { 0x36363e } else { 0xeeeeee }),
                                    ));
                                }
                            }
                        }
                        if !has_cursor {
                            return;
                        }
                        let origin = layout
                            .position_for_index(caret - start)
                            .unwrap_or(bounds.origin);
                        window.paint_quad(fill(
                            Bounds::new(origin, size(px(1.5), layout.line_height())),
                            gpui::rgb(if dark { 0xeeeeee } else { 0x252525 }),
                        ));
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
        } else {
            None
        };
        let body = div()
            .relative()
            .flex_1()
            .min_w_0()
            .child(styled)
            .children(cursor)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |surface, event: &MouseDownEvent, window, cx| {
                    let value = surface.input_value(id);
                    let Some(line) = value.get(start..end) else {
                        return;
                    };
                    let at = boundary(&press, event.position, line);
                    surface.editor_drafts.entry(key.clone()).or_default().point(
                        &value,
                        (start + at).min(end),
                        event.modifiers.shift,
                    );
                    surface.focus_node(id, window, cx);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(move |surface, event: &MouseMoveEvent, _, cx| {
                if event.dragging() {
                    let value = surface.input_value(id);
                    let Some(line) = value.get(start..end) else {
                        return;
                    };
                    let at = boundary(&drag, event.position, line);
                    surface
                        .editor_drafts
                        .entry(drag_key.clone())
                        .or_default()
                        .point(&value, (start + at).min(end), true);
                    cx.notify();
                }
            }));
        let mut row = div()
            .flex()
            .flex_none()
            .min_h(px(20.))
            .w_full()
            .min_w_0()
            .items_start();
        let mut symbol = mark;
        let mut symbol_color = gutter_color;
        if classes
            .split_ascii_whitespace()
            .any(|class| class == foundation_ui::components::editor::DECORATED_EDITOR_CLASS)
        {
            if source.starts_with("Added:") {
                symbol = "+";
                symbol_color = gpui::rgb(if dark { 0x77d693 } else { 0x277c3b });
                row = row.bg(gpui::rgb(if dark { 0x1f3c30 } else { 0xe2f6eb }));
            } else if source.starts_with("Removed:") {
                symbol = "−";
                symbol_color = gpui::rgb(if dark { 0xff8c90 } else { 0xa9303b });
                row = row.bg(gpui::rgb(if dark { 0x482b33 } else { 0xfce8e8 }));
            } else if source.starts_with("Bookmark:") {
                symbol = "★";
                symbol_color = gpui::rgb(if dark { 0x6ae4ff } else { 0x0085a9 });
            }
        } else if active {
            row = row.bg(gpui::rgb(if dark { 0x303036 } else { 0xf7f7f7 }));
        }
        let mut gutter = div()
            .flex_none()
            .w(px(15.))
            .text_color(symbol_color)
            .child(symbol);
        if let Some((action, event)) =
            super::tabs_focus::find_control(surface.view.root(), &format!("editor-fold-{line}"))
                .and_then(DesktopNode::tap_action)
        {
            let action = action.to_owned();
            gutter = gutter.cursor_pointer().on_mouse_down(
                MouseButton::Left,
                cx.listener(move |surface, _: &MouseDownEvent, window, cx| {
                    surface.activate(action.clone(), event.clone(), window, cx);
                    cx.stop_propagation();
                }),
            );
        }
        Some(row.child(number).child(gutter).child(body))
    });
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .children(query.map(|query| format!("Find  {query}")))
        .children(rows)
        .into_any_element()
}

pub(super) fn completion(text: &str, classes: &str, dark: bool) -> Option<AnyElement> {
    let highlights = spans(classes, "editor-match-", text, dark);
    (!highlights.is_empty()).then(|| {
        StyledText::new(text.to_owned())
            .with_highlights(highlights)
            .into_any_element()
    })
}

fn syntax(text: &str, dark: bool) -> Vec<(Range<usize>, HighlightStyle)> {
    rust_syntax(text)
        .into_iter()
        .map(|(range, token)| {
            let rgb = match (token, dark) {
                (Syntax::Keyword | Syntax::Function, false) => 0x0028_38AF,
                (Syntax::Keyword | Syntax::Function, true) => 0x0097_AAFF,
                (Syntax::Type, false) => 0x0070_45A1,
                (Syntax::Type, true) => 0x00D3_A6FF,
                (Syntax::String, false) => 0x0027_6D32,
                (Syntax::String, true) => 0x0099_D18C,
                (Syntax::Number, false) => 0x00A9_303B,
                (Syntax::Number, true) => 0x00FF_9690,
                (Syntax::Comment, false) => 0x006C_7079,
                (Syntax::Comment, true) => 0x0096_9AA4,
            };
            (
                range,
                HighlightStyle {
                    color: Some(gpui::rgb(rgb).into()),
                    ..Default::default()
                },
            )
        })
        .collect()
}

fn spans(
    classes: &str,
    prefix: &str,
    text: &str,
    dark: bool,
) -> Vec<(Range<usize>, HighlightStyle)> {
    classes
        .split_ascii_whitespace()
        .filter_map(|class| {
            let value = class.strip_prefix(prefix)?;
            let mut fields = value.rsplitn(3, '-');
            let end = fields.next()?.parse::<usize>().ok()?;
            let start = fields.next()?.parse::<usize>().ok()?;
            let range = start..end;
            let content = text.get(range.clone())?;
            if content.is_empty() {
                return None;
            }
            let color = |light, dark_color| gpui::rgb(if dark { dark_color } else { light }).into();
            let mut style = HighlightStyle::default();
            match fields.next() {
                Some("notice") => {
                    style.color = Some(color(0x0092_2332, 0x00FF_A4AA));
                    style.background_color = Some(color(0x00F9_EBC8, 0x0049_3B1F));
                    style.font_weight = Some(FontWeight::BOLD);
                }
                Some("color") => {
                    style.color = Some(color(0x0027_6D32, 0x0099_D18C));
                    style.font_weight = Some(FontWeight::BOLD);
                    style.font_style = Some(FontStyle::Italic);
                }
                Some("italic") => {
                    style.color = Some(color(0x0028_38AF, 0x0097_AAFF));
                    style.font_style = Some(FontStyle::Italic);
                }
                Some("underline" | "frame") => {
                    style.underline = Some(UnderlineStyle {
                        color: Some(color(0x0092_6227, 0x00FF_D681)),
                        thickness: px(1.),
                        wavy: true,
                    });
                }
                Some("fill") => style.background_color = Some(color(0x00D9_E9FB, 0x0031_4768)),
                None => {
                    style.color = Some(color(0x0028_38AF, 0x0097_AAFF));
                    style.font_weight = Some(FontWeight::BOLD);
                }
                Some(_) => return None,
            }
            Some((range, style))
        })
        .collect()
}

fn relative_range(range: &Range<usize>, start: usize, end: usize) -> Option<Range<usize>> {
    let first = range.start.max(start);
    let last = range.end.min(end);
    (first < last).then(|| first - start..last - start)
}

fn selection_style() -> HighlightStyle {
    HighlightStyle {
        background_color: Some(gpui::rgb(0x0024_57C5).into()),
        color: Some(gpui::white()),
        ..Default::default()
    }
}
