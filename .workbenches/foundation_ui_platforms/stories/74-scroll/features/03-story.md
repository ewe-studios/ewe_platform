# Scroll — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the scroll area below Options. Short has five rows but still extends beyond the viewport horizontally.

[Related Kit page](../../63-scrollbar/features/03-story.md) · [Page measurements](../../63-scrollbar/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![scroll in the Kit gallery, 59-scrollbar with light theme](../../../design/explorer-review/reference/light/59-scrollbar.jpg)

### Scroll distances by dataset

Options lists Dataset before Placement. The selected choices show checks.
Each row measures 50 pixels high. The list has four pixels of vertical padding and 12 pixels of horizontal padding per edge.

| Dataset | Row count | First label | Last label | Row width in pixels |
| --- | ---: | --- | --- | ---: |
| Standard | 5000 | Item 0 | Item 4999 | 3000 |
| Wide | 100 | Item 0 | Item 99 | 10000 |
| Stress | 500000 | Item 0 | Item 499999 | 10000 |
| Short | 5 | Item 0 | Item 4 | 10000 |

Placement offers TopLeft, TopRight, BottomLeft and BottomRight in that order.
The first word sets the horizontal track edge. The second sets the vertical track edge.
Keep the selected dataset when moving the tracks.

[See the scenarios for Wide content scrolls even when the list is short](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

Follow a visible example from the component explorer.

The Kit gallery has no dedicated Scroll registration. Use the [shared ScrollbarStory example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs).

## Verbs (actions)

- Scroll upward.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The vertical position changes and the right edge stays visible.

## Invariants

- Scrolling leaves the perpendicular offset unchanged.

## Scenarios

```gherkin
Rule: The vertical position changes and the right edge stays visible

  Scenario: The vertical position changes and the right edge stays visible
    Given The shared Scrollbar example is at the bottom-right corner
    When I scroll upward
    Then The vertical position changes and the right edge stays visible
```

```gherkin
Rule: The content stays at its initial position

  Scenario: The content stays at its initial position
    Given The Short data set fits a viewport on one axis
    When I try to scroll along that axis
    Then The content stays at its initial position
```

<a id="scenario-reference-1"></a>

### Kit reference – Wide content scrolls even when the list is short

```gherkin
Rule: Wide content scrolls even when the list is short
Scenario: Scroll a short wide list
  Given the list area measures 800 pixels wide and 400 pixels high
  And I choose Short
  When I scroll to the right
  Then the row content moves left
  And the five rows keep their vertical positions
  And no sixth row appears
```

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
