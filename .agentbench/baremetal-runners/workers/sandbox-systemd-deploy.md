# sandbox-systemd-deploy

Worktree: .worktrees/baremetal-runners

Workbench: baremetal-runners

## Assignment

Wire native systemd service deploy target into foundation_sandbox (ewe_sandbox deploy systemd) reusing foundation_installer::SystemdDeploy, with tests and operator guide

## 1 · completed

Implemented native Linux systemd service deploy target in foundation_sandbox (ewe_sandbox deploy systemd), tests, and operator guide.

Evidence: 3 systemd_deploy_tests, clippy -D warnings, slave-cli check, and openssl-sys absence check passed
