# Operator and runtime decisions

13 December 2026. The owner approves these outcomes. Verify each outcome separately.

| Area | Acceptance |
| --- | --- |
| Guest capacity | Calculate capacity automatically. Accept `--guest-disk-size-mib` in mebibytes. Keep `--size-mib` as a compatibility alias. |
| [Operator version](https://github.com/ewe-studios/ewe_platform/issues/1848) | Print the installed version with `ewe_sandbox --version`. Start no service and make no network request. |
| [Docker information](https://github.com/ewe-studios/ewe_platform/issues/945) | Save the actual creation time. Keep synchronous snapshot reads. Use asynchronous inspection for current state and report inspection failures. |
| [Firecracker recovery](https://github.com/ewe-studios/ewe_platform/issues/1580) | Reconnect after operator restart when the runtime preserves the guest. Check identity before attaching. Preserve unrelated guests. |
| [Blob storage](https://github.com/ewe-studios/ewe_platform/issues/2141) | Stream large transfers with bounded buffers. Verify peak memory, partial operations and cleanup independently of the overlay. |

## Open design

The owner proposes recording command identity before execution for [Docker cancellation](https://github.com/ewe-studios/ewe_platform/issues/944).
Evaluate the existing guest executor. Keep the container and unrelated commands alive.
The owner has not approved a separate supervisor process.
