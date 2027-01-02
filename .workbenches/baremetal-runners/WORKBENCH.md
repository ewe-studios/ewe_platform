---
name: baremetal-runners
status: active
branch: baremetal-runners
worktree: .worktrees/baremetal-runners
runtime: valtron
---

# Baremetal Runners Workbench

## Ordered Milestones

1. **Completed (on `master` `4e67a55ab9`):** Add `CliBackend` and optional `ssh2` feature to `foundation_sshkit`.
2. **Completed (on `master` `d5fba937bb`):** Create `foundation_deployment_baremetal` with `foundation_tasks` and anti-lockout provisioning steps.
3. **In Progress (this branch):** Wire `ewe_sandbox baremetal` subcommand, tests, and operator guide (`how-to-provision-a-baremetal-host.md`).
4. **Pending:** Test `ewe_sandbox baremetal provision` and `verify` live against the GCP Spot VM testbed (`oluwafemi_ewetumo@35.208.96.112`).
5. **Pending:** Group `backends/foundation_sandbox/docs/guides/` into subdirectories (`hosts/`, `local/`, `release/`, `cloudflare/`) and update links.
6. **Pending:** Add pure-Rust sans-Input/Output (I/O) `SunsetBackend` to `foundation_sshkit`.
7. **Pending:** Add native `systemd` service deploy target to `ewe_sandbox` and deploy direct GitHub Actions runners (`ewe-linux-1`, `ewe-kvm-1`).
8. **Pending:** Migrate Phase 1 GitHub Actions workflows (`sandbox-e2e.yaml`, `check.yaml`) and provision OneProvider `PAR-919422` when delivered (`2027-01-06`).
