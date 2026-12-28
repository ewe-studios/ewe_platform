# Collapsible — Story plan

The [owner approval on 20 December 2026](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers the [audited example](../../../checks/explorer-coverage/kit-audit.md).

## Test plan

1. Run the [29 gallery scenarios](../features/03-story.md#scenarios) locally and through the in-process server.
2. Compare all seven headings, descriptions, defaults and eight disclosure states.
3. Check the order, password answer and itemized costs. Verify Billing does not expand usage.
4. Change each checkbox. Close Settings, reject hidden input and verify saved values after reopening.
5. Check each key mask. Verify Add key and each More action leave the list unchanged.
6. Test both folder states across parent closure. Check the avatar, handle and three profile values.
7. Hover all seven tree rows in both themes. Verify indentation and exclusive highlighting.
8. Record the manual comparisons for each theme.

## Implementation plan

Use the seven Kit sections in source order. Keep the eight disclosure states independent.
Preserve checkbox values and child state across closure. Keep inactive sample actions separate from triggers.

Use the [feature](../features/03-story.md), [light image](../../../design/explorer-review/reference/light/16-collapsible.jpg) and [visual checks](../checks/04-acceptance/visuals.md).


## Desktop scope for issue [2729](https://github.com/ewe-studios/ewe_platform/issues/2729)

The marked gallery block has 29 scenarios. The earlier 28 omit **Restore the profile details in order**.
Run 29 cases per mode. Also cover the three supporting examples below the block, two base cases and the styled question.
Keep the Workspace demonstration and Reset on the preview. Check its existing routes and Back separately.
Measure the central examples, frame offsets, usage meter and tree hover in the driver.
Compare saved observations with the reference in the outcome steps.

![The first five light examples](../../../design/explorer-review/reference/light/16-collapsible.jpg)

![The lower window shows Nested and Profile](../../../design/explorer-review/reference/states/kit-collapsible.png)
