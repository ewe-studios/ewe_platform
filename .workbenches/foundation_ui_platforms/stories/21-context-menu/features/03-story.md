# Context Menu gallery example

## Context

The [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) panel contains the shared ContextMenu example. ContextMenu has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 43-menu](../../../design/explorer-review/reference/light/43-menu.jpg)

See the [related gallery story](../../19-menu/STORY.md).

## Scenarios

```gherkin
Feature: Context Menu gallery example

  Rule: The area 1 menu closes and emits no action

    Scenario: Dismiss the area 1 menu
      Given the context menu for area 1 is open
      When I press Escape
      Then the area 1 menu closes and emits no action
```

## Verbs (actions)

I press Escape.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I press Escape, the area 1 menu closes and emits no action.

## Invariants

Dismissal leaves the target without an action result.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
