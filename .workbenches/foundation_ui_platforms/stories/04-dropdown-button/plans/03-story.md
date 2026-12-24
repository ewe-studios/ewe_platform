# Plan for Dropdown Button gallery example

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.

## Implementation

- Set up the fixture so the Export alternatives are open.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the alternatives close and the last action display stays unchanged.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the alternatives close and the last action display stays unchanged.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Acceptance review

Run all 26 examples in Local and signed Server modes. Use a fresh gallery per example.
Check each of the nine command results and menu closure. Compare the five options and four sizes.
Use the [gallery cases](../features/03-story.md#scenarios) and [Kit comparison](../checks/04-acceptance/visuals.md).

## Match the three split buttons

The [audit](../../../checks/explorer-coverage/kit-audit.md) identifies a single Export control in place of three examples.
Use the [original Kit page](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) and [section measurements](../checks/04-acceptance/visuals.md).

1. Show Last action, Basic split, Inner button options and Inherited styling in order.
2. Give Export, Save and Open latest separate primary actions and menu arrows.
3. Check the nine results against the examples. Close all split menus after a choice.
4. Cancel with Escape. Check focus and keep the previous result.
5. Check disabled and loading states on both halves. Keep unrelated controls active as the feature specifies.
6. Compare all four sizes and five options. Preserve fixed styles where the example overrides the outer control.
7. Use named targets. Check the real sidebar search with other matching titles present.
8. Keep the host registration separate from the driver. Give each scenario only named Given, When and Then steps.
9. Capture the requested states and record both desktop results for each case.
