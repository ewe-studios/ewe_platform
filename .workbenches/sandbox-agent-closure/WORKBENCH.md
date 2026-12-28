# Sandbox and agent service closure

## Current scope on 21 December 2026

[Acceptance checks](closure-checklist.md#current-acceptance-on-21-december-2026) cover specifications 77, 83, 92, 99 and 100.
Only specification 92 remains active. The [host review](../../specifications/completed/99-vendored-firecracker-host/progress.md#archive-review-on-21-december-2026) confirms the final packaging check.
The [operation table](progress.md#acceptance-operations-on-21-december-2026) links each check to its assignment and evidence.
72 assignments are complete. The specification 92 acceptance assignment remains blocked.
Specifications 77 and 83 pass their active acceptance conditions.
Specification 92 meets 16 of 18 conditions. Features 11 and 15 remain open.
Feature 11 requires a successful full master run under the existing acceptance rules.
Feature 15 includes all 17 original issues. Sixteen are closed. [#447](https://github.com/ewe-studios/ewe_platform/issues/447) remains open.
It also includes high-severity defects with demonstrated impact on sandbox or agent serving.
The owner excludes unrelated desktop and mobile work, including unrelated `foundation_ui` defects.
The [Spec 100 closure record](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#current-scope-closure-on-21-december-2026) closes Features 01 through 07. Feature 08 stays deferred.
The [pending external verification workbench](../sandbox-external-verification/WORKBENCH.md) holds physical Windows and outside-network verification.
The owner defers [hosted package checks](../sandbox-external-verification/tasks/03-hosted-package-checks/task.md) for Linux jail rejection and Windows installation guidance.
Earlier delivery notes below describe their original checkpoints.

This workbench continues the closure work from specifications 77, 83, and 92.

All sandbox workers share `.worktrees/sandbox-agent-closure` on branch `sandbox-agent-closure`.
Pull requests #2544 and #2607 already form part of `master`.
Read the [assignment register](../../.agentbench/sandbox-agent-closure/agents.json) before editing.
The coordinator reviews each change and publishes verified work to `origin/sandbox-agent-closure`.

| Item | Outcome | Next decision |
| --- | --- | --- |
| [Task 01](tasks/01-private-libkrun/task.md) | Use static libkrun where supported and private paths for each dynamic dependency. | Implement the approved install and verify Linux, macOS, and Windows behavior. |
| [Task 07](tasks/07-deployment-storage/task.md) | The storage worker owns `foundation_storage` and database issue #2465. | Verify the integrated reader and paired stores against the approved checks. |
| [Task 08](tasks/08-operation-history/task.md) | Record sandbox operations and recover interrupted work. | Both the client and control plane store and synchronize task history. |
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
