# AlertDialog — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for AlertDialog

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/alert_dialog_story.rs`.

Page title — **AlertDialog**

Page description — “Require a response before the user can continue.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Compose the header, message, and footer actions. |
| Imperative API | Open an alert directly from the window. |
| Icon | Add a visual cue above the title. |
| Destructive | Use a destructive action for irreversible choices. |
| Without title | Render content without a heading. |
| Custom footer | Replace the default action row. |
| Custom content | Style header and footer regions independently. |
| Keyboard | Disable keyboard dismissal when required. |
| Confirm mode | Provide standard OK and Cancel actions. |
| Prevent close | Callbacks can keep the dialog open. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Info](../../../design/kit-icons/info.svg) · [TriangleAlert](../../../design/kit-icons/triangle-alert.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/triangle-alert.svg" width="24" height="24" alt="TriangleAlert"> | TriangleAlert | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/04-alertdialog.jpg](../../../design/explorer-review/reference/light/04-alertdialog.jpg) | 1141 × 1399 | 203, 268, 368, 433, 533, 598, 698, 763, 863, 928, 1028, 1093, 1193, 1258, 1358 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 04-alertdialog](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| AlertDialog | 271 | 61 | 121 | 23 |
| Require a response before the user can continue. | 272 | 99 | 353 | 16 |
| Default | 272 | 156 | 51 | 12 |
| Compose the header, message, and footer actions. | 272 | 179 | 283 | 11 |
| Discard Draft | 656 | 230 | 84 | 11 |
| Imperative API | 272 | 321 | 103 | 15 |
| Open an alert directly from the window. | 272 | 344 | 218 | 11 |
| Delete File | 665 | 395 | 67 | 11 |
| Icon | 272 | 486 | 29 | 12 |
| Request Permission | 635 | 560 | 126 | 14 |
| Destructive | 272 | 650 | 82 | 13 |
| Use a destructive action for irreversible choices. | 272 | 674 | 268 | 9 |
| Without title | 272 | 816 | 87 | 12 |
| Render content without a heading. | 272 | 839 | 189 | 11 |
| Continue without Title | 628 | 890 | 140 | 11 |
| Custom footer | 272 | 981 | 103 | 12 |
| Replace the default action row. | 272 | 1004 | 170 | 11 |
| Show Session Expiry | 632 | 1055 | 132 | 14 |
| Custom content | 272 | 1146 | 115 | 12 |
| Style header and footer regions independently. | 272 | 1169 | 261 | 11 |
| Install Update | 654 | 1220 | 88 | 14 |
| Keyboard | 272 | 1311 | 67 | 15 |
| Disable keyboard dismissal when required. | 272 | 1334 | 235 | 11 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `escape` | Cancel | Shared | `base/src/dialog.rs#L96` |
| `enter` | Confirm | Shared | `base/src/dialog.rs#L97` |

### Keep editing after a discard request

Discard Draft opens “Discard unsaved changes?” above “Your edits since the last save will be permanently lost.”
Place the outlined Cancel action beside the destructive Discard action. Discard reports “Draft discarded”.

```gherkin
Rule: Canceling a discard request preserves the edit
Scenario: Keep editing after a discard request
  Given I open Discard Draft
  When I choose Cancel
  Then the prompt closes
  And I see "Continuing to edit"
```

### Open AlertDialog from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

The desktop sidebar places **AlertDialog** at position 4, counting Introduction as the first page.
The filter `dialog` returns AlertDialog, Dialog in that order. Initially it opens AlertDialog.

```gherkin
Rule: The exact AlertDialog title opens confirmation examples
Scenario: Choose AlertDialog among matching titles
  Given the sidebar search contains "dialog"
  When I choose the row named "AlertDialog"
  Then the highlighted row, heading and status name all read "AlertDialog"
  And the sidebar search still contains "dialog"
  And the body shows the AlertDialog example
```

### Open and dismiss the dialog

The default dialog slides down as the surface becomes opaque. Allow 250 milliseconds in either direction.
The default top offset is one tenth of the viewport height unless the example supplies another position.
Reversing the transition keeps the same movement curve. Reduced motion removes the transition.
An explicit entrance of None has no movement. Other animated entrances use the normal 180-millisecond theme duration.

Kit sources under `crates` — `component/src/dialog/dialog.rs`, `component/src/root.rs`.

### Live Kit observation on Mac

Ten launch actions appear in this order.

1. Discard Draft
2. Delete File
3. Request Permission
4. Delete Account
5. Continue without Title
6. Show Session Expiry
7. Install Update
8. Review Notice
9. Open Confirmation
10. Close During Sync

### Symbols by state

Use [Close](../../../design/kit-icons/close.svg) where the example includes a close button. Omit the icon and its target when the example hides that button.

Kit source under `crates/component/src` — `dialog/dialog.rs`.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Without title, body | Continue with this action? |
| Custom content, heading | Update Available |
| Keyboard, title | Important Notice |
| Confirm mode, title | Are you sure? |
| Prevent close, description | Your changes are still syncing. The dialog remains open until syncing finishes. |

The first prompt has no title. Important Notice blocks keyboard dismissal.
The sync message appears under “Sync in progress”. A close attempt keeps that dialog visible while syncing.


### Close During Sync

```gherkin
Rule: Sync actions report their result and keep the warning open
Scenario Outline: Keep the sync warning open
  Given I open Close During Sync
  And the heading reads "Sync in progress"
  When I choose "<action>"
  Then a notification reads "<message>"
  And the dialog stays open with both actions available

  Examples:
    | action | message                              |
    | Close  | Cannot close: Process still running |
    | Wait   | Waiting...                          |
```


### Results of dialog choices

| Dialog | Choice | Notification or result |
| --- | --- | --- |
| Delete File | Delete | File deleted |
| Network Permission Required | Allow | Thank you for allowing network access |
| Network Permission Required | Deny | Dismiss the request without the Allow result. |
| Delete Account | Delete | Your account has been deleted |
| Session Expired | Sign in | Redirecting to login... |
| Update Available | Later | Update postponed |
| Update Available | Update | Starting update... |
| Important Notice | Got It | Dismiss the notice. |

The permission request centers a warning triangle above the title.
Show Allow above Deny. Both actions span the footer width.
The account warning places Cancel beside Delete. The session footer offers only Sign in.
These are demonstration messages. The gallery does not change a real account or system permission.


### Distinguish the two final prompts

Open Confirmation shows “Are you sure?” above “Continue with this action?”.
Its footer shows Cancel before OK. Either choice closes this prompt.
Close During Sync opens a separate warning. Its footer shows Wait before Close.

### Keep the sync warning open

Center Review Notice, Open Confirmation and Close During Sync in separate rows.
At 728 points wide, the white dialog spans about 448 points. Its left edge sits near point 140.
The message wraps before “syncing finishes.” Keep the cross at the upper right.
Align the outlined Wait button and dark Close button at the lower right.
Show each notification above the dimmed page near the upper right. Keep the same dialog underneath.

```gherkin
Rule: Escape and the close button preserve the active sync warning
Scenario Outline: Reject dismissal during sync
  Given I open Close During Sync
  When I <action>
  Then “Sync in progress” stays visible
  And Wait and Close remain available

  Examples:
    | action                         |
    | press Escape                   |
    | choose the dialog corner cross |
```

The Kit example has no automatic completion event. Do not expect a timeout to release the warning.

![Four lower examples have separate centered actions.](../../../design/explorer-review/reference/states/04-alertdialog-end.jpg)

![The warning opens above the page.](../../../design/explorer-review/reference/states/04-alertdialog-sync.jpg)

![Wait shows Waiting... while the warning stays open.](../../../design/explorer-review/reference/states/04-alertdialog-wait.jpg)

![Close shows Cannot close: Process still running above the warning.](../../../design/explorer-review/reference/states/04-alertdialog-close.jpg)

<!-- kit-reference-end -->

## Context

Kit registers `AlertDialogStory` for this component. Compare all ten sections in order. These scenarios describe proposed Foundation outcomes.

## Actions

Discard Draft is open over my unsaved text. I choose Cancel. Check that the prompt closes without a discard action.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose Cancel. The prompt closes without a discard action.
- L2. When I choose Close while the action is blocked, Sync in progress stays open without closing the dialog.

## Invariants

- I1. A blocked choice never commits the destructive action.

## Scenarios

```gherkin
Feature: AlertDialog — Gallery acceptance
  Rule: A blocked choice never commits the destructive action
    Scenario: Keep control of a destructive choice
      Given Discard Draft is open over my unsaved text
      When I choose Cancel
      Then the prompt closes without a discard action

    Scenario: I open Close During Sync while synchronization continues
      Given I open Close During Sync while synchronization continues
      When I choose Close while the action is blocked
      Then Sync in progress stays open without closing the dialog
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Imperative API | Delete File opens a dialog with danger-colored Info. |
| Icon | A warning triangle appears above Network Permission Required. Allow sits above Deny. |

The first image ends at Keyboard. The lower controls and sync dialog appear in the local frames above.

### Light · Default, Imperative API, Icon, Destructive, Without title, Custom footer, Custom content, Keyboard heading and description

[![Light · Default, Imperative API, Icon, Destructive, Without title, Custom footer, Custom content, Keyboard heading and description](../../../design/explorer-review/reference/light/04-alertdialog.jpg)](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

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
| Default | Cancel preserves the draft. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L60-L98) |
| Imperative API | Delete File opens one confirmation. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L100-L121) |
| Icon | Request Permission offers Allow and Deny under the icon. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L122-L159) |
| Destructive | Delete Account distinguishes Delete from Cancel. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L161-L196) |
| Without title | The body remains readable without a heading. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L198-L208) |
| Custom footer | Session Expired offers Sign in. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L209-L234) |
| Custom content | Install Update offers Later and Update. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L235-L271) |
| Keyboard | Escape leaves Review Notice open. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L272-L287) |
| Confirm mode | Open Confirmation offers acceptance and cancellation. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L288-L299) |
| Prevent close | Close and Wait both leave Sync in progress open. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L300-L325) |

## Reference comparison

[Section measurements and open states](../checks/04-acceptance/visuals.md) · [Local Kit image](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Compare all ten sections in Local and signed Server modes. Use fresh state for each of the 40 tests.
The light image shows seven full groups and part of Keyboard. Use the lower frames for the last three groups and the sync warning.

The [case mapping](../checks/04-acceptance/check.md#case-mapping) separates the page description from the ten section descriptions.
Run all 40 tests per mode, even when the page description differs.
