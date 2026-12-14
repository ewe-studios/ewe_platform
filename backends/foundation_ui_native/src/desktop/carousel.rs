//! Dispatch carousel keys through the mounted navigation buttons.

use foundation_ui::shared::carousel::{
    CAROUSEL_HORIZONTAL_CLASS, CAROUSEL_NAVIGATION_CLASS, CAROUSEL_NEXT_CLASS,
    CAROUSEL_PREVIOUS_CLASS, CAROUSEL_VERTICAL_CLASS,
};
use foundation_ui_wire::{Axis, NodeKind};

use super::{DesktopDirection, DesktopNode, DesktopView};
use crate::EventInput;

/// A desktop arrow key that can move between carousel items.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DesktopCarouselKey {
    /// Left on a horizontal carousel.
    Left,
    /// Right on a horizontal carousel.
    Right,
    /// Up on a vertical carousel.
    Up,
    /// Down on a vertical carousel.
    Down,
}

impl DesktopCarouselKey {
    pub(super) fn from_key(key: &str) -> Option<Self> {
        match key {
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "up" => Some(Self::Up),
            "down" => Some(Self::Down),
            _ => None,
        }
    }

    fn command_class(self, axis: Axis, direction: DesktopDirection) -> Option<&'static str> {
        use DesktopDirection::{LeftToRight, RightToLeft};
        match (self, axis, direction) {
            (Self::Left, Axis::Horizontal, LeftToRight)
            | (Self::Right, Axis::Horizontal, RightToLeft)
            | (Self::Up, Axis::Vertical, _) => Some(CAROUSEL_PREVIOUS_CLASS),
            (Self::Right, Axis::Horizontal, LeftToRight)
            | (Self::Left, Axis::Horizontal, RightToLeft)
            | (Self::Down, Axis::Vertical, _) => Some(CAROUSEL_NEXT_CLASS),
            _ => None,
        }
    }
}

impl DesktopView {
    /// Resolve a carousel arrow key to the same action as its enabled button.
    #[must_use]
    pub fn carousel_key_action(
        &self,
        focused_id: u32,
        key: DesktopCarouselKey,
    ) -> Option<(&str, EventInput)> {
        let (carousel, axis, direction) =
            find_carousel(self.root(), focused_id, DesktopDirection::default(), None)?;
        let command = key.command_class(axis, direction)?;
        carousel
            .children()
            .iter()
            .find(|node| has_class(node, CAROUSEL_NAVIGATION_CLASS))?
            .children()
            .iter()
            .find(|node| !node.is_hidden() && has_class(node, command))?
            .tap_action()
    }
}

fn find_carousel<'a>(
    node: &'a DesktopNode,
    focused_id: u32,
    inherited: DesktopDirection,
    owner: Option<(&'a DesktopNode, Axis, DesktopDirection)>,
) -> Option<(&'a DesktopNode, Axis, DesktopDirection)> {
    if node.is_hidden() {
        return None;
    }
    let direction = node.direction().unwrap_or(inherited);
    let owner = if has_class(node, CAROUSEL_HORIZONTAL_CLASS) {
        Some((node, Axis::Horizontal, direction))
    } else if has_class(node, CAROUSEL_VERTICAL_CLASS) {
        Some((node, Axis::Vertical, direction))
    } else {
        owner
    };
    if node.id() == focused_id {
        if !node.is_enabled()
            || matches!(
                node.kind(),
                NodeKind::TEXT_INPUT
                    | NodeKind::SEARCH_INPUT
                    | NodeKind::TEXTAREA
                    | NodeKind::SLIDER
            )
        {
            return None;
        }
        return owner;
    }
    node.children()
        .iter()
        .find_map(|child| find_carousel(child, focused_id, direction, owner))
}

fn has_class(node: &DesktopNode, name: &str) -> bool {
    node.classes().split_whitespace().any(|class| class == name)
}
