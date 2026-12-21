use alloc::{borrow::Cow, format, string::String, vec, vec::Vec};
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
    pages: Vec<(Tab, HtmlText)>,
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
            pages: Vec::new(),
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

    /// Set the named page controls and their action values in item order.
    #[must_use]
    pub fn with_pagination(mut self, pages: Vec<(Tab, HtmlText)>) -> Self {
        self.pages = pages;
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

fn direction_control(button: &Button, class: &'static str, enabled: bool) -> Html {
    let mut control = button.render(enabled);
    if let Some((_, classes)) = control
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("class"))
    {
        *classes = format!("{classes} {class}").into();
    } else {
        control.attributes.push(("class".into(), class.into()));
    }
    control
}
