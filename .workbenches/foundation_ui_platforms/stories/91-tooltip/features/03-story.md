# Tooltip — Gallery acceptance

## Context

Kit registers `TooltipStory` for this component. Compare all nine sections in order. Scroll for the last action. These scenarios describe proposed Foundation outcomes.

## Actions

The tip on Remove me is visible. I remove its trigger. Check that the tip disappears and the next control can receive focus.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I remove its trigger. The tip disappears and the next control can receive focus.
- L2. When the removed trigger reaches its delayed opening time, no orphan hint appears.

## Invariants

- I1. A hint requires a live trigger.

<!-- kit-reference-start -->
## Kit reference for Tooltip

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/tooltip_story.rs`.

Page title — **Tooltip**

Page description — “Describe a control on hover.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Button | Prefer the left, bottom, or right side, with an optional keyboard shortcut hint. |
| Show delay | Override the delay per trigger. Moving between triggers switches without waiting again. |
| Checkbox | Tooltips work on selection controls. |
| Radio | Explain an individual radio option. |
| Switch | Add context without extending the visible label. |
| Toggle | Describe text and icon-only toggles. |
| Clipboard | Clarify the copy action. |
| Custom content | Build tooltip content with an action hint. |
| Removed trigger | Dismiss cleanly when the trigger leaves the view. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Heart](../../../design/kit-icons/heart.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/heart.svg" width="24" height="24" alt="Heart"> | Heart | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/82-tooltip.jpg](../../../design/explorer-review/reference/light/82-tooltip.jpg) | 1141 × 1399 | 203, 268, 356, 421, 509, 559, 647, 697, 785, 838, 926, 991, 1079, 1132, 1220, 1279, 1367 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 82-tooltip](../../../design/explorer-review/reference/light/82-tooltip.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Tooltip | 271 | 61 | 73 | 22 |
| Describe a control on hover. | 272 | 100 | 198 | 12 |
| Button | 272 | 156 | 47 | 12 |
| Prefer the left, bottom, or right side, with an optional keyboard shortcut hint. | 272 | 179 | 427 | 11 |
| Hover me | 740 | 231 | 60 | 10 |
| Show delay | 272 | 309 | 81 | 15 |
| Immediate | 588 | 383 | 66 | 11 |
| Default | 694 | 383 | 45 | 11 |
| Slow | 779 | 383 | 30 | 11 |
| Checkbox | 272 | 462 | 71 | 12 |
| Tooltips work on selection controls. | 272 | 485 | 195 | 11 |
| Radio | 272 | 600 | 39 | 12 |
| Explain an individual radio option. | 272 | 623 | 184 | 11 |
| Switch | 272 | 738 | 47 | 12 |
| Toggle | 272 | 879 | 47 | 15 |
| Describe text and icon-only toggles. | 272 | 902 | 200 | 11 |
| Clipboard | 272 | 1032 | 68 | 15 |
| Clarify the copy action. | 272 | 1055 | 125 | 11 |
| Custom content | 272 | 1173 | 115 | 12 |
| Build tooltip content with an action hint. | 272 | 1196 | 220 | 11 |
| Hover me | 664 | 1244 | 68 | 12 |
| Removed trigger | 272 | 1320 | 119 | 15 |
| Dismiss cleanly when the trigger leaves the view. | 272 | 1343 | 272 | 11 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `ctrl-shift-delete` | Info | Shared | `story/src/stories/tooltip_story.rs#L24` |

### Move between active hints

Immediate shows “Shows as soon as the pointer enters.” Default shows “Shows after the application default delay.”
Slow shows “Shows after 1 second.” Allow one second for a fresh pointer entry into Slow.

[See the scenarios for Moving between hint triggers updates the active tooltip](#scenario-reference-1).

### Open Tooltip from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/82-tooltip.jpg)

The desktop sidebar places **Tooltip** at position 82, counting Introduction as the first page.
Searching for `tooltip` leaves only **Tooltip**. Keep the heading and status name equal to the selected row.

### Time the first and subsequent hints

Default waits 500 milliseconds. The application allows a 300-millisecond interval for switching to another trigger without a fresh wait.
A fresh hint starts four pixels low. It moves up and fades in over 150 milliseconds.
A direct switch slides horizontally over 200 milliseconds. The box adjusts its width and height to the new message when necessary.

[See the scenarios for Leaving early cancels the pending tooltip](#scenario-reference-2).

Kit sources under `crates` — `base/src/tooltip.rs`, `component/src/tooltip.rs`.

### Live Kit observation on Mac

Search gives “This is a search Button.” Info gives “This is a tooltip with Action for display keybinding.”
Hover me gives “This tooltip prefers the right side.”
Immediate gives “Shows as soon as the pointer enters.” Default gives “Shows after the application default delay.”
Slow gives “Shows after 1 second.” Remember me, Radio with tooltip and the switch start on.
Bold and Toggle favorite start off. Copy gives “Copy to clipboard”.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Radio, pointer hint | This is a radio button |
| Switch, pointer hint | This is a switch |
| Toggle, pointer hint | Toggle bold |
| Removed trigger, pointer hint | Clicking this button removes the trigger. |


### Read the text trigger tooltip

The plain Hover me text has its own tooltip in Kit `tooltip_story.rs`.
Its exact sentence is “This is a default tooltip style by GPUI.”
Show the Info action shortcut for Control+Shift+Delete beside the text using the current platform’s key symbols.


### Remove and restore the tooltip trigger

At 728 points wide, the two buttons share the same center at point 364.
The pale red Remove me button measures about 96 points across. The neutral Restore button measures about 118 points.

[See the scenarios for A tooltip can return when its trigger is restored](#scenario-reference-3).

![Remove me sits below Hover me.](../../../design/explorer-review/reference/states/82-tooltip-end.jpg)

![The wider Restore button occupies the same center.](../../../design/explorer-review/reference/states/82-tooltip-removed.jpg)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Tooltip in the component gallery

  Rule: Tooltip has the description “Describe a control on hover.”

    Scenario: Open Tooltip
      Given I have the component gallery open
      When I open Tooltip
      Then Tooltip has the description “Describe a control on hover.”
      And Search, Info and Hover me occupy the first example
      And Immediate, Default and Slow show separate delay choices
      And Checkbox, Radio, Switch, Toggle, Clipboard, Custom content and Removed trigger follow

  Rule: Hover over Search. This is a search Button. appears on the preferred left side when space permits

    Scenario: Hover over Search
      Given the pointer is outside Search
      When I hover over Search
      Then This is a search Button. appears on the preferred left side when space permits

  Rule: The hint below Info reads “This is a tooltip with Action for display keybinding.”

    Scenario: Hover over Info
      Given Info is visible
      When I hover over Info
      Then the hint below Info reads “This is a tooltip with Action for display keybinding.”
      And the shortcut reads Control+Shift+Delete

  Rule: The hint opens on the right with “This tooltip prefers the right side.”

    Scenario: Hover over Hover me
      Given the right side has room
      When I hover over Hover me in Button
      Then the hint opens on the right with “This tooltip prefers the right side.”

  Rule: The tooltip immediately reads “Shows as soon as the pointer enters.”

    Scenario: Enter Immediate
      Given no other tooltip is open
      When I enter Immediate
      Then the tooltip immediately reads “Shows as soon as the pointer enters.”

  Rule: The slow hint remains hidden

    Scenario: Hover over Slow for less than one second
      Given no other tooltip is open
      When I hover over Slow for less than one second
      Then the slow hint remains hidden

  Rule: The hint reads “Shows after 1 second.”

    Scenario: Wait one second
      Given no hint is open and the pointer enters Slow
      When I wait one second
      Then the hint reads “Shows after 1 second.”

  Rule: Only “Shows after 1 second.” appears without waiting

    Scenario: Move directly to another tooltip trigger
      Given Immediate shows “Shows as soon as the pointer enters.”
      When I move directly to Slow
      Then only “Shows after 1 second.” appears without waiting

  Rule: The tooltip reads “This is a tooltip” and Remember me stays checked

    Scenario: Hover over the checkbox
      Given Remember me starts checked
      When I hover over the checkbox
      Then the tooltip reads “This is a tooltip” and Remember me stays checked

  Rule: The tooltip reads This is a radio button and the radio stays checked

    Scenario: Hover over the radio option
      Given the radio option is checked
      When I hover over the radio option
      Then the tooltip reads This is a radio button and the radio stays checked

  Rule: The tooltip reads This is a switch and the value stays unchanged

    Scenario: Hover over the switch
      Given the switch is visible
      When I hover over the switch
      Then the tooltip reads This is a switch and the value stays unchanged

  Rule: The tooltip reads Toggle bold

    Scenario: Hover over Bold
      Given Bold is visible
      When I hover over Bold
      Then the tooltip reads Toggle bold

  Rule: The tooltip reads Toggle favorite

    Scenario: Hover over the icon
      Given the outline Heart follows Bold
      When I hover over the icon
      Then the tooltip reads Toggle favorite

  Rule: The tooltip reads Copy to clipboard without copying the value

    Scenario: Hover over Copy
      Given Copy shows the overlapping sheets icon
      When I hover over Copy
      Then the tooltip reads Copy to clipboard without copying the value

  Rule: The trigger and hint disappear together and Restore button becomes available

    Scenario: Click Remove me
      Given the removal hint is open
      When I click Remove me
      Then the trigger and hint disappear together and Restore button becomes available

  Rule: Remove me returns without a stale tooltip

    Scenario: Choose Restore button
      Given the trigger is absent
      When I choose Restore button
      Then Remove me returns without a stale tooltip
      And Restore button disappears

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Describe a control on hover. |
        | Button | Prefer the left, bottom, or right side, with an optional keyboard shortcut hint. |
        | Show delay | Override the delay per trigger. Moving between triggers switches without waiting again. |
        | Checkbox | Tooltips work on selection controls. |
        | Radio | Explain an individual radio option. |
        | Switch | Add context without extending the visible label. |
        | Toggle | Describe text and icon-only toggles. |
        | Clipboard | Clarify the copy action. |
        | Custom content | Build tooltip content with an action hint. |
        | Removed trigger | Dismiss cleanly when the trigger leaves the view. |

  Rule: Remember me, Radio with tooltip and the switch all start checked

    Scenario: Read the controls before hovering
      Given the examples have just opened without a hint
      When I read the controls before hovering
      Then Remember me, Radio with tooltip and the switch all start checked
      And Check appears in the square and circle and the thumb sits on the right

  Rule: The tooltip reads “Shows after the application default delay.”

    Scenario: Read the default delay hint
      Given no hint is active
      When I hover over Default for the application delay
      Then the tooltip reads “Shows after the application default delay.”

  Rule: The hint reads “This is a default tooltip style by GPUI.”

    Scenario: Read the custom action hint
      Given Custom content is visible
      When I hover over Hover me in Custom content
      Then the hint reads “This is a default tooltip style by GPUI.”
      And the action shortcut is Control+Shift+Delete

  Rule: Read the removal warning. The hint reads “Clicking this button removes the trigger.”

    Scenario: Read the removal warning
      Given Removed trigger shows Remove me
      When I hover over Remove me
      Then the hint reads “Clicking this button removes the trigger.”

  Rule: A neutral Restore button measures about 118 points across

    Scenario: Replace the trigger without moving its center
      Given the window measures 728 by 881 points with the sidebar hidden
      And the pale red Remove me button measures about 96 points across
      When I choose Remove me
      Then a neutral Restore button measures about 118 points across
      And its center stays 364 points from the window left
      And it has no removal hint

  Rule: Read the hint again after restoration. The hint reads “Clicking this button removes the trigger.”

    Scenario: Read the hint again after restoration
      Given I restore Remove me with Restore button
      When I hover over the restored Remove me button
      Then the hint reads “Clicking this button removes the trigger.”
      And only one hint appears
```

<!-- gallery-cases-end -->

```gherkin
Feature: Tooltip — Gallery acceptance
  Rule: A hint requires a live trigger
    Scenario: Remove a hint with its control
      Given the tip on Remove me is visible
      When I remove its trigger
      Then the tip disappears and the next control can receive focus

    Scenario: I remove the trigger before its delay expires
      Given I remove the trigger before its delay expires
      When the removed trigger reaches its delayed opening time
      Then no orphan hint appears
```

<a id="scenario-reference-1"></a>

### Kit reference – Moving between hint triggers updates the active tooltip

```gherkin
Rule: Moving between hint triggers updates the active tooltip
Scenario: Move between active hints
  Given I can see the hint for Immediate
  When I move directly onto Slow
  Then the hint switches to "Shows after 1 second." without another delay
  And the previous hint disappears
```

<a id="scenario-reference-2"></a>

### Kit reference – Leaving early cancels the pending tooltip

```gherkin
Rule: Leaving early cancels the pending tooltip
Scenario: Leave before the initial delay
  Given no hint is open and the switching interval has ended
  When I pass over Default for 200 milliseconds and leave
  Then the hint stays hidden after the original half-second delay
```

<a id="scenario-reference-3"></a>

### Kit reference – A tooltip can return when its trigger is restored

```gherkin
Rule: A tooltip can return when its trigger is restored
Scenario: Remove the trigger
  Given Remove me offers “Clicking this button removes the trigger.”
  When I choose Remove me
  Then Restore button replaces it in the same row
  And the old hint disappears
  And Restore button has no removal hint

Scenario: Restore the original hint
  Given I see Restore button
  When I choose Restore button
  Then Remove me replaces it
  And the help text reads “Clicking this button removes the trigger.”
```

## Kit sections and images

[Visual measurements and review limits](../checks/04-acceptance/visuals.md)

Run all 21 linked scenarios in both modes. Start each case with fresh state.
The first Hover me is a button. The second is plain text with the Info shortcut.
The last group contains exactly one of Remove me and Restore button.
The light image ends before these buttons.

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Button, Checkbox, Radio and Switch | Search and Info are text buttons. Check appears inside the selected square and selected circle. The switch shows a round thumb. |
| Toggle and Clipboard | Heart follows Bold. Its tooltip reads Toggle favorite. Clipboard shows Copy with Copy to clipboard and briefly switches to Check after copying Hello, World!. |

### Light · Button, Show delay, Checkbox, Radio, Switch, Toggle, Clipboard, Custom content, Removed trigger (heading and description)

[![Light · Button, Show delay, Checkbox, Radio, Switch, Toggle, Clipboard, Custom content, Removed trigger (heading and description)](../../../design/explorer-review/reference/light/82-tooltip.jpg)](../../../design/explorer-review/reference/light/82-tooltip.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and in-process Server modes. Verify signed Server delivery and action counts separately.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Button | Info shows the binding while Search keeps its own hint. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L79-L103) |
| Show delay | Immediate opens on entry. Default uses application timing. Slow waits one second unless another hint is open. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L106-L124) |
| Checkbox | The hint leaves Remember me unchanged. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L127-L134) |
| Radio | The radio starts checked and stays checked. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L137-L144) |
| Switch | The switch state stays unchanged while reading. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L147-L153) |
| Toggle | The Bold hint does not toggle formatting. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L156-L167) |
| Clipboard | Showing the hint does not copy text. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L170-L176) |
| Custom content | Plain Hover me shows the custom sentence and the Info shortcut. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L179-L190) |
| Removed trigger | Removing the trigger closes its tip. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L193-L220) |
