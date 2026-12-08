# Progress

## Approval and assignment

The owner approves implementation of all seven features on December 9, 2026.
The assigned worker owns implementation, verification, and delivery on branch
`spec/100-sandbox-hosts-and-deployment`.
The draft pull request targets `docs/sandbox-operator-guide` (pull request #1617).

## Delivery

| Feature | State | First required evidence |
| --- | --- | --- |
| 01 Operator and target | In progress | Install the release and select the default or explicit driver. |
| 02 Host registration | Assigned | Pair a device and reconnect from a second network. |
| 03 Named routing | Assigned | Resolve a saved name and reject an ambiguous name. |
| 04 Project deployment | Assigned | Start a Python service and verify the selected guest kernel. |
| 05 Cloud hosts | Assigned | Deploy the native and Wrangler Worker examples and verify container isolation. |
| 06 Presets | Assigned | Deploy the agent service and receive a streamed response. |
| 07 Address reporter | Assigned | Report a change, retry a failure, and use both destinations. |

Start with the operator and host registry, then add named routing.
Continue with host planning, verified artifact transfer, cloud deployment, presets, and address reporting.
Verify the end-to-end cases on the named hosts before recording runtime acceptance.

## Operator name

The updated installer verifies the published macOS Arm64 v0.0.8 archive and installs both executable names.
Both commands report their own names in the installer help.
The download-only option leaves runtime setup to the next command.
Hosted package checks and named host driver selection are pending.

## Cloudflare Worker publication

The Rust deployer uploads prepared modules to the selected Worker.
The local network tests verify the first upload and the next version update.
They check module names, formats, bytes, and the selected bindings.
The two image choices keep the agent bindings and migration order.
The sandbox-only plan names two classes and builds with the `entry` feature.
The local runtime returns the expected JavaScript response and the WebAssembly result `42`.
The live deployment and container isolation checks remain pending.

## Cloudflare Worker crate boundaries

The Worker keeps its existing export names while the sandbox and agent crates supply the class behavior.
The combined Worker builds for WebAssembly.
The sandbox-only release builds with locked dependencies and excludes the agent crate.
The local runtime verifies index insertion, listing, and deletion.
The legacy migration fixture verifies that a saved session can stream a reply after migration.
The authenticated Worker entry rejects an invalid token and streams the authorized model reply.
