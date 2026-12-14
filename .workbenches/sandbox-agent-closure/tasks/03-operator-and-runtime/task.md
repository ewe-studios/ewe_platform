# Operator and runtime decisions

13 December 2026. The owner approves these outcomes. Verify each outcome separately.

| Area | Acceptance |
| --- | --- |
| Guest capacity | Calculate capacity automatically. Accept `--guest-disk-size-mib` in mebibytes. Keep `--size-mib` as a compatibility alias. |
| [Operator version](https://github.com/ewe-studios/ewe_platform/issues/1848) | Print the installed version with `ewe_sandbox --version`. Start no service and make no network request. |
| [Docker information](https://github.com/ewe-studios/ewe_platform/issues/945) | Save the actual creation time. Keep synchronous snapshot reads. Use asynchronous inspection for current state and report inspection failures. |
| [Firecracker recovery](https://github.com/ewe-studios/ewe_platform/issues/1580) | Reconnect after operator restart when the runtime preserves the guest. Check identity before attaching. Preserve unrelated guests. |
| [Blob storage](https://github.com/ewe-studios/ewe_platform/issues/2141) | Stream large transfers with bounded buffers. Verify peak memory, partial operations and cleanup independently of the overlay. |

## Approved command cancellation

The owner approves [per-command cancellation](https://github.com/ewe-studios/ewe_platform/issues/944) on 13 December 2026.
Use the existing executor and a background task. Do not add a supervisor process or dedicate a thread to each command.
Register the invocation under its owner and sandbox before launch. Retain the process handle until the executor collects the exit status.
Keep [client disconnects and execution deadlines](../04-agent-lifecycle/task.md) separate from explicit cancellation.

| Test | Required result |
| --- | --- |
| Cancel before launch | The command never starts. |
| Cancel during launch | The executor observes the pending cancellation when it acquires the handle. No child survives. |
| Cancel during execution | Stop the selected process group. Keep the container and a second command running. |
| Cancel during normal completion | Record one terminal result. Preserve a completed result if completion wins. |
| Repeat a cancellation | Preserve the result. Never signal a reused process identifier. |
| Use an unrelated owner or sandbox | Reject the request without affecting any process. |
| Lose the client connection | An accepted background command continues under its execution policy. |

Test managed Docker commands through the existing guest executor. Never substitute a container-wide signal.
Report unsupported cancellation explicitly when the runtime cannot target one invocation safely.

## Firecracker recovery checks for #1580

Follow the [Linux recovery guide](../../../../backends/foundation_sandbox/docs/guides/how-to-run-linked-firecracker.md#recover-a-surviving-guest).
The [driver tests](../../../../backends/foundation_sandbox/tests/firecracker/driver.rs) check two separate boundaries.

* Reopen a saved record. Reject a different monitor, a paused monitor, a changed endpoint and an invalid process identifier.
* Restore the prepared guest through the manager. Check that the second guest survives the first guest's removal.
* Start a Linux process with two sockets. Reject a socket from another process. Stop only the verified process.

The [live restart test](../../../../backends/foundation_sandbox/tests/firecracker/e2e.rs) uses the existing Sandbox E2E workflow.
It checks both guests after the first operator process exits. It then stops one guest and checks the other.
The live check passes on hosted Linux AMD64 and Dark Tower at revision `ea2d46d9b`.
Both runs use Kernel-based Virtual Machine (KVM) support.
The Dark Tower run leaves no Firecracker process or recovery run directory in the test lane.
The current network helper loses its channel when the operator exits. The test uses guests without published services.
