# Popup Menu gallery example

## Context

The [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) panel contains the shared PopupMenu example. PopupMenu has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 43-menu](../../../design/explorer-review/reference/light/43-menu.jpg)

See the [related gallery story](../../19-menu/STORY.md).

## Scenarios

```gherkin
Feature: Popup Menu gallery example

  Rule: The popup closes and the selected action is Rename

    Scenario: Choose Rename
      Given the Menu panel shows the popup with Rename and Close
      When I choose Rename
      Then the popup closes and the selected action is Rename
```

## Verbs (actions)

I choose Rename.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I choose Rename, the popup closes and the selected action is Rename.

## Invariants

A successful choice closes the popup.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
