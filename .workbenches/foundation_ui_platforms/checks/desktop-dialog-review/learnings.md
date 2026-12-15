# Keyboard focus inside a dialog

## 15 December 2026

A modal dialog limits keyboard focus to its own controls.
[Issue #2466](https://github.com/ewe-studios/ewe_platform/issues/2466) describes a gap in the desktop focus order.

1. Open Dialog in the desktop Explorer.
2. Open TextView Dialog and click the message.
3. Use Select All and Copy.
4. Inspect the clipboard. The first implementation leaves it empty.
5. Open Scrollable Dialog. Tab skips the scrollbar even when the wheel moves the rows.

The [desktop host](../../../../backends/foundation_ui_native/src/desktop/host.rs) gives selectable text and scrollbars a focus handle.
A focus handle lets the host send keyboard input to a control.
The [modal collector](../../../../backends/foundation_ui_native/src/desktop/modal.rs) checks inputs and application actions. It misses these two controls because they handle keys locally.
A redraw can move focus back to Cancel before Copy runs.

The host now passes its existing focus lookup to the collector after it builds the handles.
The collector skips hidden branches and disabled nodes. It keeps the existing rules for text fields and application actions.
The fix uses the same handles for focus order and keyboard input.

The [regression checks](progress.md) verify the clipboard text and keyboard scrolling.
Wheel movement alone cannot prove keyboard access. A visible label alone cannot prove that Copy reaches the message.
