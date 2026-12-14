# Desktop collection input findings

A draggable scrollbar must use the same measured scroll handle as its content.
Derive thumb size from the visible length and content extent. Clamp its movement to that extent.
A full-width wrapper hides a wide row's horizontal extent from the scroll handle.
Use the content width on a horizontal axis. Keep the vertical row anchoring behavior for lists.

A tree folder needs separate named selection and expansion actions.
Return to the parent before closing its branch. Keep the selected key when its row is hidden.

A row action must carry its stable key. A node name alone supplies no submitted value.
Keep the active label sort when later rows arrive. Discard repeated keys before updating the order.

DataTable and List can share the measured VirtualList range.
Keep the row key separate from the visible range and its scroll position.
A DataTable load request stays pending for one loaded row count. A later batch changes that count.

Tree context input can use a named action attached to the selected row.
Keep the context command separate from file selection and branch expansion.

Assign a grouped table header its first column and span.
Use that same position to find the header of each body cell.

A scrollbar corner changes the tracks and hit targets.
It does not change the row order or selection.
A full view reply creates a new viewport handle. Restore the horizontal offset by the region name.
Reserve corner space only when both tracks are present.
