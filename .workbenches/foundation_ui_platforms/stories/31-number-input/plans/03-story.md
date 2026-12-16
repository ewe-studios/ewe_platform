# Plan for NumberInput · Gallery story

Product work remains paused. This revision awaits review. See the [feature](../features/03-story.md) and [Kit image](../../../design/explorer-review/reference/light/49-numberinput.jpg).

## Test plan

1. Run the [15 cases](../checks/04-acceptance/gallery.feature) through both desktop modes.
2. Compare the [six measured rows](../checks/04-acceptance/visuals.md) and exact captions.
3. Exercise pointer, keyboard and rejected actions. Record each draft and accessible value.
4. Check that Info leaves 25 unchanged and opens no help.
5. Keep the quantity preview separate. Reject a seventh detail row.

## Implementation plan

Bind each of the six sections to independent state. Supply the exact descriptions and initial values from the linked cases.
