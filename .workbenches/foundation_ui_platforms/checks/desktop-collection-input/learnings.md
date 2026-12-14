# Desktop collection input findings

A draggable scrollbar must use the same measured scroll handle as its content.
Derive thumb size from the visible length and content extent. Clamp its movement to that extent.
A full-width wrapper hides a wide row's horizontal extent from the scroll handle.
Use the content width on a horizontal axis. Keep the vertical row anchoring behavior for lists.

A tree folder needs separate named selection and expansion actions.
Return to the parent before closing its branch. Keep the selected key when its row is hidden.

A row action must carry its stable key. A node name alone supplies no submitted value.
Keep the active label sort when later rows arrive. Discard repeated keys before updating the order.
