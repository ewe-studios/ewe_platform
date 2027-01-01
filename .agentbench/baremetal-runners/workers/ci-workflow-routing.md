# ci-workflow-routing

Worktree: .worktrees/baremetal-runners

Workbench: baremetal-runners

## Assignment

Route sandbox-e2e.yaml and check.yaml Linux jobs to ci-linux/ewe-linux and ci-kvm/ewe-kvm while keeping Docker publish, macOS, and Windows on GitHub-hosted runners

## 1 · completed

Routed sandbox-e2e.yaml and check.yaml Linux jobs to ci-linux/ewe-linux and ci-kvm/ewe-kvm; kept Docker publish, macOS, and Windows on GitHub-hosted runners.

Evidence: YAML syntax check passed via ruby -ryaml; only environment and runs-on lines changed
