//! Paint a theme-defined dot grid behind the children of a stack.

use gpui::{
    canvas, fill, point, px, size, Bounds, Div, ParentElement, Pixels, Rgba, Stateful, Styled,
};

use super::{style, DesktopNode, Surface};

pub(super) fn background(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
) -> Stateful<Div> {
    let property = |name| style::value(node, &surface.utilities, name, dark);
    let Some(color) = property("dot-color").and_then(|value| Rgba::try_from(value).ok()) else {
        return view;
    };
    let Some(step) = property("dot-spacing")
        .and_then(|value| value.parse::<u16>().ok())
        .filter(|step| *step > 0)
    else {
        return view;
    };
    let step = px(f32::from(step));
    let Some(radius) = property("dot-radius")
        .and_then(style::points)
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
