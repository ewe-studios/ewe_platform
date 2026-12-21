# Feature: Carousel — Story

## Context

This example tracks the ordered items and current position. Kit registers `CarouselStory` for this panel. Compare basic, custom, multiple-item and vertical controls. Test wrapping separately. Use Go to first and Go to last in Controlled.

<!-- kit-reference-start -->
## Kit reference for Carousel

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Only looping carousels wrap at the last slide](#scenario-reference-1).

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

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Carousel in the component gallery

  Rule: Basic shows slide 1 with page 1 selected among 1, 2 and 3

    Scenario: Open Carousel
      Given I have the component gallery open
      When I open Carousel
      Then Basic shows slide 1 with page 1 selected among 1, 2 and 3
      And Custom controls shows Back and Forward
      And Controlled starts on slide 2 with “Selected slide: 2”
      And Multiple items shows 1, 2 and 3 while Vertical shows 1 above 2

  Rule: Slide 2 and indicator 2 become current

    Scenario: Press Right
      Given Basic has focus on slide 1
      When I press Right
      Then slide 2 and indicator 2 become current

  Rule: Slide 1 becomes current and Previous is disabled

    Scenario: Press Left
      Given Basic is on slide 2
      And Basic has keyboard focus
      When I press Left
      Then slide 1 becomes current and Previous is disabled

  Rule: Slide 3 becomes current and Next is disabled

    Scenario: Choose indicator 3
      Given Basic is on slide 1
      When I choose indicator 3
      Then slide 3 becomes current and Next is disabled

  Rule: Slide 2 appears and the control has the name Next project

    Scenario: Choose Forward
      Given Custom controls starts on 1
      When I choose Forward
      Then slide 2 appears and the control has the name Next project

  Rule: Slide 1 appears and the control has the name Previous project

    Scenario: Choose Back
      Given Custom controls shows 2
      When I choose Back
      Then slide 1 appears and the control has the name Previous project

  Rule: Slides 2, 3 and 4 settle into the three visible positions

    Scenario: Move forward
      Given Multiple items shows the first cards
      When I move forward
      Then slides 2, 3 and 4 settle into the three visible positions

  Rule: Press Down. 2 appears above 3

    Scenario: Press Down
      Given Vertical has focus on slide 1
      When I press Down
      Then 2 appears above 3

  Rule: 1 appears above 2

    Scenario: Press Up
      Given Vertical has focus on slide 2
      When I press Up
      Then 1 appears above 2

  Rule: Slide 1 appears without disabling navigation

    Scenario: Choose Next
      Given Looping shows 4
      When I choose Next
      Then slide 1 appears without disabling navigation

  Rule: Slide 4 appears

    Scenario: Press Left in Looping
      Given Looping shows 1
      And Looping has keyboard focus
      When I press Left in Looping
      Then slide 4 appears

  Rule: The slide and selected-slide report both show 3

    Scenario: Choose Go to last
      Given Controlled shows 2
      When I choose Go to last
      Then the slide and selected-slide report both show 3

  Rule: The slide and report both show 1

    Scenario: Choose Go to first
      Given Controlled shows 3
      When I choose Go to first
      Then the slide and report both show 1

  Rule: 3, 4 and 5 fill the row and Next becomes unavailable

    Scenario: Advance one more item
      Given Multiple items shows 2, 3 and 4
      When I advance one more item
      Then 3, 4 and 5 fill the row and Next becomes unavailable

  Rule: 2, 3 and 4 fill the row again

    Scenario: Move back one item
      Given Multiple items shows 3, 4 and 5
      When I move back one item
      Then 2, 3 and 4 fill the row again

  Rule: Both cards keep their positions

    Scenario: Press Right in Vertical
      Given Vertical has focus and shows 1 above 2
      When I press Right in Vertical
      Then both cards keep their positions

  Rule: Slide 1 remains current

    Scenario: Press Down in Basic
      Given Basic is on slide 1
      And Basic has keyboard focus
      When I press Down in Basic
      Then slide 1 remains current

  Rule: Slide 1 and the first page indicator become current

    Scenario: Press Home in Basic
      Given Basic is on slide 3
      And Basic has keyboard focus
      When I press Home in Basic
      Then slide 1 and the first page indicator become current

  Rule: Slide 3 and the final page indicator become current

    Scenario: Press End in Basic
      Given Basic is on slide 1
      And Basic has keyboard focus
      When I press End in Basic
      Then slide 3 and the final page indicator become current

  Rule: Only slide 1 and its indicator become current

    Scenario: Click page 1
      Given Basic is on slide 3
      When I click page 1
      Then only slide 1 and its indicator become current

  Rule: Slide 2 is current with both arrows available

    Scenario: Click page 2
      Given Basic is on slide 1
      When I click page 2
      Then slide 2 is current with both arrows available

  Rule: Slide 3 appears with “Selected slide: 3” and the forward arrow becomes unavailable

    Scenario: Press Right in Controlled
      Given Controlled is on slide 2
      And Controlled has keyboard focus
      When I press Right in Controlled
      Then slide 3 appears with “Selected slide: 3” and the forward arrow becomes unavailable

  Rule: The report changes to “Selected slide: 2” with slide 2 visible

    Scenario: Click Previous in Controlled
      Given Controlled is on slide 3
      When I click Previous in Controlled
      Then the report changes to “Selected slide: 2” with slide 2 visible

  Rule: Slide 2 settles into view and indicator 2 becomes current

    Scenario: Drag left past the middle and release
      Given Basic is on slide 1
      And I hold the pointer after dragging left by 65 percent of the viewport width
      When I release the pointer
      Then slide 2 settles into view and indicator 2 becomes current

  Rule: Slide 1 returns to its original position and only indicator 1 stays current

    Scenario: Cancel a short drag before changing slides
      Given Basic is on slide 1
      And I hold the pointer after dragging left by 10 percent of the viewport width
      When I release the pointer
      Then slide 1 returns to its original position and only indicator 1 stays current

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Carousel | A carousel for browsing a set of related items with keyboard and pointer navigation. |
        | Basic | Browse one full-width item at a time with Left and Right. |
        | Custom controls | Replace control content and accessibility labels while retaining navigation behavior. |
        | Multiple items | A fractional flex basis shows several items at once. Pair the content's negative margin with matching item padding to tune the gap between them. |
        | Vertical | Use Up and Down to navigate a vertical carousel. |
        | Looping | Looping navigation wraps from the last slide to the first. |
        | Controlled | The selected index is owned by application state and can be changed programmatically. |

  Rule: Slide 4 appears with both arrows available

    Scenario: Activate the Looping previous arrow
      Given Looping has just opened on slide 1
      When I activate its previous arrow
      Then slide 4 appears with both arrows available

  Rule: The menu closes and the toolbar shows the selected size

    Scenario Outline: Change <start> to <choice> without losing any position
      Given Basic and Custom controls show 2 and Multiple items shows 2, 3 and 4
      And Vertical shows 2 above 3, Looping shows 4 and Controlled reports slide 3
      And the open size menu marks only <start>
      When I choose <choice>
      Then the menu closes and the toolbar reads “Size: <choice>”
      And Previous, Next, Back, Forward and the page buttons are <height> pixels high
      And every position, page selection, report and disabled direction stays unchanged
      And Go to first and Go to last stay 32 pixels high

      Examples:
        | start  | choice | height |
        | Medium | XSmall | 20     |
        | XSmall | Small  | 24     |
        | Small  | Large  | 32     |
        | Large  | Medium | 32     |

  Rule: Keep horizontal slides independent of Vertical. 2 appears above 3

    Scenario: Keep horizontal slides independent of Vertical
      Given Vertical has focus with 1 above 2 and Basic shows 1
      And Multiple items shows 1, 2 and 3
      When I press End
      Then 2 appears above 3
      And Multiple items still shows 1, 2 and 3
      And Basic stays on 1

  Rule: The selected carousel shows the next card

    Scenario Outline: Press <key> in <group> when it shows <before>
      Given <group> has focus and shows <before>
      When I press <key>
      Then <group> shows <after>

      Examples:
        | group          | before    | key   | after     |
        | Vertical       | 1 above 2 | Up    | 1 above 2 |
        | Vertical       | 2 above 3 | Down  | 2 above 3 |
        | Vertical       | 2 above 3 | Home  | 1 above 2 |
        | Vertical       | 2 above 3 | Up    | 1 above 2 |
        | Multiple items | 1, 2, 3   | End   | 3, 4, 5   |
        | Multiple items | 3, 4, 5   | Right | 3, 4, 5   |
        | Multiple items | 3, 4, 5   | Left  | 2, 3, 4   |

  Rule: Basic returns to 1 with only page 1 selected

    Scenario: Move from a pointer click to an arrow key
      Given Basic shows slide 2 after a pointer click on Next from outside the group
      When I press Left
      Then Basic returns to 1 with only page 1 selected

  Rule: Slide 2 appears with the keyboard focus outline still on Next

    Scenario: Keep keyboard focus after activation
      Given the Next button in Basic has keyboard focus on slide 1
      When I press Space
      Then slide 2 appears with the keyboard focus outline still on Next

  Rule: Only page 2 stays selected and both directions stay available

    Scenario: Stay on the selected page
      Given Basic shows slide 2
      When I click page 2
      Then only page 2 stays selected and both directions stay available

  Rule: The tooltip reads “Next project” and the button still reads Forward

    Scenario: Inspect the custom forward control
      Given a pointer is available and Custom controls shows slide 1 with Back disabled
      When I hover over Forward
      Then the tooltip reads “Next project” and the button still reads Forward

  Rule: Basic stays on 1

    Scenario: Reject a cross-axis mouse drag
      Given Basic shows 1 and my first left-button movement is 12 pixels down and 3 pixels left
      When I continue left across the card
      Then Basic stays on 1

  Rule: The page moves down while Vertical keeps 2 above 3

    Scenario: Pass a new outward gesture to the page
      Given Vertical shows 2 above 3 and the page can scroll farther down
      When I start a new downward scroll over Vertical
      Then the page moves down while Vertical keeps 2 above 3

  Rule: Vertical settles on 2 above 3 without moving the page

    Scenario: Keep the remainder of an active gesture
      Given Vertical shows 1 above 2 with room below on the page
      When I scroll continuously through the second position and beyond it
      Then Vertical settles on 2 above 3 without moving the page

  Rule: Slide 1 returns with only page 1 selected

    Scenario: Cancel a continuous gesture
      Given Basic starts on 1 and a trackpad gesture moves it more than halfway toward 2
      When the system cancels the gesture
      Then slide 1 returns with only page 1 selected

  Rule: Multiple items settles on 2, 3 and 4

    Scenario: Group consecutive wheel steps
      Given Multiple items shows 1, 2 and 3
      When two horizontal wheel steps toward the next card arrive 10 milliseconds apart
      Then Multiple items settles on 2, 3 and 4

  Rule: Looping settles on the expected final position with both directions available

    Scenario Outline: Release a <percent> percent drag <direction> from slide <start> in Looping
      Given Looping shows <start> and I hold a drag <direction> by <percent> percent of its visible width
      When I release the pointer
      Then Looping settles on <end> with both directions available

      Examples:
        | start | direction | percent | end |
        | 1     | right     | 20      | 1   |
        | 1     | right     | 25      | 4   |
        | 4     | left      | 25      | 1   |

  Rule: Slide 3 and “Selected slide: 3” stay together

    Scenario: Repeat the direct endpoint action
      Given Controlled shows 3 and Next is disabled
      When I choose Go to last
      Then slide 3 and “Selected slide: 3” stay together

  Rule: Slide 3 appears with “Selected slide: 3” and Next becomes unavailable

    Scenario: Keep the report after a drag
      Given Controlled shows 2 and I hold a left drag across 65 percent of its width
      When I release the pointer
      Then slide 3 appears with “Selected slide: 3” and Next becomes unavailable

  Rule: Slide 3 appears without animated travel and only page 3 is selected

    Scenario: Skip animated travel
      Given reduced motion is active and Basic shows 1
      When I choose page 3
      Then slide 3 appears without animated travel and only page 3 is selected

  Rule: Only Large has a check beside it

    Scenario: Check the new size after changing it
      Given I select Large from Medium with Custom controls on 2
      When I reopen Size
      Then only Large has a check beside it
      And Back and Forward stay 32 pixels high
      And their horizontal padding increases from 10 to 12 pixels per side
      And Custom controls still shows 2
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – Only looping carousels wrap at the last slide

```gherkin
Rule: Only looping carousels wrap at the last slide
Scenario: Wrap only the looping slides
  Given the last slide in Looping has focus
  When I advance one slide
  Then the first slide returns
  And the selected slide in Controlled stays unchanged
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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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

[Visual checks and local images](../checks/04-acceptance/visuals.md) · [Gallery scenarios](#scenarios)

### Desktop comparison on 21 December 2026

Each image shows Kit on the left and the signed desktop Explorer on the right.
The Mac window measured 1141 by 923 points. We scrolled to compare the lower groups.
All 12 pairs of local and server captures matched inside the content area across both themes.
The Basic and Custom controls frames align. The other visible frames differ by at most one point.
Kit text appears slightly heavier. The original Kit images show only part of Multiple items and Controlled.

![Basic in Kit and Explorer](../checks/04-acceptance/desktop/01-basic.png)

![Custom controls in Kit and Explorer](../checks/04-acceptance/desktop/02-custom-controls.png)

![Multiple items in Kit and Explorer](../checks/04-acceptance/desktop/03-multiple-items.png)

![Vertical in Kit and Explorer](../checks/04-acceptance/desktop/04-vertical.png)

![Looping in Kit and Explorer](../checks/04-acceptance/desktop/05-looping.png)

![Controlled in Kit and Explorer](../checks/04-acceptance/desktop/06-controlled.png)

### Keep positions when the size changes

I move each group away from its starting position. I choose XSmall, Small, Large and Medium.
Each arrow and page button follows the [size table](../checks/04-acceptance/visuals.md#button-sizes-from-source).
The current pages, disabled directions and Controlled report stay unchanged.
