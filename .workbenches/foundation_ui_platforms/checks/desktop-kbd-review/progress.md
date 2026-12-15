# Desktop keyboard hint review

## 15 December 2026

The [catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/catalog.md) asks readers to distinguish plus, minus and Escape.
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) covers the desktop panel.
[Issue 2489](https://github.com/ewe-studios/ewe_platform/issues/2489) tracks the [source gaps](learnings.md).

The [specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/kbd/spec.rs) defines nine scenarios.
Local mode runs actions on the computer. Signed Server mode sends signed requests to a service.
Both fixtures use the same scenarios.

- Check plus, minus and Escape in three separate visits.
- Read both modifiers on each letter. Read Backspace, slash and Enter separately.
- Compare each outlined hint with its plain version.
- Read the literal labels. Check the outlined choice separately.
- Search for Kbd and read the three catalog hints in the preview.

The desktop driver requests visible text and bounds from the accessibility service.
It samples the left edge of the relevant hints to distinguish outlines from plain fills.
The preview check excludes the detail hint.

Formatting passes for the new test files.
The macOS runner lists all 18 tests in `controls-spec-native-list-observer.log`.
Local and Signed Server each list nine tests.
The runner did not execute them. The next check runs both modes on an isolated desktop.
The panel remains unchanged.
