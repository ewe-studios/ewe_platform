# Plan for LiveRegion · Gallery story

The owner approves this plan on 15 December 2026. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the Assertive example has keyboard focus on Fail Save.
2. I activate Fail Save.
3. Verify that the error announces once with assertive priority and focus stays on Fail Save.

Open the matching example in the gallery. Run the case in Local and signed Server modes.

## Implementation plan

1. Start with zero successful saves and no failure.
2. Place Polite before Assertive. Follow the [measured light layout](../checks/04-acceptance/visuals.md).
3. Increment the count and clear failure on Save. Set only the failure flag on Fail Save.
4. Run the [nine scenarios](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
5. Record [speech and visual results](../checks/04-acceptance/check.md) separately.
