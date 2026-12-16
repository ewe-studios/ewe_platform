# Check the Gallery assignments against Explorer

The old integration assertion reads zero keys from the [current source map](../../source-map.md).
The numbered story change replaced the old panel table. [Issue 2564](https://github.com/ewe-studios/ewe_platform/issues/2564) records the stale check.

[The integration checks][tests] compare the 84 current Gallery source names with the cards in the active Explorer frame.
Each source name and card key must occur once. The two sets have the same keys, with no renames or exceptions.
The active cards also match the Explorer reference set.
[The approved order fixture][order] uses the eight rows from `9ecf7dddb`. A separate test compares that order with the Explorer reference array.
The order check also requires 84 distinct keys in the fixture.

## Controlled results

A standalone run of the same assertions passes the clean case and rejects seven controlled changes.

| Change | Failed assertion |
| --- | --- |
| Duplicate the Badge assignment. | Gallery source names must be unique. |
| Duplicate the Avatar card. | Explorer card keys must be unique. |
| Remove the Avatar assignment. | The Avatar card has no Gallery assignment. |
| Remove the Avatar card. | Avatar is missing from Explorer. |
| Add ExtraCard. | ExtraCard has no Gallery assignment. |
| Duplicate Label in the order fixture. | Each key must occur once in the approved order. |
| Swap Label and LayoutDirection. | The approved order changes. |

## Run the integration checks

Run this command from the `foundation_ui` worktree on the Mac.
The first full run passes 48 checks. The old Gallery assertion is the one failure.
The corrected run passes all 49 checks in 552.92 seconds.

```sh
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache \
  cargo test --locked -j 2 -p component_explorer --test integration -- --test-threads=1
```

[tests]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/catalog.rs
[order]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/fixtures/approved_explorer_panel_order.txt
