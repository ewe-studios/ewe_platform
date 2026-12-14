# Desktop layout and menu findings

A dock panel keeps the same name when it moves.
Save group order, split anchors, and selection with the names.
An unknown anchor or a repeated panel makes the saved layout invalid.

A grid drop target must represent an available cell.
The registered action receives the dragged tile name.
The layout model must also reject a collision if the target changed during the drag.

The first divider test reaches 115 when the lower bound is 100.
A slider maps the pointer to a fraction of its track.
A divider adds the pointer displacement to the starting pane size.
Keep the preview separate from the committed size. Use the same bounds for pointer and keyboard input.

The Menu baseline leaves focus on the closed trigger after Down.
The action reference belongs to the application. The native host uses the same reference for the trigger and key.

A narrow viewport gives a flexible pane 180 pixels from its requested width of 240 pixels.
Keep a fixed pane at its committed size. Let the neighboring content absorb the width change.
