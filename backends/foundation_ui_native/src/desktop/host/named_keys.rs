//! Route a focused control's declared keys to enabled, named actions.

use gpui::{Context, KeyDownEvent, Window};

use super::{find_node_id, tabs_focus, DesktopNode, Surface};

/// Leave unassigned keys with the editor or the surrounding surface.
pub(super) fn dispatch(
    surface: &mut Surface,
    id: u32,
    key: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<Surface>,
) -> bool {
    let modifiers = key.keystroke.modifiers;
    let key = key.keystroke.key.as_str();
    let shortcut;
    let prefix = if modifiers.modified() {
        if modifiers.number_of_modifiers() != 1 || key.len() != 1 || !modifiers.secondary(cx) {
            return false;
        }
        shortcut = format!("shortcut-mod-{key}-");
        shortcut.as_str()
    } else {
        match key {
            "up" => "input-up-",
            "down" => "input-down-",
            "escape" => "editor-dismiss-",
            "enter" => "editor-accept-",
            "backspace" => "shortcut-backspace-",
            _ => return false,
        }
    };
    let root = surface.view.root();
    let Some(source) = find_node_id(root, id).filter(|node| node.is_enabled() && !node.is_hidden())
    else {
        return false;
    };
    if key == "enter" && !source.is_text_field() {
        return false;
    }
    let target = source
        .classes()
        .split_ascii_whitespace()
        .find_map(|class| class.strip_prefix(prefix));
    if target.is_some()
        && key == "backspace"
        && source.is_text_field()
        && !surface.input_value(id).is_empty()
    {
        return false;
    }
    let Some((action, event)) = target
        .and_then(|name| tabs_focus::find_control(root, name))
        .and_then(DesktopNode::tap_action)
    else {
        return false;
    };
    surface.activate(action.to_owned(), event, window, cx);
    true
}
