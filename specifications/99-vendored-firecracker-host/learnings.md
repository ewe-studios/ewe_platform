# Specification 99 learnings

## 2026-12-07

The pinned Firecracker library exports one application programming interface (API) server module.
The full startup sequence lives in the binary and applies process-wide settings.
A linked child must preserve that sequence. The adapter remains untested.
[Upstream library](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/src/lib.rs) · [Upstream binary](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/src/main.rs)

The review source is commit `778a26c0594c80025ed798088a66c2511ba618de`.
The downloaded archive has the Secure Hash Algorithm 256-bit (SHA-256) digest below.
Record a new digest if the owner selects another source artifact.

```text
8e0d3140fadf1dc4cf5140cd0607c64d6bfb776fc3def16088fc01d7acefc591
```

[Review archive](https://codeload.github.com/firecracker-microvm/firecracker/tar.gz/778a26c0594c80025ed798088a66c2511ba618de)

The upstream build permits an empty secure computing mode (seccomp) filter for debug or unlisted targets.
A successful build does not prove that the release applies a production filter.
The controller needs a bounded way to stop a child if signal handling does not finish.
[Build script](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/build.rs) · [Production guidance](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/docs/prod-host-setup.md)

The current helper starts a child and stays active to transfer network frames.
Its process boundary can remain if both roles enter the same executable.
This proposal still needs native launch and cleanup checks.
[Repository helper](../../backends/foundation_sandbox/src/native/firecracker_network.rs)

The demo at commit `af4e4543c` proves an older Linux guest route with `agent-slave`.
The image and upload bundle sizes do not show each executable's cost.
The lean `agent_sandbox slave` build and the linked host both need separate measurements.
[Older hosted demo](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113)
