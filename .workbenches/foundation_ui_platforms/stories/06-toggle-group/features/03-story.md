# Toggle Group gallery example

<!-- shared-kit-start -->
## Kit reference for this shared example

Bold, Italic and Code share one row. Day, Week and Month use a separate single selection.

[Related Kit page](../../05-toggle/features/03-story.md) · [Page measurements](../../05-toggle/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![toggle group in the Kit gallery, 80-toggle with light theme](../../../design/explorer-review/reference/light/80-toggle.jpg)
<!-- shared-kit-end -->

## Context

The [ToggleStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L147) panel contains the shared ToggleGroup example. ToggleGroup has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

See the [related gallery story](../../05-toggle/STORY.md).

## Scenarios

```gherkin
Feature: Toggle Group gallery example

  Rule: The period group ends with no selection and the density choice is unchanged

    Scenario: Clear the current period
      Given Month is pressed in the Single selection example
      When I activate Month again
      Then the period group ends with no selection and the density choice is unchanged
```

## Verbs (actions)

I activate Month again.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Month again, the period group ends with no selection and the density choice is unchanged.

## Invariants

Changing the period never changes the density value.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
