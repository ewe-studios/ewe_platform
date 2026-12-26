//! Render opt-in source syntax, annotations, and line gutters.

mod decorations;

use super::{DesktopNode, Surface};
use gpui::{
    Bounds, Context, InteractiveElement, MouseButton, MouseDownEvent, MouseMoveEvent, canvas, fill,
    size,
};
use std::ops::Range;

use foundation_ui::components::editor::{
    CODE_EDITOR_CLASS, FOLDED_LINE_CLASS_PREFIX, Syntax, rust_folds, rust_syntax,
};
use gpui::{
    AnyElement, FontStyle, FontWeight, HighlightStyle, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, StyledText, UnderlineStyle, div, px,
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
    text: &str,
    node: &DesktopNode,
    selection: Option<&Range<usize>>,
    dark: bool,
    surface: &Surface,
    cx: &Context<Surface>,
) -> AnyElement {
    let classes = node.classes();
    let name = node.name().expect("The source buffer has a name");
    let draft = surface.editor_drafts.get(name);
    let caret = draft.and_then(|draft| draft.caret(text));
    let query = draft.and_then(|draft| draft.find.as_ref());
    let id = node.id();
    let rust = classes
        .split_ascii_whitespace()
        .any(|class| class == CODE_EDITOR_CLASS);
    let folds = if rust { rust_folds(text) } else { Vec::new() };
    let marks = decorations::Marks::read(classes, text);
    let decorated = classes
        .split_ascii_whitespace()
        .any(|class| class == foundation_ui::components::editor::DECORATED_EDITOR_CLASS);
    let annotations = spans(classes, "editor-mark-", text, dark);
    let mut highlights = if rust {
        syntax(text, dark)
    } else {
        annotations
    };
    if let Some(search) = query {
        for hit in &search.matches {
            highlights.retain(|(range, _)| range.end <= hit.start || range.start >= hit.end);
            highlights.push((
                hit.clone(),
                HighlightStyle {
                    background_color: Some(gpui::rgba(0x5689_dd55).into()),
                    ..Default::default()
                },
            ));
        }
        highlights.sort_by_key(|(range, _)| range.start);
    }
    let collapsed: Vec<_> = classes
        .split_ascii_whitespace()
        .filter_map(|class| class.strip_prefix(FOLDED_LINE_CLASS_PREFIX))
        .filter_map(|line| line.parse::<usize>().ok())
        .filter_map(|line| folds.iter().find(|fold| fold.first_line == line))
        .collect();
    let renderer = EditorRows {
        name,
        id,
        selection,
        caret,
        marks,
        highlights,
        surface,
        dark,
        decorated,
        rust,
    };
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
        Some(renderer.row(line, source, start, folded, foldable, cx))
    });
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .mt(px(if decorated { -2. } else { 0. }))
        .children(query.map(|search| renderer.find_bar(search, cx)))
        .children(rows)
        .into_any_element()
}

fn row_styles(
    highlights: &[(Range<usize>, HighlightStyle)],
    selection: Option<&Range<usize>>,
    start: usize,
    end: usize,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let selected = selection.and_then(|range| relative_range(range, start, end));
    let mut row_highlights = Vec::new();
    for (range, style) in highlights {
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
    row_highlights
}

fn cursor_overlay(
    press: &gpui::TextLayout,
    has_cursor: bool,
    rust: bool,
    source: &str,
    caret: usize,
    start: usize,
    dark: bool,
) -> Option<AnyElement> {
    let indentation = source.bytes().take_while(|byte| *byte == b' ').count();
    if has_cursor || (rust && indentation >= 4) {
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
                                    gpui::rgb(if dark { 0x0036_363e } else { 0x00ee_eeee }),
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
                        gpui::rgb(if dark { 0x00ee_eeee } else { 0x0025_2525 }),
                    ));
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .into_any_element(),
        )
    } else {
        None
    }
}

fn line_body(
    styled: StyledText,
    cursor: Option<AnyElement>,
    name: &str,
    id: u32,
    range: Range<usize>,
    cx: &Context<Surface>,
) -> gpui::Div {
    let Range { start, end } = range;
    let press = styled.layout().clone();
    let drag = press.clone();
    let key = name.to_owned();
    let drag_key = key.clone();
    div()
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
                let draft = surface.editor_drafts.entry(key.clone()).or_default();
                if event.click_count == 2 {
                    draft.select_word(&value, start + at);
                } else {
                    draft.point(&value, (start + at).min(end), event.modifiers.shift);
                }
                surface.focus_node(id, window, cx);
                surface.caret_blink.reset_for(id, window, cx);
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
        }))
}

/// Paint a vector chevron that points right when folded and down when open.
pub(super) fn fold_chevron(folded: bool, color: gpui::Rgba) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let cx = bounds.origin.x + bounds.size.width / 2.;
            let cy = bounds.origin.y + bounds.size.height / 2.;
            let mut path = gpui::PathBuilder::stroke(px(1.25));
            if folded {
                path.move_to(gpui::point(cx - px(1.5), cy - px(3.)));
                path.line_to(gpui::point(cx + px(1.5), cy));
                path.line_to(gpui::point(cx - px(1.5), cy + px(3.)));
            } else {
                path.move_to(gpui::point(cx - px(3.), cy - px(1.5)));
                path.line_to(gpui::point(cx, cy + px(1.5)));
                path.line_to(gpui::point(cx + px(3.), cy - px(1.5)));
            }
            match path.build() {
                Ok(built) => window.paint_path(built, color),
                Err(error) => tracing::warn!(%error, "Cannot draw fold chevron"),
            }
        },
    )
    .size(px(12.))
    .into_any_element()
}

fn fold_gutter(
    line: usize,
    fold: Option<bool>,
    decorated: bool,
    gutter_color: gpui::Rgba,
    surface: &Surface,
    cx: &Context<Surface>,
) -> gpui::Div {
    let mut gutter = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(if decorated { 17. } else { 15. }))
        .h(px(20.));
    if let Some(folded) = fold {
        let chevron = fold_chevron(folded, gutter_color);
        // Show unfolded chevrons only on hover so resting lines match GPUI Kit.
        gutter = if folded {
            gutter.child(chevron)
        } else {
            gutter
                .opacity(0.)
                .hover(|style| style.opacity(1.))
                .child(chevron)
        };
    }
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
    gutter
}

struct EditorRows<'a> {
    name: &'a str,
    id: u32,
    selection: Option<&'a Range<usize>>,
    caret: Option<usize>,
    marks: decorations::Marks<'a>,
    highlights: Vec<(Range<usize>, HighlightStyle)>,
    surface: &'a Surface,
    dark: bool,
    decorated: bool,
    rust: bool,
}

impl EditorRows<'_> {
    fn find_bar(&self, search: &super::comparison::Search, cx: &Context<Surface>) -> gpui::Div {
        let id = self.id;
        let (_, count) = search.count();
        let mut bar = search.with_query(div().flex().items_center().gap_2());
        for (caption, label, selected) in [
            ("Aa", "Match case", search.sensitive),
            ("W", "Whole word", search.words),
            ("‹", "Previous match", false),
            ("›", "Next match", false),
            ("×", "Close Find", false),
        ] {
            let key = self.name.to_owned();
            let mut button = div()
                .id(label)
                .role(gpui::Role::Button)
                .aria_label(label)
                .w(px(24.))
                .text_center()
                .child(caption);
            #[cfg(feature = "desktop-headless-tests")]
            {
                let bounds = self.surface.find_buttons.clone();
                button = button.relative().child(
                    canvas(
                        |_, _, _| (),
                        move |rect, (), _, _| {
                            bounds.borrow_mut().insert(label, rect);
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                );
            }
            if selected {
                button = button.bg(gpui::rgba(0x5294_ea77));
            }
            if count == 0 && matches!(caption, "‹" | "›") {
                button = button.aria_disabled(true).opacity(0.4);
            } else {
                button = button.cursor_pointer().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |surface, _: &MouseDownEvent, window, cx| {
                        if let Some(draft) = surface.editor_drafts.get_mut(&key) {
                            draft.find_action(label);
                        }
                        surface.focus_node(id, window, cx);
                        surface.caret_blink.reset_for(id, window, cx);
                        cx.stop_propagation();
                    }),
                );
            }
            bar = bar.child(button);
        }
        bar
    }

    fn row(
        &self,
        line: usize,
        source: &str,
        start: usize,
        folded: bool,
        foldable: bool,
        cx: &Context<Surface>,
    ) -> gpui::Div {
        let Self {
            name,
            id,
            selection,
            caret,
            surface,
            dark,
            decorated,
            rust,
            ..
        } = *self;
        let caret_pos = caret.unwrap_or(0);
        let end = start + source.len();
        let gutter_color = gpui::rgb(if dark { 0x0096_9AA4 } else { 0x006C_7079 });
        let row_highlights = row_styles(&self.highlights, selection, start, end);
        let shown = if folded {
            format!("{source}  ⋯")
        } else {
            source.to_owned()
        };
        let active = (start..=end).contains(&caret_pos);
        let number = div()
            .flex_none()
            .w(px(28.))
            .pr(px(8.))
            .text_right()
            .text_size(px(12.))
            .text_color(if active {
                gpui::rgb(if dark { 0x00ee_eeee } else { 0x0025_2525 })
            } else {
                gutter_color
            })
            .child((line + 1).to_string());
        let fold = if folded {
            Some(true)
        } else if foldable {
            Some(false)
        } else {
            None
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
        let (tint, overlay) = self.marks.row(start, end, dark, press.clone());
        let caret_visible =
            surface
                .caret_blink
                .is_visible(id, cx.reduce_motion(), cx.background_executor().now());
        let has_cursor = active && caret.is_some() && selection.is_none() && caret_visible;
        let cursor = cursor_overlay(&press, has_cursor, rust, source, caret_pos, start, dark);
        let body = line_body(styled, cursor, name, id, start..end, cx);
        let mut row = div()
            .flex()
            .flex_none()
            .min_h(px(20.))
            .min_w_0()
            .items_start();
        if let Some(color) = tint {
            row = row.bg(color);
        } else if active {
            row = row.bg(gpui::rgb(if dark { 0x0030_3036 } else { 0x00f3_f3f3 }));
        }
        let gutter = fold_gutter(line, fold, decorated, gutter_color, surface, cx);
        if decorated {
            // Extend the tinted rows through the left padding of the source field.
            row = row
                .relative()
                .ml(px(-10.))
                .child(div().w(px(32.)).flex_none());
        } else {
            row = row.w_full();
        }
        row.child(number)
            .child(gutter)
            .child(body)
            .children(overlay)
    }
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
                    style.color = Some(color(0x00ff_2c35, 0x00FF_A4AA));
                    style.background_color = Some(gpui::rgba(0xffb0_0033).into());
                    style.font_weight = Some(FontWeight::BOLD);
                }
                Some("color") => {
                    style.color = Some(color(0x0000_c950, 0x0099_D18C));
                    style.font_weight = Some(FontWeight::BOLD);
                    style.font_style = Some(FontStyle::Italic);
                }
                Some("italic") => {
                    style.color = Some(color(0x0000_b8ee, 0x006a_e4ff));
                    style.font_style = Some(FontStyle::Italic);
                }
                Some("underline") => {
                    style.underline = Some(UnderlineStyle {
                        color: Some(color(0x00ff_b000, 0x00FF_D681)),
                        thickness: px(2.),
                        wavy: true,
                    });
                }
                Some("fill") => style.background_color = Some(color(0x00e5_e5e5, 0x0045_4545)),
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
