# Desktop overlay trigger findings

The existing anchor attaches a supporting pane to its named control.
The desktop host keeps pointer state for the trigger and pane together.
Keyboard focus can show the same supporting pane.
Escape dismisses a hint locally. The popover sends its existing named cancel action.
When the response removes the popover, the host finds its trigger in the new frame and restores focus.
