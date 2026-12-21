# Desktop Tabs review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks desktop coverage.
The [navigation checklist](../explorer-coverage/04-navigation.md#tabs) lists the eight examples.
The [approved plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#extend-desktop-coverage-in-parallel) requires behavior tests before implementation.

The shared macOS runner uses a simulated desktop window.
Local mode runs actions on the device. Signed Server mode sends actions with signed view state to the host.
The [Tabs tests](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs) cover both modes.

## First run before the pinned source audit

The shared run uses the working tree based on `be398a401` with the review changes.
The logs are in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.

- `reference-followup-managed-combined.log` records six initial failures. The original panel lacks the example rows and editing controls.
- The toolbar test follows the initial run and precedes the toolbar change.
- `reference-followup-managed-final.log` records 73 passing desktop checks. The filter excludes 46 checks.
- The same log records six passing integration checks. The filter excludes 40 checks, including the separate Tabs integration test.

The [gallery preview](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs) keeps Overview and Details on one line.
The preview selection and assigned navigation checks pass.
The Tree file and folder checks also pass with the shared secondary pointer action.

## Corrective tests

The [source audit](learnings.md#pinned-source-audit) identifies differences between the first implementation and the pinned story.
The [first view](../../design/explorer-review/reference/light/75-tabs.jpg) and [second view](../../design/explorer-review/reference/light/75-tabs-page2.jpg) show the controls.
The source defines the action bindings.

The shared log `reference-followup-tabs-corrective-baseline.log` records the ten revised cases.
The general keyboard, pointer and disabled choices case passes. The other nine Tabs cases fail.
This result replaces the initial seven cases as evidence for reference coverage.
The shared log `reference-followup-tabs-tree-input-final.log` records the corrected implementation.
All 35 selected desktop checks pass. The filter excludes 96 checks.

- Lines 178, 182 and 187 record the navigation, gallery preview and catalog keyboard regressions.
- Lines 192 through 274 record ten passing Tabs cases in Local and signed Server modes.
- Line 362 gives the desktop result.
- Lines 368 through 370 record one passing integration test. The filter excludes 45 checks.

The [integration test](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/tabs.rs) checks one accepted selection and an unchanged count after a duplicate selection.
This run includes the corrected code. The earlier standalone pass used the first implementation.

| Example | Checklist lines | Corrective test scope |
| --- | --- | --- |
| Tabs | 208–255 | Keep the arrows, Inbox and ellipsis passive. Move focus past Profile with the keyboard. |
| Underline Tabs | 258–277 | Accept Profile. Share its selected position with the other static strips. |
| Pill Tabs | 280–299 | Reject Profile activation. Keep the full documents label in More. |
| Outline Tabs | 302–321 | Preserve the full label, disabled choices and shared selection. |
| Segmented Tabs | 324–339 | Move from Assistant to Calendar. Exempt icons from width limits. |
| Folder Tabs | 342–390 | Keep the plus icon passive. Let the close icon click reach the enclosing tab. |
| Dynamic Tabs | 393–466 | Retain one tab. Scroll to new tabs. Preserve the selected position on close and identity on drag. |
| Filling Space | 469–484 | Share the strip equally at 1320 × 1000 and 640 × 760 pixels. |

The toolbar tests cover four sizes, unlimited width and four width limits.
More starts off. Six strips can list all their choices through separate named menu entries.
The editing tests cover all three menu commands and keyboard reorder.
They check both halves of the drop target in each text direction.
The selection tests check accessible names, the tab list role, the tab role and the selected state.
The checks also verify disabled controls, reset, focus recovery and two window widths.

## Open checks

Compare the rendered examples with both reference views at both widths in light and dark themes.
Check icons, borders, spacing, clipping, folder controls and the dynamic menu.
Check large text, right-to-left appearance and spoken output with a screen reader.
The simulated accessibility tree records labels and states. It cannot prove what a screen reader speaks.
Keep the visual review open until the capture owner records the results.
