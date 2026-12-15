# Searchable List gallery example

## Context

The [ComboboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L84) panel contains the shared SearchableList example. SearchableList has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 18-combobox-page2](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

[Kit capture, light 18-combobox](../../../design/explorer-review/reference/light/18-combobox.jpg)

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
