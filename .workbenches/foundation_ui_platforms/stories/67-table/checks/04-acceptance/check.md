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

## Observed results (2026-12-24, `foundation-ui/stories-embedded-media`)

- Gallery module: `backends/foundation_ui/src/stories/explorer/panels/collections/table_gallery.rs` renders the Kit `Default` and `Bordered` invoice tables with `foundation_ui::components::collections::Table`, `TableHeader`, `TableRow`, `TableCell`, `Tag`, and `Menu` while preserving `table-sample-grid`, `table-header-shared`, `table-style`, `table-change-style`, and `table-reset` for workflow tests.
- `foundation_ui` strict Clippy (`cargo clippy --locked -p foundation_ui --no-deps --features stories --tests -- -D warnings`): passed with zero warnings.
- `foundation_ui` tests (`cargo test --locked -p foundation_ui --features stories`): 145 passed, 0 failed (3 acceptance, 5 toolbar, 54 shared including 3 `grouped_table::*` tests, 82 units, 1 doc-test).
- `component_explorer` integration tests (`cargo test --locked -p component_explorer --test integration -- panels server_sessions::diff_table_tree`): 19 passed, 0 failed (16 `panels::*` tests including `panels::collections::collection_details_demonstrate_the_eight_named_controls`, 1 `server_collection_interrupt_and_message_panels_open_all_twenty_eight_details`, and `signed_table_updates_size_without_affecting_sibling_session`).
- `component_explorer` desktop headless Table acceptance tests (`cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance -- table:: --skip datatable:: --test-threads=1`): 22 passed, 0 failed (all 11 scenarios in `desktop_local` and all 11 scenarios in `desktop_in_process_server`).
- `desktop_visual_compare` (`EWE_VISUAL_FILTER="67-table,80-diff"`): `67-table` light stage (`1772x1586 -> 921x824`) passed with `SSIM 0.721`, `DeltaE 4.73`, `MeanDiff 10.88`, `DiffPct 34.1%` (`side_by_side_light.png`).

## Remaining gaps

- Run `cargo clippy --locked -p component_explorer --no-deps --all-features --tests -- -D warnings` cleanly once sibling test/gallery lint fixes in `kbd`, `native_menu`, `tag`, `tooltip`, `button`, and `settings` land (`table` files have zero clippy warnings).
- Add a dark Table reference image when Kit captures one.
