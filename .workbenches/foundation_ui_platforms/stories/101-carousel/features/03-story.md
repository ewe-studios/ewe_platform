# Feature: Carousel — Story

<!-- kit-reference-start -->
## Kit reference for Carousel

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/carousel_story.rs`.

Page title — **Carousel**

Page description — “A carousel for browsing a set of related items with keyboard and pointer navigation.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Basic | Browse one full-width item at a time with Left and Right. |
| Custom controls | Replace control content and accessibility labels while retaining navigation behavior. |
| Multiple items | A fractional flex basis shows several items at once. Pair the content's negative margin with matching item padding to tune the gap between them. |
| Vertical | Use Up and Down to navigate a vertical carousel. |
| Looping | Looping navigation wraps from the last slide to the first. |
| Controlled | The selected index is owned by application state and can be changed programmatically. |

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-up.svg" width="24" height="24" alt="ChevronUp"> | ChevronUp | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-down.svg" width="24" height="24" alt="ChevronDown"> | ChevronDown | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/12-carousel.jpg](../../../design/explorer-review/reference/light/12-carousel.jpg) | 1141 × 1399 | 243, 708, 800, 1217, 1309 |
| [light/12-carousel-page2.jpg](../../../design/explorer-review/reference/light/12-carousel-page2.jpg) | 1141 × 1399 | 160, 385, 477, 894, 986 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 12-carousel](../../../design/explorer-review/reference/light/12-carousel.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Carousel | 272 | 61 | 95 | 18 |
| A carousel for browsing a set of related items with keyboard and pointer navigation. | 272 | 100 | 600 | 15 |
| Basic | 272 | 196 | 38 | 12 |
| Browse one full-width item at a time with Left and Right. | 272 | 219 | 312 | 11 |
| Custom controls | 272 | 753 | 118 | 12 |
| Replace control content and accessibility labels while retaining navigation behavior. | 272 | 776 | 467 | 11 |
| Forward | 918 | 1003 | 51 | 11 |
| Multiple items | 272 | 1262 | 100 | 15 |

[Light · 12-carousel-page2](../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Carousel | 272 | 61 | 95 | 18 |
| Looping | 272 | 430 | 56 | 15 |
| Looping navigation wraps from the last slide to the first. | 272 | 453 | 310 | 11 |
| Controlled | 272 | 939 | 73 | 12 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `left` | Select Left | Shared | `component/src/carousel/mod.rs#L19` |
| `right` | Select Right | Shared | `component/src/carousel/mod.rs#L20` |
| `up` | Select Up | Shared | `component/src/carousel/mod.rs#L21` |
| `down` | Select Down | Shared | `component/src/carousel/mod.rs#L22` |
| `home` | Select First | Shared | `component/src/carousel/mod.rs#L23` |
| `end` | Select Last | Shared | `component/src/carousel/mod.rs#L24` |

### Wrap only the looping slides

Use Left and Right in the horizontal example. Use Up and Down in the vertical example.
Back and Forward have the accessible names Previous project and Next project. Keep Go to first and Go to last in Controlled.

```gherkin
Rule: Only looping carousels wrap at the last slide
Scenario: Wrap only the looping slides
  Given the last slide in Looping has focus
  When I advance one slide
  Then the first slide returns
  And the selected slide in Controlled stays unchanged
```

### Open Carousel from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/12-carousel.jpg)

The desktop sidebar places **Carousel** at position 12, counting Introduction as the first page.
Searching for `carousel` leaves only **Carousel**. Keep the heading and status name equal to the selected row.

### Release a horizontal drag

Press the primary button and drag. Movement of two pixels or less does not lock an axis.
Once either distance exceeds two pixels, a larger vertical movement cancels the horizontal mouse drag.
Equal mouse drag distances favor the carousel axis. Equal wheel distances favor vertical movement. Releasing a locked drag does not activate a button.
Distinguish dragging with the mouse from scrolling with a trackpad.
In Looping, pull outward from the first slide by at least one quarter of the viewport width to wrap to the last.
Release from the current offset. The slide settles at its destination without jumping back to the start.
The default spring response is 280 milliseconds. The final fraction of the movement can continue past that time.

Kit sources under `crates` — `component/src/carousel/carousel.rs`, `component/src/carousel/state.rs`, `component/src/theme/motion.rs`, `base/src/motion.rs`.

### Separate focus, scrolling and motion

Clicking a horizontal arrow or a page from outside the group moves focus inside without drawing the keyboard focus ring.
Keyboard activation leaves focus on the button while it stays available.
Home and End act on the focused group. End shows 3, 4 and 5 in Multiple items and 2 above 3 in Vertical.
A key for the other axis leaves the current cards unchanged. The page can still receive that key.

A new outward scroll at a vertical boundary can move the page.
A continuous scroll that moves the cards keeps its remaining movement inside the group.
Cancelling a trackpad gesture restores its starting position. A wheel burst moves one position at most.
A quiet interval of 28 milliseconds separates bursts.
Reduced motion skips the settling animation. Keep the same final slide and page selection.

See Kit `crates/component/src/carousel/scroll_mask.rs` lines 115–247 and `state.rs` lines 491–683.
See `carousel.rs` lines 139–187 and 942–957 for keys and focus.

### Live Kit observation on Mac

The first carousel exposes three slides. Previous slide starts disabled and Next slide starts enabled.
Its pagination controls read Go to slide 1, Go to slide 2 and Go to slide 3.

### Symbols by state

The default horizontal controls use [ChevronLeft](../../../design/kit-icons/chevron-left.svg) for previous and [ChevronRight](../../../design/kit-icons/chevron-right.svg) for next. The Kit source assigns vertical controls [ChevronUp](../../../design/kit-icons/chevron-up.svg) and [ChevronDown](../../../design/kit-icons/chevron-down.svg) respectively.

Kit source under `crates/component/src` — `carousel/carousel.rs`.
### Vertical controls at the default text size

The three slides occupy two visible positions. At default scale, the viewport is 192 points high and at most 256 points wide.
The centered, 32-point controls sit 16 points beyond the top and bottom of the viewport.
The enclosing story surface clips both buttons and their pointer hit areas.
The vertical cards still respond to Up and Down when the carousel has focus.

[Clip and input sources](../research/01-source.md#vertical-clipping) · [Archive geometry](../checks/04-acceptance/visuals.md#vertical-archive-geometry) · [Live check](../checks/04-acceptance/check.md#check-vertical-in-kit)

### Kit window at 1600 × 1200

See the [visibility review](https://github.com/ewe-studios/ewe_platform/issues/2623) and [remaining input checks](https://github.com/ewe-studios/ewe_platform/issues/2638).

![Vertical shows two stacked cards. The frame does not show either arrow.](../../../design/explorer-review/reference/states/kit-carousel-vertical.png)

<!-- kit-reference-end -->

## Context

This example tracks the ordered items and current position. Kit registers `CarouselStory` for this panel. Compare basic, custom, multiple-item and vertical controls. Test wrapping separately. Use Go to first and Go to last in Controlled.

## Scenarios

```gherkin
Feature: Move through a collection

  Rule: Opposite moves restore the original item away from the bounds

    Scenario: B4 — I press Right on the first item
      Given the Basic example starts on the first item
      When I press Right on the first item
      Then the centered numeral 2 appears with the second indicator selected

    Scenario: B5 — I choose Previous on the second item
      Given the second item is current
      When I choose Previous on the second item
      Then the first item returns
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I press Right on the first item | the centered numeral 2 appears with the second indicator selected |
| B5 | I choose Previous on the second item | the first item returns |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Opposite moves restore the original item away from the bounds.

## Invariants

I1. A bounded Previous or Next action moves at most one position.
I2. Repeating an observation leaves the ordered items and current position unchanged.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Basic, Multiple items, Looping and Controlled | ChevronLeft and ChevronRight flank the slides. Dim unavailable directions at the ends. Looping keeps both directions available. |
| Custom controls and Vertical | Back and Forward replace the arrows. The 1600 × 1200 Vertical frame shows neither arrow. Use Up and Down to check navigation. |

### Light · Basic, Custom controls, Multiple items heading and description

[![Light · Basic, Custom controls, Multiple items heading and description](../../../design/explorer-review/reference/light/12-carousel.jpg)](../../../design/explorer-review/reference/light/12-carousel.jpg)

### Light · Vertical navigation description, Looping, Controlled

[![Light · Vertical navigation description, Looping, Controlled](../../../design/explorer-review/reference/light/12-carousel-page2.jpg)](../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#carousel) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Basic | Press Right and then Left. One full-width slide advances and the first slide returns. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L162-L190) |
| 02 Custom controls | Use Forward and Back. The original slide returns after two moves. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L193-L224) |
| 03 Multiple items | Read the first row. Three of five items fit together with gaps between them. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L227-L252) |
| 04 Vertical | Use Down and Up. The next slide appears below and the first returns. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L255-L278) |
| 05 Looping | Choose Next on the last slide. The first slide appears. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L281-L300) |
| 06 Controlled | Use Go to last and Go to first. The reported position follows each selection. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L303-L351) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

## Gallery comparison

Exercise all six groups independently. Check exact copy, geometry and selection before and after each action.
Keep the Controlled report synchronized with both arrow and command input.

[Visual checks and local images](../checks/04-acceptance/visuals.md) · [Gallery scenarios](../checks/04-acceptance/gallery.feature)

### Keep positions when the size changes

I move each group away from its starting position. I choose XSmall, Small, Large and Medium.
Each arrow and page button follows the [size table](../checks/04-acceptance/visuals.md#button-sizes-from-source).
The current pages, disabled directions and Controlled report stay unchanged.
