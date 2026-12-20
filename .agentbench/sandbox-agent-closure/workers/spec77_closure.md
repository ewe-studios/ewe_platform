# spec77_closure

Worktree: .worktrees/sandbox-agent-closure

Workbench: sandbox-agent-closure

## Assignment

Own specification 77 closure. Verify each remaining requirement on master. Start approved local installation and runtime checks. Record evidence and external dependencies.

## 1 · blocked

Apple Silicon passes staged installation, repeat installation, boot after relocation, missing firmware detection, repair and a second boot. Windows package capabilities and both processor tests pass. The staging check uses a different catalog from the pending release. Hosted image checks and release attachment remain open.

Evidence: .tmp/spec77-private-runtime-20261216 and specification 77 progress

## 2 · blocked

Preview installation passes. A separate guest boot is diagnostic only.

Evidence: Issue 2532 tracks the privileged installation check. Issue 2076 still needs the complete version 6 catalog.

## 3 · active

The rehearsal passes. The owner authorizes production at master revision 4ccd0f2fd. Resolve hosted failures separately.

Evidence: Release run 49664915875 follows the signed tag. Pull request 2518 has six failed checks.

## 4 · verifying

Verify integration of boot, storage, installer and disconnect fixes.

Evidence: Pull request 2544 includes three Firecracker passes, 40 installer checks and the controlled operation checks.

## 5 · waiting

Remote master at 677b68b5e contains pull requests 2544 and 2607. Signed release 0.0.10 is published. Issues 2076, 2532, 2617 and 2621 are closed. The current release predates the merged fixes. Open issues 1686, 2139, 952 and 954 need separate proof or disposition. Issue 2622 concerns native authentication startup. No live install or build ran for this review.

Evidence: Specification 77 progress records signed run 49664915875, 48 published files, tagged platform checks, clean-profile Mac installation and both Linux Firecracker modes. Master Sandbox E2E run 50463586658 passes and skips the two-agent job. Six Linux install exits do not reproduce issue 2139.

## 6 · waiting

The latest signed release remains 0.0.10. Verify the fixes when a newer signed package becomes available.

Evidence: Master contains the package repairs from pull request #2644 at f5b0150f3. The published 0.0.10 release predates those repairs.

## 7 · active

The owner directs completion of live verification, signed package checks and Task 08. Resume the assigned verification.

## 8 · active

Issue #2733 blocks the package. The archived Mac operator has 19 verified commands. Both missing entries pass help checks. The package rerun continues.

## 9 · completed

The local signed Mac 0.0.11 package passes installation and modified archive rejection. Dark Tower remains unavailable for separate Linux and Windows packages.

Evidence: The release tool and OpenSSL accept the signed manifest. The staged installation guide passes on Apple M5 macOS 27.2.1.
