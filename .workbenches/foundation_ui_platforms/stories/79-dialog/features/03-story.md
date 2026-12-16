# Dialog — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Dialog

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Scenario: Return from a nested dialog
  Given Basic Dialog is open
  When I choose Open Other Dialog
  Then Other Dialog appears above Basic Dialog
  And the foreground message reads "This is another dialog."
```

### Open Dialog from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/23-dialog.jpg)

The desktop sidebar places **Dialog** at position 23, counting Introduction as the first page.
The filter `dialog` returns AlertDialog, Dialog in that order. Initially it opens AlertDialog.

```gherkin
Scenario: Choose Dialog among matching titles
  Given the sidebar search contains "dialog"
  When I choose the row named "Dialog"
  Then the highlighted row, heading and status name all read "Dialog"
  And the sidebar search still contains "dialog"
  And the body shows the Dialog example
```

### Open and dismiss the dialog

The default dialog slides down as the surface becomes opaque. Allow 250 milliseconds in either direction.
The default top offset is one tenth of the viewport height unless the example supplies another position.
Reversing the transition keeps the same movement curve. Reduced motion removes the transition.
An explicit entrance of None has no movement. Other animated entrances use the normal 180-millisecond theme duration.

Kit sources under `crates` — `component/src/dialog/dialog.rs`, `component/src/root.rs`.

### Live Kit observation on Mac

Options precedes Open Dialog, Custom Buttons, Scrollable Dialog, Table Dialog, Dialog without Title and Custom Paddings.
Custom Dialog Style, Custom Width (400px) and TextView Dialog follow. The final text field says “Type before opening a dialog” before Run Action.
<!-- kit-reference-end -->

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

## Scenarios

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

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
Apply all 30 [gallery examples](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
Keep the greeting in story state. Confirm shows only “You have pressed confirm.”
Run Action shows “You have clicked the TestAction.” after dismissal.
