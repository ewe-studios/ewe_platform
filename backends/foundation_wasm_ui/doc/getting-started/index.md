# Getting started

[Manual](../index.md)

## Use it in an application

Open [custom browser mounts](../../docs/getting-started.md#mode-2-native-server-streams-to-the-browser-fullstack) to build a Rust server with item-specific routes.
It mounts a plain summary, one binary snapshot, an optional feed, and a local island.

Run the [Todo browser application](../../../foundation_ui_native/examples/ui_todo/README.md#run-the-example). The page loads an initial frame into the element named `page`.
The [Rust export](../../README.md#install-a-browser-action-host) installs Todo's local host actions. Open the add dialog to see the local action update the mounted view.
The application passes its root, actions, and transport to `createApp` before calling `boot`.
[Production browser boot](../../../foundation_ui_native/examples/ui_todo/web/app.js)

## Mount a local counter

Create an `App` and start a local signal at `0`.
Read the count in a child slot and bind a button to its setter.
Call `app.stabilize()?` after the mount. The reader applies the emitted `EWF1` frame.
Click the button and check that the count changes while the heading stays in place.

Use the [Rust-only application example](../../docs/getting-started.md) for the page and its exported entry.
Use the [event binding guide](../../docs/reactivity-and-events.md) to connect more actions.
