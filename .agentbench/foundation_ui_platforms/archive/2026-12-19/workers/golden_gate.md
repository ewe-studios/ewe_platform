# golden_gate

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac. Add a repeatable check for golden set completeness and all supplemental examples. Verify case counts, paths, expected lock membership and negative cases.

## 1 · completed

Add the golden set check, regression tests and clean checkout commands. The check verifies 118 stories, 84 gallery files, 2035 gallery cases, three supplemental files and 561 lock paths. The existing lock lacks 207 required paths. The coordinator creates and verifies the approved lock after committing its inputs.

Evidence: Five unit tests pass. The real tree passes --list-files and --lock .artefacts/kit-spec-review/golden-gate/proposed-membership.json. The temporary manifest tests membership only.
