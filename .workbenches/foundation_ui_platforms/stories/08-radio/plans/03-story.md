# Plan for Radio gallery example

The previous plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so the delivery sample is open.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the current delivery selection stays selected.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the current delivery selection stays selected.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Six comparisons

Use the [six scenarios](../checks/04-acceptance/gallery.feature) and [Kit measurements](../checks/04-acceptance/visuals.md).
Open a fresh detail for each scenario in Local and signed Server modes.
Check the default Medium size, two sections, headings, notes and six states.
Choose Express delivery, reject Store pickup, then test Yearly to Lifetime in a fresh example.
Choose Express delivery and Monthly before changing size. Compare both groups at each step.
Check 640 × 760 and 1320 × 1000 windows. Record differences from the original light image.
Keep preview, Back and Reset checks separate from the Kit detail.
