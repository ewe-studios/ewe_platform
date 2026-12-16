# Searchable List gallery example

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the search field inside the open Combobox. The gallery sidebar filters pages instead.

[Related Kit page](../../16-combobox/features/03-story.md) · [Page measurements](../../16-combobox/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![searchable list in the Kit gallery, 18-combobox with light theme](../../../design/explorer-review/reference/light/18-combobox.jpg)

### Position the open dropdown

The default popup leaves six pixels between the trigger and the surface. It starts eight pixels above its final position.
It moves down and fades in over 150 milliseconds. Motion slows near the end. The shadow becomes visible after the surface starts to appear.
Closing removes the surface immediately. Reduced motion shows the final position on the first frame.

Kit sources under `crates` — `component/src/searchable_list/state.rs`, `component/src/popover.rs`.
<!-- shared-kit-end -->

## Context

The [ComboboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L84) panel contains the shared SearchableList example. SearchableList has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

See the [related gallery story](../../16-combobox/STORY.md).

## Scenarios

```gherkin
Feature: Searchable List gallery example

  Rule: React appears in the picker and the list closes

    Scenario: Confirm React
      Given the Combobox framework picker shows React as the search result
      When I confirm React
      Then React appears in the picker and the list closes
```

## Verbs (actions)

I confirm React.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I confirm React, React appears in the picker and the list closes.

## Invariants

Confirmation returns the selected result identity.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
