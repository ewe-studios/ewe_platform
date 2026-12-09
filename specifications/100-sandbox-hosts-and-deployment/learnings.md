# Design evidence

The existing demo exports a guest disk and checksum. [Guest build guide](../../examples/sandbox-agent-demo/README.md)

The separate Python example runs ordinary web services. [Python service](../../examples/firecracker-sandbox-demo/server.py)

The mesh already supplies a private network connector. [WireGuard connector](../../backends/foundation_wireguard/src/native/overlay_connector.rs)

Existing examples prove local components. The remote travel scenario requires a separate Mac-to-host run.
