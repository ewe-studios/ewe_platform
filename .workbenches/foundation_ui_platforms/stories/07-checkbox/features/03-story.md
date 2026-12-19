# Checkbox gallery example

<!-- kit-reference-start -->
## Kit reference for Checkbox

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Rule: The parent checkbox shows when only some files are selected
Scenario: Show a partial file selection
  Given All files shows a dash
  When I clear README.md
  Then all three file rows are clear
  And the dash disappears from All files
  And Remember this device stays checked
```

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

## Context

The Kit gallery registers [CheckboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L80) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Checkbox gallery example

  Rule: Product updates becomes checked with one action and Remember this device remains checked

    Scenario: Focus Product updates and press Space
      Given Product updates is clear and Remember this device is checked
      When I focus Product updates and press Space
      Then Product updates becomes checked with one action and Remember this device remains checked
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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
