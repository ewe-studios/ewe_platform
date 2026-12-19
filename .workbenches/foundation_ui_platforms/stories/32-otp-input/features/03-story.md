# OtpInput · Gallery story

## Context

The Kit registers [OtpInputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L116) for OtpInput. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for OtpInput

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Masking a code preserves digit order](#scenario-reference-1).

### Pointer and keyboard behavior

Enter digits in sequence. Backspace removes the last digit. Masking changes the display and preserves the entered sequence.

### Open OtpInput from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/50-otpinput.jpg)

The desktop sidebar places **OtpInput** at position 50, counting Introduction as the first page.
The filter `input` returns Input, Input Group, NumberInput, OtpInput in that order. Initially it opens Input.

[See the scenarios for The exact OtpInput title opens code entry examples](#scenario-reference-2).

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

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: OtpInput in the component gallery

  Background:
    Given I repeat each example in Local and signed Server modes in English

  Rule: Default has six empty positions without a completed value and Masked starts checked

    Scenario: Open OtpInput
      Given I have the component gallery open
      When I open OtpInput
      Then Default has six empty positions without a completed value and Masked starts checked
      And Size: Medium precedes Options
      And Default and Disabled each have two triples of 32-pixel cells
      And Grouping has six cells above three pairs and Custom size has four 55-pixel cells
      And the four populated rows show 22 centered Asterisk icons

  Rule: The cells read 0, 1, 2, 3, 4 and 5 in order and the value retains its leading zero

    Scenario: Type 012345
      Given the empty six-cell code has focus with Masked off
      When I type 012345
      Then the cells read 0, 1, 2, 3, 4 and 5 in order and the value retains its leading zero

  Rule: The last digit clears without moving the first five and the last complete report stays 012345

    Scenario: Press Backspace at the end
      Given Default has completed 012345
      When I press Backspace at the end
      Then the last digit clears without moving the first five and the last complete report stays 012345

  Rule: The code cells conceal each digit without losing the entered code

    Scenario: Enable Masked
      Given Default shows 012345 with Masked off
      When I enable Masked
      Then the code cells conceal each digit without losing the entered code

  Rule: Turn Masked off. The same digits reappear in their original positions

    Scenario: Turn Masked off
      Given Default contains 012345 with Masked on
      When I turn Masked off
      Then the same digits reappear in their original positions

  Rule: The second pair starts with 2 and the disabled code stays 123456

    Scenario: Compare grouping
      Given Masked is off and Grouping initially shows 123456 above 01 23 45
      And four Backspace presses leave only 01 in the second row
      When I type 2 in the second row
      Then the second pair starts with 2 and the disabled code stays 123456
      And the first row stays 123456

  Rule: Disabled shows 123 and 456 in the same two triples

    Scenario: Reveal the disabled code
      Given Default is empty and Disabled shows six faint Asterisk icons in two triples
      When I clear Masked
      Then Disabled shows 123 and 456 in the same two triples
      And Default stays empty without a report

  Rule: Disabled still shows 123456 without a focus ring or caret

    Scenario: Click the first disabled cell
      Given Masked is off and Disabled shows 123456
      And Default is empty and no editable row has focus
      When I click the first disabled cell
      Then Disabled still shows 123456 without a focus ring or caret
      And Default stays empty without a report

  Rule: Disabled still shows 123456 including the final 6

    Scenario: Press Backspace after the disabled click
      Given Masked is off and Default is empty
      And the first disabled cell received a click while Disabled showed 123456
      When I press Backspace
      Then Disabled still shows 123456 including the final 6
      And Default stays empty without a report

  Rule: Disabled still shows 123456 with 1 first and 6 last

    Scenario: Try to replace the first digit
      Given Masked is off and Default is empty
      And Disabled still shows 123456 after a first-cell click and Backspace
      When I type 9
      Then Disabled still shows 123456 with 1 first and 6 last
      And Default stays empty without a report
      And Grouping still shows 123456 above 012345 and Custom size still shows 6543

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Enter short verification and recovery codes with clear grouping and masking controls. |
        | Default | Six cells with masking and value updates. |
        | Grouping | Cells can be shown as one or several groups. |
        | Custom size | Custom cell dimensions. |
        | Disabled | Disabled input with a value. |

  Rule: Grouping shows 123456 together and 012345 in three pairs

    Scenario: Reveal the initial examples
      Given all five examples start masked
      When I reveal the initial examples
      Then Grouping shows 123456 together and 012345 in three pairs
      And Custom size shows 6543 across four 55 pixel cells and Disabled shows 123456

  Rule: The complete report reads 012345 including the leading zero

    Scenario: Type the final digit 5
      Given the first five digits are 01234
      When I type the final digit 5
      Then the complete report reads 012345 including the leading zero

  Rule: The stored code stays 012345

    Scenario: Type a seventh digit
      Given the six positions contain 012345
      When I type 9
      Then the stored code stays 012345

  Rule: The first three cells show 1, 2 and 3 in order

    Scenario: Type １２３
      Given the empty unmasked field has focus
      When I type １２３
      Then the first three cells show 1, 2 and 3 in order

  Rule: All six positions remain empty

    Scenario: Paste a copied six-digit code
      Given the empty default field has focus
      When I paste the copied code 012345
      Then all six positions remain empty

  Rule: Default still shows 012 followed by three empty cells without a report

    Scenario: Type a letter
      Given Default has focus with Masked off and shows 012
      When I type x
      Then Default still shows 012 followed by three empty cells without a report

  Rule: The cells in Default, Grouping and Disabled grow from 32 to 44 pixels

    Scenario: Enlarge the standard cells
      Given Size is Medium and Masked is off
      When I select Large
      Then the cells in Default, Grouping and Disabled grow from 32 to 44 pixels
      And Custom size still shows 6543 in four 55-pixel cells

  Rule: Size reads XSmall and Default, Grouping and Disabled use 24-pixel cells

    Scenario: Select XSmall with a completed masked code
      Given Size is Large and Masked is checked
      And Default contains 012345 with the report “Value: 012345”
      When I select XSmall
      Then Size reads XSmall and Default, Grouping and Disabled use 24-pixel cells
      And Custom size keeps four 55-pixel cells
      And all 28 cells show centered Asterisk icons and the report still reads “Value: 012345”

  Rule: Size reads Small and Default, Grouping and Disabled use 24-pixel cells

    Scenario: Select Small with a completed masked code
      Given Size is XSmall and Masked is checked
      And Default contains 012345 with the report “Value: 012345”
      When I select Small
      Then Size reads Small and Default, Grouping and Disabled use 24-pixel cells
      And Custom size keeps four 55-pixel cells
      And all 28 cells show centered Asterisk icons and the report still reads “Value: 012345”

  Rule: Size reads Medium and Default, Grouping and Disabled use 32-pixel cells

    Scenario: Select Medium with a completed masked code
      Given Size is Small and Masked is checked
      And Default contains 012345 with the report “Value: 012345”
      When I select Medium
      Then Size reads Medium and Default, Grouping and Disabled use 32-pixel cells
      And Custom size keeps four 55-pixel cells
      And all 28 cells show centered Asterisk icons and the report still reads “Value: 012345”
```

<!-- gallery-cases-end -->

```gherkin
Feature: OtpInput Gallery story

  Rule: The user can compare editable and disabled codes

    Scenario: Compare editable and disabled codes
      Given Masked is off and only 01 remains in the three-pair example
      When I type 2 in the grouped code
      Then the second pair starts with 2 and the disabled code stays 123456
```

<a id="scenario-reference-1"></a>

### Kit reference – Masking a code preserves digit order

```gherkin
Rule: Masking a code preserves digit order
Scenario: Hide digits without changing their order
  Given I enter 123456 in the default cells with masking off
  When I turn on Masked in Options
  Then each occupied cell conceals its digit
  And the six cells keep their positions
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact OtpInput title opens code entry examples

```gherkin
Rule: The exact OtpInput title opens code entry examples
Scenario: Choose OtpInput among matching titles
  Given the sidebar search contains "input"
  When I choose the row named "OtpInput"
  Then the highlighted row, heading and status name all read "OtpInput"
  And the sidebar search still contains "input"
  And the body shows the OtpInput example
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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Options and masked cells | Check marks Masked in Options. Each populated masked cell centers one Asterisk. The four custom cells show larger marks. Disabled uses faint marks. Unmasking reveals digits in place. |

### Light · Default, Grouping, Custom size, Disabled

[![Light · Default, Grouping, Custom size, Disabled](../../../design/explorer-review/reference/light/50-otpinput.jpg)](../../../design/explorer-review/reference/light/50-otpinput.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [visual checks for each section](../checks/04-acceptance/visuals.md) with the [21 scenarios](#scenarios).

- Default starts empty in two triples. Complete 012345 and check “Value: 012345”. Backspace preserves this report.
- Grouping shows 123456 in one row and 012345 in three pairs. Edit only the second row.
- Custom size shows 6543 in four 55-pixel cells. Keep their size when Medium changes to Large.
- Disabled shows 123456 in two triples. Check 123456 separately after reveal, first-cell click, Backspace and digit entry.
- Options toggles Masked across all rows. Size changes the four standard rows together.
