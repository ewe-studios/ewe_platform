# GridLayout — Base plan

This revision is proposed. Product implementation remains paused.

## Test plan

1. Set up this case. Orders and Visitors start at columns 6 and 9 in Free mode with Prevent collision on.
2. Drag Orders three columns right onto Visitors.
3. Verify the result. Orders stays at column 6 and Visitors stays at column 9.


## Implementation plan

Compare all seven areas before and after a rejected move. Check the locked Notes tile separately.
Clamp Revenue at three by two and Conversion at eight by four. Keep selection separate from the saved report.
Record the scenario evidence against [the feature](../features/01-base.md).

[Light reference](../../../design/explorer-review/reference/light/31-gridlayout.jpg) · [Measurements](../checks/04-acceptance/visuals.md) · [Cases](../checks/04-acceptance/gallery.feature)
