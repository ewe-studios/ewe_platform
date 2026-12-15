# Pagination gallery example

## Context

The Kit gallery registers [PaginationStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L117) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 51-pagination](../../../design/explorer-review/reference/light/51-pagination.jpg)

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

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** starts on page 5 of 10. Choose Previous. Page 4 becomes current after one change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L61-L76)
- **Visible Pages.** starts on page 1 of 50. Choose page 2. The selected number and summary agree after one change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L78-L98)
- **Compact Style.** starts on page 3 of 10. Choose Next. Page 4 becomes current after one change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L100-L115)
- **Disabled.** keeps page 4 of 10 selected. Next reports disabled. A click produces no page change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L117-L126)
