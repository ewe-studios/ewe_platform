# DataTable — Story plan

The earlier plan records approval on 15 December 2026. This revision awaits review. Product implementation stays paused.

## Test plan

1. Set up this case. The full data set includes the target cell.
2. Choose “Cell 5:3” from Go To.
3. Verify the result. The target cell enters the viewport.
4. Set up the second case. The Options menu is open and a cell is selected.
5. Choose Clear Selection.
6. Verify the result. The cell selection mark disappears.
7. Export the current data and compare the header and row values in the comma-separated values file.

Use the [27 examples](../checks/04-acceptance/gallery.feature) and [section measurements](../checks/04-acceptance/visuals.md).
Run each example locally and through the in-process server with a fresh desktop.
Check the initial menu marks, scroll ranges, pinned edges, sort icons and export precision.
Compare the light top and dark scrolled states separately. Keep unsupported observations open.

[Light Kit image](../../../design/explorer-review/reference/light/20-datatable.jpg) · [Dark Kit image](../../../design/explorer-review/reference/dark/20-datatable.jpg)

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Kit visual references](../research/01-source.md#reference-images)
