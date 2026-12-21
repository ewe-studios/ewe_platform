# AlertDialog — Gallery acceptance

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

<!-- kit-reference-start -->
## Kit reference for AlertDialog

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Canceling a discard request preserves the edit](#scenario-reference-1).

### Open AlertDialog from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

The desktop sidebar places **AlertDialog** at position 4, counting Introduction as the first page.
The filter `dialog` returns AlertDialog, Dialog in that order. Initially it opens AlertDialog.

[See the scenarios for The exact AlertDialog title opens confirmation examples](#scenario-reference-2).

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

[See the scenarios for Sync actions report their result and keep the warning open](#scenario-reference-3).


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

[See the scenarios for Escape and the close button preserve the active sync warning](#scenario-reference-4).

The Kit example has no automatic completion event. Do not expect a timeout to release the warning.

![Four lower examples have separate centered actions.](../../../design/explorer-review/reference/states/04-alertdialog-end.jpg)

![The warning opens above the page.](../../../design/explorer-review/reference/states/04-alertdialog-sync.jpg)

![Wait shows Waiting... while the warning stays open.](../../../design/explorer-review/reference/states/04-alertdialog-wait.jpg)

![Close shows Cannot close: Process still running above the warning.](../../../design/explorer-review/reference/states/04-alertdialog-close.jpg)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: AlertDialog in the component gallery

  Rule: The triggers in order are Discard Draft, Delete File, Request Permission, Delete Account and Continue without Title

    Scenario: Open AlertDialog
      Given I have the component gallery open
      When I open AlertDialog
      Then the triggers in order are Discard Draft, Delete File, Request Permission, Delete Account and Continue without Title
      And the lower examples offer Show Session Expiry, Install Update, Review Notice, Open Confirmation and Close During Sync

  Rule: The dialog asks “Discard unsaved changes?” above “Your edits since the last save will be permanently lost.”

    Scenario: Choose Discard Draft
      Given Default is visible
      When I choose Discard Draft
      Then the dialog asks “Discard unsaved changes?” above “Your edits since the last save will be permanently lost.”
      And Cancel and Discard are available

  Rule: The dialog closes with Continuing to edit

    Scenario: Choose Cancel
      Given the discard question is open
      When I choose Cancel
      Then the dialog closes with Continuing to edit

  Rule: The dialog closes with Draft discarded

    Scenario: Choose Discard
      Given the discard question is open
      When I choose Discard
      Then the dialog closes with Draft discarded

  Rule: The prompt closes with File deleted

    Scenario: Confirm Delete
      Given the delete file prompt is open
      When I confirm Delete
      Then the prompt closes with File deleted

  Rule: A warning triangle appears above Network Permission Required with Allow and Deny actions

    Scenario: Choose Request Permission
      Given the permission example is visible
      When I choose Request Permission
      Then a warning triangle appears above Network Permission Required with Allow and Deny actions

  Rule: The permission dialog closes and the feedback reads “Thank you for allowing network access”

    Scenario: Choose Allow
      Given the permission question is open
      When I choose Allow
      Then the permission dialog closes and the feedback reads “Thank you for allowing network access”

  Rule: The question closes without the permission success message

    Scenario: Choose Deny
      Given the permission question is open
      When I choose Deny
      Then the question closes without the permission success message

  Rule: The account dialog closes and the feedback reads Your account has been deleted

    Scenario: Confirm account deletion
      Given the destructive prompt is open
      When I confirm account deletion
      Then the account dialog closes and the feedback reads Your account has been deleted

  Rule: The dialog asks Continue with this action? without a heading

    Scenario: Choose Continue without Title
      Given the untitled example is visible
      When I choose Continue without Title
      Then the dialog asks Continue with this action? without a heading

  Rule: Session Expired closes and the feedback reads Redirecting to login...

    Scenario: Choose Sign in
      Given Session Expired is open
      When I choose Sign in
      Then Session Expired closes and the feedback reads Redirecting to login...

  Rule: The dialog closes with Update postponed

    Scenario: Choose Later
      Given Update Available is open
      When I choose Later
      Then the dialog closes with Update postponed

  Rule: Update Available closes and the feedback reads Starting update...

    Scenario: Choose Update
      Given Update Available is open
      When I choose Update
      Then Update Available closes and the feedback reads Starting update...

  Rule: The notice stays open with Got It available

    Scenario: Press Escape
      Given Important Notice is open
      When I press Escape
      Then the notice stays open with Got It available

  Rule: The notice closes

    Scenario: Choose Got It
      Given Important Notice is open
      When I choose Got It
      Then the notice closes

  Rule: “Are you sure?” appears above “Continue with this action?”

    Scenario: Open Confirmation
      Given the confirmation example is visible
      When I open Confirmation
      Then “Are you sure?” appears above “Continue with this action?”
      And Cancel precedes OK in the footer
      And the page behind the dialog cannot receive input

  Rule: “Cannot close: Process still running” appears and the dialog stays open

    Scenario: Choose Close
      Given Sync in progress is open
      When I choose Close
      Then “Cannot close: Process still running” appears and the dialog stays open

  Rule: The feedback reads Waiting... and the dialog stays open

    Scenario: Choose Wait
      Given Sync in progress is open
      When I choose Wait
      Then the feedback reads Waiting... and the dialog stays open

  Rule: Delete File asks “Are you sure you want to delete this file? This action cannot be undone.”

    Scenario: Choose Delete File
      Given the file action is available
      When I choose Delete File
      Then Delete File asks “Are you sure you want to delete this file? This action cannot be undone.”
      And a red information icon accompanies Delete File with Cancel and Delete

  Rule: The prompt closes without File deleted

    Scenario: Cancel file deletion
      Given Delete File is open
      When I cancel file deletion
      Then the prompt closes without File deleted

  Rule: Delete Account says “This will permanently delete your account and all associated data. This action cannot be undone.”

    Scenario: Choose Delete Account
      Given the destructive action is visible
      When I choose Delete Account
      Then Delete Account says “This will permanently delete your account and all associated data. This action cannot be undone.”
      And the warning ends with “This action cannot be undone.” above Cancel and a red Delete button

  Rule: The dialog closes without a deletion message

    Scenario: Cancel account deletion
      Given Delete Account is open
      When I cancel account deletion
      Then the dialog closes without a deletion message

  Rule: The dialog closes without a success message

    Scenario: Choose Cancel without a title
      Given the titleless confirmation is open
      When I choose Cancel without a title
      Then the dialog closes without a success message

  Rule: The dialog closes without an extra message

    Scenario: Choose OK without a title
      Given the titleless confirmation is open
      When I choose OK without a title
      Then the dialog closes without an extra message

  Rule: Session Expired says “Your session has expired due to inactivity.Please log in again to continue.”

    Scenario: Choose Show Session Expiry
      Given Custom footer is visible
      When I choose Show Session Expiry
      Then Session Expired says “Your session has expired due to inactivity.Please log in again to continue.”
      And Sign in spans the footer

  Rule: Update Available says “A new version (v2.0.0) is available.This update includes new features and bug fixes.”

    Scenario: Choose Install Update
      Given Custom content is visible
      When I choose Install Update
      Then Update Available says “A new version (v2.0.0) is available.This update includes new features and bug fixes.”
      And Later and Update share the footer

  Rule: Important Notice says “Please read this important notice carefully before proceeding.” above Got It

    Scenario: Choose Review Notice
      Given Keyboard is visible
      When I choose Review Notice
      Then Important Notice says “Please read this important notice carefully before proceeding.” above Got It

  Rule: The question closes and the page accepts input

    Scenario: Choose OK in Confirm mode
      Given Are you sure? asks Continue with this action?
      When I choose OK in Confirm mode
      Then the question closes and the page accepts input

  Rule: The question closes without a new message

    Scenario: Choose Cancel in Confirm mode
      Given Are you sure? asks Continue with this action?
      When I choose Cancel in Confirm mode
      Then the question closes without a new message

  Rule: Sync in progress says “Your changes are still syncing. The dialog remains open until syncing finishes.”

    Scenario: Choose Close During Sync
      Given Prevent close is visible
      When I choose Close During Sync
      Then Sync in progress says “Your changes are still syncing. The dialog remains open until syncing finishes.”
      And the close cross, Wait and Close are available

  Rule: Tab from Cancel to OK. The focus ring moves directly to OK inside the dialog

    Scenario: Tab from Cancel to OK
      Given “Are you sure?” is open with Cancel followed by OK
      And Cancel has keyboard focus
      When I press Tab once
      Then the focus ring moves directly to OK inside the dialog
      And “Continue with this action?” stays visible without a notification
      And the page behind the dialog remains unavailable

  Rule: Tab wraps from OK to Cancel. The focus ring moves directly to Cancel inside the dialog

    Scenario: Tab wraps from OK to Cancel
      Given “Are you sure?” is open with Cancel followed by OK
      And OK has keyboard focus
      When I press Tab once
      Then the focus ring moves directly to Cancel inside the dialog
      And “Continue with this action?” stays visible without a notification
      And the page behind the dialog remains unavailable

  Rule: Shift Tab wraps from Cancel to OK. The focus ring moves directly to OK inside the dialog

    Scenario: Shift Tab wraps from Cancel to OK
      Given “Are you sure?” is open with Cancel followed by OK
      And Cancel has keyboard focus
      When I press Shift+Tab once
      Then the focus ring moves directly to OK inside the dialog
      And “Continue with this action?” stays visible without a notification
      And the page behind the dialog remains unavailable

  Rule: Shift Tab from OK to Cancel. The focus ring moves directly to Cancel inside the dialog

    Scenario: Shift Tab from OK to Cancel
      Given “Are you sure?” is open with Cancel followed by OK
      And OK has keyboard focus
      When I press Shift+Tab once
      Then the focus ring moves directly to Cancel inside the dialog
      And “Continue with this action?” stays visible without a notification
      And the page behind the dialog remains unavailable

  Rule: The message asks for network permission to provide better services

    Scenario: Read the network instructions
      Given the permission question is open
      When I read the network instructions
      Then the message asks for network permission to provide better services
      And “Please allow network access in your system settings.” precedes full-width Allow and Deny buttons in vertical order

  Rule: Press Escape while syncing. Waiting... appears and Sync in progress stays open

    Scenario: Press Escape while syncing
      Given Sync in progress is open
      When I press Escape while syncing
      Then Waiting... appears and Sync in progress stays open

  Rule: Click the close cross while syncing. Waiting... appears and Sync in progress stays open

    Scenario: Click the close cross while syncing
      Given Sync in progress is open
      When I click the close cross while syncing
      Then Waiting... appears and Sync in progress stays open

  Rule: “Are you sure?” stays open with Cancel and OK

    Scenario: Click outside the confirmation
      Given “Are you sure?” is open above the Close During Sync trigger
      When I click Close During Sync behind the overlay
      Then “Are you sure?” stays open with Cancel and OK
      And Sync in progress does not open and no notification appears

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Require a response before the user can continue. |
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

  Rule: The white dialog measures about 448 points across

    Scenario: Read the sync warning above the last gallery rows
      Given the window measures 728 by 881 points with the sidebar hidden
      And Review Notice, Open Confirmation and Close During Sync occupy separate centered rows
      When I choose Close During Sync
      Then the white dialog measures about 448 points across
      And its left edge sits about 140 points from the window left
      And the second message line reads “syncing finishes.”
      And the cross sits at the upper right
      And the outlined Wait button precedes the dark Close button at the lower right

  Rule: “Cannot close: Process still running” appears near the upper right

    Scenario: Keep the warning available after a blocked close
      Given I see Sync in progress over the dimmed gallery
      When I choose the dark Close button
      Then “Cannot close: Process still running” appears near the upper right
      And the warning stays in place with both actions available
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – Canceling a discard request preserves the edit

```gherkin
Rule: Canceling a discard request preserves the edit
Scenario: Keep editing after a discard request
  Given I open Discard Draft
  When I choose Cancel
  Then the prompt closes
  And I see "Continuing to edit"
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact AlertDialog title opens confirmation examples

```gherkin
Rule: The exact AlertDialog title opens confirmation examples
Scenario: Choose AlertDialog among matching titles
  Given the sidebar search contains "dialog"
  When I choose the row named "AlertDialog"
  Then the highlighted row, heading and status name all read "AlertDialog"
  And the sidebar search still contains "dialog"
  And the body shows the AlertDialog example
```

<a id="scenario-reference-3"></a>

### Kit reference – Sync actions report their result and keep the warning open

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

<a id="scenario-reference-4"></a>

### Kit reference – Escape and the close button preserve the active sync warning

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

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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

Compare all ten sections in Local and signed Server modes. Use fresh state for each of the 43 tests.
The light image shows seven full groups and part of Keyboard. Use the lower frames for the last three groups and the sync warning.

The [case mapping](../checks/04-acceptance/check.md#case-mapping) separates the page description from the ten section descriptions.
Run all 43 tests per mode, even when the page description differs.

## Open Kit dialogs

[Compare the Mac results with Kit](../checks/04-acceptance/desktop/results.md)

[Window sizes and measurement method](../checks/04-acceptance/kit/README.md)

### Discard Draft

![Discard Draft in Kit](../checks/04-acceptance/kit/default.png)

![Foundation on macOS](../checks/04-acceptance/desktop/draft-confirm.png)

### Delete File

![Delete File in Kit](../checks/04-acceptance/kit/imperative.png)

![Foundation on macOS](../checks/04-acceptance/desktop/file-confirm.png)

### Request Permission

![Request Permission in Kit](../checks/04-acceptance/kit/icon.png)

![Foundation on macOS](../checks/04-acceptance/desktop/permission-confirm.png)

### Delete Account

![Delete Account in Kit](../checks/04-acceptance/kit/destructive.png)

![Foundation on macOS](../checks/04-acceptance/desktop/account-confirm.png)

### Continue without Title

![Continue without Title in Kit](../checks/04-acceptance/kit/untitled.png)

![Foundation on macOS](../checks/04-acceptance/desktop/untitled-confirm.png)

### Show Session Expiry

![Show Session Expiry in Kit](../checks/04-acceptance/kit/expiry.png)

![Foundation on macOS](../checks/04-acceptance/desktop/session-confirm.png)

### Install Update

![Install Update in Kit](../checks/04-acceptance/kit/update.png)

![Foundation on macOS](../checks/04-acceptance/desktop/update-confirm.png)

### Review Notice

![Review Notice in Kit](../checks/04-acceptance/kit/keyboard.png)

![Foundation on macOS](../checks/04-acceptance/desktop/notice-confirm.png)

### Open Confirmation

![Open Confirmation in Kit](../checks/04-acceptance/kit/confirm.png)

![Foundation on macOS](../checks/04-acceptance/desktop/confirmation-cancel.png)

### Close During Sync

![Close During Sync in Kit](../checks/04-acceptance/kit/sync.png)

![Foundation on macOS](../checks/04-acceptance/desktop/sync-confirm.png)
