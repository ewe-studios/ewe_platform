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

### Filter groups and preserve disabled rows

Match a substring without regard to case. A group name alone reveals the complete group when no child name matches.
If children match, retain only those matching children. Keep the original row order.
The grouped example starts with Apples. The separate Disabled items example also disables Bananas.

| Query | Heading | Results in order | Unavailable choices |
| --- | --- | --- | --- |
| Fruits | Fruits | Apples, Bananas, Cherries | None |
| Vegetables | Vegetables | Carrots, Broccoli, Spinach | Broccoli |
| BEVERAGES | Beverages | Tea, Coffee, Juice | Coffee |
| RoC | Vegetables | Broccoli | Broccoli |
| offee | Beverages | Coffee | Coffee |

[See the scenarios for An unmatched university search can add a choice](#scenario-reference-1).

Kit sources — `crates/story/src/stories/combobox_story.rs` and `crates/component/src/searchable_list/vec.rs`.

### Symbols by state

Show [Check](../../../design/kit-icons/check.svg) for a selected option. The default empty list uses [Inbox](../../../design/kit-icons/inbox.svg). Preserve custom empty content where the example supplies it.

Kit source under `crates/component/src` — `searchable_list/item.rs`, `select.rs`, `combobox.rs`.

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |

</details>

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

<a id="scenario-reference-1"></a>

### Kit reference – An unmatched university search can add a choice

```gherkin
Rule: An unmatched university search can add a choice
Scenario: Add the current search as a university
  Given the university list contains Harvard University, MIT, Stanford and Cambridge
  And I search for "North Campus"
  When I press New university
  Then North Campus appears in the filtered list
  And the field retains the search text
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
