# Slider gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/68-slider.jpg)
- [View 2](../../../../design/explorer-review/reference/light/68-slider-page2.jpg)

## Procedure

Run the [20 scenarios](../../features/03-story.md#scenarios) with a fresh Slider in Local and signed Server modes.
Follow the [section measurements](visuals.md) at both scroll positions.
Record each mode, viewport, action, expected result, actual result and capture. Any mismatch fails that case.
The desktop cases live in `tests/acceptance/controls/slider` under the component explorer.
The coordinator runs the suite. Results remain pending.

## Observation limits

The section checks expect named title and description elements under `slider-{key}-title` and `slider-{key}-description`.
Use default, range, reverse, duration, temperature, picker, speed and level in order. Picker has no description.
The icon check expects `slider-copy-icon`. The current panel lacks these names. Keep those failures visible.
Compare the following details directly in both modes.

- Inspect all extra or missing content, visible label text, heading alignment, font weight, size, color and clipping.
- Measure the outer frames, inner cards, margins, padding, borders, radii and scrolling boundaries.
- Compare painted rail thickness, fill direction, thumb positions, focus outlines and disabled thumb stability. Named bounds measure controls.
- Count major and minor tick marks and inspect their lengths. Compare the temperature gradient, seam and end corners.
- Compare the tinted hexadecimal text, actual Copy and Check shapes, notification placement and timing. The simulated clock checks the icon name after two seconds.
- Inspect the Disabled menu check and verify that enabling input restores interaction.
- Compare the dark theme separately. No dark Kit image is available.

## Price range

Before moving either thumb, follow the [range inspection](visuals.md#check-the-range-before-moving-either-thumb).
The desktop check reads the separate text label and its adjacent value in reading order.
It checks the group name and both slider names within that group.
The label has no individual rendering target. Check its painted position, clipping and weight in the capture.
