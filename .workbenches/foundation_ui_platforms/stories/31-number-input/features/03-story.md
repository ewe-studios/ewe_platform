# NumberInput · Gallery story

## Context

The Kit registers [NumberInputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L115) for NumberInput. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for NumberInput

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/number_input_story.rs`.

Page title — **NumberInput**

Page description — “Adjust constrained numeric values precisely with typing or increment and decrement controls.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Application-managed step events. |
| Disabled | Read-only disabled state. |
| Suffix | Small size with a suffix action. |
| Range | Step buttons disable at the minimum and maximum. |
| Number format | Grouping, decimals, range, and step. |
| Custom style | Appearance-free input with dynamic steps. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Info](../../../design/kit-icons/info.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/minus.svg" width="24" height="24" alt="Minus"> | Minus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/49-numberinput.jpg](../../../design/explorer-review/reference/light/49-numberinput.jpg) | 1141 × 1399 | 203, 268, 356, 421, 509, 566, 654, 719, 807, 872, 960, 1025 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 49-numberinput](../../../design/explorer-review/reference/light/49-numberinput.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Adjust constrained numeric values precisely with typing or increment and decrement controls. | 272 | 99 | 677 | 16 |
| Default | 272 | 156 | 51 | 12 |
| Application-managed step events. | 271 | 179 | 190 | 11 |
| Disabled | 272 | 309 | 61 | 12 |
| Suffix | 272 | 462 | 41 | 12 |
| Unsized Integer | 642 | 532 | 101 | 14 |
| Range | 272 | 607 | 44 | 15 |
| Step buttons disable at the minimum and maximum. | 272 | 630 | 287 | 11 |
| Number format | 272 | 760 | 109 | 12 |
| Grouping, decimals, range, and step. | 272 | 783 | 203 | 11 |
| Custom style | 272 | 913 | 93 | 15 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `up` | Increment | Shared | `base/src/number_input.rs#L18` |
| `down` | Decrement | Shared | `base/src/number_input.rs#L19` |

### Release the upper step limit

Range starts at 10. The permitted interval is 0 through 10. At zero the decrease control is unavailable. The disabled example reads 100.

[See the scenarios for The number stepper can move away from the upper limit](#scenario-reference-1).

### Open NumberInput from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/49-numberinput.jpg)

The desktop sidebar places **NumberInput** at position 49, counting Introduction as the first page.
The filter `input` returns Input, Input Group, NumberInput, OtpInput in that order. Initially it opens Input.

[See the scenarios for The exact NumberInput title opens numeric input examples](#scenario-reference-2).

### Symbols by state

Use [Minus](../../../design/kit-icons/minus.svg) for decrease and [Plus](../../../design/kit-icons/plus.svg) for increase. Keep both symbols in place when a limit disables one direction.

Kit source under `crates/component/src` — `input/number_input.rs`.

### Live Kit observation on Mac

Normal Integer starts at 1 with both directions available. Disabled shows 100 with both directions disabled.
Unsized Integer starts empty with Decrement disabled. Range starts at 10 with Increment disabled and Decrement available.


### Empty field prompts

| Example or state | Exact Kit text |
| --- | --- |
| Number with separators, empty field | Mask pattern |
| Variable step, empty field | Styling |

The first example starts at 1234.56, displays a thousands separator and changes by 100.
The second starts at 0.9. One increase reaches 1.0. The next reaches 1.5.
A decrease from 1.0 returns to 0.9.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: NumberInput in the component gallery

  Rule: Default, Disabled, Suffix, Range, Number format and Custom style are the only six examples in that order

    Scenario: Open NumberInput
      Given I have the component gallery open
      When I open NumberInput
      Then Default, Disabled, Suffix, Range, Number format and Custom style are the only six examples in that order
      And Default starts at 1
      And Suffix is empty with Minus unavailable and Info before Plus
      And Number format exposes 1,234.56 and Custom style starts at 0.9
      And Range starts at 10 with increment unavailable and the disabled input shows 100

  Rule: Increase it once. It reads 9

    Scenario: Increase it once
      Given a normal integer reads 8
      When I increase it once
      Then it reads 9

  Rule: Decrease it once. It reads 7

    Scenario: Decrease it once
      Given a normal integer reads 8
      When I decrease it once
      Then it reads 7

  Rule: Try to decrease it. The value stays zero

    Scenario: Try to decrease it
      Given the unsigned input reads 0
      When I try to decrease it
      Then the value stays zero

  Rule: Decrease once. The value becomes 9 and both directions become available

    Scenario: Decrease once
      Given the range value is 10
      When I decrease once
      Then the value becomes 9 and both directions become available

  Rule: Zero appears and decrement becomes unavailable

    Scenario: Decrease to the minimum
      Given the range value is 1
      When I decrease to the minimum
      Then zero appears and decrement becomes unavailable
      And a further decrement leaves zero unchanged

  Rule: Increase by one step. The value becomes 1,334.56 with both decimal places intact

    Scenario: Increase by one step
      Given the formatted value is 1,234.56
      When I increase by one step
      Then the value becomes 1,334.56 with both decimal places intact

  Rule: The next value is 1.0

    Scenario: Increase the custom value
      Given the custom value is 0.9
      When I increase the custom value
      Then the next value is 1.0

  Rule: The next value is 0.9

    Scenario: Decrease the custom value
      Given the custom value is 1
      When I decrease the custom value
      Then the next value is 0.9

  Rule: 100 remains and the step buttons stay unavailable

    Scenario: Try to enter 42
      Given the disabled value is 100
      When I try to enter 42
      Then 100 remains and the step buttons stay unavailable

  Rule: I read NumberInput as the page title

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then I read NumberInput as the page title
      And each heading has this text
        | Heading | Description |
        | Page | Adjust constrained numeric values precisely with typing or increment and decrement controls. |
        | Default | Application-managed step events. |
        | Disabled | Read-only disabled state. |
        | Suffix | Small size with a suffix action. |
        | Range | Step buttons disable at the minimum and maximum. |
        | Number format | Grouping, decimals, range, and step. |
        | Custom style | Appearance-free input with dynamic steps. |

  Rule: Its placeholder reads Unsized Integer

    Scenario: Inspect the unsigned field
      Given Suffix is empty
      When I inspect the unsigned field
      Then its placeholder reads Unsized Integer

  Rule: The number stays at 25 and no help popup appears

    Scenario: Click the Info symbol
      Given the suffix field reads 25
      When I click the Info symbol
      Then the number stays at 25 and no help popup appears

  Rule: Custom style shows 1.5

    Scenario: Increase the custom value from one
      Given Custom style shows 1.0
      When I choose its increment button
      Then Custom style shows 1.5

  Rule: Custom style shows 1.0

    Scenario: Decrease the custom value from one and a half
      Given Custom style shows 1.5
      When I choose its decrement button
      Then Custom style shows 1.0
```

<!-- gallery-cases-end -->

```gherkin
Feature: NumberInput Gallery story

  Rule: The user can exercise the range example

    Scenario: Exercise the range example
      Given the Range field is at its upper bound of 10
      When I click its increment control
      Then the field stays at 10 and emits no value change
```

<a id="scenario-reference-1"></a>

### Kit reference – The number stepper can move away from the upper limit

```gherkin
Rule: The number stepper can move away from the upper limit
Scenario: Release the upper step limit
  Given Range shows 10 and its increase button is disabled
  When I decrease the value once
  Then the increase button becomes available
  And the disabled example still reads 100
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact NumberInput title opens numeric input examples

```gherkin
Rule: The exact NumberInput title opens numeric input examples
Scenario: Choose NumberInput among matching titles
  Given the sidebar search contains "input"
  When I choose the row named "NumberInput"
  Then the highlighted row, heading and status name all read "NumberInput"
  And the sidebar search still contains "input"
  And the body shows the NumberInput example
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Exercise the range example | The field stays at 10 and emits no value change. |

## Scope

Own the example setup and observation needed to exercise the range example. The base and themed features own reusable behavior.

## Laws

L1. A disabled increment does not make decrement unavailable.

## Invariants

I1. A rejected step emits no value change.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| All number fields | Minus sits to the left and Plus to the right of the centered number. Both fade in Disabled. At 10 in Range only Plus fades. |
| Suffix | An extra-small Info button sits immediately before Plus beside Unsized Integer. |

### Light · Default, Disabled, Suffix, Range, Number format, Custom style

[![Light · Default, Disabled, Suffix, Range, Number format, Custom style](../../../design/explorer-review/reference/light/49-numberinput.jpg)](../../../design/explorer-review/reference/light/49-numberinput.jpg)

<!-- end Kit sections -->

## Verification

Run the cases in the detail view. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [measured visual checks](../checks/04-acceptance/visuals.md) and [15 scenarios](#scenarios).
The independent preview does not add a Quantity section to this story.

- **Default.** Type 8. Check 9 after Plus and 7 after Minus from 8. Keep the last valid integer during incomplete edits.
- **Disabled.** Reject focus, typing 42, invocation and both clicks. Keep 100.
- **Suffix.** Show Unsized Integer. Reject letters. Keep 25 after Info with no popup. Stop at zero.
- **Range.** At 10 reject Plus. At 9 enable both. From 1 reach zero and reject Minus.
- **Number format.** Expose 1,234.56 to assistive technology. After Plus expose 1,334.56. Preserve two decimal places.
- **Custom style.** Step from 0.9 through 1.0 to 1.5 and back. Check both step sizes.

All comparisons remain open during the product pause.
