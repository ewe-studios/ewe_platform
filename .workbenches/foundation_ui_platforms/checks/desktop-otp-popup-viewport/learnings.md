# Desktop verification codes, popups, and viewport findings

Both the verification field and the desktop renderer use one digit policy.
The field supplies its length while the desktop keeps partial digits out of application actions.
The popup follows the trigger's measured location. It leaves ordinary layout and fits against the viewport.
An orphaned popup has no trigger to attach to.

A scroll handle reports the first visible row and its offset.
The host captures the row by name before a new frame and resolves that name with the new layout.
The new layout can have different internal element handles and a different row index.
The existing positioner chooses where the popup fits after the renderer gives it the trigger's bounds.
