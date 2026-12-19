# DataTable gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs)

Compare the [measured sections](visuals.md) against both Kit images. Use one stock table.
Run all 27 examples on a fresh local desktop and a fresh in-process server desktop.
Compare generated data by record identity. Use the fixed examples only for sorting and export precision.

**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

The specification (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs`) groups these examples into 25 gallery cases.
Three supplemental checks bring the local total to 28 cases per mode.
Record failures and missing observations separately. Keep the product comparison open.

- [Light appearance · top](../../../../design/explorer-review/reference/light/20-datatable.jpg)

[Dark appearance · scrolled](../../../../design/explorer-review/reference/dark/20-datatable.jpg)

Run the supplemental `lazy_completion` case in both modes.
Follow the [last batch checks](visuals.md#verify-the-last-incremental-load) for the spinner and footer.

## Match each example to the desktop case

Use the same mapping in both delivery modes. Record each observation before continuing to the next action.
The first activation in `price` checks the descending mark. Compare the intermediate record order manually.
The second activation checks the ascending mark, values and order.
The first drag in `widen` checks the heading, cells and symbols. The disabled drag checks the heading width.
After the disabled drag, compare the cell widths and symbol alignment manually.
Keep the supplemental `size_48`, `header_40` and `lazy_completion` checks separate.

| Gallery example | Desktop case |
| --- | --- |
| Open DataTable | `open` |
| Choose Cell 5:3 | `cell_53` |
| Choose Cell 10:7 | `cell_107` |
| Choose Clear Selection | `clear` |
| Choose Bottom | `bottom` |
| Choose Top | `top` |
| Read Rows | `rows` |
| Choose 8 extra columns | `extra` |
| Sort descending by price | `price` |
| Sort ascending by price | `price` |
| Widen Name | `widen` |
| Keep Name width with Column Resize off | `widen` |
| Move Symbol before Name | `reorder` |
| Scroll right | `pinned` |
| Enable Striped Rows | `stripes` |
| Turn Loading on | `loading` |
| Enable Group Headers | `groups` |
| Extend the final group before Price | `extend` |
| Export CSV to an available destination | `export` |
| Export CSV again | `blocked` |
| Compare the visible headings and descriptions | `description` |
| Read Options for DataTable | `options` |
| Open Export CSV | `prompt` |
| Cancel the export | `cancel` |
| Scroll the financial columns horizontally | `quotes` |
| Read the initial controls and footer | `initial` |
| Choose Descending on Symbol | `symbol` |
