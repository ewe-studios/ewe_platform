# web_lock

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Repair the Explorer web lockfile and check nested locks for #2675 on the Mac.

## 1 · completed

I add num-traits to the Explorer web lockfile. The Mac reproduces the original failure. The pinned Firecracker preparation and all 46 nested lockfile checks pass in the combined export.

Evidence: .artefacts/ci2663/lock.patch, web-lock-before.log, web-lock-prepare.log and web-lock-plan.log.
