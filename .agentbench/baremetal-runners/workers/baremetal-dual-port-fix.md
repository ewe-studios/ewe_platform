# baremetal-dual-port-fix

Worktree: .worktrees/baremetal-runners

Workbench: baremetal-runners

## Assignment

Fix Ubuntu 24.04 ssh.socket port migration in foundation_deployment_baremetal to dual-listen on connect_port and target_ssh_port before dropping connect_port

## 1 · completed

Upgraded SSH port migration to dual-listen on connect_port and target_ssh_port with explicit IPv4/IPv6 ListenStream lines.

Evidence: 12 foundation_deployment_baremetal tests and clippy -D warnings passed
