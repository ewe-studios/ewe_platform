# build_disconnect

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Verify both approved image build ownership policies under caller disconnect for specification 77.

## Caller disconnect check

The macOS locked operator test passes `sandboxfile::sim::dropping_build_progress_cancels_the_running_step`.
The test waits for guest output, drops the progress stream, and checks that the guest stops.
It checks that the work disk is removed and the base image remains.
The existing Linux and macOS image test selections include this test.

## Open acceptance check

The local image command owns its build progress stream.
All public image builder entry points use a stream whose drop cancels active work.
The current service exposes no image build admission path that owns the operation after a caller disconnects.
The service-owned check remains open under Task 04 until that boundary exists or the owner revises the requirement.

[Issue 2527](https://github.com/ewe-studios/ewe_platform/issues/2527) tracks the missing service-owned check.

## 1 · blocked

The caller cancellation test passes. No service owns a build after disconnect.

Evidence: Issue #2527 tracks the missing service operation. Task 04 stays open.

## 2 · active

Implement accepted image builds and owner recovery under issue 2527.

Evidence: The owner approves all three recovery paths in Task 04 on 16 December 2026.

## 3 · completed

Task 04 passes the controlled disconnect checks.

Evidence: Linux and macOS pass the service test. Linux also verifies caller cancellation. Owner retry, changed input, restart, cancellation and deadlines pass.
