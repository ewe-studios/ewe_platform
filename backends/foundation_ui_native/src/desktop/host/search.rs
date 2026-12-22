//! Keep the last edit to a named search field while its previous change is pending.
use super::{
    find_node_id, route_history, tabs_focus, Context, EventInput, NodeKind, Surface, Window,
};

pub(super) struct Request {
    id: u32,
    name: String,
    scope: Option<String>,
    action: String,
    sent: String,
}

impl Request {
    pub(super) fn start(surface: &Surface, event: &EventInput, action: &str) -> Option<Self> {
        if event.event_name != "change" {
            return None;
        }
        let root = surface.view.root();
        let field = find_node_id(root, event.node_id)?;
        if field.kind() != NodeKind::SEARCH_INPUT {
            return None;
        }
        Some(Self {
            id: field.id(),
            name: field.name()?.to_owned(),
            scope: route_history::scope_for(root, field.id()).map(str::to_owned),
            action: action.to_owned(),
            sent: event.value.clone(),
        })
    }

    // Read the draft before the reply can replace the input or its focus handle.
    pub(super) fn newer_edit(self, surface: &Surface) -> Option<(Self, String)> {
        let value = surface.inputs.get(&self.id)?;
        let field = tabs_focus::find_control(surface.view.root(), &self.name)?;
        if *value == self.sent || field.id() != self.id {
            return None;
        }
        Some((self, value.clone()))
    }

    pub(super) fn send_latest(
        self,
        surface: &mut Surface,
        value: String,
        window: &mut Window,
        cx: &mut Context<Surface>,
    ) {
        let root = surface.view.root();
        let Some(field) = tabs_focus::find_control(root, &self.name) else {
            return;
        };
        if field.kind() != NodeKind::SEARCH_INPUT
            || field.change_action() != Some(self.action.as_str())
            || route_history::scope_for(root, field.id()) != self.scope.as_deref()
            || field.value().unwrap_or_default() != self.sent
        {
            return;
        }
        // Use the current field and its signed state, even if the reply replaced the node.
        let event = field.text_input_event("change");
        if surface.allows_event(&event) {
            surface.edit_input(&event, value, Some(self.action), window, cx);
        }
    }
}
