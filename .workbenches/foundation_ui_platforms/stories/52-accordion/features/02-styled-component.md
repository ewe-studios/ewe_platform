# Accordion — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Default and Custom style in Kit](../../../design/explorer-review/reference/light/02-accordion.jpg)](../../../design/explorer-review/reference/light/02-accordion.jpg)

Default and Custom style in Kit. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Toggle Icons and Bordered. Change Size. Compare both groups.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The border and icons distinguish the header from its answer.

## Invariants

- Both groups stay centered at 480 pixels. Custom style keeps its frame, tiles and tag.

## Scenarios

```gherkin
Rule: The border and icons distinguish the header from its answer

  Scenario: The border and icons distinguish the header from its answer
    Given Bordered mode shows one open item with an icon
    When I render its closed neighbor
    Then The border and icons distinguish the header from its answer
```

```gherkin
Rule: Default and Custom style keep separate presentation settings

  Scenario: Turn on the Default icons
    Given both groups have their first answer open
    When I enable Icons
    Then Info, Inbox and Moon precede the first three Default titles
    And Settings, Eye and Info remain in their 32 pixel tiles
    And Disabled item has no leading icon or chevron
```

[Exact geometry and appearance](../checks/04-acceptance/visuals.md)

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
