# Plan for DescriptionList · Gallery story

The owner [approves the audited components on 20 December 2026](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026). See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Open DescriptionList in Local and signed Server modes.
2. Run every linked scenario with a fresh desktop. Compare all eight pairs after each change.
3. Reject the file sample, Reset, added icons and any change to the repository address.

[Gallery cases](../features/03-story.md#scenarios) · [Measurements](../checks/04-acceptance/visuals.md) · [Light Kit image](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

## Implementation plan

Use the linked feature and repeat the checks above.

[Kit audit](../../../checks/explorer-coverage/kit-audit.md) · [Issue 2598](https://github.com/ewe-studios/ewe_platform/issues/2598)

## Desktop comparison

1. Open the visible DescriptionList card. Check all eight pairs and the empty separator after Author.
2. Center the summary in the detail area. Use the available width up to 720 pixels.
3. At 1141 × 1399 pixels, check the Medium frame from x338 through x1057 and y216 through y597.
4. Verify paragraph emphasis and the repository link. Compare the label positions and column spans with the measured image.
5. Check all four sizes. Change Vertical and Bordered independently. Keep every label with its value after each change.

Use named scenario steps for input and expected results. Keep host setup and observations in the driver.
Run the same checks in Local and signed Server modes. Record each result separately.
