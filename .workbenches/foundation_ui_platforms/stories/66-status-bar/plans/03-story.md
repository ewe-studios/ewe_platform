# StatusBar — Story plan

The previous plan records approval on 15 December 2026. These revisions await review. Product work remains paused.

## Test plan

1. Set up this case. Editor displays Ln 12, Col 34 and Rust.
2. Inspect the Editor and Alignment examples.
3. Verify the result. The editor values remain readable and the alignment example keeps distinct regions.
4. Set up the second case. The Editor status bar displays Ln 12, Col 34.
5. Activate Ln 12, Col 34.
6. Verify the result. A notification reads “Go to Line/Column”.
7. Static status text does not dispatch an action.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Kit visual references](../research/01-source.md#reference-images)

## Complete gallery comparison

1. Run all [13 scenarios](../checks/04-acceptance/gallery.feature) locally and through the in-process server.
2. Match [Editor](../checks/04-acceptance/visuals.md#editor), [Application](../checks/04-acceptance/visuals.md#application) and [Alignment](../checks/04-acceptance/visuals.md#alignment) in order.
3. Start each command with a fresh example. Compare all five notices and three hints.
4. Reject changes to passive values and any extra alignment row.
5. Record remaining manual checks with the [light reference](../../../design/explorer-review/reference/light/71-statusbar.jpg).
