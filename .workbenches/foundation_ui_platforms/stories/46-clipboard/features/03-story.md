# Clipboard · Gallery story

## Context

The Kit registers [ClipboardStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L81) for Clipboard. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for Clipboard

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Copy uses the current edited value](#scenario-reference-1).

### Open Clipboard from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/15-clipboard.jpg)

The desktop sidebar places **Clipboard** at position 15, counting Introduction as the first page.
Searching for `clipboard` leaves only **Clipboard**. Keep the heading and status name equal to the selected row.

### Keep the copied state for two seconds

Replace the Copy symbol with Check immediately after copying. During those two seconds, clicking the same button does not copy again.
Return to Copy when the two seconds end. Preserve the current input and the button position.

[See the scenarios for Copy confirmation leaves the clipboard operation complete](#scenario-reference-2).

Kit sources under `crates` — `component/src/clipboard.rs`.

### Live Kit observation on Mac

The first control reads Copy value. The editable address starts at https://github.com and its trailing control reads Copy.

### Symbols by state

Show [Copy](../../../design/kit-icons/copy.svg) at rest and [Check](../../../design/kit-icons/check.svg) for the two-second confirmation. Keep both drawings inside the same target.

Kit source under `crates/component/src` — `clipboard.rs`.
<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Clipboard in the component gallery

  Rule: Default offers Copy value and With Input shows https://github.com in an editable field

    Scenario: Open Clipboard
      Given I have the component gallery open
      When I open Clipboard
      Then Default offers Copy value and With Input shows https://github.com in an editable field
      And Default precedes With Input with a centered Copy value action and a centered 480 by 32 pixel field
      And both actions show Copy without a notification or a reset action

  Rule: Pasting gives exactly “masked :false” and the notification reads “Copied value: masked :false”

    Scenario: Choose Copy value
      Given the clipboard contains previous text
      When I choose Copy value
      Then pasting gives exactly “masked :false” and the notification reads “Copied value: masked :false”

  Rule: Pasting gives exactly https://github.com and the notification reads “Copied value: https://github.com”

    Scenario: Copy With Input
      Given the field contains https://github.com
      When I copy With Input
      Then pasting gives exactly https://github.com and the notification reads “Copied value: https://github.com”

  Rule: Pasting gives exactly Résumé 42 without the earlier address

    Scenario: Copy the edited value
      Given the field now contains “Résumé 42”
      When I copy the edited value
      Then pasting gives exactly Résumé 42 without the earlier address
      And the notification reads “Copied value: Résumé 42”

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Copy text or generated values to the clipboard. |
        | Default | Copies a value supplied by the application. |
        | With Input | Copies the field's current value. |

  Rule: Only the default copy symbol becomes a check for two seconds

    Scenario: Activate Copy value with the keyboard
      Given the default and input buttons show copy symbols
      When I activate Copy value with the keyboard
      Then only the default copy symbol becomes a check for two seconds

  Rule: The clipboard reads Résumé 42 and only the suffix becomes a check

    Scenario: Activate the Copy suffix
      Given the input holds Résumé 42
      When I activate the Copy suffix
      Then the clipboard reads Résumé 42 and only the suffix becomes a check

  Rule: The clipboard retains Résumé 42 without a second notification

    Scenario: Activate Copy again immediately
      Given the input check still shows after copying Résumé 42 and the field now reads Revised
      When I activate Copy again immediately
      Then the clipboard retains Résumé 42 without a second notification

  Rule: The clipboard now reads Revised and the check returns

    Scenario: Copy Revised after the check disappears
      Given the copy symbol returns two seconds after the first copy
      When I copy Revised after the check disappears
      Then the clipboard now reads Revised and the check returns

  Rule: Pasting produces no characters and the default value stays unchanged

    Scenario: Copy the empty field
      Given the field is empty and ready to copy
      When I copy the empty field
      Then pasting produces no characters and the default value stays unchanged

  Rule: The clipboard retains both leading and trailing spaces

    Scenario: Copy the padded text
      Given the input contains two spaces before and after Résumé 42
      When I copy the padded text
      Then the clipboard retains both leading and trailing spaces
```

<!-- gallery-cases-end -->

```gherkin
Feature: Clipboard Gallery story

  Rule: The user can compare fixed and field-derived copies

    Scenario: Compare fixed and field-derived copies
      Given With Input is visible and its value has changed
      When I click the field copy action
      Then the clipboard gets the new field value and the confirmation names that value
```

<a id="scenario-reference-1"></a>

### Kit reference – Copy uses the current edited value

```gherkin
Rule: Copy uses the current edited value
Scenario: Copy the edited field value
  Given I replace the field contents with "https://gpui-kit.com/"
  When I copy from With Input
  Then the clipboard contains "https://gpui-kit.com/"
  And the notification reads "Copied value: https://gpui-kit.com/"
```

<a id="scenario-reference-2"></a>

### Kit reference – Copy confirmation leaves the clipboard operation complete

```gherkin
Rule: Copy confirmation leaves the clipboard operation complete
Scenario: Avoid a second copy during confirmation
  Given I copy the field value "alpha"
  And I change the field to "beta" while the check mark remains
  When I press the same copy button before the two seconds end
  Then the clipboard still contains "alpha"
  And no second copy notice appears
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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
- **Panel controls.** Use the [detailed examples](#scenarios) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L57)

## Exact gallery contract

Run all eleven [gallery scenarios](#scenarios) in Local and signed Server modes.
Use the [measured section checks](../checks/04-acceptance/visuals.md) for the page, Default and With Input.
Default supplies `masked :false`. With Input supplies the current field text, initially `https://github.com`.
Prefix each successful notification with `Copied value: `. Do not show an initial status or reset action.
