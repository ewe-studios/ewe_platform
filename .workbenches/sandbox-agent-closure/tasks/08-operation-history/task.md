# Task 08 — Record sandbox operations and recover interrupted work

## Goal and decision

On 20 December 2026, the owner approves a common task model for sandbox operations.
The owner wants to see the status of each operation and recover after an interruption.
This plan covers all sandbox backends. [Named deployment](../../stories/04-deploy-to-a-named-host/STORY.md) provides the first recovery example.

**Storage decision.** The owner requires both the client and the control plane to store each shared task and its history.
Both stores use one task identifier. Each side records its own steps before it reports progress.
The owner directs implementation on 20 December 2026.
Start with durable client records, verified remote operations and synchronized recovery.
Use existing storage and authorization boundaries. Retain history unless an authorized retention policy permits removal.
Only a verified caller with permission for the original operation can resume, retry or cancel it.
The sequence diagram below defines recovery after a lost confirmation.

## Terms

- A task records one operation. A parent task groups the steps of a larger operation.
- An attempt records one execution of a task. A retry starts another attempt on the same task.
- A receipt identifies a resource reservation or confirms a provider action.
- A checkpoint records the last step that the system can verify after a restart.
- A digest identifies file contents. A revision identifies one version of a record.

## Operator story

As an operator, I can find each operation by host, workload, time, or result.
I can see the last confirmed step, what remains, and which action is safe.
I can recover an interrupted upload without replacing a working deployment or repeating a completed write.

## Task table

Create a durable row before each operation starts. Use child rows for steps that can fail or resume independently.
Include registration, provisioning, builds, uploads, deployment, replacement, fetch, list, stop, removal, cleanup, and recovery.
Record one operation per request. Do not create another task when the recorder writes its own state.

| Field group | Details to record |
| --- | --- |
| Identity | Task identifier, parent, root operation, operation type, schema version, revision and attempt number |
| Authority | Verified account, immutable owner, control plane, authenticated caller and authorization scope |
| Target | Backend, registered host, workload, project, resource identifier and previous selection |
| Input | Sanitized arguments, configuration version, artifact references, sizes, digests and tool versions |
| Execution | Current state, current step, completed steps, progress, responsible component and outstanding dependencies |
| Timing | Creation, start, last update, deadline, retry time and completion time |
| Provider | Request identifier, safe receipt reference, expected destination and confirmed deployment identifier |
| Recovery | Stable operation key, checkpoint, retry count, last reconciliation result, allowed actions and remaining cleanup |
| Failure | Failed step, error category, bounded safe explanation and retry conditions |
| Result | Verified outcome, selected resource, output references, final state and cleanup result |

Use the complete verified account, owner and plane key for personal deployments.
Use the existing local scope for local operations. Never identify a remote project by host alias alone.
Keep the caller separate from the owner. Restrict each read and change to the authorized scope.
Store references to protected data. Exclude credentials, sign-in codes, authorization headers, private keys, signed links and raw request bodies.
Stream payloads to their assigned storage. Keep only safe metadata and references in the table.

## History and recovery

Keep a chronological event history for each task. Retain events from earlier attempts.
Each event records the task, attempt, sequence, time, actor, step, previous state, new state, evidence and reason.
Update the current row and append its event in one transaction. Reject stale revisions.
Use one active writer per step. Prevent two clients from resuming the same operation at the same time.

The diagram shows how a task recovers when the provider response is missing.

```mermaid
flowchart TD
    A[Record intent] --> B[Run the next step]
    B --> C{Can the system confirm the outcome?}
    C -->|Yes| D[Save the result and checkpoint]
    D --> E{More steps?}
    E -->|Yes| B
    E -->|No| F[Complete the task]
    C -->|No| G[Read the current provider state]
    G -->|Matching result| D
    G -->|Confirmed absent and safe to retry| B
    G -->|Conflicting or unknown| H[Block the task and display the reason]
```

1. Save the intended change and stable operation key before a provider write.
2. Stop before the write if the task store cannot save the intent.
3. After interruption, verify the caller, target, input digests, receipt and current provider state.
4. Continue from the first unconfirmed step when the evidence agrees.
5. Keep an unknown result visible. Never treat a missing response as proof that a write fails.
6. On cancellation, wait for the current write to settle. Protect the selected deployment.
7. Remove only a confirmed inactive candidate. Record each cleanup failure and its next safe action.
8. Keep a completed task closed. Link a new request to the previous task when its inputs change.

Use queued, running, waiting, blocked, recovering, failed, canceled and completed states.
Record cancellation requests separately until the operation settles. Show incomplete cleanup even when the main step succeeds.

## Operator commands

Use the task identifier from the list to inspect an operation or request recovery.

```sh
ewe_sandbox tasks list
ewe_sandbox tasks show <task-id>
ewe_sandbox tasks resume <task-id>
ewe_sandbox tasks retry <task-id>
ewe_sandbox tasks cancel <task-id>
```

List operations by verified host, workload, status, type and time range.
Show the last confirmed step, event history, attempts, failure, affected resources and next safe action.
Resume starts at the checkpoint. Retry starts a new attempt after the system verifies that the previous write has settled.
Cancel requests a safe stop. Each command verifies the caller before it returns details or changes state.

## Storage and synchronization

Reuse the [deployment storage boundaries](../07-deployment-storage/task.md).
The existing [provisioning journal](../../../../backends/foundation_sandbox/src/project_deploy/files/provisioning.rs) tracks provider changes.
The [Worker receipt store](../../../../backends/foundation_sandbox/src/shared/cloudflare/store.rs) tracks activation results.
Neither record alone covers every operation. Link their evidence to the task without creating two independent sources for the same state.

The client confirms local builds and artifact checks. The control plane confirms remote reservations, selections and cleanup decisions.
Use one task identifier across both sides. Synchronize ordered events and ignore duplicate deliveries.
A replacement client must verify remote results before it resumes. Report missing local artifacts when the client cannot reproduce them.

The diagram shows how both stores recover after a connection failure.

```mermaid
sequenceDiagram
    participant C as Client task store
    participant P as Control plane task store
    C->>C: Save intent and local evidence
    C->>P: Send task identifier and pending events
    P->>P: Check owner and save remote intent
    P->>P: Record the verified remote result
    P--xC: Connection fails before confirmation
    C->>P: Request events after the last confirmed sequence
    P-->>C: Return the verified result and sequence
    C->>C: Save missing events once
    C->>P: Confirm the saved sequence
```

Keep a durable queue of events that the other side has yet to confirm.
Track a separate sequence for each writer. Identify each event by task, writer and sequence.
Save the event and its queue entry together. Confirm receipt only after the receiving store saves the event.
After reconnection, exchange missing events in order. Request missing entries before advancing across a gap.
Display the last confirmed remote state and the synchronization status separately.
A disconnected client cannot mark a remote operation complete from local evidence alone.
If evidence conflicts, retain both records and block the affected step until reconciliation.
Synchronize safe metadata only. Keep credentials and local file contents out of both task histories.

## Delivery sequence

1. Preserve task history and enforce the original operation permissions during recovery.
2. Map each operation to its existing records, authority checks and external changes.
3. Define the shared task types, durable store, event sequence and recovery rules.
4. Connect named deployment, replacement and cleanup. Preserve current Python behavior.
5. Connect the remaining sandbox operations and expose the task commands.
6. Test restart, synchronization, concurrent recovery, access control, cancellation and incomplete cleanup.
7. Add a linked operator guide and verify each supported host before closure.

[Issue #2700](https://github.com/ewe-studios/ewe_platform/issues/2700) covers interrupted Worker reservations.
[Issue #2666](https://github.com/ewe-studios/ewe_platform/issues/2666) covers local publication. Neither issue alone delivers this general task table.

## Acceptance examples

```gherkin
Feature: Track and recover sandbox operations
  Scenario: The client stops after the provider accepts an upload
    Given the task records the expected destination and module digests
    And the provider accepts the upload
    When the client restarts before it saves the response
    Then recovery verifies the provider result against the task
    And activation continues without a second upload

  Scenario: The provider cannot confirm the outcome
    Given an upload has no confirmed result
    When the provider cannot identify the candidate
    Then the task shows the unresolved step and reason
    And the system makes no new upload or deletion

  Scenario: Both stores recover after a lost confirmation
    Given the control plane saves an activation result
    And the client loses the connection before confirmation
    When the client reconnects and receives the result twice
    Then both stores show the same task identifier and verified outcome
    And each history contains the activation event once
    And the client does not repeat activation

  Scenario: Two clients resume the same operation
    Given both clients read the same task revision
    When both clients request recovery
    Then only one client starts the next write
    And the other client sees the updated status

  Scenario: Another owner uses the same workload name
    Given two owners deploy a workload with the same name
    When one owner lists or changes tasks
    Then the system exposes only that owner's authorized records
    And the other deployment remains unchanged

  Scenario: Cleanup fails after replacement
    Given the system confirms the replacement
    When removal of the old candidate fails
    Then the task shows the active deployment and pending cleanup
    And retry removes only the old candidate
    And the history retains both attempts
```
