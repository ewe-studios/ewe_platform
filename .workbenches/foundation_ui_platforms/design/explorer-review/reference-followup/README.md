# Historical desktop reference follow-up results

The product source is [signed revision 3bea8267d](https://github.com/ewe-studios/ewe_platform/commit/3bea8267d2e829559577bf4d439cbbc5d24c9d9d).
The macOS Metal renderer ran in a windowless test host. The follow-up recorded 348 captures across four viewports.
The product tests used the same revision. They covered Local and signed Server behavior.
The macOS run passed all 136 headless tests and all 46 integration tests. The run ignored zero tests.

Use the [GPUI Kit visual reference](../README.md) for design.
The [desktop continuation brief](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#continue-the-reference-examples-after-the-desktop-corrections) records the reviewed scope.

## Checks and observations

- Both capture routines used the same product revision. The Button routine reran with a corrected pointer event hook.
- The four viewports each contained 70 component captures, three Story captures and 14 Button captures.
- The month and year selectors remain centered at both widths. The detail still reaches the two-month travel example.
- Each Input suggestions capture shows the typed query and a highlighted choice.
  The Next match button extends past the popup border at both widths. [Issue 2467](https://github.com/ewe-studios/ewe_platform/issues/2467)
- The Chart captures show updated paint and series summaries. The automated tests verify guide actions separately.
- The Tree context capture shows the selected file and its available commands. It does not reproduce disk loading.
- The [coverage checklist](../../../checks/explorer-coverage/README.md) lists the remaining platform, accessibility and reference differences.
