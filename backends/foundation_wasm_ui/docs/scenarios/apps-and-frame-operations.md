# Application setup and frame operations

Follow the [browser application guide](../getting-started.md) to mount a Rust view.
For a server-owned view, run the [item router](../getting-started.md#mode-2-native-server-streams-to-the-browser-fullstack).
The router sends one complete snapshot and can send later frames on a separate feed.

## Install a theme before building content

Pass the generated theme to the application before you mount its first view.
The browser uses its stylesheet when the view appears.
See [theme setup](../theming.md) and the [shared Todo theme](../../../foundation_ui_native/examples/ui_todo/src/theme.rs).

## Mount content before a script

Create named elements before a script reads them. Put a scoped script inside its owner.
The island in the [complete item example](../getting-started.md#add-the-page) reads its local badge when the island connects.
It changes the badge from **Local label** to **Island ready**.

## Toggle a signal from a button

Read the signal in the slot that shows its value. Bind the button to a setter.
Call the normal application flush to send the resulting text change.
See the [event and signal guide](../reactivity-and-events.md) for the mounting code.

## Preserve the effect of retired operations

Send the current shared operations for element creation, placement, text, properties, and events.
Send table data through the data fields. Render operations use the current binary frame, not the retired operation representations.
Inspect the [wire writer example](../../../foundation_ui_wire/examples/frame_writer.rs) and [frame reader](../../runtimes/foundation-ui-frames.js).
