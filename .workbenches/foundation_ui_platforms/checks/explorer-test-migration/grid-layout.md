# GridLayout test migration

[Story 56](../../stories/56-grid-layout/STORY.md) covers a dashboard with movable cards.
The [acceptance specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/grid_layout/spec.rs) checks user outcomes.
The [renderer integration test](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/grid_layout_simulated_desktop.rs) keeps panel geometry and keyboard input evidence.

| Original assertion | Acceptance replacement | Renderer integration evidence |
| --- | --- | --- |
| `desktop_review_grid_keeps_occupied_cell_and_move_target_inside_the_panel` checks both target bounds at 1320 and 640 pixels. | No acceptance case replaces bounds. | Keep both named target bounds inside the panel at both widths. |
| Dragging Activity into the occupied cell leaves the result as `Ready`. | `occupied_drop_preserves_separate_cells` checks `Ready` and separate card cells after the drag. | Pointer input remains in the shared desktop driver. |
| Dragging Activity into the available cell changes the result to `Tile moved`. | `available_drop_moves_activity` checks `Tile moved` and the changed cell order. | Pointer input remains in the shared desktop driver. |
| The column control receives focus. Enter changes the arrangement. Activity moves below Status. | `enter_reflows_the_moved_cards_to_one_column` checks the focused control, Enter action, shared left edge, and separate rows. | Keep focus, Enter, and visible vertical order in the renderer test. |
| `sample_outcomes::grid_layout` checks Reset returns the result to `Ready` and restores the original shared row. | No replacement is claimed. | Reset remains in the sample outcome check. |

The acceptance target registers three cases in Local mode and three in in-process Server mode.
Each case opens a fresh panel, resizes it to 1320 and 640 pixels, and enables editing.

## Verification

On the Mac, the focused Cargo run passed nine tests in 47.99 seconds.
It passed six acceptance cases, one renderer case, and the retained Rating and Pagination cases.
The desktop target discovered 1,006 tests after the migration.
The story coverage check reported zero problems.
Rust formatting and `git diff --check` passed.

```sh
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance -- 'grid_layout::' 'grid_layout_integration::' desktop_review_rating desktop_review_pagination
```

Five controlled wrong-observation runs passed. Each acceptance observation failed in both delivery modes after corruption.
The renderer checks rejected one overflow bound and one wrong card order.

| Case | Controlled observation | Expected failure |
| --- | --- | --- |
| Occupied drop, Local and Server | Replace `Ready` with `Tile moved`. | The result check fails. |
| Available drop, Local and Server | Replace `Tile moved` with `Ready`. | The result check fails. |
| One-column Enter, Local and Server | Replace the one-column arrangement with the one-row arrangement. | The card arrangement check fails. |
| Renderer overflow | Move the captured target bound beyond the panel edge. | The containment check fails. |
| Renderer row order | Replace the Activity bound with the Status bound. | The vertical order check fails. |

## Scope still pending

Live desktop, signed Server, browser, Apple mobile, Android, and Kit visual evidence need separate checks.
