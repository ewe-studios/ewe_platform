# Desktop Tag review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Tag checklist](../explorer-coverage/06-visuals.md#tag).
The [plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) requires both filled and outline tags to read Danger.
See the [source audit](learnings.md).

The [scenarios](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tag/spec.rs) describe one comparison or size change each.
The [domain steps](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tag/dsl.rs) check the evidence from each action.
The [protocol](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tag/protocol.rs) defines the observations that each host supplies.
The [desktop registration](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tag/desktop.rs) registers local and signed server fixtures.

The [desktop driver](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tag/infra/drivers/desktop.rs) requests visible text and bounds from the native application.
Each size action presses a named choice once. The driver waits for the displayed size to change before measuring the labels.

| Scenario | Evidence requested |
| --- | --- |
| Compare Danger | Read both labels from one window. Check that the filled example appears above the outline example. |
| Compare styles | Read both lists in display order. Each list ends with Custom after six standard labels. |
| Compare shapes | Read the six standard labels in each row. Require Custom to be absent from these rows. |
| Read colors | Read 18 names in display order. Check that no nineteenth tag appears. |
| Choose Large | Check that both Danger tags grow. |
| Choose Small or XSmall | Check each choice separately. Both Danger tags shrink from Medium. |
| Restore Medium | Enlarge the examples. Check that Medium restores the original widths and text. |

The shared macOS runner stores logs in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
The first build fails in `desktop-specs-tag-link.log` before any scenario runs.
The native desktop build completes in `controls-spec-native-list-observer.log`.
Lines 109 to 124 list eight scenarios for each delivery mode. This check lists tests without running them.
The baseline needs an isolated desktop. The shared runner has no isolated desktop available for this run.
The panel and its styles stay unchanged until the baseline shows the missing outcomes.
Next, run the 16 cases on the isolated desktop. Record the failures before changing the panel.

## Open checks

The native observer supplies text and bounds. These do not prove the fill, border, corner radius or selected button state.
Check these properties separately. Check the gallery preview, keyboard navigation, spoken output and the reference size menu separately.
Compare light and dark themes at both widths. Check color contrast and individual swatches.
