# App Menu Bar gallery example

## Context

The gallery application uses the shared menu bar in the [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/app_menus.rs#L10). The [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) panel is a related menu example. AppMenuBar has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 43-menu](../../../design/explorer-review/reference/light/43-menu.jpg)

See the [related gallery story](../../19-menu/STORY.md).

## Scenarios

```gherkin
Feature: App Menu Bar gallery example

  Rule: Edit closes and no item action runs

    Scenario: Dismiss the Edit menu
      Given the shared application menu bar has Edit open
      When I press Escape
      Then Edit closes and no item action runs
```

## Verbs (actions)

I press Escape.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I press Escape, Edit closes and no item action runs.

## Invariants

Escape closes the current menu without running an item action.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
