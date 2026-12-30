//! Keep keyboard focus in the top desktop modal and restore its opener.

use foundation_ui_wire::NodeKind;

use super::{DesktopNode, DesktopView};

/// Focus decisions for the active desktop modal stack.
#[derive(Default)]
pub struct DesktopModalFocus {
    active: Vec<FocusScope>,
    targets: Vec<FocusTarget>,
}

#[derive(Clone)]
struct FocusTarget {
    id: u32,
    name: Option<String>,
}

impl FocusTarget {
    fn of(node: &DesktopNode) -> Self {
        Self {
            id: node.id(),
            name: node.name().map(str::to_owned),
        }
    }

    fn same_control(&self, other: &Self) -> bool {
        if let Some(name) = &self.name {
            other.name.as_ref() == Some(name)
        } else {
            self.id == other.id
        }
    }
}

struct FocusScope {
    modal: FocusTarget,
    entries: Vec<u32>,
    escape_only: Vec<u32>,
    opener: Option<FocusTarget>,
}

impl FocusScope {
    fn first(&self) -> u32 {
        self.entries.first().copied().unwrap_or(self.modal.id)
    }

    fn contains(&self, node: u32) -> bool {
        self.modal.id == node || self.entries.contains(&node) || self.escape_only.contains(&node)
    }
}

impl DesktopModalFocus {
    /// Update the modal stack after a frame changes the desktop surface.
    /// The given node is the focused opener or current desktop focus.
    /// Return the node to focus when a modal opens, closes, or removes its focused control.
    pub fn update(&mut self, view: &DesktopView, focused: Option<u32>) -> Option<u32> {
        self.update_with_controls(view, focused, |_| false)
    }

    /// Include controls that the host gives keyboard focus without an application action.
    pub(super) fn update_with_controls(
        &mut self,
        view: &DesktopView,
        focused: Option<u32>,
        has_handle: impl Fn(&DesktopNode) -> bool,
    ) -> Option<u32> {
        let mut next = Vec::new();
        let mut targets = Vec::new();
        collect(view.root(), &mut next, &mut targets, None, &has_handle);
        let common = self
            .active
            .iter()
            .zip(&next)
            .take_while(|(old, new)| old.modal.same_control(&new.modal))
            .count();
        let opener = focused.and_then(|id| {
            self.targets
                .iter()
                .chain(&targets)
                .find(|target| target.id == id)
                .cloned()
        });
        let restore = self
            .active
            .get(common)
            .and_then(|scope| scope.opener.as_ref())
            .and_then(|opener| targets.iter().find(|target| target.same_control(opener)))
            .map(|target| target.id);
        let mut opening_control = opener;
        for (index, scope) in next.iter_mut().enumerate() {
            if index < common {
                scope.opener.clone_from(&self.active[index].opener);
            } else {
                scope.opener = opening_control.replace(scope.modal.clone());
            }
        }
        let has_new_modal = common < next.len();
        let closed = common < self.active.len();
        self.active = next;
        self.targets = targets;

        let focus = if closed { restore } else { focused };
        match self.active.last() {
            Some(scope) if has_new_modal => Some(scope.first()),
            Some(scope) if focus.is_none_or(|id| !scope.contains(id)) => Some(scope.first()),
            _ if closed => focus,
            _ => None,
        }
    }

    /// Move to the next or previous control within the top modal.
    /// Return no target when the surface has no active modal.
    #[must_use]
    pub fn step(&self, focused: Option<u32>, backwards: bool) -> Option<u32> {
        let scope = self.active.last()?;
        let len = scope.entries.len();
        if len == 0 {
            return Some(scope.modal.id);
        }
        let index = match focused.and_then(|id| scope.entries.iter().position(|entry| *entry == id))
        {
            Some(0) | None if backwards => len - 1,
            Some(index) if backwards => index - 1,
            Some(index) => (index + 1) % len,
            None => 0,
        };
        Some(scope.entries[index])
    }

    /// Permit control input only inside the top modal when a modal is active.
    #[must_use]
    pub fn allows(&self, node: u32) -> bool {
        self.active.last().is_none_or(|scope| scope.contains(node))
    }

    /// Return the top modal's handle so the host can find its cancellation action.
    #[must_use]
    pub fn current(&self) -> Option<u32> {
        self.active.last().map(|scope| scope.modal.id)
    }

    /// Return all active modal handles from bottom to top.
    pub fn stack(&self) -> impl Iterator<Item = u32> + '_ {
        self.active.iter().map(|scope| scope.modal.id)
    }
}

fn collect(
    node: &DesktopNode,
    scopes: &mut Vec<FocusScope>,
    targets: &mut Vec<FocusTarget>,
    mut scope: Option<usize>,
    has_handle: &impl Fn(&DesktopNode) -> bool,
) {
    if node.is_hidden() {
        return;
    }
    if node.kind() == NodeKind::MODAL {
        scope = Some(scopes.len());
        let modal = FocusTarget::of(node);
        targets.push(modal.clone());
        scopes.push(FocusScope {
            modal,
            entries: Vec::new(),
            escape_only: Vec::new(),
            opener: None,
        });
    } else if node.is_enabled() && (accepts_focus(node) || has_handle(node)) {
        if super::keyboard::has_class(node, "modal-escape-only")
            || super::keyboard::has_class(node, "skip-tab")
        {
            if let Some(index) = scope {
                scopes[index].escape_only.push(node.id());
            }
        } else {
            targets.push(FocusTarget::of(node));
            if let Some(index) = scope {
                scopes[index].entries.push(node.id());
            }
        }
    }
    for child in node.children() {
        collect(child, scopes, targets, scope, has_handle);
    }
}

fn accepts_focus(node: &DesktopNode) -> bool {
    node.is_text_field()
        || node.kind() == NodeKind::SUBMIT_BUTTON
        || node.tap_action().is_some()
        || node.change_action().is_some()
}
