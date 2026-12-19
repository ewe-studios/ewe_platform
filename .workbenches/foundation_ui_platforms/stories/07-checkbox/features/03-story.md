# Checkbox gallery example

## Context

The Kit gallery registers [CheckboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L80) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Checkbox

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/checkbox_story.rs`.

Page title — **Checkbox**

Page description — “Select one or more independent options.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Checked and unchecked options can be mixed freely. |
| Without label | The label can be supplied by surrounding content. |
| Indeterminate | A group checkbox shows a dash while only some items are checked. |
| Disabled | Both checked and unchecked values remain visible. |
| Labels | Labels can wrap and include supporting content. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Check](../../../design/kit-icons/check.svg) · [Minus](../../../design/kit-icons/minus.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/minus.svg" width="24" height="24" alt="Minus"> | Minus | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/14-checkbox.jpg](../../../design/explorer-review/reference/light/14-checkbox.jpg) | 1141 × 1399 | 239, 289, 377, 426, 514, 639, 727, 777, 865, 1044 |
| [dark/14-checkbox.jpg](../../../design/explorer-review/reference/dark/14-checkbox.jpg) | 1141 × 1399 | 239, 289, 377, 426, 514, 639, 727, 777, 865, 1044 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 14-checkbox](../../../design/explorer-review/reference/light/14-checkbox.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Checkbox | 272 | 61 | 108 | 18 |
| Select one or more independent options. | 272 | 100 | 293 | 15 |
| Default | 272 | 192 | 51 | 12 |
| Checked and unchecked options can be mixed freely. | 272 | 215 | 297 | 11 |
| Without label | 272 | 330 | 94 | 12 |
| The label can be supplied by surrounding content. | 272 | 353 | 278 | 11 |
| Indeterminate | 272 | 467 | 99 | 12 |
| Disabled | 272 | 680 | 61 | 12 |
| Labels | 272 | 818 | 46 | 12 |
| Download updates when the application is idle. | 563 | 906 | 260 | 11 |
| account | 562 | 959 | 52 | 10 |

[Dark · 14-checkbox](../../../design/explorer-review/reference/dark/14-checkbox.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Checkbox | 272 | 61 | 108 | 18 |
| Select one or more independent options. | 272 | 100 | 293 | 15 |
| Default | 272 | 192 | 51 | 12 |
| Checked and unchecked options can be mixed freely. | 272 | 215 | 297 | 11 |
| Without label | 272 | 330 | 94 | 12 |
| The label can be supplied by surrounding content. | 272 | 353 | 278 | 11 |
| Indeterminate | 272 | 467 | 99 | 12 |
| A group checkbox shows a dash while only some items are checked. | 272 | 490 | 380 | 11 |
| Disabled | 272 | 680 | 61 | 12 |
| Both checked and unchecked values remain visible. | 272 | 703 | 286 | 9 |
| Labels | 272 | 818 | 46 | 12 |
| Labels can wrap and include supporting content. | 272 | 841 | 270 | 11 |
| Download updates when the application is idle. | 563 | 906 | 260 | 11 |
| account | 562 | 959 | 52 | 10 |

</details>

### Show a partial file selection

Product updates starts clear. Remember this device starts checked. README.md starts checked above Cargo.toml and main.rs, which start clear.

[See the scenarios for The parent checkbox shows when only some files are selected](#scenario-reference-1).

### Open Checkbox from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/14-checkbox.jpg)

The desktop sidebar places **Checkbox** at position 14, counting Introduction as the first page.
Searching for `checkbox` leaves only **Checkbox**. Keep the heading and status name equal to the selected row.

### Follow the mark during selection

The check and the partial selection dash change opacity inside the fixed box. Keep the label still as the mark fades.
Clearing the last selected file removes the dash. Selecting every file replaces the partial mark with a check.
The default spring response is 180 milliseconds. The final fraction of the movement can continue past that time.

Kit sources under `crates` — `component/src/checkbox.rs`, `component/src/theme/motion.rs`, `base/src/motion.rs`.

### Live Kit observation on Mac

Product updates starts off. Remember this device and README.md start on. The Mac reports a boolean value for All files.
Use the visible dash to distinguish a partial selection from a complete selection.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Disabled, after Checked | Unchecked |
| Labels, first row | Automatic updates |
| Labels, second row | Notify me when a new device signs in to my account |
| Labels, third row | Accept the terms |

Read Checked before Unchecked in Disabled. Each retains its original mark.
The three label blocks each span 320 pixels. Keep the long account label intact when it wraps.
Under Automatic updates, show “Download updates when the application is idle.” in smaller muted text.
Under Accept the terms, show “Read the terms of service before continuing.” Make only “terms of service” a link.
Each choice has its own mark.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Checkbox in the component gallery

  Rule: Product updates starts clear and Remember this device starts checked

    Scenario: Open Checkbox
      Given I have the component gallery open
      When I open Checkbox
      Then Product updates starts clear and Remember this device starts checked
      And Without label shows a separate empty box
      And All files shows a dash with README.md checked and Cargo.toml and main.rs clear

  Rule: Both boxes are checked and the three file choices keep their values

    Scenario: Select Product updates
      Given the default pair has its initial values
      When I select Product updates
      Then both boxes are checked and the three file choices keep their values

  Rule: Both default boxes are clear

    Scenario: Clear Remember this device
      Given the default pair has its initial values
      When I clear Remember this device
      Then both default boxes are clear

  Rule: That box is checked without changing the default pair

    Scenario: Press Space on the unlabeled box
      Given the unlabeled box is clear
      When I press Space on the unlabeled box
      Then that box is checked without changing the default pair

  Rule: README.md, Cargo.toml and main.rs are checked and the dash becomes a check

    Scenario: Select All files
      Given only README.md is checked
      When I select All files
      Then README.md, Cargo.toml and main.rs are checked and the dash becomes a check

  Rule: All files shows a dash and only README.md and main.rs are checked

    Scenario: Clear Cargo.toml
      Given all files are selected
      When I clear Cargo.toml
      Then All files shows a dash and only README.md and main.rs are checked

  Rule: All three filenames and the group box are clear

    Scenario: Clear All files
      Given all files are checked
      When I clear All files
      Then all three filenames and the group box are clear

  Rule: Activate the disabled Checked box. It stays checked and unavailable

    Scenario: Activate the disabled Checked box
      Given the Disabled row shows Checked and Unchecked
      When I activate the disabled Checked box
      Then it stays checked and unavailable

  Rule: Activate the disabled Unchecked box. It stays clear and unavailable

    Scenario: Activate the disabled Unchecked box
      Given the Disabled row shows Checked and Unchecked
      When I activate the disabled Unchecked box
      Then it stays clear and unavailable

  Rule: The associated box changes and “Download updates when the application is idle.” stays readable

    Scenario: Click Automatic updates
      Given the Labels example is visible
      When I click Automatic updates
      Then the associated box changes and “Download updates when the application is idle.” stays readable

  Rule: Click its last line. The same notification box changes exactly once

    Scenario: Click its last line
      Given “Notify me when a new device signs in to my account” wraps across lines
      When I click its last line
      Then the same notification box changes exactly once

  Rule: The destination is https://github.com and the box stays clear

    Scenario: Follow the terms of service link
      Given Accept the terms is clear
      When I follow the terms of service link
      Then the destination is https://github.com and the box stays clear

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Select one or more independent options. |
        | Default | Checked and unchecked options can be mixed freely. |
        | Without label | The label can be supplied by surrounding content. |
        | Indeterminate | A group checkbox shows a dash while only some items are checked. |
        | Disabled | Both checked and unchecked values remain visible. |
        | Labels | Labels can wrap and include supporting content. |

  Rule: Only Remember this device stays checked

    Scenario: Clear Product updates
      Given the default pair is checked
      When I clear Product updates
      Then only Remember this device stays checked

  Rule: Product updates stays clear and Remember this device is checked

    Scenario: Select Remember this device again
      Given both default boxes are clear
      When I select Remember this device again
      Then Product updates stays clear and Remember this device is checked

  Rule: All three files are clear and the dash disappears

    Scenario: Clear README.md
      Given only README.md is selected
      When I clear README.md
      Then all three files are clear and the dash disappears

  Rule: The parent stays mixed and only main.rs remains clear

    Scenario: Select Cargo.toml
      Given only README.md is selected
      When I select Cargo.toml
      Then the parent stays mixed and only main.rs remains clear

  Rule: All files shows a check and the three files stay checked

    Scenario: Select main.rs
      Given README.md and Cargo.toml are checked
      When I select main.rs
      Then All files shows a check and the three files stay checked

  Rule: Only README.md is checked and the parent shows a dash

    Scenario: Select README.md
      Given the file group is clear
      When I select README.md
      Then only README.md is checked and the parent shows a dash

  Rule: All three children and the parent become checked once

    Scenario: Select All files using Space
      Given only README.md is checked
      When I select All files using Space
      Then all three children and the parent become checked once

  Rule: Focus moves to Automatic updates without stopping on Checked or Unchecked

    Scenario: Tab past the disabled examples
      Given the last file has focus
      When I tab past the disabled examples
      Then focus moves to Automatic updates without stopping on Checked or Unchecked

  Rule: Only Accept the terms gains a check and no link opens

    Scenario: Click Accept the terms away from its link
      Given the three long labels are clear
      When I click Accept the terms away from its link
      Then only Accept the terms gains a check and no link opens

  Rule: Automatic updates clears once and both other labels stay clear

    Scenario: Click Download updates when the application is idle.
      Given the automatic update option is checked
      When I click Download updates when the application is idle.
      Then Automatic updates clears once and both other labels stay clear

  Rule: Labels and their boxes use the selected size while only README.md remains selected in the file group

    Scenario Outline: Set Size to <size>
      Given the original example shows Medium
      When I select <size> in Size
      Then labels and their boxes use <size> while only README.md remains selected in the file group

      Examples:
        | size |
        | XSmall |
        | Small |
        | Medium |
        | Large |

  Rule: Exactly twelve boxes appear in the five sections

    Scenario: Compare the five sections at Medium
      Given Checkbox opens at Medium in the reference window
      When I compare each section with its matching light or dark capture
      Then exactly twelve boxes appear in the five sections
      And Default and Disabled each center a pair on one row
      And Without label centers one empty square
      And the three files start 24 logical pixels to the right of All files
      And the Labels rows each span 320 logical pixels and only account wraps
      And no extra file group, missing mark or clipped label appears

  Rule: The menu lists XSmall, Small, Medium and Large in order

    Scenario: Choose a size from one menu
      Given the toolbar shows Size: Medium
      When I open Size
      Then the menu lists XSmall, Small, Medium and Large in order
      And only Medium has a check
```

<!-- gallery-cases-end -->

```gherkin
Feature: Checkbox gallery example

  Rule: Product updates becomes checked with one action and Remember this device remains checked

    Scenario: Focus Product updates and press Space
      Given Product updates is clear and Remember this device is checked
      When I focus Product updates and press Space
      Then Product updates becomes checked with one action and Remember this device remains checked
```

<a id="scenario-reference-1"></a>

### Kit reference – The parent checkbox shows when only some files are selected

```gherkin
Rule: The parent checkbox shows when only some files are selected
Scenario: Show a partial file selection
  Given All files shows a dash
  When I clear README.md
  Then all three file rows are clear
  And the dash disappears from All files
  And Remember this device stays checked
```

## Verbs (actions)

I focus Product updates and press Space.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I focus Product updates and press Space, Product updates becomes checked with one action and Remember this device remains checked.

## Invariants

Product updates and Remember this device retain separate values.

## Kit sections and images

[Section measurements and image comparisons](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Checkbox square | Center Check in a selected box and Minus for a partial All files selection. Leave unchecked boxes empty. Disabled boxes retain their mark with reduced contrast. |

### Light · Default, Without label, Indeterminate, Disabled, Labels

[![Light · Default, Without label, Indeterminate, Disabled, Labels](../../../design/explorer-review/reference/light/14-checkbox.jpg)](../../../design/explorer-review/reference/light/14-checkbox.jpg)

### Dark · Default, Without label, Indeterminate, Disabled, Labels

[![Dark · Default, Without label, Indeterminate, Disabled, Labels](../../../design/explorer-review/reference/dark/14-checkbox.jpg)](../../../design/explorer-review/reference/dark/14-checkbox.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Product updates starts clear. Remember this device starts selected. Each accepts changes independently. [checkbox_story.rs:77](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L77-L98)
- **Without label.** The checkbox without text has its own accessible name and changes once per activation. [checkbox_story.rs:101](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L101-L111)
- **Indeterminate.** One selected file gives All files a mixed state. All files selects every file. [checkbox_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L114-L148)
- **Disabled.** Attempt activation and confirm the disabled checkbox keeps its original value. [checkbox_story.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L151-L172)
- **Labels.** Activate the labeled examples and confirm only the corresponding checkbox changes. [checkbox_story.rs:175](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L175-L227)
- **Size controls.** Measure every square at XSmall, Small, Medium and Large. Use one Size menu. Keep every selection unchanged. [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#checkbox)
