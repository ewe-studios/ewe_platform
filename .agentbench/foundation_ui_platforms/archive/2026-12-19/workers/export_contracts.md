# export_contracts

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Move the invalid Data Table export contract into the regular integration target. Prove that neither invalid request creates a file.

## 1 · completed

Verify that invalid requests cannot create an empty file. Keep service coverage in the desktop job.

Evidence: Mac passes six export tests. Both invalid requests reject an extra create call. The valid request and three host checks pass. Discovery lists 998 tests. See checks/explorer-test-migration/table-export.md.
