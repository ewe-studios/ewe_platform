# Input review progress

## 2026-12-15

Fifteen headless checks and three integration checks cover the outcomes in the [test record](check.md).
The first shared build stopped before test execution because MacSSD had little free space.
The second build stopped during storage maintenance. The next shared run uses the managed compiler cache.
[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks remaining coverage.

The managed desktop run executes eight Input checks before the control changes.
Two checks pass. The phone field preserves digits, and the order form preserves the typed name.
Six checks fail. Escape leaves `savedx` in the submitted field.
The prefilled, formatting, appearance and locked examples are missing. The focused readout returns no text.

The first change adds public field options and a named clear action.
The desktop host uses the same change event for Escape and the clear action.
The panel uses these controls for its draft, formatting, appearance and locked field examples.

### Desktop behavior

Each desktop case exercises Local and signed Server modes on macOS.
The [test module](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs) checks named controls and keyboard input.
The first successful shared desktop run passes 73 selected checks, including eight Input checks. It excludes 46 other checks.

The first run covers eight sections. The next run expands the set of checked behaviors.

### Integration checks

The decimal and pattern check passes. The existing submission check also passes.
The new mobile view check finds a desktop focus readout in the first mobile frame.
The panel now creates this readout only for the desktop host.
The next run passes all six selected integration checks, including all three Input checks. It excludes 40 other checks.
The Android and iOS frames keep the phone and message fields and omit the desktop focus readout.
The desktop readout still tracks public drafts. This check covers generated view data. It does not verify device rendering.

### Additional desktop examples

The five new checks initially fail because the panel lacks the corresponding controls.
The next checks confirm that the search fields reject unsupported symbols and keep separate drafts.
Backspace deletes one complete image reference. The save and restore actions preserve both reference identifiers.
The content check must identify a password field by role and label. A separate text label can have the same name.

The twelve content purposes pass in Local and signed Server modes.
Both security code snapshots report three mask characters before editing and four afterwards.
The context menu, copy and paste, list matches and variable insertion pass in both modes.

### Further keyboard checks

The first keyboard run finds three gaps.
The rendered label omits the live draft. A named text query alone misses this error.
The arrow keys do not highlight a match. Copy after Shift+Left does not select a complete reference.
The next change routes the focused draft through the text renderer and exposes the current focus in the accessibility snapshot.
The named editor now treats an atomic range as one unit for selection and deletion.
Suggestion controls respond to the arrow keys. Enter can accept a match or submit unrestricted text.

### Current result

All fifteen desktop Input checks pass in the next shared run.
The eight [original checks](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs) now check the separate rendered label.
The seven [additional checks](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs) cover input purposes, composition, clipboard commands, inline references, search and completion.
The test restores the reference identifier after undo. The list accepts a highlighted match and unrestricted text separately.
The variable field accepts the highlighted variable or submits the draft when no menu is open.

The [coverage checklist](../explorer-coverage/03-forms.md#input) still tracks layout, size variants and simulated remote lookup.
The current suggestion list filters local sample values.

The shared verification on 15 December 2026 passes 27 selected desktop checks and three selected integration checks.
This includes all fifteen Input desktop checks and all three Input integration checks.
The desktop filter excludes 109 other checks. The integration filter excludes 43 other checks. Neither run ignores a selected test.

### Suggestion popup containment, issue 2467

The [popup check](check.md#suggestion-popup-targets) reproduces the defect in both delivery modes at both widths.
At 640 points the popup ends at 243 and Next match ends at 332.
At 1320 points the popup ends at 543 and Next match ends at 632.
The action extends 89 points outside the popup in all four cases.
Previous match and Next match now use consecutive rows in the existing popup.

The shared macOS run passes all eight `input_examples::` checks with no ignored checks. The filter excludes 129 other checks.
The two actions stay inside the popup at both desktop widths in Local and signed Server modes.
Both targets meet the 44-point minimum in each direction.
The pointer test moves the highlight to the second suggestion and back. The draft remains `gpu`.
The new light and dark captures still need review at both widths.

### Input size and width review

The initial tests fail at 640 points. The panel has no XSmall action.
The phone field starts at 37 points and measures 400 points wide.
The panel starts at 20 points and measures 600 points wide. Its center is 83 points to the right of the field center.

The desktop example now offers four size choices and a centered field column with a 512-point maximum width.
The size action refreshes named fields and selection controls without replacing the panel.
Both focused tests in `input_sizes::` pass on macOS. No test fails or runs with the ignore flag.
The checks use Local and signed Server modes at 640 by 760 and 1320 by 1000 points.
All 23 measured fields grow from XSmall through Large. Both drafts stay intact. The submission count stays at zero.
Reset restores Medium and the initial field heights.
The phone field sits within one point of the panel center. The other measured rows share its edges.
The action targets stay inside that column.

The earlier combined run stops before these two tests. Only the focused run supplies this result.
Text alignment, custom appearance, text color, icon actions and simulated remote lookup remain open.

## 2026-12-16

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) maps each of the eighteen original desktop tests to a replacement.
The [migration record](../explorer-test-migration/input.md#desktop-behavior-and-rendering) lists each original assertion and its new owner.

The shared steps preserve the keyboard and pointer clear paths.
Typed targets let the same cases run with Local or in-process Server delivery.
The renderer measures the exact desktop bounds and checks the separately announced draft label.
The shared scenarios keep the focus, submitted text, private values and token reference assertions.

The scoped Rust format check and standalone compiler metadata check pass on the arm64 Mac.
The compiler expansion confirms 84 cases per mode and four renderer checks.
The two story coverage checks and the source link check also pass.
All 18 original checks and 172 replacements pass in the same Cargo test build on macOS.
The 168 named cases and 22 renderer probes fail at their intended checks when a captured result changes.
The final build passes all 172 replacements after the 18 original registrations and three source modules retire.
Discovery lists 84 Local cases, 84 in-process Server cases, and four renderer checks for Input.
The [desktop verification record](../explorer-test-migration/input.md#verification-of-the-desktop-split) gives the run times and assertions.
Live signed Server, native devices, browser, Apple mobile, Android and Kit visual comparison require separate results.
