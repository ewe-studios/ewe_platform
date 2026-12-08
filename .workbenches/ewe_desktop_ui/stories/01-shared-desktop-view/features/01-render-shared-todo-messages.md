# Feature 01. Render shared Todo messages through GPUI

[Story](../STORY.md)

## Context

The Todo application builds a shared `Html` tree.
The tree contains a `ChecklistRow` and a `CheckmarkButton` for each item.
The wire vocabulary assigns stable node kinds to these primitives.
The native client sends native operations to its frame listener.
The proposed GPUI adapter consumes those operations and emits desktop events.

This feature records current source evidence and proposed desktop behavior separately.
It does not claim that the GPUI adapter or desktop proof already exists.

## Current source evidence

| Evidence | Source | Observation |
| --- | --- | --- |
| Shared row | [`row`](../../../../../examples/ui_todo/src/shared/mod.rs) | Builds `ChecklistRow`, text, `CheckmarkButton`, and delete control. |
| Shared page | [`page_tree`](../../../../../examples/ui_todo/src/shared/mod.rs) | Builds the Todo view and named targets such as `todo-list`, `todo-filter`, `notification`, and `dialog`. |
| Toggle action | [`toggle_todo`](../../../../../examples/ui_todo/src/shared/mod.rs) | Parses the input Todo identifier and calls the shared mutation path. |
| Mutation | [`mutations::apply`](../../../../../examples/ui_todo/src/shared/mutations.rs) | Toggles the selected item and publishes a delivery. |
| Wire kinds | [`common.fbs`](../../../../../backends/foundation_ui_wire/schema/common.fbs) | Defines `CHECKLIST_ROW`, `CHECKMARK_BUTTON`, `Platform::Desktop`, and native versus web surfaces. |
| Native core | [`NativeCore`](../../../../../backends/foundation_ui_native/src/core.rs) | Builds native capabilities, sends action events, and publishes encoded frames to a listener. |
| Native validation | [`reply_message`](../../../../../backends/foundation_ui_runtime/src/network.rs) | Rejects web operations on a native mount. |

The current native platform enum contains iOS and Android only.
The desktop mapping and GPUI adapter remain implementation work.

## Proposed flow

```mermaid
sequenceDiagram
    participant App as ui_todo shared view
    participant Wire as Ewe wire frame
    participant GPUI as Desktop GPUI adapter
    participant Core as NativeCore action path
    participant Server as toggle_todo mutation

    App->>Wire: ChecklistRow + CheckmarkButton + BindAction
    Wire->>GPUI: Decode shared native operations
    GPUI-->>GPUI: Draw named Todo row
    GPUI->>Core: Activate toggle_todo with row Todo identifier
    Core->>Server: Dispatch action request
    Server-->>Core: Publish incoming Todo update
    Core-->>Wire: Encode update frame
    Wire-->>GPUI: Apply row update
```

The adapter maps shared native operations to GPUI elements and keeps action origin separate from rendering platform.

## Scenarios

```gherkin
Feature: Render shared Todo messages through GPUI

  Background:
    Given the shared ui_todo view has two open items named "first" and "second"
    And the desktop client identifies itself as Platform::Desktop
    And a real GPUI window displays the Todo view with the Open filter selected

  Rule: A shared Todo row renders on every target

    Scenario: A shared Todo row renders on desktop and toggles the selected item
      Given the desktop window shows both item titles under Open
      When the user clicks Complete on "first"
      Then the native boundary receives a `toggle_todo` event for the identifier of "first"
      And the desktop window receives an incoming update
      And the Done filter shows the same title and identifier for "first"

  Rule: A toggle changes only its selected item

    Scenario: A toggle keeps another open item open
      Given both "first" and "second" are open before the action
      When the user clicks Complete on "first"
      And the desktop window applies the incoming update
      Then the Open filter still shows the title and identifier for "second"
      And the Open filter does not show the title and identifier for "first"
      And the Done filter shows the title and identifier for "first"
```

## Laws

| Law | Statement | Scenarios |
| --- | --- | --- |
| L1 | The shared Todo meaning remains equal across web, iOS, Android, and desktop. | A shared Todo row renders on desktop and toggles the selected item |
| L2 | A toggle action carries the identity of its selected Todo row. | A shared Todo row renders on desktop and toggles the selected item |
| L3 | An update for one Todo does not change another open Todo. | A toggle keeps another open item open |

## Named targets and identity

The view uses named targets for updates.
Examples include `#todo-list`, `#todo-filter`, `#notification`, and `#dialog`.
The adapter uses the receiving view or a named target for placement.
It does not expose numeric anchors to application code.
The framework may allocate numeric node identifiers inside wire operations.
The row's control action value supplies the Todo identifier.
The title and status remain visible in the rendered filters.

## Executable specification

The following example matches the scenarios.
It uses observable assertions and includes the failed-state counterexample.
It is a proposed acceptance driver interface, not an executed test.

```python
def test_a_shared_todo_row_renders_on_desktop_and_toggles_the_selected_item():
    window = open_gpui_todo_window("first", "second")
    assert window.platform == Platform.DESKTOP
    assert window.filter("Open").shows_title_and_id("first")
    assert window.filter("Open").shows_title_and_id("second")
    first_id = window.todo_id("first")
    window.click_complete("first")
    assert window.native_boundary.last_event == ("toggle_todo", first_id)
    window.wait_until_incoming_update()
    assert window.filter("Done").shows_title_and_id("first", first_id)


def test_a_toggle_keeps_another_open_item_open():
    window = open_gpui_todo_window("first", "second")
    first_id = window.todo_id("first")
    second_id = window.todo_id("second")
    window.click_complete("first")
    assert window.native_boundary.last_event == ("toggle_todo", first_id)
    window.wait_until_incoming_update()
    assert window.filter("Done").shows_title_and_id("first", first_id)
    assert window.filter("Open").shows_title_and_id("second", second_id)
    assert not window.filter("Open").shows_title_and_id("first", first_id)

    # Failed-state counterexample: a broad refresh that marks both rows done
    # violates L3 even when the selected row appears correct.
    assert not window.filter("Done").shows_title_and_id("second", second_id)
```

## Verification

| Check | Command or evidence | Expected result |
| --- | --- | --- |
| Current wire evidence | Inspect the linked source files and schema. | Shared row kinds, action binding, named targets, and desktop wire identity are present or clearly marked as gaps. |
| Proposed GPUI proof | Run the executable specification after the adapter exists. | The two scenario functions pass. |
| Comparison evidence | Use the existing `ui_todo` web, iOS, and Android checks. | These targets provide comparison evidence for the shared Todo meaning. |
| Desktop acceptance | Run the new desktop check against a real GPUI window. | The desktop scenarios pass with the same Todo meaning and action result. |
No GPUI proof has run for this draft.
The desktop check is a required future evidence item.
