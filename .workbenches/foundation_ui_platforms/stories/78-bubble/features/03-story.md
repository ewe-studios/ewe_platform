# Bubble — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Bubble

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/bubble_story.rs`.

Page title — **Bubble**

Page description — “A styleable chat surface for text, rich content, and reactions.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Variants | Semantic variants match the Base UI bubble treatments. |
| Alignment | Use the same alignment value as Message. |
| Reactions | Use action for integrated Button controls; child keeps emoji and arbitrary reactions composable. |
| Group | Group consecutive bubbles using the shared spacing scale. |
| Links and buttons | Compose external links and application actions inside a bubble. |
| Collapsible content | Keep long responses readable with an explicit disclosure action. |
| Tooltip | Label icon-only reaction controls with their concrete meaning. |
| Popover | Use a semantic popover for contextual failure details. |
| Rich content | Any GPUI element can be placed directly in the surface. |
| Custom style | Caller refinements override the surface defaults. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[ChevronsUpDown](../../../design/kit-icons/chevrons-up-down.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg) · [Info](../../../design/kit-icons/info.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/chevrons-up-down.svg" width="24" height="24" alt="ChevronsUpDown"> | ChevronsUpDown | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-check.svg" width="24" height="24" alt="CircleCheck"> | CircleCheck | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/09-bubble.jpg](../../../design/explorer-review/reference/light/09-bubble.jpg) | 1141 × 1399 | 203, 601, 693, 820, 912, 1107, 1199 |
| [light/09-bubble-page2.jpg](../../../design/explorer-review/reference/light/09-bubble-page2.jpg) | 1141 × 1399 | 285, 377, 483, 575, 681, 773, 879, 971, 1163, 1255, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 09-bubble](../../../design/explorer-review/reference/light/09-bubble.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Bubble | 272 | 62 | 75 | 17 |
| Variants | 272 | 156 | 57 | 12 |
| The neutral secondary bubble. | 371 | 292 | 196 | 14 |
| A lower-emphasis muted bubble. | 371 | 349 | 212 | 14 |
| A softly tinted primary bubble. | 371 | 406 | 195 | 14 |
| Ghost content is unframed and can use the full row width. | 359 | 568 | 370 | 11 |
| Alignment | 272 | 646 | 72 | 15 |
| Reactions | 272 | 865 | 70 | 12 |
| This bubble has reaction feedback. | 371 | 968 | 222 | 11 |
| Group | 272 | 1152 | 43 | 15 |
| Group consecutive bubbles using the shared spacing scale. | 272 | 1175 | 331 | 11 |
| Can you tell me what changed? | 372 | 1231 | 200 | 14 |
| The registry route was stale. | 371 | 1280 | 182 | 14 |

[Light · 09-bubble-page2](../../../design/explorer-review/reference/light/09-bubble-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Bubble | 272 | 62 | 75 | 17 |
| The implementation guide is available online. | 371 | 158 | 288 | 14 |
| Open the component documentation | 372 | 189 | 236 | 14 |
| Collapsible content | 272 | 330 | 138 | 15 |
| The accessibility review found two focus states that need more contrast. | 371 | 409 | 467 | 14 |
| Tooltip | 272 | 528 | 47 | 15 |
| Label icon-only reaction controls with their concrete meaning. | 272 | 551 | 345 | 11 |
| Popover | 272 | 726 | 59 | 15 |
| Use a semantic popover for contextual failure details. | 272 | 749 | 295 | 11 |
| The build command could not finish. | 372 | 821 | 229 | 11 |
| Rich content | 272 | 924 | 90 | 12 |
| Any GPUI element can be placed directly in the surface. | 272 | 947 | 310 | 11 |
| design-notes.pdf | 424 | 1003 | 110 | 13 |
| A longer message wraps naturally within the bubble's available width, | 371 | 1075 | 446 | 14 |
| preserving the shared text scale, comfortable reading rhythm, and leading | 372 | 1098 | 475 | 14 |
| alignment. | 371 | 1121 | 67 | 14 |
| Custom style | 272 | 1208 | 93 | 15 |
| Caller refinements override the surface defaults. | 272 | 1231 | 268 | 9 |
| Custom semantic color | 372 | 1287 | 148 | 11 |

</details>

### Expand the review without changing its neighbors

The paired vertical chevrons belong beside the disclosure label. Keep both detail sentences between the opener and that control.
The thumbs-up shows “Like this message” on hover. Activation leaves 👍 2 and ✨ 1 unchanged.
The read hint says “Read today at 4:32 PM”. The information button shows “Show error details” on hover.
Clicking it opens “Build command failed” above “The workspace lockfile could not be found.”

```gherkin
Rule: Expanding a review preserves nearby messages
Scenario: Expand the review without changing its neighbors
  Given the opening sentence reads "The accessibility review found two focus states that need more contrast."
  When I press Show more
  Then I see "Dialog and sheet controls already keep their focus rings visible."
  And the next line reads "Update the menu focus token separately from its pointer hover state."
  And Show less replaces Show more below the details
```

### Open Bubble from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/09-bubble.jpg)

The desktop sidebar places **Bubble** at position 9, counting Introduction as the first page.
Searching for `bubble` leaves only **Bubble**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The live image shows seven variant messages. The dark theme uses a light outgoing bubble and a dark incoming bubble.
The first reaction exposes “👍 2” with the help text “Like this message”. The sparkle has no separate action.
After scrolling, Show more changes to Show less. Show error details opens a non-modal popover. Escape closes the popover and leaves Show less visible.
The popover exposes the dialog role to assistive technology.

```gherkin
Rule: Closing error details preserves the expanded review
Scenario: Close error details without folding the review
  Given I expand the accessibility review
  And I open Show error details
  When I press Escape
  Then the error popup closes
  And Show less still appears below the expanded details
  And the thumbs-up count stays at two
```

### Bubble shapes, group spacing and reaction positions

Kit `bubble.rs` limits ordinary bubbles to 80 percent of their available row.
At the default scale, allow 12 pixels on each horizontal side and eight on each vertical side inside a one-pixel border.
Line height equals 1.625 times the text size. Ghost uses the full width without padding, rounding, border or fill.
The first seven samples use these treatments in order.

| Sample | Fill | Text or edge |
| --- | --- | --- |
| Filled | Primary | Primary foreground |
| Secondary | Muted | Secondary foreground |
| Muted | Muted | Foreground |
| Tinted | Primary mixed with the background | Foreground |
| Outline | Background | Visible border and foreground |
| Destructive | Destructive at 10 percent opacity in light mode and 20 percent in dark mode | Destructive text |
| Ghost | Transparent | Foreground |

In the Group section, keep eight pixels between messages from one side. Leave 20 pixels between the two groups.
“Can you tell me what changed?” and “The registry route was stale.” align to the start.
“I removed the stale route.” and “The updated registry is ready to review.” align to the end.

Each reaction has a muted pill and a three-pixel rim in the page background color.
The lower edge of the thumbs-up pill extends 20 pixels below the first bubble. Its right inset is 12 pixels.
The sparkle pill extends 20 pixels above the second bubble. Its left inset is 12 pixels.
The sparkle has six pixels of horizontal padding and two pixels of vertical padding per side.
The integrated thumbs-up button uses its own padding. The information button has no outer padding.
The error panel measures 256 pixels across. Keep eight pixels between its title and reason.

On the [second image](../../../design/explorer-review/reference/light/09-bubble-page2.jpg), the guide starts near (368,157).
Its link starts near (368,189) and leads to `https://gpui-kit.com/`.
The report action follows its sentence on the same line. The disclosure sits below its opening sentence.
The file example starts with a 40-pixel square at 18 percent foreground opacity.
Leave 12 pixels before “design-notes.pdf”. Place “2.4 MB · PDF” below it at 75 percent opacity.
The long message wraps after “width,” and “leading”. Only “alignment.” occupies the last line at the reference width.
The final custom bubble uses the success color for text, 15 percent opacity for fill and 35 percent for its border.

```gherkin
Rule: Dismissing an error preserves the expanded review
Scenario: Dismiss the error without collapsing the review
  Given the review shows both extra sentences and Show less
  And the error panel shows "Build command failed"
  When I press Escape
  Then the failure panel closes
  And both extra sentences remain visible
  And Show less stays available
  And the reactions still read “👍 2” and “✨ 1”
```


### Messages in reading order

| Variants, top to bottom | Exact Kit text |
| --- | --- |
| Primary | A strong primary bubble. |
| Secondary | The neutral secondary bubble. |
| Muted | A lower-emphasis muted bubble. |
| Tinted | A softly tinted primary bubble. |
| Outline | A bordered bubble for rich content. |
| Destructive | A failed action with its reason in text. |
| Ghost | Ghost content is unframed and can use the full row width. |

Alignment places “Incoming message” at the start and “Outgoing message” at the end of the next row.
The outlined reaction example reads “This bubble has reaction feedback.” Its small button reads “👍 2”.
The opposite bubble reads “Reactions can attach to any edge.” Place “✨ 1” above its leading edge.
The outlined guide bubble places its underlined link below the sentence.
The muted report bubble shares the same left edge and sits 12 points below the guide at the default scale.
“The generated report is ready.” and Open report share one row inside the muted bubble.
The read receipt belongs to “The updated registry route is live.”

In Rich content, preserve the entire paragraph below. Let the available width determine line breaks.

> A longer message wraps naturally within the bubble's available width, preserving the shared text scale, comfortable reading rhythm, and leading alignment.

```gherkin
Rule: The response expands in place and can collapse again
Scenario: Reveal the two focus recommendations in place
  Given the muted bubble reads "The accessibility review found two focus states that need more contrast."
  When I choose Show more
  Then the first detail reads "Dialog and sheet controls already keep their focus rings visible."
  And the second reads "Update the menu focus token separately from its pointer hover state."
  And Show less follows both lines with the paired chevrons

Scenario: Collapse the same response
  Given both focus recommendations appear
  When I choose Show less
  Then the opening sentence remains
  And both recommendations disappear
  And the control reads Show more
```

### Keep static examples separate from actions

The thumbs-up button has a hint. Activating it leaves both counts unchanged.
The sparkle is text and takes no keyboard focus. The read indicator supplies a time without changing the reply.
The documentation link opens the Kit site. Open report leaves the example unchanged.
Show more and Show less control the review alone.
Enter or Space on the information button opens the failure details.
Escape restores the previous focus when focus is inside the popover. Check this with the information button focused before opening the popover.
See `crates/base/src/popover.rs` lines 238–241 and `crates/story/src/stories/bubble_story.rs` lines 262–310.

### Kit window at 1600 × 1200

![Group precedes Links and buttons. The link and report action occupy separate bubbles.](../../../design/explorer-review/reference/states/kit-bubble.png)

<!-- kit-reference-end -->

## Context

Kit registers `BubbleStory` for this component. Compare all ten examples with the two light captures and the Group image above.

## Actions

I move focus to the thumbs-up button with Tab. I press Space. Check that the counts stay at 👍 2 and ✨ 1 without a selection change.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I press Space. The counts stay at 👍 2 and ✨ 1 without a selection change.
- L2. When I move focus to the reaction without activating it, the selection and count stay unchanged.

## Invariants

- I1. The counts stay at two and one without a selection change.

## Scenarios

```gherkin
Feature: Bubble — Gallery acceptance
  Rule: The counts stay at two and one without a selection change
    Scenario: React to a single reply
      Given Like this message has keyboard focus
      And the unselected button shows 👍 2 and the other reply shows ✨ 1
      When I press Space
      Then the counts stay at 👍 2 and ✨ 1 without a selection change

    Scenario: The reaction starts unselected
      Given the Reactions example is visible
      And the unselected button shows 👍 2 and the other reply shows ✨ 1
      When I move keyboard focus to Like this message with Tab
      Then Like this message has visible keyboard focus
      And the counts stay at 👍 2 and ✨ 1 without a selection change
```

## Kit sections and images

[Measured section bounds, proportions and rejection checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Reactions and Collapsible content | Keep emoji and counts as content. ChevronsUpDown precedes Show more and Show less as the text expands and collapses. |
| Tooltip and Popover | CircleCheck identifies the feedback control with a tooltip. Info opens failure details. |

### First capture

- Variants shows seven left-aligned rows. Primary uses white text on black. Secondary and Muted use light gray.
- Tinted uses a darker gray. Outline has a thin border. Destructive uses red text on pale red.
- Ghost has no frame or inset. The Alignment example puts incoming text above outgoing text.
- The thumbs-up overlaps the lower right of the outlined message. The sparkle overlaps the upper left of the dark reply.
- Group shows the first three messages in this capture. The source supplies the fourth message.

### Light · Variants, Alignment, Reactions, Group

[![Light · Variants, Alignment, Reactions, Group](../../../design/explorer-review/reference/light/09-bubble.jpg)](../../../design/explorer-review/reference/light/09-bubble.jpg)

### Second capture

- Links and buttons starts above the visible area. The underlined guide link sits below the first sentence.
- The report button shares a row with its sentence. Neither the report button nor the thumbs-up changes content.
- Show more has paired vertical chevrons. Show less restores the single review sentence.
- A circled check sits below the outgoing message. A circled information icon sits below the red failure.
- The attachment has a square preview beside two lines of text. The gray paragraph below wraps at the leading edge.
- The last example has green text, a green border and a pale green background.
- Check expanded details, hover text and the failure popup separately. Both captures show the resting state.

### Light · Links and buttons examples, Collapsible content, Tooltip, Popover, Rich content, Custom style

[![Light · Links and buttons examples, Collapsible content, Tooltip, Popover, Rich content, Custom style](../../../design/explorer-review/reference/light/09-bubble-page2.jpg)](../../../design/explorer-review/reference/light/09-bubble-page2.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Variants | Seven distinct messages appear in order from Primary to Ghost. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L68-L103) |
| Alignment | Incoming appears on the left above Outgoing on the right. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L106-L120) |
| Reactions | The thumbs-up stays at two and the sparkle stays at one. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L123-L153) |
| Group | Two left replies precede two right replies. The gap between pairs exceeds either internal gap. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L156-L188) |
| Links and buttons | The documentation link opens https://gpui-kit.com/. Open report leaves the content unchanged. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L191-L224) |
| Collapsible content | Expanding reveals the hidden details. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L227-L259) |
| Tooltip | The hint closes when the pointer leaves. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L262-L280) |
| Popover | The popup opens beside its reply. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L283-L309) |
| Rich content | Formatted content remains in reading order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L312-L340) |
| Custom style | Green text and a green outline appear on pale green. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L343-L356) |
