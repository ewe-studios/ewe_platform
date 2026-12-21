# bench_check

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Check the proposed agentbench extraction against master and run isolated tool verification.

## 1 · completed

The installed tools match the package. The existing master hook settings call the tool directly. The extraction excludes settings.

Evidence: The worker checks the manifest and parses all ten Python files. The worker does not invoke live hooks.
