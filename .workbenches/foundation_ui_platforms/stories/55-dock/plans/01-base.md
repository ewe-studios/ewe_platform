# Dock — Base plan

The original plan records approval on 15 December 2026. The revised checks await review.
Product implementation remains paused.

## Test plan

1. Set up this case. The saved layout has Preview beside Editor and the current layout has Preview elsewhere.
2. Restore the saved layout.
3. Verify the result. Preview returns beside Editor.


## Additional checks

Save a resized split with Search and Problems selected. Move Preview into Editor.
Compare all seven memberships, active panels and split sizes after restore.
Repeat the same drag while locked and unlocked. Reject duplicates.

Use the [Kit image](../../../design/explorer-review/reference/light/25-dock.jpg) and [section measurements](../checks/04-acceptance/visuals.md).

## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).
