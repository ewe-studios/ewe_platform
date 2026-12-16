# GridLayout — Story plan

This revision is proposed. Product implementation remains paused.

## Test plan

1. Set up this case. The editable Dashboard contains a card that has moved.
2. Choose Reset layout.
3. Verify the result. The original card bounds return.
4. Set up the second case. The Dashboard example has more than one card across.
5. Enable One column.
6. Verify the result. The Dashboard cards occupy separate rows in one column.
7. Turning Editable off prevents the same drag from moving the card.

## Implementation plan

Run all 19 examples in both delivery modes. Compare full report strings after each committed change.
Check the two grids independently. Compare lower header and body drags over the same distance.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Light reference](../../../design/explorer-review/reference/light/31-gridlayout.jpg) · [Measurements](../checks/04-acceptance/visuals.md) · [Cases](../checks/04-acceptance/gallery.feature)
