# installer-systemd-ext

Worktree: .worktrees/baremetal-runners

Workbench: baremetal-runners

## Assignment

Extend foundation_installer::SystemdDeploy with optional working_dir, supplementary_groups, kill_mode, and create_home fields plus unit tests

## 1 · completed

Extended foundation_installer::SystemdDeploy with working_dir, supplementary_groups, kill_mode, create_home, and environment_file.

Evidence: 56 foundation_installer tests and clippy -D warnings passed
