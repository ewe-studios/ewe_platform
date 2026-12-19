# Clipboard · Gallery story

<!-- kit-reference-start -->
## Kit reference for Clipboard

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/clipboard_story.rs`.

Page title — **Clipboard**

Page description — “Copy text or generated values to the clipboard.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Copies a value supplied by the application. |
| With Input | Copies the field's current value. |

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/copy.svg" width="24" height="24" alt="Copy"> | Copy | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/15-clipboard.jpg](../../../design/explorer-review/reference/light/15-clipboard.jpg) | 1141 × 1399 | 203, 256, 344, 409 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 15-clipboard](../../../design/explorer-review/reference/light/15-clipboard.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Clipboard | 272 | 61 | 104 | 22 |
| Copy text or generated values to the clipboard. | 272 | 100 | 338 | 15 |
| Default | 272 | 156 | 51 | 12 |
| Copies a value supplied by the application. | 272 | 179 | 236 | 11 |
| With Input | 272 | 297 | 73 | 15 |
| Copies the field's current value. | 272 | 320 | 175 | 11 |
| https://github.com | 470 | 371 | 117 | 14 |

</details>

### Copy the edited field value

The field starts with https://github.com. The separate Copy value action supplies “masked :false”. Preserve its space before the colon.

```gherkin
Rule: Copy uses the current edited value
Scenario: Copy the edited field value
  Given I replace the field contents with "https://gpui-kit.com/"
  When I copy from With Input
  Then the clipboard contains "https://gpui-kit.com/"
  And the notification reads "Copied value: https://gpui-kit.com/"
```

### Open Clipboard from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/15-clipboard.jpg)

The desktop sidebar places **Clipboard** at position 15, counting Introduction as the first page.
Searching for `clipboard` leaves only **Clipboard**. Keep the heading and status name equal to the selected row.

### Keep the copied state for two seconds

Replace the Copy symbol with Check immediately after copying. During those two seconds, clicking the same button does not copy again.
Return to Copy when the two seconds end. Preserve the current input and the button position.

```gherkin
Rule: Copy confirmation leaves the clipboard operation complete
Scenario: Avoid a second copy during confirmation
  Given I copy the field value "alpha"
  And I change the field to "beta" while the check mark remains
  When I press the same copy button before the two seconds end
  Then the clipboard still contains "alpha"
  And no second copy notice appears
```

Kit sources under `crates` — `component/src/clipboard.rs`.

### Live Kit observation on Mac

The first control reads Copy value. The editable address starts at https://github.com and its trailing control reads Copy.

### Symbols by state

Show [Copy](../../../design/kit-icons/copy.svg) at rest and [Check](../../../design/kit-icons/check.svg) for the two-second confirmation. Keep both drawings inside the same target.

Kit source under `crates/component/src` — `clipboard.rs`.
<!-- kit-reference-end -->

## Context

The Kit registers [ClipboardStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L81) for Clipboard. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Clipboard Gallery story

  Rule: The user can compare fixed and field-derived copies

    Scenario: Compare fixed and field-derived copies
      Given With Input is visible and its value has changed
      When I click the field copy action
      Then the clipboard gets the new field value and the confirmation names that value
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare fixed and field-derived copies | The clipboard gets the new field value and the confirmation names that value. |

## Scope

Own the example setup and observation needed to compare fixed and field-derived copies. The base and themed features own reusable behavior.

## Laws

L1. The fixed-value and field-value actions read separate providers.

## Invariants

I1. Copy leaves the source text intact.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Copy feedback | Copy precedes Copy value and sits at the trailing edge of the input. It changes to Check during copied feedback and returns to Copy. |

### Light · Default, With Input

[![Light · Default, With Input](../../../design/explorer-review/reference/light/15-clipboard.jpg)](../../../design/explorer-review/reference/light/15-clipboard.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Activate Copy value and compare its supplied value with the clipboard and confirmation. [clipboard_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L64-L84)
- **With Input.** Open. Edit the field and copy it. The clipboard and confirmation show the edited text. [clipboard_story.rs:87](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L87-L101)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L57)

## Exact gallery contract

Run all eleven [gallery scenarios](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
Use the [measured section checks](../checks/04-acceptance/visuals.md) for the page, Default and With Input.
Default supplies `masked :false`. With Input supplies the current field text, initially `https://github.com`.
Prefix each successful notification with `Copied value: `. Do not show an initial status or reset action.
