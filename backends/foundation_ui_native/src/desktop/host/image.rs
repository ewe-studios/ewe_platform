//! Show a named image and its fallback through the native image loader.

use foundation_theme::compiled::{KnownProp, StyleKeyword, StyleValue};
use foundation_ui::shared::avatar::avatar_initials;
use gpui::{
    AnyElement, Div, InteractiveElement, IntoElement, ObjectFit, ParentElement, Role, Stateful,
    StatefulInteractiveElement, Styled, StyledImage, div, img,
};

use super::{DesktopNode, Surface, find_node_id, style};

#[cfg(feature = "desktop-headless-tests")]
pub(super) type ObservedFallbacks =
    std::rc::Rc<std::cell::RefCell<std::collections::BTreeMap<String, String>>>;

pub(super) fn render(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    viewport: style::Viewport,
    in_picture_with_description: bool,
    reduced: bool,
) -> AnyElement {
    let mut image = style::apply(view.role(Role::Image), node, &surface.utilities, viewport);
    if has_class(node, "breadcrumb-separator") || has_class(node, "decorative-icon") {
        image = image
            .flex_shrink_0()
            .a11y_synthetic_children(|builder| builder.parent_node().set_hidden());
    } else if let Some(label) = node.label() {
        image = image.aria_label(label.to_owned());
    }
    let avatar = has_class(node, "avatar");
    if avatar {
        image = image
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden();
    }
    let text = fallback_text(node, in_picture_with_description, avatar);
    let fallback = ImageFallback {
        text,
        #[cfg(feature = "desktop-headless-tests")]
        name: node.name().map(str::to_owned),
        #[cfg(feature = "desktop-headless-tests")]
        observed: surface.image_fallbacks.clone(),
    };
    if let Some(path) = surface
        .clipboard
        .source(node)
        .and_then(|source| surface.image_paths.as_ref()?(source))
    {
        if let Some(icon) = tinted_icon(&path, node, surface, viewport.dark, reduced) {
            return image.child(icon).into_any_element();
        }
        let fit = if style::keyword(
            node,
            &surface.utilities,
            KnownProp::ObjectFit,
            viewport.dark,
        ) == Some(StyleKeyword::Contain)
        {
            ObjectFit::Contain
        } else {
            ObjectFit::Cover
        };
        let portrait = img(path).size_full().object_fit(fit);
        #[cfg(feature = "desktop-headless-tests")]
        let portrait = if let Some(cache) = surface.headless_image_cache.as_ref() {
            portrait.image_cache(cache)
        } else {
            portrait
        };
        let portrait = if avatar {
            // A stable child identifier lets the image loader schedule a redraw during loading.
            let loading = fallback.text.clone();
            let portrait = portrait
                .id("avatar-image")
                .aspect_square()
                .with_loading(move || centered_fallback(loading.clone()));
            // Match the image corners to the frame, including custom portrait shapes.
            match style::resolve_points(node, &surface.utilities, KnownProp::BorderRadius, viewport)
            {
                Some(radius) => portrait.rounded(radius),
                None => portrait.rounded_full(),
            }
            .with_fallback(move || fallback.render())
            .into_any_element()
        } else {
            // The loader tracks pending images by child identity and schedules a redraw.
            let portrait = portrait.id(("content-image", node.id() as usize));
            let portrait = match style::resolve_points(
                node,
                &surface.utilities,
                KnownProp::BorderRadius,
                viewport,
            ) {
                Some(radius) => portrait.rounded(radius),
                None => portrait,
            };
            portrait
                .with_fallback(move || fallback.render())
                .into_any_element()
        };
        image = image.child(portrait);
    } else {
        image = image.child(fallback.render());
    }
    image.into_any_element()
}

pub(super) fn color_value<'a>(
    node: &DesktopNode,
    surface: &'a Surface,
    dark: bool,
) -> Option<&'a StyleValue> {
    let source = surface
        .rating_hover
        .and_then(|id| {
            let root = surface.view.root();
            let hovered = find_node_id(root, id)?;
            let group = find_node_id(root, hovered.parent())?;
            group
                .children()
                .iter()
                .take_while(|item| item.id() != id)
                .chain(std::iter::once(hovered))
                .find(|item| {
                    item.id() == node.parent()
                        && item.is_enabled()
                        && has_class(item, "rating-star")
                })
        })
        .unwrap_or(node);
    style::prop(source, &surface.utilities, KnownProp::Color, dark)
}

fn has_class(node: &DesktopNode, name: &str) -> bool {
    node.classes().split_whitespace().any(|class| class == name)
}

struct ImageFallback {
    text: Option<String>,
    #[cfg(feature = "desktop-headless-tests")]
    name: Option<String>,
    #[cfg(feature = "desktop-headless-tests")]
    observed: ObservedFallbacks,
}

impl ImageFallback {
    fn render(&self) -> AnyElement {
        #[cfg(feature = "desktop-headless-tests")]
        if let Some((name, text)) = self.name.as_ref().zip(self.text.as_ref()) {
            self.observed
                .borrow_mut()
                .insert(name.clone(), text.clone());
        }
        centered_fallback(self.text.clone())
    }
}

fn centered_fallback(text: Option<String>) -> AnyElement {
    div()
        .flex()
        .justify_center()
        .items_center()
        .children(text)
        .into_any_element()
}

fn fallback_text(
    node: &DesktopNode,
    in_picture_with_description: bool,
    avatar: bool,
) -> Option<String> {
    if avatar {
        Some(avatar_initials(node.label().unwrap_or_default()))
    } else if in_picture_with_description {
        None
    } else {
        node.label()
            .filter(|label| !label.is_empty())
            .map(str::to_owned)
    }
}

pub(super) fn svg_from_path(path: &std::path::Path, surface: &Surface) -> gpui::Svg {
    #[cfg(feature = "desktop-headless-tests")]
    if surface.headless_image_cache.is_some() {
        if let Some(bytes) = super::headless::read_svg_bytes(path) {
            return gpui::svg().data(&bytes);
        }
    }
    #[cfg(not(feature = "desktop-headless-tests"))]
    let _ = surface;
    gpui::svg().external_path(path.to_string_lossy().into_owned())
}

fn tinted_icon(
    path: &std::path::Path,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
    reduced: bool,
) -> Option<AnyElement> {
    if has_class(node, "icon-tint") && path.extension().is_some_and(|extension| extension == "svg")
    {
        let tone = color_value(node, surface, dark).and_then(style::as_color);
        if let (Some(color), Some(_)) = (tone, path.to_str()) {
            let glyph = svg_from_path(path, surface)
                .size_full()
                .text_color(color);
            let glyph = if let Some(angle) = node
                .name()
                .filter(|_| has_class(node, "accordion-chevron"))
                .and_then(|name| surface.disclosures.render_angle(name))
            {
                let base = if node.image_source() == Some("chevron-up") {
                    std::f32::consts::PI
                } else {
                    0.
                };
                glyph.with_transformation(gpui::Transformation::rotate(gpui::Radians(angle - base)))
            } else {
                glyph
            };
            if !reduced && !has_class(node, "static-preview") && has_class(node, "spinner-ring") {
                use gpui::AnimationExt as _;
                let mut spin = gpui::Animation::new(std::time::Duration::from_millis(800)).repeat();
                if has_class(node, "spinner-bounce") {
                    spin = spin.with_easing(|t| {
                        let u = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
                        gpui::ease_in_out(u)
                    });
                } else if has_class(node, "spinner-ease-out-quint") {
                    spin = spin.with_easing(|t| 1.0 - (1.0 - t).powi(5));
                } else {
                    spin = spin.with_easing(gpui::ease_in_out);
                }
                let icon =
                    glyph.with_animation(("spinner-ring", node.id() as usize), spin, |glyph, t| {
                        glyph.with_transformation(gpui::Transformation::rotate(gpui::Radians(
                            t * std::f32::consts::TAU,
                        )))
                    });
                return Some(icon.into_any_element());
            }
            return Some(glyph.into_any_element());
        }
    }
    None
}
