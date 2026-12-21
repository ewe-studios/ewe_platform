# Popover — Gallery acceptance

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

<!-- kit-reference-start -->
## Kit reference for Popover

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Loaded results replace the open submenu placeholder](#scenario-reference-1).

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

[See the scenarios for Popover placement keeps the panel and its pointer tied to the trigger](#scenario-reference-2).

Keep three buttons in each outer row. Leave the middle space between LeftCenter and RightCenter empty.
The TopCenter panel measures about 146 points across. Its center lies at point 364.

![Arrow starts clear above eight positions.](../../../design/explorer-review/reference/states/52-popover-end.jpg)

![The panel crosses the left pane edge.](../../../design/explorer-review/reference/states/52-popover-without.jpg)

![The panel starts against the right pane edge.](../../../design/explorer-review/reference/states/52-popover-with.jpg)

![The upper pointer connects the centered panel to TopCenter.](../../../design/explorer-review/reference/states/52-popover-top.jpg)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Popover in the component gallery

  Rule: Only Default Open displays “This popover is open by default when first rendered.”

    Scenario: Open Popover
      Given I have the component gallery open
      When I open Popover
      Then only Default Open displays “This popover is open by default when first rendered.”
      And Popover sits left of Default Open without a Close button
      And at 1141 by 1399 the rounded white surface measures 402 by 50 pixels inside the outer ring
      And its left edge aligns with Default Open four pixels below the button
      And Escape removes the message and reopening restores it once without the greeting
      And Form, List, Right click, Custom style, Async submenu, Boundary and Anchor have separate triggers

  Rule: The 400 pixel panel reads “Hello, this is a Popover.” above a horizontal divider

    Scenario: Open the default trigger
      Given the regular popover is closed
      When I open the default trigger
      Then the 400 pixel panel reads “Hello, this is a Popover.” above a horizontal divider
      And below it I read “You can put any content here, including text,buttons, forms, and more.”

  Rule: “This is a form container.” precedes “Click submit to dismiss the popover.”

    Scenario: Choose Popup Form
      Given the form is closed
      When I choose Popup Form
      Then “This is a form container.” precedes “Click submit to dismiss the popover.”
      And the input has focus above the primary Submit button
      And Escape keeps my draft without submission when I reopen the form

  Rule: The form closes and focus returns to its trigger

    Scenario: Choose Submit
      Given the form is open
      When I choose Submit
      Then the form closes and focus returns to its trigger

  Rule: Later numbered items appear without moving the page behind it

    Scenario: Scroll inside its items
      Given Popup List is open
      When I scroll inside its items
      Then later numbered items appear without moving the page behind it

  Rule: The panel opens below the trigger with their left edges aligned when space permits

    Scenario: Right-click Right Click Popover
      Given the secondary trigger is visible
      When I right-click Right Click Popover
      Then the panel opens below the trigger with their left edges aligned when space permits
      And “Hello, this is a Popover on the Bottom Right.” precedes a divider and Dismiss
      And a primary click on the closed trigger does not open it

  Rule: The panel closes and “You have clicked dismiss via DismissEvent.” appears once

    Scenario: Choose Dismiss
      Given the secondary panel is open
      When I choose Dismiss
      Then the panel closes and “You have clicked dismiss via DismissEvent.” appears once

  Rule: I read “A styled Popover with custom background and text color.”

    Scenario: Choose Style Popover
      Given the custom trigger is visible
      When I choose Style Popover
      Then I read “A styled Popover with custom background and text color.”
      And the panel uses primary fill, primary foreground, half the theme radius and shadow_2xl

  Rule: Loading... rejects activation until one second after the parent opens

    Scenario: Enter Async Submenu
      Given Async Menu has just opened with Copy, a separator and Async Submenu in order
      When I enter Async Submenu
      Then Loading... rejects activation until one second after the parent opens

  Rule: Loaded Item 1, Loaded Item 2 and Loaded Item 3 appear immediately in order

    Scenario: Enter the submenu after the delay
      Given Async Menu has been open for two seconds
      When I enter Async Submenu
      Then Loaded Item 1, Loaded Item 2 and Loaded Item 3 appear immediately in order
      And no loading line appears

  Rule: “You have clicked copy” appears below the trigger

    Scenario: Choose Copy in Async Menu
      Given Async Menu shows Copy above a divider and Async Submenu below it
      When I choose Copy
      Then “You have clicked copy” appears below the trigger

  Rule: The panel reads “Opens leftward from the trigger, wider than the room.” inside all four pane edges

    Scenario: Choose Open under With boundary
      Given the bounded trigger is near its pane edge
      When I choose Open under With boundary
      Then the panel reads “Opens leftward from the trigger, wider than the room.” inside all four pane edges

  Rule: Choose Open under Without. The same panel extends left of the pane but stays inside the window

    Scenario: Choose Open under Without
      Given the unbounded example is near the pane edge
      When I choose Open under Without
      Then the same panel extends left of the pane but stays inside the window

  Rule: The panel points back to the chosen edge of the trigger

    Scenario: Choose an anchor
      Given Arrow is enabled
      When I choose an anchor
      Then the panel points back to the chosen edge of the trigger

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Show focused content beside a trigger. |
        | Default | Display lightweight contextual content. |
        | Form | Keep focus and controlled open state around a form. |
        | List | Place a scrollable selection list in the popover. |
        | Right click | Open from the secondary mouse button. |
        | Custom style | Customize appearance, radius, and shadow. |
        | Async submenu | Rebuild submenu content after asynchronous loading. |
        | Boundary | Keep a popover inside the pane its trigger sits in, not just the window. |
        | Anchor | Position content from each edge of the trigger. |

  Rule: Exactly Item 0 through Item 9 appear in ascending order

    Scenario: Read its entire list
      Given the List popover is open
      When I read its entire list
      Then exactly Item 0 through Item 9 appear in ascending order
      And typing 7 keeps all ten rows and search focus

  Rule: The popover closes without a selected item report

    Scenario: Choose Item 7
      Given Item 7 is visible
      When I choose Item 7
      Then the popover closes without a selected item report

  Rule: Loaded Item 1, Loaded Item 2 and Loaded Item 3 replace Loading... in order

    Scenario: Wait one second
      Given I enter Async Submenu immediately after opening Async Menu
      When I wait one second
      Then Loaded Item 1, Loaded Item 2 and Loaded Item 3 replace Loading... in order

  Rule: The feedback reads You have clicked info: 2

    Scenario: Choose Loaded Item 2
      Given the async submenu is ready
      When I choose Loaded Item 2
      Then the feedback reads You have clicked info: 2

  Rule: TopLeft, TopCenter and TopRight form the first row

    Scenario: Read the anchor positions
      Given Anchor is visible
      When I inspect the three rows of triggers
      Then TopLeft, TopCenter and TopRight form the first row
      And LeftCenter and RightCenter sit at opposite ends of the second row
      And BottomLeft, BottomCenter and BottomRight form the third row

  Rule: The panel reads “Popover content” without a pointer

    Scenario: Open an anchor without an arrow
      Given Arrow is off
      When I choose TopCenter
      Then the panel reads “Popover content” without a pointer

  Rule: The panel appears below Open at about 372 points from the window left

    Scenario: Keep the open panel inside the right pane
      Given the window measures 728 by 881 points with the sidebar hidden
      And the Boundary panes have equal widths and a 16 point gap
      When I choose Open under With boundary
      Then the panel appears below Open at about 372 points from the window left
      And the first line reads “Opens leftward from the”
      And the second line reads “trigger, wider than the room.”
      And the panel stays inside the right pane

  Rule: The panel appears below Open about 7 points from the window left

    Scenario: Allow the left panel to cross the pane edge
      Given the window measures 728 by 881 points with the sidebar hidden
      When I choose Open under Without
      Then the panel appears below Open about 7 points from the window left
      And its left edge crosses the pane border
      And the message wraps after “the” and remains fully visible

  Rule: The panel shows “Popover content” below the button

    Scenario: Point up from below TopCenter
      Given the window measures 728 by 881 points with the sidebar hidden
      And Arrow is on
      When I choose TopCenter
      Then the panel shows “Popover content” below the button
      And the panel measures about 146 points across
      And the triangle points up at the button center about 364 points from the window left
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – Loaded results replace the open submenu placeholder

```gherkin
Rule: Loaded results replace the open submenu placeholder
Scenario: Replace the loading row in the open submenu
  Given I open Async Menu and enter its submenu immediately
  When the one-second delay ends
  Then Loaded Item 1, Loaded Item 2 and Loaded Item 3 replace "Loading..." in order
  And I can choose a row without reopening the menu
```

<a id="scenario-reference-2"></a>

### Kit reference – Popover placement keeps the panel and its pointer tied to the trigger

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

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
