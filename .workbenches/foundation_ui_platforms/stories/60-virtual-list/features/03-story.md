# VirtualList — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [VirtualListStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L151). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L200).

## Verbs (actions)

- Choose Center 25.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Row 25 appears centered vertically.

## Invariants

- Every visible item belongs to the selected data set.

## Scenarios

```gherkin
Rule: Row 25 appears centered vertically

  Scenario: Row 25 appears centered vertically
    Given The Standard data set and Both axes are selected
    When I choose Center 25
    Then Row 25 appears centered vertically
```

```gherkin
Rule: The visible range includes row index 50 at its leading edge

  Scenario: The visible range includes row index 50 at its leading edge
    Given The Stress data set is selected in Vertical mode
    When I choose Row 50
    Then The visible range includes row index 50 at its leading edge
```

## Gallery acceptance checks

- **Datasets and axes**. Check the four datasets and the three available axes below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Scroll commands**. Check the four named scroll targets below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- **Standard**. Standard displays the ordinary row sizes and reports a visible range. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Wide**. Wide enables content wider than the viewport. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Stress**. Stress supports jumps into the long dataset and reports the new visible range. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Short**. Short fits on at least one axis when the viewport is large enough. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Both**. Both permits movement in each overflowing direction. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L115)
- **Vertical**. Vertical permits only vertical scrolling. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L115)
- **Horizontal**. Horizontal permits only horizontal scrolling. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L115)
- **Top**. Top shows the first item. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- **Row 50**. Row 50 aligns row index 50 with the start. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- **Center 25**. Center 25 aligns row index 25 with the center. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- **Bottom**. Bottom shows the last item. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Dataset and Axis | Check marks the selected entry in each menu. Initially Dataset shows Standard and Axis shows Both. Top, Row 50, Center 25 and Bottom are text buttons. The grid uses numeric cells. |

### Light · Dataset, Axis, Top, Row 50, Center 25, Bottom, Visible range and numbered grid

[![Light · Dataset, Axis, Top, Row 50, Center 25, Bottom, Visible range and numbered grid](../../../design/explorer-review/reference/light/84-virtuallist.jpg)](../../../design/explorer-review/reference/light/84-virtuallist.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
