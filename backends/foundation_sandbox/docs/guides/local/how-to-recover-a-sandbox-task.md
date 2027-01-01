# Recover an interrupted sandbox task

A task records the intended operation, the steps that ran, and the evidence
that each step produced. A receipt identifies one reservation on the control
plane.

## Prerequisites

- On the operator machine, use a preview of `ewe_sandbox` that includes `tasks`.
- To recover a remote task, register the same control plane and sign in as the
  caller that started the task.
- To recover a Worker publication, use the approved provider credential on the
  operator machine. See the [Worker deployment guide](../cloudflare/how-to-deploy-worker-to-project.md).

## Find the last confirmed step

On the operator machine, list tasks for the registered host. To inspect local
records, omit `--host`.

```sh
ewe_sandbox tasks list --host edge
ewe_sandbox tasks list --host edge --workload web --type deploy
ewe_sandbox tasks show <task-id> --host edge
```

Use `--status` to select a state. Use `--since-ms` and `--until-ms` to select
creation times in Unix milliseconds.

The list prints a task identifier, operation, state, and host. The task detail
shows the client events and the last confirmed control plane snapshot. Compare
the acknowledged client sequence with the last client event. A difference
identifies events that the client still needs to synchronize.

`client_timing` and `control_plane_timing` show the recorded times in Unix
milliseconds. The summary gives creation, start, last update, and attempt end
when the history contains those events. Deadline and retry times appear when
the service observes a request deadline or accepts a retry. Verify the receipt
and provider state after a request deadline expires.

New events carry the running sandbox build version in `metadata.tool_version`.
Worker build evidence also includes the verified Wrangler or Ewe build version.
Use an operator and control plane from the same preview release to synchronize
this metadata. Existing records keep their saved events and times.

## Continue or cancel the task

Use the task identifier on the same operator machine or on a replacement
machine that can verify the same registration.

```sh
ewe_sandbox tasks resume <task-id> --host edge
ewe_sandbox tasks show <task-id> --host edge
```

For an interrupted Worker upload, the operator checks the receipt, active
provider deployment, and module digests. If the checks agree, it verifies the route and continues
activation from the saved receipt. A confirmed selection closes the deployment
step. The selected generation continues to serve during cleanup.

If the state is `blocked`, read the reason before you take action. For an
unknown upload outcome, wait for the write to settle and run `tasks resume`
again. Use `tasks retry` to request a new attempt for an eligible task.

```sh
ewe_sandbox tasks retry <task-id> --host edge
ewe_sandbox tasks cancel <task-id> --host edge
```

A cancel request lets a pending write settle. The operator removes a Worker
candidate only after it verifies the candidate and the control plane confirms
that the candidate is inactive. Inspect the task again if cleanup is pending. When the control plane already
confirms selection, a linked cleanup task records the retry.

Recovery also supports a sandbox list request and a workload root fetch on the
verified host. For a root fetch, the saved workload must still select the same
generation. The command streams the service response. A fetch that uses a
different path requires the original command.

Generated project applications record the project name, deployment name,
account, and registry revision. For an interrupted project application, inspect
the local task. Run the original project command with its plan and build
inputs. The project deployment journal verifies provider progress.

Commands that write images, install artifacts, or launch programs can require
the original input or a confirmed remote result. If the task has neither,
recovery reports the unresolved step. Check the original resource before
submitting a new command with those inputs.

## Control plane evidence

With a registered host, the control plane records list, fetch, create, command
execution, command results, stop, and kill. A fetch records the HTTP status.
It streams the response body to the operator. The control plane also records
Worker cleanup claims and acknowledgments for inactive receipts.

The task stores identifiers, resource counts, and exit status. Command
arguments and output stay with the existing command service. A command result
can require its original invocation identifier. Run the original result
command when the task has insufficient evidence to continue.

On a native image build host, use `tasks --connect <address> list --type build`
to find the original task. Keep the same connection and caller for `show`,
`resume`, `retry`, and `cancel`. Resume and retry read the original receipt.
Cancel verifies the accepted input and stops that receipt. The history stores
the receipt, input fingerprint, and observed status. Use the
[remote image build guide](how-to-build-images-on-a-sandbox-host.md) for exact
commands and for hosts that do not expose task history.

## Check hosted list history

On an Apple silicon Mac, use a preview operator and Cloudflare Worker from the same build revision.
Use the saved registration for the approved owner. In the commands, replace `edge` with its alias.

```sh
ewe_sandbox list --host edge
ewe_sandbox tasks list --host edge --type list --status completed
```

Copy the identifier of the new list task. Use that identifier in both reads.

```sh
ewe_sandbox tasks show "$TASK_ID" --host edge
ewe_sandbox tasks show "$TASK_ID" --host edge
```

Check that the client and control plane show the same completed task.
Compare the saved list count with the number of workloads in the first command.
Verify that the second read adds no event.
Check the times each writer observes and the build version in its new events.
The check retains its task records. It creates no workload or temporary Worker.

On 20 December 2026, both approved Cloudflare projects pass this check with operator and Worker revision `b701efb0d`.
Both use their saved owner registrations. Each task retains four client events and two control plane events.
The repeat read advances the client revision from 10 to 11. Both event sequences and the remote revision stay the same.
This hosted check covers list synchronization and repeated reads.
The hosted interruption check below covers recovery after a confirmed provider publication.
The local recovery checks cover cancellation and claim contention.

## Check hosted recovery after a confirmed publication

On an Apple silicon Mac, use the existing verified owner registration, preview operator, and a Worker with the receipt fix.
Select a disposable workload name and a prepared JavaScript project. The project returns a known synthetic response.

```sh
ewe_sandbox deploy --host edge --name "$WORKLOAD" "$PROJECT"
```

For the interruption check, stop only this disposable client after its task records a confirmed provider publication.
Find the saved task identifier and read both writers' state. Resume it while its receipt remains valid.

```sh
ewe_sandbox tasks list --host edge --workload "$WORKLOAD"
ewe_sandbox tasks show "$TASK_ID" --host edge
ewe_sandbox tasks resume "$TASK_ID" --host edge
ewe_sandbox tasks show "$TASK_ID" --host edge
ewe_sandbox deploy fetch --host edge --name "$WORKLOAD" /
ewe_sandbox stop --host edge --name "$WORKLOAD"
ewe_sandbox deploy cleanup --host edge --name "$WORKLOAD"
ewe_sandbox list --host edge
```

Check the service returns the expected response and the workload disappears after stop.
The task retains both histories after cleanup.
If a receipt expires, verify that the provider write settles before explicit abandonment.
Use only the exact disposable receipt shown by the cleanup command.

```sh
ewe_sandbox deploy cleanup --host edge --name "$WORKLOAD"
ewe_sandbox deploy cleanup --host edge --name "$WORKLOAD" --abandon-receipt "$RECEIPT"
ewe_sandbox deploy cleanup --host edge --name "$WORKLOAD"
```

On 21 December 2026, the Mac operator interrupts a disposable deployment after its confirmed publication on an approved hosted plane.
The corrected Worker recovers from five client events and two control plane events.
Both writers complete with nine and five events, respectively.
The saved provider publication is the same. One control plane Select event confirms selection.
The repeated Show keeps both streams and remote revision 16. The client revision advances from 26 to 27.
Stop and Cleanup succeed. List is empty and the exact provider script is absent.
The first attempt exposes the missing verified workload name in the pending receipt status.
Its exact temporary candidate is also removed after the receipt expires.
The tested Worker fix is active on both approved protected projects. Both saved aliases pass List.
The next check records hosted cancellation and contention on the registered client.
[Receipt fix](https://github.com/ewe-studios/ewe_platform/issues/2791)


## Check hosted cancellation and contention

On the same Mac, repeat the disposable interruption check with a new workload name for each operation.
Use the saved owner registration and the durable task identifier. For cancellation, use the exact inactive candidate.

```sh
ewe_sandbox tasks cancel "$TASK_ID" --host edge
ewe_sandbox tasks show "$TASK_ID" --host edge
ewe_sandbox deploy cleanup --host edge --name "$WORKLOAD"
ewe_sandbox list --host edge
```

Both writers report Canceled and retain their earlier events. The task records no selection.
The inactive candidate is absent after cleanup.

For contention, interrupt a different disposable deployment after its confirmed publication.
Start two commands for the same task from the same operator registry.

```sh
ewe_sandbox tasks resume "$TASK_ID" --host edge &
ewe_sandbox tasks resume "$TASK_ID" --host edge &
wait
ewe_sandbox tasks show "$TASK_ID" --host edge
ewe_sandbox deploy fetch --host edge --name "$WORKLOAD" /
ewe_sandbox stop --host edge --name "$WORKLOAD"
ewe_sandbox deploy cleanup --host edge --name "$WORKLOAD"
ewe_sandbox list --host edge
```

One resume succeeds. The other reports that another process holds the task write lock.
Both history writers report Completed. One recovery claim and one completed selection appear in the control plane history.
The expected response remains available until Stop.

On 21 December 2026, both checks pass on Apple silicon macOS against the corrected hosted Worker.
Cancellation keeps eleven client events and five control plane events. Same-client contention keeps nine and five.
All four exact disposable provider scripts from the hosted checks are absent.
The approved original projects and registrations remain available with empty workload lists.
The local Workerd fixture also checks competing claims from independent clients. The hosted check uses one client registry.

## Verification

On `b701efb0d`, 19 focused tests pass on macOS and 19 pass on Linux in Kiri.
Strict sandbox Clippy and the locked WebAssembly build check pass on macOS.
The [operator and store tests](../../../tests/task_history/mod.rs) check filtered
listing, inspection, local cancellation, caller scope, metadata across
restart, and duplicate delivery. The [recovery tests](../../../tests/workload_client/worker/deployment.rs)
use a mock provider and control plane. They check an interrupted upload,
replacement cleanup, and cancellation without another upload. The
[provider tests](../../../tests/deploy/workload_provider.rs) check matching,
conflicting, and missing evidence. The
[project task test](../../../tests/project_deploy/mod.rs) checks saved intent and
safe metadata. The [fetch test](../../../tests/workload_client/worker.rs) checks
the original scope, selected generation, and streamed response.
The [image build service test](../../../tests/sandboxfile/service.rs) uses a real
Unix socket and a separate bearer listener on macOS. It checks list, show,
resume, cancellation, and receipt verification after a lost response.

The [native RPC test](../../../tests/control/task_operations.rs) checks verified
create, list, command, and kill events. It checks repeated reads and rejects
a mismatched operation or sandbox. The
[Worker runtime check](../../../../../infrastructure/sandbox_worker/test/task-history.mjs)
uses prepared modules and a pinned Wrangler binary on macOS. It checks a restart,
caller scope, list results, cleanup acknowledgments, and exact candidate
cancellation. The hosted interruption, resume, cancellation, and same-client contention checks pass. Independent-client hosted claim contention remains separate.
