# Sandbox and agent service closure

This workbench continues the closure work from specifications 77, 83, and 92.

All Sandbox workers share `.worktrees/sandbox-workstream` on local branch `sandbox-workstream`.
The local branch tracks `origin/fix/sandbox-release-verification`.
Use [pull request #2544](https://github.com/ewe-studios/ewe_platform/pull/2544) for delivery.
Read the [assignment register](../../.agentbench/sandbox-agent-closure/agents.json) and [restart instructions](../resumables/sandbox-ai-rpc.progress.md#restart-the-coordinator).
Coordinate file ownership before editing. The coordinator reviews, commits and pushes each verified change.
Push with `git push origin HEAD:refs/heads/fix/sandbox-release-verification`.

| Item | Outcome | Next decision |
| --- | --- | --- |
| [Task 01](tasks/01-private-libkrun/task.md) | Use static libkrun where supported and private paths for each dynamic dependency. | Implement the approved install and verify Linux, macOS, and Windows behavior. |
| [Task 07](tasks/07-deployment-storage/task.md) | The storage worker owns `foundation_storage` and database issue #2465. | Verify the integrated reader and paired stores against the approved checks. |
| [Feature 14](stories/01-secure-agent-calls/features/14-secure-client.md) | A native client calls a secure service. | The owner approves implementation on December 7. |
| [Native signing key rotation](native-signing-rotation.md) | The native server keeps signing public keys during rotation. | Queued for the native key worker under [#1589](https://github.com/ewe-studios/ewe_platform/issues/1589) after the macOS restart diagnosis. |

The [original closure specification](../../specifications/92-sandbox-and-agent-rpc-closure/requirements.md) defines the other outcomes.

## Closure order

The owner approves the remaining work on December 7.
The owner also requires a working Firecracker example with real guest tests.

| Feature | Required evidence |
| --- | --- |
| 00–06 and 10 | Repeat the affected proof when a change touches the sandbox or the agent host. |
| [Firecracker example](firecracker-example.md) | Build the kernel and guest image. Publish them and boot two guests. Verify internet access and both Python services. |
| [Cloudflare product stream](cloudflare-product-stream.md) | Prove container startup and command output through the Connect wire format. |
| 14, then 07 | Prove secure transport locally. Then [run the two-service Cloud Run demonstration](stories/03-cloud-run-demo/features/07-live-services.md). |
| 08, then 09 | Move model serving out of the sandbox. [Verify service supervision](stories/02-service-supervision/features/09-supervisor.md). |
| 11 and 12 | Check the merged changes against each original acceptance test. |
| 13 | [Check emulator workflow selection](kms-emulator-filters.md), [live key ownership and cleanup](gcp-live-key-ownership.md). |
| 15 | Check the tracked fixes and identify outstanding upstream dependencies. |

[Closure checklist](closure-checklist.md) · [Active work](progress.md) · [Verification findings](learnings.md)

[Agent service acceptance plan for owner review](agent-service-acceptance-plan.md)
