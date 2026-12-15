# LayoutDirection — Base plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. A named form input has focus and contains a search term.
2. Change the form from left-to-right to right-to-left.
3. Verify the result. The same input retains its focus and search term.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).
