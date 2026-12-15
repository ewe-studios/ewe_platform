# Stories scroll results

The guarded macOS Local fixture reached the end of Stories with a wheel event.
The final Messages case opened. Back returned to the scrollable Stories list.
The fixture sent its event to its own window.

The macOS capture before the fix places the first story at vertical position 2048 points.
After the fix, the search field measures 48 points tall and the first row is visible.

Chromium wheel input at 1320 pixels and touch input at 390 pixels reached the final Messages case.
The End key also reached the last case at both widths.
The case opened and Back returned to the Stories list in both viewports.

The Linux and Windows native results remain open.

[Check steps](check.md)
