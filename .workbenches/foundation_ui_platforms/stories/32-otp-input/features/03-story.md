# OtpInput · Gallery story

<!-- kit-reference-start -->
## Kit reference for OtpInput

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/otp_input_story.rs`.

Page title — **OtpInput**

Page description — “Enter short verification and recovery codes with clear grouping and masking controls.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Six cells with masking and value updates. |
| Grouping | Cells can be shown as one or several groups. |
| Custom size | Custom cell dimensions. |
| Disabled | Disabled input with a value. |

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/asterisk.svg" width="24" height="24" alt="Asterisk"> | Asterisk | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/50-otpinput.jpg](../../../design/explorer-review/reference/light/50-otpinput.jpg) | 1141 × 1399 | 247, 312, 408, 521, 617, 705, 801, 866 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 50-otpinput](../../../design/explorer-review/reference/light/50-otpinput.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Enter short verification and recovery codes with clear grouping and masking controls. | 272 | 100 | 616 | 15 |
| Default | 272 | 200 | 51 | 12 |
| Six cells with masking and value updates. | 272 | 223 | 229 | 11 |
| Grouping | 272 | 361 | 65 | 15 |
| Cells can be shown as one or several groups. | 272 | 384 | 249 | 11 |
| Custom size | 272 | 570 | 88 | 12 |
| Custom cell dimensions. | 272 | 593 | 133 | 9 |
| Disabled | 272 | 754 | 61 | 12 |
| Disabled input with a value. | 272 | 777 | 150 | 11 |

</details>

### Hide digits without changing their order

The default input has six cells. The grouping examples contrast one continuous group with three groups.

```gherkin
Rule: Masking a code preserves digit order
Scenario: Hide digits without changing their order
  Given I enter 123456 in the default cells with masking off
  When I turn on Masked in Options
  Then each occupied cell conceals its digit
  And the six cells keep their positions
```

### Pointer and keyboard behavior

Enter digits in sequence. Backspace removes the last digit. Masking changes the display and preserves the entered sequence.

### Open OtpInput from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/50-otpinput.jpg)

The desktop sidebar places **OtpInput** at position 50, counting Introduction as the first page.
The filter `input` returns Input, Input Group, NumberInput, OtpInput in that order. Initially it opens Input.

```gherkin
Rule: The exact OtpInput title opens code entry examples
Scenario: Choose OtpInput among matching titles
  Given the sidebar search contains "input"
  When I choose the row named "OtpInput"
  Then the highlighted row, heading and status name all read "OtpInput"
  And the sidebar search still contains "input"
  And the body shows the OtpInput example
```

### Symbols by state

Use [Asterisk](../../../design/kit-icons/asterisk.svg) in each filled masked cell. An empty cell has no symbol. Disabled cells keep their faint marks.

Kit source under `crates/component/src` — `input/otp_input.rs`.

### Live Kit observation on Mac

The page exposes Size: Medium followed by Options. The two controls precede the code entry examples.


### Masking and cell capacity

The Custom size sample supplies 654321 to four cells. With masking off, the visible digits are 6543.
Keep the four 55-pixel cells together. The last two digits do not create extra cells.
The two Grouping examples reveal 123456 in one group and 012345 in three groups.
Disabled reveals 123456 and rejects typing. Changing the mask affects all five examples together.

<!-- kit-reference-end -->

## Context

The Kit registers [OtpInputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L116) for OtpInput. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: OtpInput Gallery story

  Rule: The user can compare editable and disabled codes

    Scenario: Compare editable and disabled codes
      Given Masked is off and only 01 remains in the three-pair example
      When I type 2 in the grouped code
      Then the second pair starts with 2 and the disabled code stays 123456
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare editable and disabled codes | The second pair starts with 2 and the disabled code stays 123456. |

## Scope

Own the example setup and observation needed to compare editable and disabled codes. The base and themed features own reusable behavior.

## Laws

L1. The disabled example retains its initial digits.

## Invariants

I1. Group gaps never enter the code buffer.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Options and masked cells | Check marks Masked in Options. Each populated masked cell centers one Asterisk. The four custom cells show larger marks. Disabled uses faint marks. Unmasking reveals digits in place. |

### Light · Default, Grouping, Custom size, Disabled

[![Light · Default, Grouping, Custom size, Disabled](../../../design/explorer-review/reference/light/50-otpinput.jpg)](../../../design/explorer-review/reference/light/50-otpinput.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [visual checks for each section](../checks/04-acceptance/visuals.md) with the [21 scenarios](../checks/04-acceptance/gallery.feature).

- Default starts empty in two triples. Complete 012345 and check “Value: 012345”. Backspace preserves this report.
- Grouping shows 123456 in one row and 012345 in three pairs. Edit only the second row.
- Custom size shows 6543 in four 55-pixel cells. Keep their size when Medium changes to Large.
- Disabled shows 123456 in two triples. Check 123456 separately after reveal, first-cell click, Backspace and digit entry.
- Options toggles Masked across all rows. Size changes the four standard rows together.
