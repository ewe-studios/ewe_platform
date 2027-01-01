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

Follow the [Linux recovery guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-run-linked-firecracker.md#recover-a-surviving-guest).
The [driver tests](../../../../backends/foundation_sandbox/tests/firecracker/driver.rs) check two separate boundaries.

* Reopen a saved record. Reject a different monitor, a paused monitor, a changed endpoint and an invalid process identifier.
* Restore the prepared guest through the manager. Check that the second guest survives the first guest's removal.
* Start a Linux process with two sockets. Reject a socket from another process. Stop only the verified process.

The [live restart test](../../../../backends/foundation_sandbox/tests/firecracker/e2e.rs) uses the existing Sandbox E2E workflow.
It checks both guests after the first operator process exits. It then stops one guest and checks the other.
The live check passes on hosted Linux AMD64 and Dark Tower at revision `ea2d46d9b`.
Both runs use Kernel-based Virtual Machine (KVM) support.
The Dark Tower run leaves no Firecracker process or recovery run directory in the test lane.
The direct test uses guests without published services. The original network helper loses its channel when the operator exits.

### Recover guests with published services

The owner approves this design on 15 December 2026.
Start one persistent child of `ewe_sandbox` for each published Firecracker guest.
Keep the existing guest executable. Do not add another executable to the package.
The child owns the network interface, relay, and port listeners until the guest stops.
The main operator can exit without closing these resources.
Store the process and socket identities in private guest state.
Verify both identities before reconnecting or stopping the child.
Reject stale or foreign identities without signalling another process.
Keep direct guest recovery and cleanup working.

The child keeps the network alive through a restart.

```mermaid
flowchart LR
    A[Main operator] -->|Launch| B[Persistent operator child]
    C[New operator] -->|Verify and reattach| B
    B --> D[Network interface and relay]
    B --> E[Published listeners]
    D --> F[Firecracker guest]
```

```gherkin
Scenario: Recover two published guests
  Given two guests serve distinct replies on separate ports
  When the main operator exits abruptly and a new operator starts
  Then both original identifiers and ports return the original replies
  When the owner stops the first guest
  Then only the first port becomes available
  And the second guest still replies

Scenario: Keep DNS on the guest link after published recovery
  Given one guest uses a configured DNS server and one has an explicit UDP port 53 forward
  When the published guests start and the operator later recovers them
  Then each guest names its private link address in `/etc/resolv.conf`

Scenario: Reject a stale process or socket
  Given a saved identity no longer matches the live process or socket
  When the operator tries to restore or stop the guest
  Then the operator rejects the record without signalling the foreign process
```

The implementation covers direct Firecracker launches with published Transmission Control Protocol (TCP) ports.
The persistent child owns the network stack and uses the existing network helper for the private interface.
The linked jail supervisor keeps its existing exit policy and requires separate approval for restart recovery.

### Hosted published-service result on 15 December 2026

The exact hosted candidate is `dc27cde5182d2467da1f211872ab5bf4d7ffb612`.
The named test `e2e_recover_published_services_after_operator_exit` passes in [Sandbox E2E run 49425286217](https://github.com/ewe-studios/ewe_platform/actions/runs/49425286217/job/152136094757).
Its log confirms the operator received `SIGKILL`, the replacement attached to both guest identifiers, and the first guest stopped.
The second published service continued to answer. The test freed the stopped guest's port for another listener.
The sandbox step reports 469 passed and 0 failed.
This automated check ran on hosted Linux AMD64 with required end-to-end tests enabled.
The manual command sequence in the guide was not run separately.
Issue [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580) remains open pending master verification.
