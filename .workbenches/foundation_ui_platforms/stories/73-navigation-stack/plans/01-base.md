# NavigationStack — Base plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. The stack contains Home, Notes and Photos with Notes current after going back.
2. Push Settings.
3. Verify the result. Settings becomes current and Photos leaves forward history.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).
