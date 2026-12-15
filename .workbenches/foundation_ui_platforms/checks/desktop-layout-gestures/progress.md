# Desktop layout and menu input

The macOS simulated desktop suite passes 43 tests with zero ignored. Five tests cover layout gestures and fixed panes.
The Dock test moves a panel to a named split. Its saved layout keeps the group, panel, and active selection.
The GridLayout test rejects an occupied cell and locked editing. An available cell accepts one move.
The Resizable test previews the clamped pane width. Release commits once. End moves to the upper bound.
The simulated accessibility tree reports the divider role and current value.

The macOS Menu check opens a nested menu, dismisses it, and restores the opener focus.
The keyboard shortcut and the menu item reach the same named Search action.

The simulated check uses an in-memory application snapshot. Physical input and assistive technology remain separate.
The shared model suite passes three checks with zero ignored.
The fixed pane keeps 240 pixels of width in both test viewports. Multiple-cell grid tiles remain open.
