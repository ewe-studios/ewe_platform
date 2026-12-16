# Plan for Slider gallery example

The previous plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so the logarithmic sample is at its minimum.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the displayed value follows the configured mapping and stays within its bounds.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the displayed value follows the configured mapping and stays within its bounds.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Full comparison

Open a fresh example for each of the [20 cases](../checks/04-acceptance/gallery.feature).
Start Speed at 1.00×. Select Home before the minimum fixture above.
Compare all eight sections and Options with [Section measurements and visual checks](../checks/04-acceptance/visuals.md).
Use the [top](../../../design/explorer-review/reference/light/68-slider.jpg) and [continuation](../../../design/explorer-review/reference/light/68-slider-page2.jpg).
Compare Local and signed Server observations separately. Keep each discrepancy open until both modes pass.
