# Design evidence

The existing demo exports a guest disk and checksum. [Guest build guide](../../examples/sandbox-agent-demo/README.md)

The separate Python example runs ordinary web services. [Python service](../../examples/firecracker-sandbox-demo/server.py)

The mesh already supplies a private network connector. [WireGuard connector](../../backends/foundation_wireguard/src/native/overlay_connector.rs)

Existing examples prove local components. The remote travel scenario requires a separate Mac-to-host run.

## Operator and package compatibility

The new operator uses the same command parser and installation task as the existing entry point.
The existing release archives keep their internal file name. The installer exposes both command names.
The macOS check compares the executable bytes and verifies the signature on the new path.

## Worker class relocation

The Worker export names identify existing Durable Objects.
Keep the state keys and migration tags when class behavior moves to a library crate.
The sandbox-only plan uses the Worker build that excludes the agent dependency.
