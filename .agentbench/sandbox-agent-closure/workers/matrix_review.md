# matrix_review

Worktree: .worktrees/sandbox-agent-closure

Workbench: sandbox-agent-closure

## Assignment

Verify the current aggregate plan, hosted matrix and dependency status for specification 92 features 11, 12 and 15.

## 1 · active

Local plan passes. Correct two current test source failures. Hosted runs wait for a runner.

Evidence: The plan selects 162 Linux, 161 macOS and 134 Windows packages. Issue 2317 closes after authentication and signing tests.

## 2 · active

Both test compilation fixes pass on Mac. Check the Windows image fixture separately.

Evidence: The local plan and all 46 locks pass. Clippy passes for issues 2530 and 2531.

## 3 · active

Windows verifies both image digests with automatic line conversion enabled.

Evidence: Issue 2533 passes on Windows. Issue 2534 blocks staging before the first chunk.

## 4 · blocked

Local plan and all 46 locks pass. The two test target corrections and Windows image fix pass.

Evidence: Hosted jobs remain queued. The local results appear in specification 92.

## 5 · active

The rehearsal passes. The owner authorizes production at master revision 4ccd0f2fd. Resolve hosted failures separately.

Evidence: Release run 49664915875 follows the signed tag. Pull request 2518 has six failed checks.

## 6 · verifying

Hosted checks remain queued. Review scoped lint corrections.

Evidence: Linux passes 258 checks together and three focused reruns. Windows links the target with 346 compiler cache requests.

## 7 · verifying

The reduced operator passes strict lint for all targets. Hosted checks remain queued.

Evidence: Dark Tower passes 48 tests. macOS passes 17 container tests and strict Clippy without dependencies.

## 8 · verifying

Dark Tower passes strict full operator and guest checks for #2563.

Evidence: 43 host and enrollment tests and 28 guest tests pass. Windows tagged package passes five checks.

## 9 · blocked

The package checks fail on pull request 2607 and master. Issues #2632 and #2633 track the fixes. Dependency issues #2577 and #447 remain open.

Evidence: Run 49785645260 checks 8aaec53e. The Worker has an unused helper without default features. The sandbox package fails formatting and lint checks. Master run 50254630647 fails both packages at 677b68b5e.

## 10 · blocked

Confirm current diagnostic evidence for issues #2632 and #2633. Check package commands and affected files. No implementation.

## 11 · active

Recheck both failing package jobs on master for the repair plan. Keep source files unchanged.

## 12 · waiting

The master review confirms both package failures. Await approval of the Feature 11 repair plan.

Evidence: Jobs 155001047513 and 155001056216 show the missing executor, similar binding names, long function and unused Worker helper.

## 13 · waiting

Implement #2633 only in backends/foundation_sandbox. Verify all affected profiles per specification 92 Feature 11.

## 14 · active

Implement #2633 only in backends/foundation_sandbox. Verify all affected profiles per specification 92 Feature 11.

## 15 · waiting

The review confirms the failing profiles. The worker stops without edits. Transfer the repair to sandbox_lint.

## 16 · completed

The review identifies the original package failures. The implementation workers complete the approved local repairs. Track hosted results on pull request #2644.

Evidence: The Worker passes all five build and lint combinations. The sandbox passes all 38 feature selections on the Mac. External dependency issues #2577 and #447 remain open.
