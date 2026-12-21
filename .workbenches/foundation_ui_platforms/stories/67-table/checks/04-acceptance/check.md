# Table gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/74-table.jpg)

Use [the section measurements](visuals.md) for the light comparison.
Run the Table acceptance module in local and in-process server modes.
Record each failure and each check that needs visual inspection. No dark Table capture exists in the reference set.

## Desktop observations

The proposed driver uses named targets. For example, table-default-row-4-method identifies the fourth payment cell.
A suffix of -text identifies the text bounds inside a cell. A suffix of -tag identifies the status outline.
The driver checks named rectangles within one logical pixel at the reference viewport.
It checks the requested invoice widths in a separate scenario.
Missing targets leave the corresponding result open. Record the actual target and measurement before claiming a match.
Use [the manual checks](visuals.md#manual-evidence-still-required) for details outside these observations.

## Rust correspondence

The fifteen examples map to eleven Rust scenarios in each mode.

**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

The proposed Rust scenarios use the repository path `backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/table/spec.rs`.

| Gallery observation | Rust scenario |
| --- | --- |
| Initial sections and invoice values | `open_table` |
| Status and payment | `status_and_payment` |
| Total and caption | `total` |
| Six Bordered invoices | `bordered` |
| Five size transitions in example order | `change_size` |
| Page heading and description | `description` |
| Alternate fills | `stripes` |
| Default highlight | `hover_default` |
| Transfer and recovery | `transfer_hover` |
| Column widths and alignment | `column_geometry` |
| Fixed tag dimensions | `fixed_tags` |

Run the five size examples consecutively on one page in each mode. Do not reopen Table between choices.
Each choice supplies the starting size for the next example. Compare both returns to Medium with the initial row heights.
The Rust scenario checks the menu before each choice and reads the control after each choice.
Reopen the menu after the final choice to confirm that only Medium has a check mark.
