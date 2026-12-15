# Desktop detail shell learnings

Keep the heading outside the examples' scroll container. A smaller title alone still scrolls with the sample.

Keep the detail search independent from the gallery filter.
A component from the detail list can be outside the saved gallery results.
Refresh the departing component's preview before opening another detail.

Preserve the named rail viewport and its search when the selected component changes.
Replace the named example region so each component starts at the beginning of its examples.

A narrow viewport can remove the currently focused rail control.
Route focus to the named Back control when the rail disappears.

Use the existing scroll handle to reveal the selected row on mount.
Keep the rail and examples in separate viewports so each region can scroll by itself.

Use wheel input to verify an ordinary example viewport.
The headless direct offset helper needs a tracked scroll handle.
The example viewport can scroll without that handle.

Use the headless Metal renderer to check pixels without opening a native Foundation window.
Keep its diagnostic setup out of the application delivery.
