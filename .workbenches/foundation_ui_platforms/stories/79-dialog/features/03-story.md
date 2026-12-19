# Dialog — Gallery acceptance

## Context

Kit registers `DialogStory` for this component. Use the four Kit captures for the nine sections and desktop focus check. These scenarios describe proposed Foundation outcomes.

## Actions

Open Other Dialog placed a second dialog above the first. I press Escape. Check that only Other Dialog closes and the first dialog remains.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I press Escape. Only Other Dialog closes and the first dialog remains.
- L2. When I press Escape with keyboard dismissal disabled, the form stays open and Cancel remains available.

## Invariants

- I1. Only the top dialog can accept dismissal.

<!-- kit-reference-start -->
## Kit reference for Dialog

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/dialog_story.rs`.

Page title — **Dialog**

Page description — “Present focused content above the current view.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Compose form controls and footer actions. |
| Without title | Render content without a heading. |
| Custom actions | Replace the default footer actions. |
| Scrollable | Keep long content inside a fixed dialog size. |
| Data table | Embed a full interactive component. |
| Padding | Control spacing around dialog content. |
| Custom style | Customize color, radius, and foreground. |
| Custom content | Compose header, body, and footer explicitly. |
| Selectable text | Embed selectable rich text. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[TriangleAlert](../../../design/kit-icons/triangle-alert.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/triangle-alert.svg" width="24" height="24" alt="TriangleAlert"> | TriangleAlert | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/23-dialog.jpg](../../../design/explorer-review/reference/light/23-dialog.jpg) | 1141 × 1399 | 251, 316, 416, 481, 581, 646, 746, 811, 911, 976, 1076, 1141, 1241, 1306 |
| [light/23-dialog-page2.jpg](../../../design/explorer-review/reference/light/23-dialog-page2.jpg) | 1141 × 1399 | 196, 296, 361, 461, 526, 626, 691, 791, 856, 956, 1021, 1121, 1186 |
| [dark/23-dialog.jpg](../../../design/explorer-review/reference/dark/23-dialog.jpg) | 1141 × 1399 | 251, 316, 416, 481, 581, 646, 746, 811, 911, 976, 1076, 1141, 1241, 1306 |
| [dark/23-dialog-open.jpg](../../../design/explorer-review/reference/dark/23-dialog-open.jpg) | 1141 × 1399 | 481, 581, 646, 746, 811, 911, 976, 1076, 1141, 1241, 1306 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 23-dialog](../../../design/explorer-review/reference/light/23-dialog.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Dialog | 272 | 61 | 67 | 23 |
| Present focused content above the current view. | 272 | 100 | 348 | 12 |
| Options | 1066 | 158 | 49 | 14 |
| Default | 272 | 204 | 51 | 12 |
| Compose form controls and footer actions. | 272 | 227 | 237 | 11 |
| Open Dialog | 659 | 278 | 78 | 14 |
| Custom actions | 272 | 369 | 112 | 12 |
| Custom Buttons | 647 | 444 | 103 | 10 |
| Scrollable | 272 | 534 | 70 | 12 |
| Keep long content inside a fixed dialog size. | 272 | 557 | 243 | 11 |
| Scrollable Dialog | 644 | 608 | 106 | 14 |
| Data table | 272 | 699 | 73 | 12 |
| Embed a full interactive component. | 272 | 722 | 199 | 11 |
| Table Dialog | 658 | 773 | 78 | 14 |
| Without title | 272 | 864 | 87 | 12 |
| Render content without a heading. | 272 | 887 | 189 | 11 |
| Dialog without Title | 636 | 938 | 123 | 14 |
| Padding | 272 | 1029 | 57 | 15 |
| Control spacing around dialog content. | 272 | 1052 | 215 | 11 |
| Custom Paddings | 642 | 1103 | 112 | 14 |
| Custom style | 272 | 1194 | 93 | 15 |
| Customize color, radius, and foreground. | 272 | 1217 | 224 | 11 |
| Custom Dialog Style | 633 | 1268 | 129 | 14 |

[Light · 23-dialog-page2](../../../design/explorer-review/reference/light/23-dialog-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Dialog | 272 | 61 | 67 | 23 |
| Present focused content above the current view. | 272 | 99 | 348 | 13 |
| Scrollable Dialog | 644 | 158 | 106 | 14 |
| Data table | 272 | 249 | 73 | 12 |
| Embed a full interactive component. | 272 | 272 | 199 | 11 |
| Table Dialog | 658 | 323 | 78 | 14 |
| Without title | 272 | 413 | 87 | 13 |
| Render content without a heading. | 272 | 437 | 193 | 11 |
| Dialog without Title | 636 | 488 | 123 | 14 |
| Padding | 272 | 579 | 57 | 15 |
| Control spacing around dialog content. | 272 | 602 | 215 | 11 |
| Custom Paddings | 642 | 653 | 112 | 14 |
| Custom style | 272 | 744 | 93 | 15 |
| Customize color, radius, and foreground. | 272 | 767 | 225 | 11 |
| Custom Dialog Style | 633 | 818 | 129 | 14 |
| Custom content | 272 | 909 | 115 | 12 |
| Compose header, body, and footer explicitly. | 272 | 932 | 247 | 11 |
| Custom Width (400px) | 625 | 983 | 145 | 14 |
| Selectable text | 272 | 1074 | 106 | 12 |
| Embed selectable rich text. | 272 | 1097 | 149 | 9 |
| TextView Dialog | 646 | 1148 | 102 | 14 |
| Focus return check | 520 | 1254 | 139 | 13 |
| Run Action | 797 | 1319 | 68 | 11 |

[Dark · 23-dialog](../../../design/explorer-review/reference/dark/23-dialog.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Dialog | 272 | 61 | 67 | 22 |
| Present focused content above the current view. | 272 | 100 | 348 | 12 |
| Options | 1066 | 158 | 49 | 14 |
| Default | 272 | 204 | 51 | 12 |
| Compose form controls and footer actions. | 272 | 227 | 237 | 11 |
| Open Dialog | 659 | 278 | 78 | 14 |
| Custom actions | 272 | 369 | 112 | 12 |
| Replace the default footer actions. | 272 | 392 | 190 | 11 |
| Custom Buttons | 647 | 443 | 103 | 11 |
| Scrollable | 272 | 534 | 70 | 12 |
| Keep long content inside a fixed dialog size. | 272 | 557 | 242 | 11 |
| Scrollable Dialog | 644 | 608 | 107 | 14 |
| Data table | 272 | 699 | 73 | 12 |
| Embed a full interactive component. | 272 | 722 | 199 | 11 |
| Table Dialog | 658 | 773 | 79 | 14 |
| Without title | 272 | 864 | 87 | 12 |
| Dialog without Title | 636 | 938 | 123 | 14 |
| Padding | 272 | 1029 | 57 | 15 |
| Control spacing around dialog content. | 272 | 1052 | 215 | 11 |
| Custom Paddings | 642 | 1103 | 112 | 14 |
| Custom style | 272 | 1194 | 93 | 15 |
| Customize color, radius, and foreground. | 272 | 1217 | 224 | 11 |
| Custom Dialog Style | 633 | 1268 | 130 | 14 |

[Dark · 23-dialog-open](../../../design/explorer-review/reference/dark/23-dialog-open.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Dialog | 272 | 61 | 67 | 22 |
| Present focused content above the current view. | 272 | 100 | 346 | 12 |
| Options | 1066 | 158 | 49 | 14 |
| Basic Dialog | 365 | 160 | 91 | 16 |
| Default | 272 | 204 | 51 | 12 |
| This is a dialog dialog, you can put anything here. | 364 | 230 | 356 | 16 |
| Date of Birth | 376 | 360 | 80 | 11 |
| Custom ac | 272 | 369 | 75 | 12 |
| Replace the d | 272 | 392 | 75 | 9 |
| Open Other Dialog | 376 | 424 | 118 | 14 |
| Scrollable | 272 | 534 | 70 | 12 |
| Keep long content inside a fixed dialog size. | 272 | 557 | 242 | 11 |
| Scrollable Dialog | 644 | 608 | 106 | 14 |
| Data table | 272 | 699 | 72 | 12 |
| Embed a full interactive component. | 272 | 722 | 198 | 9 |
| Table Dialog | 658 | 773 | 78 | 14 |
| Without title | 272 | 864 | 87 | 12 |
| Render content without a heading. | 272 | 877 | 189 | 28 |
| Dialog without Title | 636 | 938 | 123 | 14 |
| Padding | 272 | 1029 | 57 | 15 |
| Control spacing around dialog content. | 272 | 1052 | 215 | 11 |
| Custom Paddings | 642 | 1103 | 112 | 14 |
| Custom style | 272 | 1194 | 93 | 15 |
| Customize color, radius, and foreground. | 272 | 1217 | 224 | 11 |
| Custom Dialog Style | 633 | 1268 | 129 | 14 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `escape` | Cancel | Shared | `base/src/dialog.rs#L96` |
| `enter` | Confirm | Shared | `base/src/dialog.rs#L97` |

### Return from a nested dialog

Open Dialog presents Basic Dialog with Date of Birth. Open Other Dialog creates a second surface above it.

[See the scenarios for Closing the nested dialog restores its parent](#scenario-reference-1).

### Open Dialog from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/23-dialog.jpg)

The desktop sidebar places **Dialog** at position 23, counting Introduction as the first page.
The filter `dialog` returns AlertDialog, Dialog in that order. Initially it opens AlertDialog.

[See the scenarios for The exact Dialog title opens dialog examples](#scenario-reference-2).

### Open and dismiss the dialog

The default dialog slides down as the surface becomes opaque. Allow 250 milliseconds in either direction.
The default top offset is one tenth of the viewport height unless the example supplies another position.
Reversing the transition keeps the same movement curve. Reduced motion removes the transition.
An explicit entrance of None has no movement. Other animated entrances use the normal 180-millisecond theme duration.

Kit sources under `crates` — `component/src/dialog/dialog.rs`, `component/src/root.rs`.

### Live Kit observation on Mac

Options precedes Open Dialog, Custom Buttons, Scrollable Dialog, Table Dialog, Dialog without Title and Custom Paddings.
Custom Dialog Style, Custom Width (400px) and TextView Dialog follow. The final text field says “Type before opening a dialog” before Run Action.

### Symbols by state

Use [Close](../../../design/kit-icons/close.svg) where the example includes a close button. Omit the icon and its target when the example hides that button.

Kit source under `crates/component/src` — `dialog/dialog.rs`.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Empty name field | Your Name |
| Focus return, instruction | Type here, then open and close any dialog. |
| Focus return, pointer hint | Verify actions still dispatch after a dialog closes. |
| Scrollable, title | Dialog with scrollbar |
| Data table, title | Dialog with Table |
| Data table, description | This is a dialog contains a table component. |
| Padding, title | Custom Dialog Title |
| Custom style, body | This is a custom dialog content. |
| Custom content, body | This dialog has a custom width of 400px. |


### Restart prompt results

The footer places the outlined Later action before the primary Restart Now action.
Restart Now shows “You have pressed restart.” Later shows “You have pressed later.”
These notifications identify the choice. The example does not restart the computer.


### Choose how a dialog opens

Options starts with Overlay, Close on overlay click, Close button and Keyboard checked.
Entrance offers Slide down, Fade, Fade and slide, then No animation.
Kit `dialog/entrance.rs` starts with Slide down. The surface moves from the top of the window while becoming visible.

[See the scenarios for Dialog entrance motion preserves the final position](#scenario-reference-3).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Dialog in the component gallery

  Rule: Default, Custom actions, Scrollable, Data table and Without title appear in order

    Scenario: Open Dialog
      Given I have the component gallery open
      When I open Dialog
      Then Default, Custom actions, Scrollable, Data table and Without title appear in order
      And Padding, Custom style, Custom content and Selectable text follow
      And on desktop Focus return check and Run Action come last

  Rule: Basic Dialog shows Your Name, Please select, Date of Birth, Open Other Dialog, Cancel and Confirm

    Scenario: Choose Open Dialog
      Given the name, selection and birth date are empty
      When I choose Open Dialog
      Then Basic Dialog shows Your Name, Please select, Date of Birth, Open Other Dialog, Cancel and Confirm

  Rule: Other Dialog appears above the original with “This is another dialog.”

    Scenario: Choose Open Other Dialog
      Given Basic Dialog is open
      When I choose Open Other Dialog
      Then Other Dialog appears above the original with “This is another dialog.”

  Rule: The original form returns with the entered name and date intact

    Scenario: Close the top dialog
      Given Other Dialog is open
      When I close the top dialog
      Then the original form returns with the entered name and date intact

  Rule: The dialog closes with “You have pressed confirm.”

    Scenario: Choose Confirm
      Given I enter “ada” and set the date to 2000-01-01
      When I choose Confirm
      Then the dialog closes with “You have pressed confirm.”
      And the story saves “Hello, ada, date: ” followed by the formatted date without displaying the greeting

  Rule: Focus returns and the draft still reads “keep me”

    Scenario: Close the dialog
      Given the focus field contains “keep me” and its dialog is open
      When I close the dialog
      Then focus returns and the draft still reads “keep me”

  Rule: The feedback reads “You have clicked the TestAction.”

    Scenario: Choose Run Action
      Given the empty field shows “Type before opening a dialog” before opening and after Cancel
      And Run Action shows “Verify actions still dispatch after a dialog closes.” on hover both times
      When I choose Run Action
      Then the feedback reads “You have clicked the TestAction.”

  Rule: No heading or footer appears

    Scenario: Choose Dialog without Title
      Given Without title is visible
      When I choose Dialog without Title
      Then no heading or footer appears
      And the body reads “This is a dialog without title, you can use it when the title is not necessary.”

  Rule: The feedback reads “You have pressed later.”

    Scenario: Choose Later
      Given Custom Buttons shows TriangleAlert above “Update successful, we need to restart the application.”
      And Later and Restart Now appear in that order
      When I choose Later
      Then the feedback reads “You have pressed later.”

  Rule: The feedback reads “You have pressed restart.”

    Scenario: Choose Restart Now
      Given Custom Buttons shows TriangleAlert above “Update successful, we need to restart the application.”
      And Later and Restart Now appear in that order
      When I choose Restart Now
      Then the feedback reads “You have pressed restart.”

  Rule: The Kit readme scrolls inside the 720 by 600 pixel dialog

    Scenario: Scroll its long text
      Given Dialog with scrollbar is open
      When I scroll its long text
      Then the Kit readme scrolls inside the 720 by 600 pixel dialog
      And Cancel and Confirm remain reachable without moving the gallery

  Rule: Dialog with Table requests 800 by 600 pixels and shows 200 records

    Scenario: Choose Table Dialog
      Given the example list is visible
      When I choose Table Dialog
      Then Dialog with Table requests 800 by 600 pixels and shows 200 records
      And the first and last records match
        | ID | Name | Email | Role | Status |
        | 0 | User 0 | user-0@mail.com | User | Active |
        | 199 | User 199 | user-199@mail.com | User | Active |

  Rule: Custom Width measures 400 pixels and shows “This dialog has a custom width of 400px.”

    Scenario: Open Custom Width (400px)
      Given the custom width example is visible
      When I open Custom Width (400px)
      Then Custom Width measures 400 pixels and shows “This dialog has a custom width of 400px.”
      And Cancel and Done have equal widths

  Rule: Only the first seven characters “This is” are highlighted

    Scenario: Select part of a paragraph
      Given TextView Dialog shows “This is a dialog with a selectable TextView in it. This text should be selectable.”
      And the paragraph has no selection
      And the clipboard contains “before”
      When I drag from the start of the paragraph to the gap between “This is” and the following space
      Then only the first seven characters “This is” are highlighted
      And the following space and the rest of the paragraph remain unselected
      And neither the heading nor the footer is highlighted
      And the clipboard still contains “before”

  Rule: The clipboard contains exactly “This is” without a trailing space or newline

    Scenario: Copy the selected paragraph prefix
      Given TextView Dialog shows “This is a dialog with a selectable TextView in it. This text should be selectable.”
      And only the first seven characters “This is” are highlighted
      And the clipboard contains “before”
      When I press Command+C
      Then the clipboard contains exactly “This is” without a trailing space or newline
      And only “This is” remains highlighted in the open dialog

  Rule: Click outside the dialog. Basic Dialog stays open with Cancel available and no confirmation

    Scenario: Click outside the dialog
      Given Close on overlay click is disabled
      When I click outside the dialog
      Then Basic Dialog stays open with Cancel available and no confirmation

  Rule: Press Escape. Basic Dialog stays open with Cancel available and no confirmation

    Scenario: Press Escape
      Given Keyboard dismissal is disabled
      When I press Escape
      Then Basic Dialog stays open with Cancel available and no confirmation

  Rule: Slide down, Fade, Fade and slide and No animation are separate choices

    Scenario: Read Entrance
      Given the Options menu is open
      When I read Entrance
      Then Slide down, Fade, Fade and slide and No animation are separate choices

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Present focused content above the current view. |
        | Default | Compose form controls and footer actions. |
        | Custom actions | Replace the default footer actions. |
        | Scrollable | Keep long content inside a fixed dialog size. |
        | Data table | Embed a full interactive component. |
        | Without title | Render content without a heading. |
        | Padding | Control spacing around dialog content. |
        | Custom style | Customize color, radius, and foreground. |
        | Custom content | Compose header, body, and footer explicitly. |
        | Selectable text | Embed selectable rich text. |

  Rule: The heading reads Custom Dialog Title

    Scenario: Open Custom Paddings
      Given Padding is visible
      When I choose Custom Paddings
      Then the heading reads Custom Dialog Title
      And the same inset separates all four edges from the content
      And the body reads
        """
        This is a custom dialog content, we can use paddings to control the layout and spacing within the dialog.
        """

  Rule: Custom Dialog Title appears above “This is a custom dialog content.”

    Scenario: Open Custom Dialog Style
      Given Custom style is visible
      When I choose Custom Dialog Style
      Then Custom Dialog Title appears above “This is a custom dialog content.”
      And the cyan surface uses the theme’s large corner radius and information foreground color

  Rule: Overlay, Close on overlay click, Close button and Keyboard are checked

    Scenario: Read Dialog Options
      Given the page has just opened
      When I read Dialog Options
      Then Overlay, Close on overlay click, Close button and Keyboard are checked
      And Entrance starts at Slide down

  Rule: The dialog closes and focus returns to its opener

    Scenario: Press Escape with Keyboard enabled
      Given Basic Dialog opens with the default settings
      When I press Escape with Keyboard enabled
      Then the dialog closes and focus returns to its opener

  Rule: The dialog closes without confirming

    Scenario: Click outside with Close on overlay click enabled
      Given Basic Dialog opens with the default overlay
      When I click outside with Close on overlay click enabled
      Then the dialog closes without confirming

  Rule: No close cross appears and Cancel and Confirm remain available

    Scenario: Open Basic Dialog without a close button
      Given the Close button setting is clear
      When I open Basic Dialog without a close button
      Then no close cross appears and Cancel and Confirm remain available

  Rule: The dialog appears at its final position without moving

    Scenario: Open the fading dialog
      Given the active entrance is Fade
      When I open the fading dialog
      Then the dialog appears at its final position without moving

  Rule: The dialog moves a short distance downward while fading in

    Scenario: Open the short sliding dialog
      Given the active entrance is Fade and slide
      When I open the short sliding dialog
      Then the dialog moves a short distance downward while fading in

  Rule: The complete dialog appears immediately without a slide or fade

    Scenario: Open the static dialog
      Given No animation is selected
      When I open the static dialog
      Then the complete dialog appears immediately without a slide or fade

  Rule: The saved greeting stays empty and the launcher regains focus

    Scenario: Cancel the basic form
      Given the form has an unsaved name
      When I cancel the basic form
      Then the saved greeting stays empty and the launcher regains focus
      And no confirmation appears

  Rule: Option 1, Option 2 and Option 3 appear in order

    Scenario: Open the selection after Your Name
      Given Basic Dialog is open
      When I open the selection after Your Name
      Then Option 1, Option 2 and Option 3 appear in order
```

<!-- gallery-cases-end -->

```gherkin
Feature: Dialog — Gallery acceptance
  Rule: Only the top dialog can accept dismissal
    Scenario: Cancel a form without losing work
      Given Open Other Dialog placed a second dialog above the first
      When I press Escape
      Then only Other Dialog closes and the first dialog remains

    Scenario: The form blocks Escape
      Given the form blocks Escape
      When I press Escape with keyboard dismissal disabled
      Then the form stays open and Cancel remains available
```

<a id="scenario-reference-1"></a>

### Kit reference – Closing the nested dialog restores its parent

```gherkin
Rule: Closing the nested dialog restores its parent
Scenario: Return from a nested dialog
  Given Basic Dialog is open
  When I choose Open Other Dialog
  Then Other Dialog appears above Basic Dialog
  And the foreground message reads "This is another dialog."
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Dialog title opens dialog examples

```gherkin
Rule: The exact Dialog title opens dialog examples
Scenario: Choose Dialog among matching titles
  Given the sidebar search contains "dialog"
  When I choose the row named "Dialog"
  Then the highlighted row, heading and status name all read "Dialog"
  And the sidebar search still contains "dialog"
  And the body shows the Dialog example
```

<a id="scenario-reference-3"></a>

### Kit reference – Dialog entrance motion preserves the final position

```gherkin
Rule: Dialog entrance motion preserves the final position
Scenario: Open immediately with motion available
  Given I choose No animation under Entrance with motion enabled
  When I open Basic Dialog
  Then the first visible frame shows the full surface at its final position and opacity

Scenario: Keep the final position throughout a fade
  Given I choose Fade under Entrance with motion enabled
  When I open Basic Dialog
  Then the surface becomes visible at its final position without vertical travel

Scenario: Use a short entrance
  Given I choose Fade and slide under Entrance with motion enabled
  When I open Basic Dialog
  Then the surface starts just above its final position
  And its travel stays within the available space above the dialog
```

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default | The open Basic Dialog has a trailing Close control when enabled. Verify the dark open capture separately. |
| Custom actions | Custom Buttons opens a dialog with warning-colored TriangleAlert above the Later and Restart Now actions. |

### Light · Default, Custom actions, Scrollable, Data table, Without title, Padding, Custom style, Custom content heading

[![Light · Default, Custom actions, Scrollable, Data table, Without title, Padding, Custom style, Custom content heading](../../../design/explorer-review/reference/light/23-dialog.jpg)](../../../design/explorer-review/reference/light/23-dialog.jpg)

### Light · Scrollable trigger, Data table, Without title, Padding, Custom style, Custom content, Selectable text, Focus return check

[![Light · Scrollable trigger, Data table, Without title, Padding, Custom style, Custom content, Selectable text, Focus return check](../../../design/explorer-review/reference/light/23-dialog-page2.jpg)](../../../design/explorer-review/reference/light/23-dialog-page2.jpg)

### Dark · Basic Dialog open above Default through Custom content. The dialog obscures the middle rows.

[![Dark · Basic Dialog open above Default through Custom content. The dialog obscures the middle rows.](../../../design/explorer-review/reference/dark/23-dialog-open.jpg)](../../../design/explorer-review/reference/dark/23-dialog-open.jpg)

### Dark · Default, Custom actions, Scrollable, Data table, Without title, Padding, Custom style, Custom content heading

[![Dark · Default, Custom actions, Scrollable, Data table, Without title, Padding, Custom style, Custom content heading](../../../design/explorer-review/reference/dark/23-dialog.jpg)](../../../design/explorer-review/reference/dark/23-dialog.jpg)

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
| Default | Escape closes only the top dialog. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L172-L262) |
| Without title | Content starts without an empty heading. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L315-L332) |
| Custom actions | Later leaves the application running. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L339-L392) |
| Scrollable | The final line stays reachable inside the dialog. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L399-L428) |
| Data table | The table responds inside the panel. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L435-L465) |
| Padding | The custom inset separates content from the edge. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L469-L484) |
| Custom style | The custom foreground stays legible against the surface. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L488-L504) |
| Custom content | The narrow form keeps Cancel and Done visible. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L508-L556) |
| Selectable text | A selected passage copies without the footer text. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L562-L610) |

## Section measurements

[Compare each section with the original Kit images](../checks/04-acceptance/visuals.md).
Apply all 30 [gallery examples](#scenarios) in Local and signed Server modes.
Keep the greeting in story state. Confirm shows only “You have pressed confirm.”
Run Action shows “You have clicked the TestAction.” after dismissal.
