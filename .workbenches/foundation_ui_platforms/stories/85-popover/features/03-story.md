# Popover — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Popover

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/popover_story.rs`.

Page title — **Popover**

Page description — “Show focused content beside a trigger.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Display lightweight contextual content. |
| Form | Keep focus and controlled open state around a form. |
| List | Place a scrollable selection list in the popover. |
| Right click | Open from the secondary mouse button. |
| Custom style | Customize appearance, radius, and shadow. |
| Async submenu | Rebuild submenu content after asynchronous loading. |
| Boundary | Keep a popover inside the pane its trigger sits in, not just the window. |
| Anchor | Position content from each edge of the trigger. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/52-popover.jpg](../../../design/explorer-review/reference/light/52-popover.jpg) | 1141 × 1399 | 203, 368, 433, 533, 598, 698, 763, 863, 928, 1028, 1093, 1193, 1210 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 52-popover](../../../design/explorer-review/reference/light/52-popover.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Popover | 272 | 62 | 88 | 21 |
| Show focused content beside a trigger. | 272 | 100 | 281 | 15 |
| Default | 272 | 156 | 51 | 12 |
| Display lightweight contextual content. | 272 | 179 | 215 | 11 |
| Default Open | 702 | 230 | 84 | 14 |
| Popover | 610 | 231 | 52 | 13 |
| This popover is open by default when first rendered. | 702 | 274 | 376 | 16 |
| Form | 272 | 321 | 36 | 12 |
| Keep focus and controlled open state around a form. | 272 | 344 | 292 | 11 |
| Popup Form | 659 | 396 | 77 | 13 |
| List | 272 | 486 | 25 | 12 |
| Place a scrollable selection list in the popover. | 272 | 509 | 257 | 11 |
| Popup List | 664 | 560 | 67 | 14 |
| Right click | 272 | 651 | 74 | 15 |
| Open from the secondary mouse button. | 272 | 674 | 224 | 11 |
| Right Click Popover | 635 | 725 | 125 | 14 |
| Custom style | 272 | 816 | 93 | 15 |
| Customize appearance, radius, and shadow. | 272 | 839 | 245 | 11 |
| Style Popover | 654 | 890 | 88 | 14 |
| Boundary | 272 | 1146 | 68 | 15 |
| Keep a popover inside the pane its trigger sits in, not just the window. | 272 | 1169 | 388 | 11 |
| Without | 302 | 1229 | 56 | 13 |
| With boundary | 720 | 1229 | 106 | 16 |
| Open | 311 | 1264 | 33 | 13 |
| Open | 729 | 1264 | 33 | 13 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `cmd-c` | Copy | macOS | `story/src/stories/popover_story.rs#L29` |
| `ctrl-c` | Copy | Other desktops | `story/src/stories/popover_story.rs#L31` |
| `cmd-v` | Paste | macOS | `story/src/stories/popover_story.rs#L33` |
| `ctrl-v` | Paste | Other desktops | `story/src/stories/popover_story.rs#L35` |
| `cmd-x` | Cut | macOS | `story/src/stories/popover_story.rs#L37` |
| `ctrl-x` | Cut | Other desktops | `story/src/stories/popover_story.rs#L39` |
| `cmd-shift-f` | Search All | macOS | `story/src/stories/popover_story.rs#L41` |
| `ctrl-shift-f` | Search All | Other desktops | `story/src/stories/popover_story.rs#L43` |
| `escape` | Cancel | Shared | `base/src/popover.rs#L20` |
| `enter` | Confirm | Shared | `base/src/popover.rs#L21` |
| `space` | Confirm | Shared | `base/src/popover.rs#L22` |
| `escape` | Cancel | Shared | `base/src/popover.rs#L23` |
| `enter` | No Action | Shared | `base/src/popover.rs#L27` |
| `space` | No Action | Shared | `base/src/popover.rs#L28` |

### Replace the loading row in the open submenu

Opening Async Menu starts a one-second delay. Keep the submenu attached to its parent while the rows change.

```gherkin
Rule: Loaded results replace the open submenu placeholder
Scenario: Replace the loading row in the open submenu
  Given I open Async Menu and enter its submenu immediately
  When the one-second delay ends
  Then Loaded Item 1, Loaded Item 2 and Loaded Item 3 replace "Loading..." in order
  And I can choose a row without reopening the menu
```

### Open Popover from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/52-popover.jpg)

The desktop sidebar places **Popover** at position 52, counting Introduction as the first page.
Searching for `popover` leaves only **Popover**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Popover, Default Open, Popup Form, Popup List, Right Click Popover, Style Popover and Async Menu precede two separate Open buttons.
Arrow starts off. The eight positions read TopLeft, TopCenter, TopRight, LeftCenter, RightCenter, BottomLeft, BottomCenter and BottomRight.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Form, description | This is a form container. |
| Form, instruction | Click submit to dismiss the popover. |
| Form, dismissal | Submit |
| Default, body | Hello, this is a Popover. |
| Right click, body | Hello, this is a Popover on the Bottom Right. |
| Custom style, body | A styled Popover with custom background and text color. |
| Boundary, body | Opens leftward from the trigger, wider than the room. |
| Anchor, body | Popover content |

Submit dismisses the form. Use the secondary mouse button for the Right click example.
The text describes the preferred direction. Available space determines the final position. See the two open panes below.


### Delayed menu and right-click results

Async Menu contains Copy, a separator and Async Submenu. The submenu starts with “Loading...”.
The one-second delay starts when Async Menu opens. Entering the submenu does not restart it.
After that delay, three choices replace the loading line. Copy stays above the divider in the parent menu.

| Choice | Message under the example |
| --- | --- |
| Copy | You have clicked copy |
| Loaded Item 1 | You have clicked info: 1 |
| Loaded Item 2 | You have clicked info: 2 |
| Loaded Item 3 | You have clicked info: 3 |

Open Right Click Popover with the secondary mouse button.
An 80-pixel primary Dismiss button sits below a separator.
Pressing it closes the popover and shows “You have clicked dismiss via DismissEvent.”


### Results when the Popover story receives a shortcut

The shortcut must reach the story. An editing field can consume a shortcut first.
Read the result below Async Menu. The submenu itself contains only the three loaded choices.

| Mac | Other desktops | Message |
| --- | --- | --- |
| Command+C | Control+C | You have clicked copy |
| Command+X | Control+X | You have clicked cut |
| Command+V | Control+V | You have clicked paste |
| Command+Shift+F | Control+Shift+F | You have clicked search all |


### Compare the two pane edges and the top arrow

Use a 728 by 881 point window with the sidebar hidden. Each point spans two pixels.
The equal panes have a 16 point gap. Each Open button sits below its own label.
The message wraps after “the” in both panels. The second line reads “trigger, wider than the room.”

```gherkin
Rule: Popover placement keeps the panel and its pointer tied to the trigger
Scenario Outline: Place the wide panel below Open
  Given I see the two Boundary panes at 728 points
  When I choose Open in "<pane>"
  Then the panel starts below the button
  And its left edge is near point <x> from the window left
  And the panel <result>

  Examples:
    | pane          | x   | result                       |
    | Without       | 7   | extends beyond its left pane |
    | With boundary | 372 | stays inside its right pane  |

Scenario: Show the upper pointer
  Given I select Arrow in Anchor
  When I choose TopCenter
  Then “Popover content” appears below TopCenter
  And a triangle points up at the center of the button
```

Keep three buttons in each outer row. Leave the middle space between LeftCenter and RightCenter empty.
The TopCenter panel measures about 146 points across. Its center lies at point 364.

![Arrow starts clear above eight positions.](../../../design/explorer-review/reference/states/52-popover-end.jpg)

![The panel crosses the left pane edge.](../../../design/explorer-review/reference/states/52-popover-without.jpg)

![The panel starts against the right pane edge.](../../../design/explorer-review/reference/states/52-popover-with.jpg)

![The upper pointer connects the centered panel to TopCenter.](../../../design/explorer-review/reference/states/52-popover-top.jpg)

<!-- kit-reference-end -->

## Context

Kit registers `PopoverStory` for this component. Use the [eight section checks](../checks/04-acceptance/visuals.md). These scenarios describe proposed Foundation outcomes.

## Actions

Popup Form contains an unsaved edit. I press Escape. Check that the form closes without submitting and Popup Form regains focus.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I press Escape. The form closes without submitting and Popup Form regains focus.
- L2. When I move focus outside before the form closes, the outside control keeps focus.

## Invariants

- I1. Dismissing the form cannot submit its data.

## Scenarios

```gherkin
Feature: Popover — Gallery acceptance
  Rule: Dismissing the form cannot submit its data
    Scenario: Close a temporary form
      Given Popup Form contains an unsaved edit
      When I press Escape
      Then the form closes without submitting and Popup Form regains focus

    Scenario: A form opens above another control
      Given a form opens above another control
      When I move focus outside before the form closes
      Then the outside control keeps focus
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Async submenu | Async Menu opens plain Copy and Async Submenu with a trailing ChevronRight in left-to-right layout. Open it to replace Loading... with Loaded Item 1 through Loaded Item 3. |
| Anchor | Arrow toggles the pointer on the popover surface. The trigger itself uses text. |

### Light · Default, Form, List, Right click, Custom style, Async submenu, Boundary (partial)

[![Light · Default, Form, List, Right click, Custom style, Async submenu, Boundary (partial)](../../../design/explorer-review/reference/light/52-popover.jpg)](../../../design/explorer-review/reference/light/52-popover.jpg)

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
| Default | Default Open starts visible. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L244-L269) |
| Form | Escape returns focus without submitting. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L272-L287) |
| List | The final list option remains reachable. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L290-L306) |
| Right click | A secondary click opens the panel and Dismiss closes it. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L309-L335) |
| Custom style | The custom radius and shadow surround the custom message. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L338-L353) |
| Async submenu | Three loaded choices replace Loading... one second after Async Menu opens. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L356-L394) |
| Boundary | Both Open triggers keep their panels reachable at both widths. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L397-L435) |
| Anchor | Each edge places the arrow toward its trigger. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L438-L479) |
