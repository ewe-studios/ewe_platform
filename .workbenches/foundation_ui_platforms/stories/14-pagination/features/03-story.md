# Pagination gallery example

## Context

The Kit gallery registers [PaginationStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L117) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Pagination gallery example

  Rule: Page one becomes current again and Previous shows disabled

    Scenario: Return to page one
      Given the Visible Pages example has page two selected
      When I activate Previous
      Then page one becomes current again and Previous shows disabled
```

## Verbs (actions)

I activate Previous.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Previous, page one becomes current again and Previous shows disabled.

## Invariants

Previous cannot request a page before page one.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Visible Pages | ChevronLeft precedes Previous. ChevronRight follows Next. Ellipsis fills each gap in page numbers. Previous fades at page one. |
| Compact Style and Disabled | The compact control has only ChevronLeft and ChevronRight. The disabled row fades both arrows, labels, gaps and page numbers. |

### Light · Default, Visible Pages, Compact Style, Disabled

[![Light · Default, Visible Pages, Compact Style, Disabled](../../../design/explorer-review/reference/light/51-pagination.jpg)](../../../design/explorer-review/reference/light/51-pagination.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** starts on page 5 of 10. Choose Previous. Page 4 becomes current after one change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L61-L76)
- **Visible Pages.** starts on page 1 of 50. Choose page 2. Only page 2 has the selected treatment. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L78-L98)
- **Compact Style.** starts on page 3 of 10. Choose Next. Page 4 becomes current after one change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L100-L115)
- **Disabled.** keeps page 4 of 10 selected. Next reports disabled. A click produces no page change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L117-L126)
