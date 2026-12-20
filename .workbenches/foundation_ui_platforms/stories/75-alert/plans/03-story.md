# Alert — gallery acceptance plan

The owner approves this revision on 20 December 2026 for pull request 2673.
Implement the gallery examples in Local and signed Server modes.
Keep the existing checks. Compare the rendered examples with the following Kit captures.

- [Light Kit capture](../../../design/explorer-review/reference/light/03-alert.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/03-alert-page2.jpg)
- [Dark Kit capture](../../../design/explorer-review/reference/dark/03-alert.jpg)

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The reporting and desktop update banners appear together.
3. I close the read-only reporting banner. Verify that the reporting banner disappears and the desktop update notice remains.
4. Prepare the second case. The banner has already closed.
5. Close maintenance. Verify that reporting stays absent and all other messages remain.

Run the same example in Local and signed Server modes. Compare the complete visible result and available actions.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Compose the Alert example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Each close action affects only its own banner.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and available actions. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Revised checks

Run the [15 gallery examples](../features/03-story.md#scenarios) in both modes. Compare [the Kit images](../checks/04-acceptance/visuals.md).
Check the ordered choices and all eleven notices. Close maintenance before and after reporting in separate cases.

## Desktop review for issue 2731

The owner approves the component review and implementation sequence on 20 December 2026.
The audit confirms that the current gallery changes the distance between banners when the user changes Size.
Use the [light page](../../../design/explorer-review/reference/light/03-alert.jpg), [continuation](../../../design/explorer-review/reference/light/03-alert-page2.jpg) and [dark page](../../../design/explorer-review/reference/dark/03-alert.jpg).
Use the [measured dimensions](../checks/04-acceptance/visuals.md#kit-layout-rules) for each size.

1. Start each size check from a fresh local or server session.
2. Measure the horizontal padding, vertical padding and icon gap at each size.
3. Keep eight pixels between banners and twelve pixels between variants.
4. Center the banner icons and use square banner corners.
5. Match the status borders and the neutral information and calendar icons.
6. Emphasize only “12 members” in the first list item.
7. Give each close control a cross and the accessible name “Close”.
8. Check that only the reporting banner closes. Keep the maintenance banner visible.
9. Compare both themes and the continuation with the reference images. Save the results beside the story.
