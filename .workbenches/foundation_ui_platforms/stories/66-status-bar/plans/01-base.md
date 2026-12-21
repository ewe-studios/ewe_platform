# StatusBar — Base plan

The previous plan records approval on 15 December 2026. These revisions await review. Product work remains paused.

## Test plan

1. Set up this case. The line and column action has one handler.
2. Activate the line and column control.
3. Verify the result. Its handler receives one invocation.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).

## Additional checks

1. Count one callback per command and zero for static labels.
2. Compare the [five placement cases](../checks/04-acceptance/visuals.md#alignment) with different end widths.
3. Check insertion order and clip each region separately when space runs out.
