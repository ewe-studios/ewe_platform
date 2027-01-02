# Agent lifecycle and cancellation

The owner approves these seven outcomes. The owner distinguishes a lost response from an explicit cancellation.

| Issue | Required outcome |
| --- | --- |
| #191 | Stop the entire shell command tree when its execution budget expires. Use the existing cross-platform task runner. |
| #1004 | Require explicit owner selection for ambiguous names. Verify isolation with two owners and the same name. |
| #1564 | Cancel a pending remote procedure call when the caller explicitly cancels. Preserve distinct deadline errors. |
| #802 | Keep existing certificate clients compatible. Direct new deployments to the current authentication service. |
| #682 | Record authenticated client activity. Make the minimum interval between writes configurable. |
| #1005 | Version the migration. Preserve owners, agent registrations and access to existing stored objects. Test migration twice. |
| #1002 | Persist registrations and credential revocations across Worker instances. Check both after a restart. |

## Model secret references for issue 931

The owner approves a breaking change on 13 December 2026.
This decision replaces the earlier proposal to keep string inputs.
The agent service worker (`agent_specs`) owns implementation and verification for specification 83, feature 05.

Use the shared Rust type `SecretRef` for `ApiModelConfig.api_key_secret`.
A reference identifies a secret by name. It never contains the secret value.
Both hosts use the same configuration parser. Each host resolves references through its own secret provider.

| Old input | Required replacement |
| --- | --- |
| `"OPENAI_KEY"` | `{"kind":"worker_secret","name":"OPENAI_KEY"}` |
| `"{\"kind\":\"secrets_store\",\"binding\":\"MODEL_KEY\"}"` | `{"kind":"secrets_store","binding":"MODEL_KEY"}` |

Update callers, sample configurations, deployment plans, fixtures and the migration guide together.
Reject string inputs and invalid references before provider access. Explain the required structure without printing the input.

```mermaid
flowchart LR
  A[Read model configuration] --> B{Valid typed reference}
  B -->|No| C[Return a configuration error]
  B -->|Yes| D[Resolve through the host provider]
  D --> E[Use the key in memory]
```

The shared parser validates the reference before either host requests a secret.

```gherkin
Scenario: Load a typed reference
  Given a model names a Worker secret or a Secrets Store binding with a typed object
  When either host reads the model configuration
  Then the parser preserves the reference kind and name
  And the configuration and logs contain no secret value

Scenario: Reject an old string input
  Given a model uses a plain name or an object encoded inside a string
  When either host reads the model configuration
  Then the parser reports the required object format before any secret lookup
  And the error omits the supplied value
```

## Shell execution context for issue 191

The owner approves a breaking change to the public tool execution interface on 13 December 2026.
The agent service worker (`agent_specs`) owns this change.

Pass the Valtron execution context through tool dispatch to every tool implementation.
Update all callers and implementations together.
Read process controls and timers from the environment in that context.
Return a typed error if the required environment is missing.
Use the existing cross-platform task runner to manage the shell and its descendants.

```mermaid
flowchart LR
  A[Dispatch with context] --> B[Start the selected command tree]
  B --> C{Which event occurs first?}
  C -->|Completion| D[Collect the command result]
  C -->|Execution deadline| E[Stop the selected tree and collect its exit status]
  E --> F[Return one execution timeout]
```

The runner owns the process tree until it collects the exit status.

Use simulated clocks and process controls to test completion and timeout races.
Repeat the shell deadline scenario below on Linux, macOS and Windows.
Verify that the shell and its descendants stop and that an independent command continues.

## Approved cancellation policy

The owner approves these defaults on 13 December 2026.
The service owns an accepted operation. The caller decides how long to wait for a response.
For [issue 1564](https://github.com/ewe-studios/ewe_platform/issues/1564), cancel the pending network request when the caller stops waiting.
Only an explicit operation cancellation or an applicable execution policy can stop accepted independent work.

| Operation or event | Default action |
| --- | --- |
| Sandbox creation | Continue after acceptance. Show progress and the outcome to the owner. |
| Deployment | Continue after acceptance. Retain the deployment identity across reconnects. |
| Image import | Continue once the service has all required input. Reject incomplete uploads and remove partial output. |
| Image build | Continue service-owned builds. Preserve cancellation for builds that require the caller. |
| Background command | Continue after acceptance. Preserve the result for the owner. |
| Interactive terminal | Apply the session policy. |
| Model generation | Apply the generation policy. |
| Information request | Stop unnecessary work when the caller disconnects. |
| Explicit command cancellation | Stop only the [selected command group](../03-operator-and-runtime/task.md#approved-command-cancellation). |
| Shell execution deadline | Terminate the command tree. Report an execution timeout. |

## Acceptance checks

Exercise each row with a controlled disconnect or its specified event.
Test both sides of the input boundary for imports and both ownership modes for builds.
Test terminal and model policies that permit continuation and policies that require termination.

```gherkin
Scenario: Cancelling a request stops the wait
  Given the service accepts a deployment and the response remains pending
  When the caller cancels only the network request
  Then the caller receives a cancellation result promptly
  And the service continues the same deployment
  And the owner can retrieve its final result

Scenario: A request deadline expires before a command deadline
  Given the service accepts a background command with a longer execution budget
  When the request deadline expires
  Then the client reports a request timeout
  And the command continues under its original execution budget

Scenario: The shell exhausts its execution budget
  Given a shell command has a running child and another command runs independently
  When the shell execution deadline expires
  Then the executor stops the shell and its child
  And the executor records one execution timeout
  And the independent command continues
```

## Provisioning example

An accepted Cloudflare creation belongs to the service. A waiting client can disconnect without cancelling that operation.
Record the operation under its owner before provisioning. Retain the same sandbox identity across reconnects.
Keep service execution limits independent of the client wait time.

```gherkin
Scenario: The client stops waiting after the service accepts the request
  Given the service accepts a sandbox creation
  When the client times out before the sandbox becomes ready
  Then ewe_sandbox list shows the same sandbox as creating or ready
  And a later check shows readiness or a specific failure
  And the service creates no duplicate sandbox

Scenario: The owner explicitly cancels creation
  Given the service accepts a sandbox creation
  When the owner explicitly cancels the pending operation
  Then the service stops that operation and cleans up its incomplete resources
  And other operations continue
```

Keep operations that explicitly depend on a live caller separate. Do not remove cancellation guards globally.
Test a lost acknowledgement, a duplicate retry, a failed provision, and a cancellation that races completion.
Never report that a timed-out request created a sandbox without evidence of acceptance.

## Worker storage compatibility

The approved migration preserves records from the index with a composite scope and name key.
That release addressed each Durable Object by its unscoped name.
Use the scoped key for index ownership. Keep the previous object address for each migrated row.
Current records retain their scoped object addresses. New records use scoped addresses.

Use an atomic Cloudflare database (D1) batch to add the version marker with the index change.
An interrupted migration preserves the prior index. A second Worker verifies the completed schema.
Exercise two starts against the same D1 database and confirm owners still resolve their prior object addresses.

The full Worker host stores client registration and credential revocation in D1.
Use separate Worker instances over the same persisted database to verify both records after a restart.
The thin orchestrator retains its documented per-isolate lifetime.

## Native certificate activity

Use the current native host and the existing certificate client.
Set a sixty-second minimum between activity writes in the trust configuration.
Use an injected wall clock to check a first authenticated call, a second call before the limit, and a call at the limit.
Revoke the certificate and verify that the same connection cannot authenticate its next call.

## Accepted Cloudflare creation verification

[Issue #2324](https://github.com/ewe-studios/ewe_platform/issues/2324) tracks the gap.
The current streamed response owns the preparation future.
The Worker gives each retry a new identifier.

Use the existing Worker host spawner for bounded creation after acceptance.
Keep the response in its originating Durable Object.
Persist the authenticated owner and operation identity before sending the acceptance event.
Look up an existing accepted operation before a retry can start another launch.
Repeat requests with different input must return a conflict.
Use an existing stable request identifier only if it identifies the same operation across retries.
Keep existing clients compatible when no retry identifier is supplied.

```mermaid
sequenceDiagram
    participant Client
    participant Worker
    participant Object as Durable Object
    Client->>Worker: Send authenticated Create
    Worker->>Object: Find or create owner-scoped operation
    Object->>Object: Validate and persist accepted identity
    Object-->>Client: Observe the accepted operation
    Client--xObject: Stop waiting
    Object->>Object: Continue within the execution budget
    Client->>Worker: Retry or retrieve the accepted operation
    Worker-->>Client: Return the same sandbox identity
```

The caller can stop waiting without stopping the accepted operation.

Keep three separate controls.

- Before acceptance, cancel a disconnected request without publishing an operation.
- After acceptance, close only the response when the observer disconnects.
- After an explicit owner cancellation, stop and clean up the selected incomplete operation.

Use a local fixture to hold launch between acceptance and readiness.
Check a lost acknowledgement, duplicate retry, failed launch, and cancellation racing completion.
Verify that another owner cannot observe, retry or cancel the operation.

## Local accepted Create result

The authenticated Worker owns the default accepted creation.
A caller can select caller-owned execution with the explicit request header.
The caller supplies an idempotency key to retry after losing the full response.

Seven native tests pass on Apple Silicon.
The tests cover replay, foreign owners, launch failure, and cancellation order.
The local Worker package also runs on the Kiri container host.
Both configured classes launch and run their expected commands.
The fixture drops the accepted response and retries twice with one sandbox identity.
A changed class returns an error. An explicit kill stops one incomplete launch.
The independent sandbox stays ready. The fixture removes its own containers and images.

[Issue #2324](https://github.com/ewe-studios/ewe_platform/issues/2324)

## Restart recovery for accepted creation

[Issue 2327](https://github.com/ewe-studios/ewe_platform/issues/2327) tracks the persisted pending phase after loss of the host task.
A fresh object checks the accepted slot before it observes a retry or processes the idle alarm.
A ready accepted sandbox retains its identifier. The Worker restores its index entry.
The Worker releases an interrupted launch and saves its failure. It saves an explicit cancellation after cleanup succeeds.
The Worker keeps the result pending and retries the alarm when cleanup fails.

On Apple Silicon macOS, all 37 accepted creation, control, and lifetime checks pass.
Three checks replace the earlier control plane and retain its storage.
They cover an interrupted launch, a cleanup failure during cancellation, and the ready guest before the terminal write.
The local Worker and two real Kiri containers also pass the live disconnect, retry, explicit cancellation, and image class checks.
See the [operator guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#create-progress-and-disconnects).

The Worker module has Secure Hash Algorithm 256 (SHA-256) digest `12046c5cc88220f5f5b822762b1373639b02689362189bfec47225ee60fbd2f3`.
The build uses the offline Worker lock refresh for issue 2317.

## Operation recovery checks on 16 December 2026

The owner approves all three interface changes and implementation on 16 December 2026.

The existing services need three paths to meet the approved cancellation policy.
The owner retains control of each accepted operation.

This diagram shows when the service takes responsibility for work.

```mermaid
flowchart LR
    A[Authenticated caller] --> B[Check owner and complete input]
    B --> C[Accept once for this owner and operation]
    C --> D[Service executes within its budget]
    D --> E[Owner reads status and result]
    C --> F[Owner cancels the selected operation]
```

- Extend the existing sandbox control service for image builds. Preserve local caller cancellation.
- Accept only complete staged inputs. Bind the request identifier to the owner and input identity.
- Return the same operation on an identical retry. Reject changed inputs and foreign requests.
- Keep the original command output and exit result under the invocation owner.
- Stream result reads. Apply configurable byte limits and retention. Report expiry and truncation explicitly.
- Add a service setting for model generation after disconnect. Keep cancellation as the default.
- Continue an accepted turn only under the configured continuation policy. Preserve the result in the existing conversation.
- Keep explicit cancellation, execution deadlines and shutdown effective in both modes.
- Use existing services, storage pairs and authentication. Add no external resources.

```gherkin
Scenario: Recover accepted work
  Given an authenticated caller submits a complete operation
  When the caller disconnects after acceptance
  Then the owner can obtain the original result without starting a second operation
  And another owner cannot obtain or cancel it

Scenario: Apply the model policy
  Given a turn starts under each configured policy
  When the response reader disconnects
  Then the cancellation policy stops the model
  And the continuation policy saves the final answer once
```

### Deployment status after acceptance on 16 December 2026

The owner permits read-only receipt checks. The host must never deploy a second time through the same receipt.
The [native host](../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-an-activation-after-the-client-stops-waiting) rejects a second activation and exposes the running deployment through the list.
The [Cloudflare Worker](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-activation-after-the-client-disconnects) returns the saved result for a completed receipt.
Reading a historical result after stop must leave the workload stopped.
