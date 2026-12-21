//! Dispatch carousel keys through the mounted navigation buttons.

use foundation_ui::shared::carousel::{
    CAROUSEL_HORIZONTAL_CLASS, CAROUSEL_NEXT_CLASS, CAROUSEL_PREVIOUS_CLASS,
    CAROUSEL_VERTICAL_CLASS,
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
    /// Show the first position.
    Home,
    /// Show the final position.
    End,
}

impl DesktopCarouselKey {
    pub(super) fn from_key(key: &str) -> Option<Self> {
        match key {
            "home" => Some(Self::Home),
            "end" => Some(Self::End),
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
            (Self::Home, _, _) => Some("carousel-first"),
            (Self::End, _, _) => Some("carousel-last"),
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
        if let Some(button) = control(carousel, command) {
            return button.tap_action();
        }
        let fallback = match key {
            DesktopCarouselKey::Home => CAROUSEL_PREVIOUS_CLASS,
            DesktopCarouselKey::End => CAROUSEL_NEXT_CLASS,
            _ => return None,
        };
        control(carousel, "carousel-viewport")?;
        let (action, mut event) = control(carousel, fallback)?.tap_action()?;
        command.clone_into(&mut event.event_name);
        Some((action, event))
    }
}

fn control<'a>(node: &'a DesktopNode, class: &str) -> Option<&'a DesktopNode> {
    if node.is_hidden() {
        return None;
    }
    if has_class(node, class) && (node.kind() == NodeKind::BUTTON || class == "carousel-viewport") {
        return Some(node);
    }
    node.children()
        .iter()
        .filter(|child| {
            !has_class(child, CAROUSEL_HORIZONTAL_CLASS)
                && !has_class(child, CAROUSEL_VERTICAL_CLASS)
        })
        .find_map(|child| control(child, class))
}

pub(super) fn has_viewport(node: &DesktopNode) -> bool {
    control(node, "carousel-viewport").is_some()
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
        if (!node.is_enabled() && node.kind() != NodeKind::BUTTON)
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
