# Button Group gallery example

## Context

The [ButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L76) panel contains the shared ButtonGroup example. ButtonGroup has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit capture, dark 10-button](../../../design/explorer-review/reference/dark/10-button.jpg)

[Kit capture, light 10-button-page2](../../../design/explorer-review/reference/light/10-button-page2.jpg)

[Kit capture, light 10-button](../../../design/explorer-review/reference/light/10-button.jpg)

See the [related gallery story](../../02-button/STORY.md).

## Scenarios

```gherkin
Feature: Button Group gallery example

  Rule: Only the vertical Three control emits its action

    Scenario: Activate Three in the vertical group
      Given the Button panel shows horizontal and vertical groups
      When I activate Three in the vertical group
      Then only the vertical Three control emits its action
```

## Verbs (actions)

I activate Three in the vertical group.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Three in the vertical group, only the vertical Three control emits its action.

## Invariants

Each group's action target identifies its own child.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
