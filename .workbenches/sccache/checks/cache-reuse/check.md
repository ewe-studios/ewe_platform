---
id: cache-reuse
trigger: after-feature
order: 1
scope: workbench
severity: high
---

# Check Rust compiler cache reuse

## Purpose

Verify that Cargo uses sccache for the user acceptance testing (`uat`) profile.
Verify that a changed library produces a new result.

## Falsifies

The check rejects a repeat that skips compilation through Cargo’s existing build files.
It also rejects a stale library or a cache outside the shared MacSSD directory.

## Prerequisites

1. Follow the [setup guide](../../guide.md#setup) in the assigned worktree on macOS.
2. Use the repository Rust and Python versions.
3. Wait for other builds on the shared compiler cache to finish.

## Commands

Run this command from the worktree root.

```sh
mise run sccache:check
```

## Expected observation

The [script](check.sh) creates a temporary project under `/Volumes/MacSSD/worktrees/<name>/artefacts`.
It checks the Cargo output path and uses the inherited compiler wrapper.
It moves only the temporary project's build directory before each repeat.
Each Cargo build runs offline and compiles the library without incremental compilation.
A small program runs against each library and prints its answer.

| Build | Added Rust hits | Added Rust misses | Answer |
| --- | ---: | ---: | ---: |
| Cargo initial | 0 | 1 | 41 |
| Cargo repeat | 1 | 0 | 41 |
| Cargo changed | 0 | 1 | 42 |
| Rust left | 0 | 1 | 42 |
| Rust right | 1 | 0 | 42 |

The last two builds call the compiler through sccache with separate output directories.
Both builds use the same source directory. Different source paths can change the result of the cache lookup.
The script compares the repeated libraries byte for byte and checks both compiler dependency files.
It removes the temporary project on exit. It preserves shared entries and counters.

## Failure meaning

Unexpected counters can indicate concurrent builds or a compiler call that cannot use the cache.
Retry when the shared service is idle. A wrong answer means the program used incorrect output.
A missing mount stops the check before it creates the temporary project.

## Verification record

On 2026-12-15, the check exited with status zero on Apple silicon with Rust `nightly-2026-09-20` and sccache 0.18.0.
All five measurements matched the table. The service reported only the disk cache at `/Volumes/MacSSD/rust/cache/sccache`.
A separate shell check simulated an empty mount list and exited with status one.

## Evidence for the fresh agent

Report the command, exit status, complete output and matching observations to the coordinator.
Confirm that the printed temporary project path no longer exists.

## Glossary

- **User acceptance testing (uat)** is the Cargo profile for acceptance checks.
- A **hit** uses an existing compiler result.
- A **miss** requires a new compiler result.
- A **compiler wrapper** is a program that Cargo calls to run the compiler.
