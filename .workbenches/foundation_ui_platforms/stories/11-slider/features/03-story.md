# Slider gallery example

## Units

The examples use gigabytes (GB), kelvin (K) and decibels (dB).

## Context

The Kit gallery registers [SliderStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L135) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Slider gallery example

  Rule: The displayed value follows the configured mapping and stays within its bounds

    Scenario: Move the thumb across several steps
      Given the logarithmic sample is at its minimum
      When I move the thumb across several steps
      Then the displayed value follows the configured mapping and stays within its bounds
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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
