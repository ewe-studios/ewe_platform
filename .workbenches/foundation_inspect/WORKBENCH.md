---
workbench: foundation_inspect
status: active
stack: [rust, javascript, swift, kotlin]
---

# Inspect the running interface

## Goal and owner

[Capture the current interface, check an edit and replay the earlier evidence](GOAL.md).
The owner assigns the complete inspection workstream to `inspection_owner` on 13 December 2026.
The active session runs on branch `foundation_inspect` in the `.worktrees/foundation_inspect` checkout.
On 22 December 2026, the owner approves [the shared driver plan](stories/01-capture-the-running-interface/plans/shared-driver.md) for macOS, Linux through Kiri containers, Web, and mobile.
The plan defers Windows implementation and verification because no Windows host is active.
The coordinator reviews the evidence against the [approved architecture](../../specifications/runtime-design-checks.md).

## Terms

- An observation records a measured value, unit, target and source.
- A snapshot groups observations from one application state.
- Replay evaluates a recorded snapshot with explicit rule settings.
- A surface is the source or running environment that a rule can inspect.
- A finding reports what the rule detects and the supporting measurements.

## Work order

| Step | Record | Expected result |
| --- | --- | --- |
| 1 | [Capture the running interface](stories/01-capture-the-running-interface/STORY.md) | Identify the selected document or window and preserve its original measurements. |
| 2 | [Observe the open view](stories/01-capture-the-running-interface/features/01-observe-the-open-view.md) | Recheck after an edit. Reproduce the old result from the old snapshot. |
| 3 | [Measurement and replay plan](stories/01-capture-the-running-interface/plans/01-observe-the-open-view.md) | Distinguish complete evidence from absent or partial observations. |
| 4 | [Shared driver plan for review](stories/01-capture-the-running-interface/plans/shared-driver.md) | Review one handler, private requests, explicit activation and platform adapters. |
| 5 | [Rule coverage](coverage.md) | Track each of the 62 source rules, applicable surfaces, evidence and remaining tests. |
| 6 | [Release conditions](RELEASE.md) | Require proof before claiming that a rule works on a host. |

The first two rules cover skipped headings and em dash use. The full catalog remains in scope.
The source definitions set the thresholds and exemptions. Native adaptations require independent evidence.

## Records

Use the [verification record](verification.md) to find existing checks and platform results.
Update [progress](progress.md) and [findings](learnings.md) with each change.
