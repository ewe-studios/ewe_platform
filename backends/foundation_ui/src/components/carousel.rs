use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::num::NonZeroUsize;

use foundation_ui_traits::{Html, HtmlText};

use super::{Button, Tab};
use crate::shared::carousel::{
    CarouselDirection, CarouselState, CAROUSEL_HORIZONTAL_CLASS, CAROUSEL_NAVIGATION_CLASS,
    CAROUSEL_NEXT_CLASS, CAROUSEL_PREVIOUS_CLASS, CAROUSEL_VERTICAL_CLASS,
};

/// The layout direction of visible carousel items.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CarouselAxis {
    /// Place items next to each other.
    Horizontal,
    /// Place items above each other.
    Vertical,
}

/// A named sequence with controls for browsing its ordered items.
#[derive(Clone, Debug)]
pub struct Carousel {
    name: Cow<'static, str>,
    label: HtmlText,
    previous: Button,
    next: Button,
    looping: bool,
    axis: CarouselAxis,
    visible_items: NonZeroUsize,
    gap: u16,
    pages: Vec<(Tab, HtmlText)>,
    pagination_dots: Vec<(Button, HtmlText)>,
    selected_dot_class: Option<Cow<'static, str>>,
    frame_classes: Option<Cow<'static, str>>,
    frame_spacing: Option<u16>,
    viewport_classes: Option<Cow<'static, str>>,
    controls_classes: Option<Cow<'static, str>>,
    arrow_wrapper_classes: Option<Cow<'static, str>>,
    disabled_control_class: Option<Cow<'static, str>>,
    previous_content: Option<Html>,
    next_content: Option<Html>,
    previous_tooltip: Option<HtmlText>,
    next_tooltip: Option<HtmlText>,
    previous_a11y_label: Option<HtmlText>,
    next_a11y_label: Option<HtmlText>,
}

impl Carousel {
    /// Set the sequence name, its accessible label and its two navigation actions.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        previous: Button,
        next: Button,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            previous,
            next,
            looping: false,
            axis: CarouselAxis::Horizontal,
            visible_items: NonZeroUsize::MIN,
            gap: 0,
            pages: Vec::new(),
            pagination_dots: Vec::new(),
            selected_dot_class: None,
            frame_classes: None,
            frame_spacing: None,
            viewport_classes: None,
            controls_classes: None,
            arrow_wrapper_classes: None,
            disabled_control_class: None,
            previous_content: None,
            next_content: None,
            previous_tooltip: None,
            next_tooltip: None,
            previous_a11y_label: None,
            next_a11y_label: None,
        }
    }

    /// Set whether navigation can wrap at the ends of the collection.
    #[must_use]
    pub fn with_looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }

    /// Set the layout axis and the number of items to show from the current position.
    #[must_use]
    pub fn with_items(mut self, axis: CarouselAxis, visible_items: NonZeroUsize) -> Self {
        self.axis = axis;
        self.visible_items = visible_items;
        self
    }

    /// Set the gap between viewport items in pixels.
    #[must_use]
    pub const fn with_gap(mut self, gap: u16) -> Self {
        self.gap = gap;
        self
    }

    /// Set the named page controls and their action values in item order.
    #[must_use]
    pub fn with_pagination(mut self, pages: Vec<(Tab, HtmlText)>) -> Self {
        self.pages = pages;
        self
    }

    /// Set button-based pagination dots and the class added to the active dot.
    #[must_use]
    pub fn with_pagination_dots(
        mut self,
        dots: Vec<(Button, HtmlText)>,
        selected_class: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.pagination_dots = dots;
        self.selected_dot_class = Some(selected_class.into());
        self
    }

    /// Set frame utility classes and vertical spacing for `render_viewport`.
    #[must_use]
    pub fn with_frame(mut self, classes: impl Into<Cow<'static, str>>, spacing: u16) -> Self {
        self.frame_classes = Some(classes.into());
        self.frame_spacing = Some(spacing);
        self
    }

    /// Append utility classes to the viewport track in `render_viewport`.
    #[must_use]
    pub fn with_viewport_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.viewport_classes = Some(classes.into());
        self
    }

    /// Append utility classes to the viewport-and-arrows group in `render_viewport`.
    #[must_use]
    pub fn with_controls_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.controls_classes = Some(classes.into());
        self
    }

    /// Append utility classes to each arrow wrapper in `render_viewport`.
    #[must_use]
    pub fn with_arrow_wrapper_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.arrow_wrapper_classes = Some(classes.into());
        self
    }

    /// Set a utility class applied to disabled arrow buttons in `render_viewport`.
    #[must_use]
    pub fn with_disabled_control_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.disabled_control_class = Some(class.into());
        self
    }

    /// Set custom visual content for the previous button face.
    #[must_use]
    pub fn with_previous_content(mut self, content: Html) -> Self {
        self.previous_content = Some(content);
        self
    }

    /// Set custom visual content for the next button face.
    #[must_use]
    pub fn with_next_content(mut self, content: Html) -> Self {
        self.next_content = Some(content);
        self
    }

    /// Set the hover tooltip and optional accessible label for the previous control.
    #[must_use]
    pub fn with_previous_tooltip(
        mut self,
        tooltip: impl Into<HtmlText>,
        a11y_label: Option<HtmlText>,
    ) -> Self {
        self.previous_tooltip = Some(tooltip.into());
        self.previous_a11y_label = a11y_label;
        self
    }

    /// Set the hover tooltip and optional accessible label for the next control.
    #[must_use]
    pub fn with_next_tooltip(
        mut self,
        tooltip: impl Into<HtmlText>,
        a11y_label: Option<HtmlText>,
    ) -> Self {
        self.next_tooltip = Some(tooltip.into());
        self.next_a11y_label = a11y_label;
        self
    }

    /// Find the destination for the application's named navigation action.
    #[must_use]
    pub fn destination(
        &self,
        state: CarouselState,
        length: usize,
        direction: CarouselDirection,
    ) -> Option<usize> {
        state.destination(length, direction, self.looping)
    }

    /// Render a focusable viewport with one named item per child.
    /// Put the viewport and its controls inside the same horizontal or vertical carousel.
    #[must_use]
    pub fn viewport(
        name: impl Into<String>,
        axis: CarouselAxis,
        state: CarouselState,
        visible: NonZeroUsize,
        gap: u16,
        looping: bool,
        items: Vec<Html>,
    ) -> Html {
        let count = visible.get().min(items.len()).max(1);
        let last = items.len().saturating_sub(count);
        let current = state.current(items.len()).unwrap_or_default().min(last);
        let orientation = match axis {
            CarouselAxis::Horizontal => "horizontal",
            CarouselAxis::Vertical => "vertical",
        };
        let wrap = if looping && last > 0 {
            " carousel-loop"
        } else {
            ""
        };
        let classes = format!(
            "carousel-viewport carousel-track-{orientation} carousel-position-{current} carousel-visible-{count} carousel-gap-{gap}{wrap}"
        );
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), name.into().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        view.children = items;
        view
    }

    /// Render a viewport frame with previous/next arrow controls, optional pagination dots, and an optional footer.
    #[must_use]
    pub fn render_viewport(
        &self,
        state: CarouselState,
        items: Vec<Html>,
        footer: Option<Html>,
    ) -> Html {
        let count = self.visible_items.get().min(items.len()).max(1);
        let positions = items.len().saturating_sub(count) + 1;
        let current = state.current(positions).unwrap_or_default();
        let mut viewport = Self::viewport(
            self.name.as_ref(),
            self.axis,
            state,
            self.visible_items,
            self.gap,
            self.looping,
            items,
        );
        if let Some(extra) = self
            .viewport_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            append_class(&mut viewport, extra);
        }

        let group = self.render_controls_group(state, positions, viewport);
        let direction_class = match self.axis {
            CarouselAxis::Horizontal => CAROUSEL_HORIZONTAL_CLASS,
            CarouselAxis::Vertical => CAROUSEL_VERTICAL_CLASS,
        };
        let frame_class = match self
            .frame_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            Some(extra) => format!("{extra} {direction_class}"),
            None => direction_class.to_string(),
        };
        let spacing = self.frame_spacing.unwrap_or(16).to_string();
        let mut frame = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-frame", self.name).into()),
                ("class".into(), frame_class.into()),
                ("align".into(), "center".into()),
                ("spacing".into(), spacing.into()),
            ],
            false,
        );
        frame.children.push(group);

        if !self.pagination_dots.is_empty() {
            frame.children.push(self.render_pagination_dots(current, positions));
        }

        if let Some(footer) = footer {
            frame.children.push(footer);
        }
        frame
    }

    fn render_controls_group(&self, state: CarouselState, positions: usize, viewport: Html) -> Html {
        let previous_enabled = self
            .destination(state, positions, CarouselDirection::Previous)
            .is_some();
        let next_enabled = self
            .destination(state, positions, CarouselDirection::Next)
            .is_some();

        let (axis_attr, controls_base, prev_dir, next_dir) = match self.axis {
            CarouselAxis::Horizontal => ("horizontal", "carousel-controls-x", "left", "right"),
            CarouselAxis::Vertical => ("vertical", "carousel-controls-y", "top", "bottom"),
        };

        let previous = self.arrow_wrapper(
            &self.previous,
            self.previous_content.as_ref(),
            self.previous_tooltip.as_ref(),
            self.previous_a11y_label.as_ref(),
            CAROUSEL_PREVIOUS_CLASS,
            prev_dir,
            previous_enabled,
        );
        let next = self.arrow_wrapper(
            &self.next,
            self.next_content.as_ref(),
            self.next_tooltip.as_ref(),
            self.next_a11y_label.as_ref(),
            CAROUSEL_NEXT_CLASS,
            next_dir,
            next_enabled,
        );

        let controls_class = match self
            .controls_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            Some(extra) => format!("{controls_base} {extra}"),
            None => controls_base.to_string(),
        };
        let mut group = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-group", self.name).into()),
                ("class".into(), controls_class.into()),
                ("axis".into(), axis_attr.into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        group.children = vec![viewport, previous, next];
        group
    }

    fn render_pagination_dots(&self, current: usize, positions: usize) -> Html {
        let mut dots = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "8".into()),
            ],
            false,
        );
        dots.children.extend(
            self.pagination_dots
                .iter()
                .take(positions)
                .enumerate()
                .map(|(index, (button, label))| {
                    let selected = index == current;
                    let mut dot = button.clone().with_selected(selected);
                    if selected {
                        if let Some(selected_class) = self
                            .selected_dot_class
                            .as_deref()
                            .filter(|extra| !extra.is_empty())
                        {
                            let updated = match dot_classes(&dot) {
                                Some(existing) if !existing.is_empty() => {
                                    format!("{existing} {selected_class}")
                                }
                                _ => selected_class.to_string(),
                            };
                            dot = dot.with_utility_classes(updated);
                        }
                    }
                    let mut rendered = dot.render(true);
                    set_a11y_label(&mut rendered, label.clone());
                    rendered
                }),
        );
        dots
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Each argument sets one distinct control property for the arrow wrapper"
    )]
    fn arrow_wrapper(
        &self,
        button: &Button,
        content: Option<&Html>,
        tooltip: Option<&HtmlText>,
        a11y_label: Option<&HtmlText>,
        role_class: &'static str,
        direction: &'static str,
        enabled: bool,
    ) -> Html {
        let mut control = match content {
            Some(face) => button.render_with_content(face.clone(), enabled),
            None => button.render(enabled),
        };
        if let Some(target) = button_target(&mut control) {
            if !has_class(target, role_class) {
                append_class(target, role_class);
            }
            if !enabled {
                if let Some(dim) = self
                    .disabled_control_class
                    .as_deref()
                    .filter(|extra| !extra.is_empty())
                {
                    if !has_class(target, dim) {
                        append_class(target, dim);
                    }
                }
            }
            if let Some(label) = a11y_label {
                set_a11y_label(target, label.clone());
            }
        }
        let wrapper_class = match self
            .arrow_wrapper_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            Some(extra) => format!("carousel-arrow-{direction} {extra}"),
            None => format!("carousel-arrow-{direction}"),
        };
        let mut wrapper =
            Html::view_element("Stack", vec![("class".into(), wrapper_class.into())], false);
        wrapper.children.push(control);
        if let Some(tip) = tooltip {
            let mut hint = Html::view_element(
                "Text",
                vec![
                    ("id".into(), format!("{}-tooltip", button.name()).into()),
                    ("class".into(), "hover-tooltip".into()),
                ],
                false,
            );
            hint.children.push(Html {
                text: Some(tip.clone()),
                ..Html::new()
            });
            wrapper.children.push(hint);
        }
        wrapper
    }

    /// Render the visible items, their position label, and the available navigation controls.
    #[must_use]
    pub fn render(&self, state: CarouselState, items: &[Html], position: Html) -> Html {
        let mut controls = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("class".into(), CAROUSEL_NAVIGATION_CLASS.into()),
            ],
            false,
        );
        controls.children = vec![
            direction_control(
                &self.previous,
                CAROUSEL_PREVIOUS_CLASS,
                self.destination(state, items.len(), CarouselDirection::Previous)
                    .is_some(),
            ),
            direction_control(
                &self.next,
                CAROUSEL_NEXT_CLASS,
                self.destination(state, items.len(), CarouselDirection::Next)
                    .is_some(),
            ),
        ];
        let class = match self.axis {
            CarouselAxis::Horizontal => CAROUSEL_HORIZONTAL_CLASS,
            CarouselAxis::Vertical => CAROUSEL_VERTICAL_CLASS,
        };
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                ("class".into(), class.into()),
            ],
            false,
        );
        if let Some(index) = state.current(items.len()) {
            let axis = match self.axis {
                CarouselAxis::Horizontal => "horizontal",
                CarouselAxis::Vertical => "vertical",
            };
            let mut content =
                Html::view_element("Stack", vec![("axis".into(), axis.into())], false);
            content.children.extend(
                items[index..]
                    .iter()
                    .take(self.visible_items.get())
                    .cloned(),
            );
            view.children.push(content);
        }
        view.children.extend([position, controls]);
        if !self.pages.is_empty() && !items.is_empty() {
            let mut pages =
                Html::view_element("Stack", vec![("axis".into(), "horizontal".into())], false);
            let selected = state.current(items.len());
            pages.children.extend(
                self.pages
                    .iter()
                    .take(items.len())
                    .enumerate()
                    .map(|(index, (tab, value))| {
                        tab.render(value.clone(), selected == Some(index))
                    }),
            );
            view.children.push(pages);
        }
        view
    }
}

fn button_target(control: &mut Html) -> Option<&mut Html> {
    if control.tag.as_ref().and_then(|tag| tag.name()) == Some("Button") {
        Some(control)
    } else {
        control.children.first_mut()
    }
}

fn dot_classes(button: &Button) -> Option<String> {
    let preview = button.render(true);
    preview
        .attributes
        .iter()
        .find(|(name, _)| name.name() == Some("class"))
        .map(|(_, value)| value.to_string())
}

fn has_class(node: &Html, class: &str) -> bool {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some("class"))
        .is_some_and(|(_, value)| value.split_whitespace().any(|token| token == class))
}

fn append_class(node: &mut Html, class: &str) {
    if let Some((_, classes)) = node
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("class"))
    {
        *classes = format!("{classes} {class}").into();
    } else {
        node.attributes.push(("class".into(), class.to_owned().into()));
    }
}

fn set_a11y_label(node: &mut Html, label: HtmlText) {
    if let Some((_, value)) = node
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("a11y_label"))
    {
        *value = label;
    } else {
        node.attributes.push(("a11y_label".into(), label));
    }
}

fn direction_control(button: &Button, class: &'static str, enabled: bool) -> Html {
    let mut control = button.render(enabled);
    append_class(&mut control, class);
    control
}
