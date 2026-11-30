---
description: "Verify the shared task runner and guest startup on native Windows."
status: pending
created: 2026-11-29
has_features: false
has_fundamentals: false
builds_on: "specifications/90-foundation-tasks"
related_specs: ["specifications/91-windows-resource-staging", "specifications/completed/20-foundation-testbed"]
---

# Specification 96. Native Windows task verification

## Glossary

| Term | Meaning |
| --- | --- |
| Continuous integration (CI) | The service that builds and tests repository changes. |
| User acceptance testing (UAT) profile | The repository build profile named `uat`. |
| Virtual machine (VM) | A computer that runs a guest operating system. |
| Child tree | A process and the processes that it starts. |
| Just-in-time (JIT) runner | A worker that registers for one hosted CI job. |
| First stage | The verified executable or launcher that starts the runner bootstrap on a fresh guest. |

## Scope

A maintainer starts a task on Windows. The task receives its arguments and preserves its child process result.
When the maintainer cancels the task, its child tree exits.
A fresh Windows guest can start the runner that executes repository jobs.

This specification owns the native Windows evidence for the [shared task contract](../90-foundation-tasks/requirements.md#implementation-checklist).
It owns the Windows guest command and runner checks in the [migration inventory](../90-foundation-tasks/migration.md#remaining-caller-changes).
The task product requirements and remaining migrations stay in Specification 90.
[Specification 91](../91-windows-resource-staging/requirements.md) owns the native resource staging suite.
Use the same pinned tools and guest setup. Keep the completion evidence separate.

```mermaid
flowchart LR
    H[Native Windows host] --> T[Task package suites]
    H --> P[Task package entry points]
    V[Fresh Windows guest] --> C[Guest command and status]
    V --> B[Verified first stage]
    B --> R[JIT runner serves one job]
```

Collect separate evidence for package execution and fresh guest startup.

## Native package checks

Use a hosted Windows job or a native Windows guest. Record the revision, Windows version, and `rustc -vV`.
Record the Cargo version, exact commands, and exit status. Use a writable local temporary directory.
Use the [configured package recipes](../../ci/packages.toml). Follow the existing CI scheduler.

```powershell
cargo test --locked --profile uat -p foundation_tasks
cargo test --locked --profile uat -p foundation_tasks --features install,scripts
cargo test --locked --profile uat -p foundation_macros
cargo test --locked --profile uat -p foundation_ui_native --features tasks
cargo test --locked --profile uat -p ewe_platform
cargo run --locked --profile uat -p ewe_platform --bin platform -- task ls
cargo run --locked --profile uat -p ewe_platform --bin platform -- task run native:build-android --help
cargo run --locked --profile uat -p ewe_platform --bin ewe_platform -- generate --help
```

Require exit zero after each command. The native build help command does not start an Android build.
Record the named process tests from the full package output.

| Contract | Evidence |
| --- | --- |
| Discovery updates after addition, rename, and removal | [Discovery test](../../backends/foundation_tasks/tests/discovery.rs) |
| Direct and generic dispatch preserve typed arguments | [Runner tests](../../backends/foundation_tasks/tests/runner.rs) |
| A path with shell characters stays one argument | [Process tests](../../backends/foundation_tasks/tests/process.rs) |
| Both output streams stay bounded and status 7 reaches the caller | Test `drains_both_pipes_in_bounded_chunks_and_preserves_exit_code` |
| Cancellation removes owned descendants | Test `cancellation_stops_the_entire_child_tree` |
| Package imports and public command help agree | [Platform task paths](../../bin/platform/tests/task_paths.rs) |

The Unix-only process group test does not run on Windows. Use the Windows cancellation result.
[Issue 699](https://github.com/ewe-studios/ewe_platform/issues/699) records the earlier task runner correction.

## Fresh guest checks

Use a Windows guest from the [existing provisioning contract](../completed/20-foundation-testbed/features/11-windows-vm-setup/feature.md).
Record the image digest, guest version, and source revision.
For the bootstrap proof, start with no Cargo installation, source checkout, or earlier runner registration.
Require a first stage for the guest architecture. Verify its source and digest before it executes.
Keep the bootstrap item open until the verified first stage and the approved guest and runner access are available.

1. Use the [normal guest command](../../backends/foundation_ci/src/images/vm/exec.rs) with a scratch script on Windows.
   Verify the working directory, both output streams, and the exit status of a failing script.
2. Use the [Windows VM runner workflow](../../.github/workflows/platform-vms.yaml) and [runner task](../../backends/foundation_ci/src/images/vm/runner.rs).
   Verify first-stage launch, JIT registration, completion of one pinned job, and runner exit.
3. Record the job link, Windows host identity, first-stage digest, and startup and exit evidence.
   Keep the JIT configuration and credentials out of the records.

## Completion

- [x] Record the native Windows `foundation_tasks` package suites.
- [x] Record the native Windows `foundation_ui_native` package with the `tasks` feature.
- [ ] Record the native Windows macro and platform packages and platform entry-point checks.
- [ ] Record command execution and first-stage runner proof from a fresh Windows guest.

Record results in [progress](progress.md). Record the cause and native rerun of each failure.
