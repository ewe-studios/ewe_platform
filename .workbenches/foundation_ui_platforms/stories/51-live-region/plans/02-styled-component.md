# Plan for LiveRegion · Themed component

The owner approves this plan on 15 December 2026. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the failed-save message appears.
2. I inspect the status region.
3. Verify that it exposes Could not save: disk full as an assertive update.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Implementation plan

1. Render one accessible node per region. Keep the message visible beside its trigger.
2. Check polite and assertive priorities before failure, during failure and after recovery.
3. Compare the [light capture and measured rows](../checks/04-acceptance/visuals.md). Record missing theme evidence separately.
