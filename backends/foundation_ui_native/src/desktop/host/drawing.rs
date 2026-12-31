//! Paint named drawing marks in the desktop scene.

use std::{cell::Cell, collections::BTreeMap, rc::Rc, sync::Arc};

use foundation_theme::compiled::KnownProp;
use foundation_ui_wire::drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark};
use gpui::{
    canvas, point, Bounds, Context, Div, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, PathBuilder, Pixels, Point,
    Stateful, StatefulInteractiveElement, Styled,
};

use super::{ButtonFocusKey, DesktopNode, Surface};

mod bar_shading;
mod plot;
use plot::{Brush, Grid};
mod captions;
mod entrance;
mod flow;
mod guide;
mod highlight;
mod sector;
mod stack;
pub(super) use entrance::Clocks;
pub(super) use guide::{collect_text, prune};
pub(super) type PlotGuides = BTreeMap<String, guide::Selection>;

#[cfg(feature = "desktop-headless-tests")]
pub(super) struct PaintedMark {
    pub(super) points: Vec<Point<Pixels>>,
    pub(super) color: Option<u32>,
    pub(super) gradient: Option<(f32, u32, u32)>,
    pub(super) tooltip: Option<String>,
    pub(super) paint_width: Pixels,
    pub(super) stroke: Pixels,
}

#[cfg(feature = "desktop-headless-tests")]
pub(super) type PaintedPlots =
    std::rc::Rc<std::cell::RefCell<std::collections::BTreeMap<(String, String), PaintedMark>>>;

pub(super) fn render<'a>(
    mut view: Stateful<Div>,
    node: &DesktopNode,
    drawing: &Arc<Drawing>,
    surface: &'a Surface,
    cache: &'a super::render_context::RenderCache<'a>,
    cx: &Context<Surface>,
    dark: bool,
) -> gpui::AnyElement {
    let is_icon = super::super::keyboard::has_class(node, "icon");
    view = icon_role(view, node, is_icon);
    let limit = stack::limit(node, surface, dark);
    let guides = resolve_guides(is_icon, node, drawing, surface, cache, limit);
    let selected = guides.as_ref().and_then(|guides| guides.selected(surface));
    let highlight = guides.as_ref().and_then(|g| g.highlight.clone());
    let bars = guides.as_ref().and_then(|g| g.bars.clone());
    let sectors = guides
        .as_ref()
        .and_then(|g| surface.drawing_clocks.sectors(node, g));
    let rules = Grid::new(node, surface, dark);
    let outline = stroke_setting(node, surface, dark);
    let radius = plot::dot_radius(node, surface, dark);
    let fade = super::super::keyboard::has_class(node, "area-fade");
    let tint = drawing_tint(node, surface, dark, KnownProp::DrawingColor);
    let labels = captions::Labels::new(node, surface, dark, guides.as_ref());
    let ribbons = flow::RibbonStyle::new(node, surface, dark, selected.as_ref());
    let grid = drawing_tint(node, surface, dark, KnownProp::DrawingGridColor);
    let entrance = entrance::Entrance::new(node, drawing, &surface.drawing_clocks);
    let shading = bar_shading::Shading::new(node, surface, dark);
    let drawing = Arc::clone(drawing);
    #[cfg(feature = "desktop-headless-tests")]
    let name = node.name().map(str::to_owned);
    #[cfg(feature = "desktop-headless-tests")]
    let measured = surface.painted_plots.clone();
    let wheel_bounds = is_color_wheel_surface(node).then(|| Rc::new(Cell::new(None)));
    let wheel_slot = wheel_bounds.clone();
    let view = view.child(
        canvas(
            plot_layout(node, surface, dark, guides.as_ref()),
            move |_, bounds, window, cx| {
                let bounds = drawing_bounds(bounds, drawing.fit);
                record_wheel_bounds(wheel_slot.as_deref(), bounds);
                if let Some(grid) = &rules {
                    grid.paint(bounds, window);
                }
                let frame = entrance
                    .as_ref()
                    .map(|animation| animation.frame(bounds, window, cx));
                let clip = frame.as_ref().and_then(|frame| frame.mask(bounds));
                let layout = labels.as_ref().map(|labels| labels.layout(bounds, window));
                let sectors = sectors
                    .as_ref()
                    .and_then(|motion| motion.frame(selected.as_ref(), window, cx));
                let category = bars
                    .as_ref()
                    .and_then(|bars| bars.frame(selected.as_ref(), bounds, dark, window, cx));
                for original in &drawing.marks {
                    let mut mark =
                        sector::highlight(original, sectors.as_deref(), bounds.size.width);
                    if let Some(category) = &category {
                        category.dim(&mut mark);
                    }
                    plot::size_dot(&mut mark, bounds, radius);
                    stack::constrain(&mut mark, bounds.size.width, limit);
                    let brush = mark_color(
                        &mark,
                        &drawing.marks,
                        tint,
                        grid,
                        ribbons.as_ref(),
                        fade,
                        dark,
                    );
                    let brush = brush.animate(frame.as_ref(), &mark.name);
                    if let Some(layout) = &layout {
                        layout.place(mark.to_mut());
                    }
                    let stroke = stroke_size(&mark, bounds, outline);
                    let (path, points) = drawing_path(&mark, bounds, frame.as_ref(), stroke);
                    #[cfg(not(feature = "desktop-headless-tests"))]
                    drop(points);
                    match path.build() {
                        Ok(path) => {
                            let quad = shading.as_ref().and_then(|style| {
                                style.quad(&mark, bounds, frame.as_ref(), brush.start)
                            });
                            paint_mark(window, clip, quad, path, brush);
                            #[cfg(feature = "desktop-headless-tests")]
                            if let Some(name) = name.as_ref() {
                                let width = clip.map_or(bounds.size.width, |m| m.bounds.size.width);
                                record_path(&measured, name, &mark, points, brush, width, stroke);
                            }
                        }
                        Err(error) => {
                            tracing::warn!(mark = %mark.name, %error, "Cannot paint drawing mark");
                        }
                    }
                }
                if let Some(labels) = &labels {
                    labels.paint_fading(bounds, clip, window, cx);
                }
                let datum = selected.as_ref();
                let effect = highlight.as_ref();
                let positions = guide::paint(window, cx, bounds, datum, effect, dark);
                #[cfg(not(feature = "desktop-headless-tests"))]
                drop(positions);
                #[cfg(feature = "desktop-headless-tests")]
                if let (Some(datum), Some(name)) = (datum, name.as_ref()) {
                    record_guide(&measured, name, positions, datum, bounds.size.width);
                }
            },
        )
        .size_full(),
    );
    attach_wheel_and_guides(wheel_bounds, guides, view, node, surface, cx, dark)
}

fn attach_wheel_and_guides(
    wheel_bounds: Option<Rc<Cell<Option<Bounds<Pixels>>>>>,
    guides: Option<guide::Guides>,
    mut view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    cx: &Context<Surface>,
    dark: bool,
) -> gpui::AnyElement {
    if let Some(bounds) = wheel_bounds {
        view = attach_color_wheel_handlers(view, node, bounds, cx);
    }
    attach_guides(guides, view, node, surface, cx, dark)
}

fn record_wheel_bounds(slot: Option<&Cell<Option<Bounds<Pixels>>>>, bounds: Bounds<Pixels>) {
    if let Some(slot) = slot {
        slot.set(Some(bounds));
    }
}

fn is_color_wheel_surface(node: &DesktopNode) -> bool {
    super::super::keyboard::has_class(node, "color-sheet-wheel") && node.change_action().is_some()
}

fn color_wheel_payload(bounds: Option<Bounds<Pixels>>, position: Point<Pixels>) -> Option<String> {
    let bounds = bounds?;
    let width: f32 = bounds.size.width.into();
    let height: f32 = bounds.size.height.into();
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let pos_x: f32 = (position.x - bounds.origin.x).into();
    let pos_y: f32 = (position.y - bounds.origin.y).into();
    let offset_x = (pos_x / width) - 0.5;
    let offset_y = (pos_y / height) - 0.5;
    let max_radius = 0.48_f32;
    let dist = offset_x.hypot(offset_y);
    let clamped = dist.min(max_radius);
    let scale = if dist > 1e-6 { clamped / dist } else { 0.0 };
    let dx = offset_x * scale;
    let dy = offset_y * scale;
    let hue = (dy.atan2(dx).to_degrees() + 90.0).rem_euclid(360.0);
    let sat = ((clamped / max_radius) * 100.0).clamp(0.0, 100.0);
    Some(format!("{hue:.0},{sat:.0}"))
}

fn find_node(root: &DesktopNode, node_id: u32) -> Option<&DesktopNode> {
    if root.id() == node_id {
        return Some(root);
    }
    root.children()
        .iter()
        .find_map(|child| find_node(child, node_id))
}

fn dispatch_wheel_change(
    surface: &mut Surface,
    node_id: u32,
    bounds: Option<Bounds<Pixels>>,
    position: Point<Pixels>,
    window: &mut gpui::Window,
    cx: &mut Context<Surface>,
) {
    let Some(payload) = color_wheel_payload(bounds, position) else {
        return;
    };
    let target_name = find_node(surface.view.root(), node_id)
        .and_then(|target| target.name())
        .map(str::to_owned);
    if surface.pending {
        if let Some(name) = target_name {
            surface.pending_live_change = Some((name, payload));
        }
        return;
    }
    let Some((action, input)) = find_node(surface.view.root(), node_id)
        .and_then(|target| target.change_value_action(payload))
        .map(|(action, input)| (action.to_owned(), input))
    else {
        return;
    };
    surface.activate(action, input, window, cx);
}

fn attach_color_wheel_handlers(
    view: Stateful<Div>,
    node: &DesktopNode,
    wheel_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let node_id = node.id();
    let wheel_key = ButtonFocusKey::from(node);
    let down_bounds = Rc::clone(&wheel_bounds);
    let down_key = wheel_key.clone();
    let move_bounds = Rc::clone(&wheel_bounds);
    let move_key = wheel_key.clone();
    let up_bounds = Rc::clone(&wheel_bounds);
    let up_key = wheel_key.clone();
    let out_bounds = wheel_bounds;
    let out_key = wheel_key;

    view.cursor_crosshair()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseDownEvent, window, cx| {
                surface.wheel_drag = Some(down_key.clone());
                dispatch_wheel_change(
                    surface,
                    node_id,
                    down_bounds.get(),
                    event.position,
                    window,
                    cx,
                );
            }),
        )
        .on_mouse_move(
            cx.listener(move |surface, event: &MouseMoveEvent, window, cx| {
                if surface.wheel_drag.as_ref() != Some(&move_key) || !event.dragging() {
                    if !event.dragging() && surface.wheel_drag.as_ref() == Some(&move_key) {
                        surface.wheel_drag = None;
                    }
                    return;
                }
                dispatch_wheel_change(
                    surface,
                    node_id,
                    move_bounds.get(),
                    event.position,
                    window,
                    cx,
                );
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseUpEvent, window, cx| {
                if surface.wheel_drag.as_ref() != Some(&up_key) {
                    return;
                }
                surface.wheel_drag = None;
                dispatch_wheel_change(
                    surface,
                    node_id,
                    up_bounds.get(),
                    event.position,
                    window,
                    cx,
                );
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseUpEvent, window, cx| {
                if surface.wheel_drag.as_ref() != Some(&out_key) {
                    return;
                }
                surface.wheel_drag = None;
                dispatch_wheel_change(
                    surface,
                    node_id,
                    out_bounds.get(),
                    event.position,
                    window,
                    cx,
                );
            }),
        )
}

fn resolve_guides<'a>(
    is_icon: bool,
    node: &DesktopNode,
    drawing: &Drawing,
    surface: &'a Surface,
    cache: &super::render_context::RenderCache<'a>,
    limit: Option<f32>,
) -> Option<guide::Guides> {
    (!is_icon)
        .then(|| {
            guide::Guides::new(
                node,
                drawing,
                surface,
                cache.plot_labels(surface.view.root()),
                limit,
            )
        })
        .flatten()
}

fn paint_mark(
    window: &mut gpui::Window,
    clip: Option<gpui::ContentMask<Pixels>>,
    quad: Option<gpui::PaintQuad>,
    path: gpui::Path,
    brush: Brush,
) {
    window.with_content_mask(clip, |window| {
        if let Some(quad) = quad {
            window.paint_quad(quad);
        } else {
            window.paint_path(path, brush.background());
        }
    });
}

fn plot_layout(
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
    guides: Option<&guide::Guides>,
) -> impl FnOnce(Bounds<Pixels>, &mut gpui::Window, &mut gpui::App) -> Bounds<Pixels> + 'static {
    let tracked_bounds = guides.map(guide::Guides::bounds);
    let inset = bar_shading::plot_inset(node, surface, dark);
    move |bounds, _, _| {
        let bounds = inset(bounds);
        if let Some(tracked) = tracked_bounds {
            tracked.set(Some(bounds));
        }
        bounds
    }
}

fn attach_guides(
    guides: Option<guide::Guides>,
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    cx: &Context<Surface>,
    dark: bool,
) -> gpui::AnyElement {
    let Some(guides) = guides else {
        return view.into_any_element();
    };
    guides
        .attach(view, node, surface, cx, dark)
        .into_any_element()
}

#[cfg(feature = "desktop-headless-tests")]
fn record_path(
    measured: &PaintedPlots,
    plot: &str,
    mark: &DrawingMark,
    points: Vec<Point<Pixels>>,
    brush: Brush,
    paint_width: Pixels,
    stroke: Pixels,
) {
    measured.borrow_mut().insert(
        (plot.to_owned(), mark.name.clone()),
        PaintedMark {
            points,
            color: Some(brush.start),
            stroke,
            gradient: brush.gradient,
            tooltip: None,
            paint_width,
        },
    );
}

#[cfg(feature = "desktop-headless-tests")]
fn record_guide(
    measured: &PaintedPlots,
    name: &str,
    points: Vec<Point<Pixels>>,
    datum: &guide::Datum,
    paint_width: Pixels,
) {
    measured.borrow_mut().insert(
        (name.to_owned(), "$guide".into()),
        PaintedMark {
            stroke: gpui::Pixels::default(),
            points,
            color: None,
            gradient: None,
            tooltip: Some(datum.label.clone()),
            paint_width,
        },
    );
}

fn grid_mark(name: &str) -> bool {
    name.contains("-ring-") || name.contains("-axis-")
}

fn mark_color(
    mark: &DrawingMark,
    marks: &[DrawingMark],
    tint: Option<u32>,
    grid: Option<u32>,
    ribbons: Option<&flow::RibbonStyle>,
    fade: bool,
    dark: bool,
) -> Brush {
    if let Some(ink) = ribbons.and_then(|style| style.tint(mark, marks)) {
        return ink;
    }

    if grid_mark(&mark.name) {
        let base = grid.unwrap_or(mark.color);
        return Brush::solid(plot::ensure_grid_contrast(base, dark, true));
    }
    let ink = tint.map_or(mark.color, |rgb| (rgb & 0xFFFF_FF00) | (mark.color & 0xFF));
    if fade && mark.stroke_width <= 0. && ink & 255 != 0 {
        Brush::gradient(ink, ink & 0xffff_ff00, 180.)
    } else {
        Brush::solid(ink)
    }
}

fn drawing_tint(
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
    property: KnownProp,
) -> Option<u32> {
    super::style::color(node, &surface.utilities, property, dark).map(u32::from)
}

fn drawing_path(
    mark: &DrawingMark,
    bounds: Bounds<Pixels>,
    frame: Option<&entrance::Frame>,
    stroke: Pixels,
) -> (PathBuilder, Vec<Point<Pixels>>) {
    let frame = frame.filter(|animation| animation.moves(&mark.name));
    let mut path = mark_path(stroke);
    let mut points = Vec::new();
    for command in &mark.commands {
        let current = frame.map_or(*command, |frame| frame.transform(*command));
        let endpoint = append_command(&mut path, bounds, &current);
        if cfg!(feature = "desktop-headless-tests") {
            points.extend(endpoint);
        }
    }

    (path, points)
}

fn stroke_setting(node: &DesktopNode, surface: &Surface, dark: bool) -> Option<Pixels> {
    super::style::points(node, &surface.utilities, KnownProp::PlotStrokeWidth, dark)
        .filter(|width| *width > gpui::px(0.))
}

fn stroke_size(mark: &DrawingMark, bounds: Bounds<Pixels>, outline: Option<Pixels>) -> Pixels {
    if mark.stroke_width <= 0. {
        return gpui::px(0.);
    }
    outline.unwrap_or_else(|| bounds.size.width.min(bounds.size.height) * mark.stroke_width)
}

fn mark_path(stroke: Pixels) -> PathBuilder {
    if stroke > gpui::px(0.) {
        PathBuilder::stroke(stroke)
    } else {
        PathBuilder::fill()
    }
}

fn append_command(
    path: &mut PathBuilder,
    bounds: Bounds<Pixels>,
    command: &DrawingCommand,
) -> Option<Point<Pixels>> {
    match *command {
        DrawingCommand::Move(to) => {
            let to = project(bounds, to);
            path.move_to(to);
            Some(to)
        }
        DrawingCommand::Line(to) => {
            let to = project(bounds, to);
            path.line_to(to);
            Some(to)
        }
        DrawingCommand::Cubic(first, second, to) => {
            let to = project(bounds, to);
            path.cubic_bezier_to(to, project(bounds, first), project(bounds, second));
            Some(to)
        }
        DrawingCommand::Close => {
            path.close();
            None
        }
    }
}

fn drawing_bounds(bounds: Bounds<Pixels>, fit: DrawingFit) -> Bounds<Pixels> {
    if fit == DrawingFit::Stretch {
        return bounds;
    }
    let side = bounds.size.width.min(bounds.size.height);
    let origin = bounds.center() - point(side * 0.5, side * 0.5);
    Bounds::new(origin, gpui::size(side, side))
}

fn project(bounds: Bounds<Pixels>, [x, y]: [f32; 2]) -> Point<Pixels> {
    bounds.origin + point(bounds.size.width * x, bounds.size.height * y)
}

fn icon_role(mut view: Stateful<Div>, node: &DesktopNode, is_icon: bool) -> Stateful<Div> {
    if is_icon {
        view = view.role(gpui::Role::Image);
        if let Some(label) = node.label().filter(|label| !label.is_empty()) {
            view = view.aria_label(label.to_owned());
        } else {
            view = view.a11y_synthetic_children(|builder| builder.parent_node().set_hidden());
        }
    }

    view
}
