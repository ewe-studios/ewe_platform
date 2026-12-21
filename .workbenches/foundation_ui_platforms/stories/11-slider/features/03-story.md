# Slider gallery example

## Units

The examples use gigabytes (GB), kelvin (K) and decibels (dB).

## Context

The Kit gallery registers [SliderStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L135) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Slider

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/slider_story.rs`.

Page title — **Slider**

Page description — “Displays a slider control for selecting a value within a range.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Adjust a single value within a defined range. |
| Range | Choose minimum and maximum values together. |
| Reverse | Reverse the fill direction for remaining capacity. |
| Duration | Compose a slider with a labeled tick scale. |
| Color temperature | Place a color scale beside a regular slider. |
| Color Picker | — |
| Playback speed | Logarithmic mappings provide finer control near common values. |
| Output level | A dB fader from silence to +6 dB, with finer travel around 0 dB. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/68-slider.jpg](../../../design/explorer-review/reference/light/68-slider.jpg) | 1141 × 1399 | 239, 372, 460, 591, 679, 778, 866, 991, 1079, 1198, 1267 |
| [light/68-slider-page2.jpg](../../../design/explorer-review/reference/light/68-slider-page2.jpg) | 1141 × 1399 | 206, 305, 393, 518, 606, 725, 794, 955, 1043, 1142, 1230, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 68-slider](../../../design/explorer-review/reference/light/68-slider.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Slider | 272 | 61 | 62 | 18 |
| Displays a slider control for selecting a value within a range. | 272 | 100 | 429 | 15 |
| Options | 1066 | 158 | 49 | 14 |
| Default | 272 | 192 | 51 | 12 |
| Adjust a single value within a defined range. | 271 | 215 | 244 | 11 |
| Output volume | 536 | 280 | 106 | 15 |
| Range | 272 | 413 | 44 | 15 |
| Choose minimum and maximum values together. | 272 | 436 | 270 | 11 |
| Price range | 535 | 499 | 81 | 16 |
| Reverse | 272 | 632 | 57 | 12 |
| Reverse the fill direction for remaining capacity. | 272 | 655 | 264 | 11 |
| Storage remaining | 519 | 702 | 131 | 16 |
| Duration | 272 | 819 | 60 | 12 |
| Compose a slider with a labeled tick scale. | 272 | 833 | 235 | 28 |
| Duration (months) | 519 | 889 | 130 | 16 |
| Color temperature | 272 | 1032 | 131 | 15 |
| Place a color scale beside a regular slider. | 272 | 1055 | 233 | 11 |
| Color temperature | 519 | 1102 | 131 | 16 |
| Color Picker | 272 | 1239 | 87 | 12 |

[Light · 68-slider-page2](../../../design/explorer-review/reference/light/68-slider-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Slider | 272 | 61 | 62 | 18 |
| Displays a slider control for selecting a value within a range. | 272 | 100 | 429 | 15 |
| Reverse | 272 | 159 | 57 | 12 |
| Reverse the fill direction for remaining capacity. | 272 | 182 | 265 | 11 |
| Storage remaining | 519 | 229 | 131 | 16 |
| Duration | 272 | 346 | 60 | 12 |
| Compose a slider with a labeled tick scale. | 272 | 360 | 235 | 28 |
| Duration (months) | 519 | 416 | 130 | 16 |
| Color temperature | 272 | 559 | 131 | 15 |
| Place a color scale beside a regular slider. | 272 | 582 | 233 | 11 |
| Color temperature | 519 | 629 | 131 | 16 |
| Color Picker | 272 | 766 | 87 | 12 |
| Saturation | 581 | 893 | 73 | 13 |
| Hue | 474 | 894 | 28 | 12 |
| Playback speed | 272 | 996 | 112 | 15 |
| Logarithmic mappings provide finer control near common values. | 272 | 1019 | 361 | 11 |
| Speed | 519 | 1066 | 45 | 16 |
| Output level | 272 | 1183 | 86 | 15 |
| Level | 519 | 1253 | 36 | 13 |

</details>

### Stop at the end of the volume scale

The first slider starts at 75. Its limits are −255 and 255. Each step changes the value by 15. Keep range and reverse examples independent.

[See the scenarios for Volume changes stop at the scale limits](#scenario-reference-1).

### Pointer and keyboard behavior

Up increases and Down decreases by one step. Right increases on a horizontal left-to-right track. Reverse the horizontal keys in a right-to-left layout.
Page Up and Page Down move ten steps. Home and End reach the limits. Drag with the primary button and release even outside the track.

### Open Slider from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/68-slider.jpg)

The desktop sidebar places **Slider** at position 68, counting Introduction as the first page.
Searching for `slider` leaves only **Slider**. Keep the heading and status name equal to the selected row.

### Follow the active thumb

Press the thumb or focus it with the keyboard. Its ring grows to three pixels and reaches half opacity.
The ring contracts when the thumb loses focus and the press ends. Its growth leaves the track and value labels in place.
The default spring response is 180 milliseconds. The final fraction of the movement can continue past that time.

Kit sources under `crates` — `component/src/slider.rs`, `component/src/theme/motion.rs`, `base/src/motion.rs`.

### Live Kit observation on Mac

Options precedes Output volume at 75. Price range reports 45 for the upper end.
Keep both handles. Kit sets the lower end to 12 in `slider_story.rs`.
Storage remaining and Duration (months) each start at 5. Color temperature starts at 3600.
Copy precedes Hue at 0.38, Saturation at 0.5, Lightness at 0.5 and Alpha at 0.5.
Speed starts at 1. Level starts at 0.


### Copy the current color

[See the scenarios for The copied color reflects the current slider value](#scenario-reference-2).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Slider in the component gallery

  Rule: Output volume starts at 75, Price range at $12..45 and Storage remaining at 5 GB

    Scenario: Open Slider
      Given I have the component gallery open
      When I open Slider
      Then Output volume starts at 75, Price range at $12..45 and Storage remaining at 5 GB
      And Duration starts at 5 months, Color temperature at 3600 K, Speed at 1.00× and Level at 0.0 dB

  Rule: Volume reads 90 and the price limits remain unchanged

    Scenario: Increase volume one step
      Given volume is 75
      When I increase volume one step
      Then volume reads 90 and the price limits remain unchanged

  Rule: The price display becomes $20..45 and only the lower handle moves

    Scenario: Move the lower handle to 20
      Given the price handles are at 12 and 45
      And I see Price range immediately before $12..45
      And the Price range group contains Minimum price and Maximum price in that order
      When I move the lower handle to 20
      Then the price display becomes $20..45 and only the lower handle moves

  Rule: The readout stops at $45..45 and the upper handle stays at 45

    Scenario: Try to move the lower handle beyond it
      Given the upper price limit is 45
      When I try to move the lower handle beyond it
      Then the readout stops at $45..45 and the upper handle stays at 45

  Rule: Storage remaining reads 4 GB and the fill spans the last four tenths

    Scenario: Decrease the remaining value
      Given Storage remaining is 5 GB
      When I press Right once
      Then Storage remaining reads 4 GB and the fill spans the last four tenths

  Rule: The thumb aligns with 6 months and the value reads 6

    Scenario: Advance one tick
      Given Duration is at 5
      When I advance one tick
      Then the thumb aligns with 6 months and the value reads 6

  Rule: The scale reads 3700 K and the thumb follows the color strip

    Scenario: Increase one step
      Given Color temperature is 3600 K
      When I increase one step
      Then the scale reads 3700 K and the thumb follows the color strip

  Rule: Hue reads 90 and the sample reads #80BF4080

    Scenario: Change Hue
      Given the color sample is visible
      When I select one quarter from the bottom on Hue
      Then Hue reads 90 and the sample reads #80BF4080
      And Saturation, Lightness and Alpha each remain at 50

  Rule: The clipboard matches the visible color and the confirmation reads Color copied to clipboard.

    Scenario: Copy the color
      Given a color is selected
      When I copy the color
      Then the clipboard matches the visible color and the confirmation reads Color copied to clipboard.

  Rule: 1.05× appears

    Scenario: Increase speed one step
      Given the speed control is focused
      When I increase speed one step
      Then 1.05× appears

  Rule: The readout shows -∞ dB

    Scenario: Drag to the minimum
      Given the level is at zero
      When I drag to the minimum
      Then the readout shows -∞ dB

  Rule: The readout reaches 6.0 dB

    Scenario: Drag to the maximum
      Given the level is at the minimum
      When I drag to the maximum
      Then the readout reaches 6.0 dB

  Rule: None of the values or thumb positions change

    Scenario: Try to drag a slider
      Given I increase Output volume to 90 and check Disabled in Options
      When I drag Output volume from 90 toward its minimum
      Then none of the values or thumb positions change

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Slider | Displays a slider control for selecting a value within a range. |
        | Default | Adjust a single value within a defined range. |
        | Range | Choose minimum and maximum values together. |
        | Reverse | Reverse the fill direction for remaining capacity. |
        | Duration | Compose a slider with a labeled tick scale. |
        | Color temperature | Place a color scale beside a regular slider. |
        | Playback speed | Logarithmic mappings provide finer control near common values. |
        | Output level | A dB fader from silence to +6 dB, with finer travel around 0 dB. |

  Rule: The Copy symbol changes to Check and the clipboard matches the readout

    Scenario: Copy the hexadecimal readout
      Given the color value is visible
      When I copy the hexadecimal readout
      Then the Copy symbol changes to Check and the clipboard matches the readout
      And Copy returns after two seconds

  Rule: Hue shows 137, Saturation shows 50, Lightness shows 50 and Alpha shows 50

    Scenario: Read the initial color values
      Given Color Picker has just opened
      When I compare the vertical controls from left to right
      Then Hue shows 137, Saturation shows 50, Lightness shows 50 and Alpha shows 50
      And the green readout shows #40BF6380 before Copy

  Rule: Storage remaining reads 0 GB

    Scenario: Read the reverse scale
      Given Storage remaining starts at 5 GB
      When I move the reverse slider to its maximum value of 10
      Then Storage remaining reads 0 GB

  Rule: Speed reads 0.25×

    Scenario: Measure the speed minimum
      Given Playback speed is enabled
      When I move the speed handle to the minimum
      Then Speed reads 0.25×

  Rule: Speed reads 1.00×

    Scenario: Measure the speed midpoint
      Given Playback speed is enabled
      When I move the speed handle to the midpoint
      Then Speed reads 1.00×

  Rule: Speed reads 4.00×

    Scenario: Measure the speed maximum
      Given Playback speed is enabled
      When I move the speed handle to the maximum
      Then Speed reads 4.00×
```

<!-- gallery-cases-end -->

```gherkin
Feature: Slider gallery example

  Rule: The displayed value follows the configured mapping and stays within its bounds

    Scenario: Move the thumb across several steps
      Given the logarithmic sample is at its minimum
      When I move the thumb across several steps
      Then the displayed value follows the configured mapping and stays within its bounds
```

<a id="scenario-reference-1"></a>

### Kit reference – Volume changes stop at the scale limits

```gherkin
Rule: Volume changes stop at the scale limits
Scenario: Stop at the end of the volume scale
  Given the default slider is enabled
  When I drag its thumb to the maximum
  Then Output volume reads 255
  And the price range keeps its previous endpoints
```

<a id="scenario-reference-2"></a>

### Kit reference – The copied color reflects the current slider value

```gherkin
Rule: The copied color reflects the current slider value
Scenario: Copy a changed color
  Given I change a channel in Color Picker
  And the subtitle shows the new color value
  When I use the copy control beside that value
  Then the clipboard contains the displayed value
  And a notification reads "Color copied to clipboard."
```

## Verbs (actions)

I move the thumb across several steps.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I move the thumb across several steps, the displayed value follows the configured mapping and stays within its bounds.

## Invariants

The displayed logarithmic value stays within the configured range.

## Kit sections and images

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

Start Speed at 1.00×. Press Home to set up the minimum.
Read 0.25×, 0.50×, 1.00×, 2.00× and 4.00× at equal intervals.

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Options | Check indicates Disabled when enabled. The slider tracks use round handles. Range has two handles. |
| Default | Output volume starts at 75. Right selects 90. |
| Range | Show “Price range” beside `$12..45`. Name the group “Price range” before moving either thumb. |
| Reverse | Storage remaining starts at 5 GB. Right selects 6 and leaves 4 GB. |
| Duration | Duration (months) starts at 5. Label only even months from 0 through 12. |
| Color temperature | Show 3600 K above a separate color strip and rail. |
| Color Picker | Copy follows the colored hexadecimal value. Activating it temporarily replaces Copy with Check. The four vertical controls retain their separate values. |
| Playback speed | Speed starts at 1.00× in the center. |
| Output level | Level starts at 0.0 dB at four fifths of the rail. |

### Light · Default, Range, Reverse, Duration, Color temperature, Color Picker (partial)

[![Light · Default, Range, Reverse, Duration, Color temperature, Color Picker (partial)](../../../design/explorer-review/reference/light/68-slider.jpg)](../../../design/explorer-review/reference/light/68-slider.jpg)

### Light · Reverse, Duration, Color temperature, Color Picker, Playback speed, Output level

[![Light · Reverse, Duration, Color temperature, Color Picker, Playback speed, Output level](../../../design/explorer-review/reference/light/68-slider-page2.jpg)](../../../design/explorer-review/reference/light/68-slider-page2.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes for each case.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Check discrete steps, displayed values and bounds in the linear tracks. [slider_story.rs:306](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L306-L335)
- **Range.** Move each price thumb independently and confirm the fill stays between the thumbs. [slider_story.rs:338](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L338-L366)
- **Reverse.** Keep the fill on the right. Subtract the selected value from 10. [slider_story.rs:369](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L369-L399)
- **Duration.** Confirm the duration label follows the selected value as the thumb moves. [slider_story.rs:402](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L402-L457)
- **Color temperature.** Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [slider_story.rs:460](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L460-L522)
- **Color Picker.** Confirm that changes to the hue and other color tracks update the displayed color. [slider_story.rs:525](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L525-L619)
- **Playback speed.** Move across several steps. Check logarithmic mapping and displayed bounds. [slider_story.rs:622](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L622-L646)
- **Output level.** Adjust the track and compare the displayed level with the configured mapping. [slider_story.rs:649](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L649-L670)
