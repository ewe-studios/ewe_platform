# Desktop Sidebar findings

## 15 December 2026

A user needs to keep the same route when the sidebar closes and opens again.
The original sample shows only the last name. It gives no way to return to the parent.
The sample now keeps one route key. The breadcrumb and sidebar use that key in the preview and detail.

The [reference menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sidebar/menu.rs#L566-L581) separates selection from expansion.
The disclosure control opens and closes a group. Click to open also opens it when the user selects its parent.
Group headers and footers can hold interactive controls. Compact mode omits these controls so they cannot receive focus.

The first test expects a tab role. The desktop sidebar exposes a button with a toggled state.
The corrected test checks that state separately from keyboard focus. It then detects the missing parent breadcrumb.

The [reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L605-L644) gives the project button a tooltip and leaves the child actions empty.
The Explorer checklist requires a local result. Child A and Child B select routes. The project prompt creates a named route.

The first project check fails after the user enters a name.
A disabled button has no activation action. A property refresh keeps the original actions.
The sample replaces only the named Create button when the name changes between empty and valid.
The text field stays mounted. The [second run](progress.md#results) confirms the new route.
