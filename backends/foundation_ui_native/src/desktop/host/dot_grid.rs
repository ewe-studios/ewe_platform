//! Paint a theme-defined dot grid behind the children of a stack.

use foundation_theme::compiled::KnownProp;
use gpui::{Bounds, Div, ParentElement, Pixels, Stateful, Styled, canvas, fill, point, px, size};

use super::{DesktopNode, Surface, style};

pub(super) fn background(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
) -> Stateful<Div> {
    let Some(color) = style::color(node, &surface.utilities, KnownProp::DotColor, dark) else {
        return view;
    };
    let Some(step) = style::int(node, &surface.utilities, KnownProp::DotSpacing, dark)
        .and_then(|step| u16::try_from(step).ok())
        .filter(|step| *step > 0)
    else {
        return view;
    };
    let step = px(f32::from(step));
    let Some(radius) = style::points(node, &surface.utilities, KnownProp::DotRadius, dark)
        .filter(|radius| *radius > px(0.) && *radius * 2. < step)
    else {
        return view;
    };
    #[cfg(feature = "desktop-headless-tests")]
    let painted = surface.painted_grids.clone();
    #[cfg(feature = "desktop-headless-tests")]
    let name = node.name().map(str::to_owned);
    let grid = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let visible = bounds.intersect(&window.content_mask().bounds);
            let origin = bounds.center();
            let first = |edge: Pixels, center: Pixels| {
                let start = edge + radius;
                start + ((center - start) % step + step) % step
            };
            let mut y = first(visible.top(), origin.y);
            while y + radius <= visible.bottom() {
                let mut x = first(visible.left(), origin.x);
                while x + radius <= visible.right() {
                    let dot = Bounds::centered_at(point(x, y), size(radius * 2., radius * 2.));
                    window.paint_quad(fill(dot, color).corner_radii(radius));
                    #[cfg(feature = "desktop-headless-tests")]
                    if let Some(name) = &name {
                        painted
                            .borrow_mut()
                            .entry(name.clone())
                            .or_default()
                            .push(dot);
                    }
                    x += step;
                }
                y += step;
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    view.relative().child(grid)
}
