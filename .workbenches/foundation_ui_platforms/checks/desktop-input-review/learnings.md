# Input review findings

Use the desktop host's `draft_value` to check editable text.
The mounted value can differ from the local draft while the user types.
The quantity story needs an actual name before invalid input. Comparing two empty values cannot prove preservation.

A phone number has two representations. The application needs the accepted digits.
The display shows separators. Check both after replacing a digit.

Escape must update the host draft and the application value together.
The clear button needs the field name to restore keyboard focus.
A focus readout must require explicit consent from the field.
A masked field must keep its text private even when it has keyboard focus.

The managed run confirms that the clear action needs focus restoration after keyboard and pointer activation.
The order form keeps the name `ada` when 2001 fails and 200 succeeds.
An edit test alone cannot verify a font, text color or alignment. Compare the rendered field with the reference.

The desktop renderer owns the focused value. A mobile host cannot update this readout.
Check the generated view for each mobile host before showing a desktop control on a shared panel.

The final integration check confirms that the guard removes the fallback from both mobile frames.
The desktop focus check still passes in both delivery modes.

The desktop accessibility helper reconstructs the view. The previous version copies only the mounted values.
The new version passes the local drafts into that view. This includes edits that the user has yet to submit.
A label and a password field can share a name. Match the password role before checking its masked value.

An early privacy check searches the entire serialized tree for four digits and fails.
That run saves no tree. Its exact match remains unknown.
Later diagnostics find no match in the updated tree. The security code exposes only mask characters before and after editing.
The current test checks the strings of every accessibility node and the exact mask length on the password control.

The original readout check exercises the text query and misses the renderer.
Inspect the separate label in the painted accessibility tree. Preserve the actual focused field when creating the snapshot.

The renderer now exposes the same live public value that the user sees.
The separate label check detects a stale display even when the named text query returns the expected value.
A range around an inline reference also controls keyboard movement. Shift+Left can now select a full image label for copying.

The Input detail scrolls with a wheel event. The direct scroll helper requires a tracked handle that this view does not expose.
The original row needs more space than the 188-point content column.
Adding both buttons to the existing vertical stack lets each label use the available width.
Measure the popup border and pointer targets separately. An arrow key can activate an action outside that border.

The first width check compares the phone field with the visible panel, instead of comparing only the fields with one another.
Equal field widths alone can still leave the whole group against the left edge.
Changing the field utility classes on named nodes lets the host keep unsent drafts and the application state.

The migrated acceptance cases replay the same edits before each named action.
Change the observed result after those edits to check the named assertion.
The action result is the observation when a case checks whether a field accepts focus or activation.
Run each renderer fault in both modes. A fault at the wide width must leave the narrow width result intact.
