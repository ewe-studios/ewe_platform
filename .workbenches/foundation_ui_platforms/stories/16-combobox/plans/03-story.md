# Plan for Combobox gallery example

The owner [approves the audited components on 20 December 2026](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026).

## Implementation

- Start Maximum selections empty. Choose React and Angular. Try a third framework.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that React and Angular remain selected.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and in-process Server modes for all 34 examples.
- Verify that React and Angular remain selected.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Gallery verification

Open a fresh Combobox panel for each case in Local and in-process Server modes.
Check the full row order, disabled and checked states, trigger content and report after each action.
Compare both scroll positions. Keep the four reports independent.

[Cases](../features/03-story.md#scenarios) · [Kit images and dimensions](../checks/04-acceptance/visuals.md)

[Kit audit](../../../checks/explorer-coverage/kit-audit.md) · [Issue 2729](https://github.com/ewe-studios/ewe_platform/issues/2729)

[First view](../../../design/explorer-review/reference/light/18-combobox.jpg) · [Scrolled view](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

## Desktop comparison

1. Open the visible Combobox card. Compare the 14 pickers and the Values section at both scroll positions.
2. At 1141 × 1399 pixels, check each 854 × 66 frame and its centered 280 × 32 trigger.
3. Search with mixed case. Confirm the single match with Enter. Check Escape and disabled rows separately.
4. Verify grouped results, icons, university creation, custom triggers, pinned checks, rich rows and badge removal.
5. Check the selection limit, overflow, count and four independent reports after changes.

Use named scenario steps for input and expected results. Keep host setup and observations in the driver.
Run the same checks in Local and signed Server modes. Record each result separately.
