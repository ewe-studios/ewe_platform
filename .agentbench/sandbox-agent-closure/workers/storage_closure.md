# storage_closure

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Own Task 07 through production integration and verification. Check the native control plane, agent file use, transfer limits, restart, isolation and cleanup. Preserve existing identities and data. Report each uncovered service path.

## 1 · blocked

Verified native migration, recovery and rejection on macOS, Windows and Linux. Keep the assignment open for existing enrollment identities that differ from the registry identity. The operator stops without replacing trust files.

Evidence: Pull request #2518, specification 100 progress and the native migration guide.

## 2 · active

The owner approves migration for all enrolled hosts. Preserve the trusted enrollment identity and explicitly bind the selected directories to the configured storage identity.

## 3 · active

The upgrade preserves existing enrollment and registry identities. Continue the paired transfer test for issue 2529.

Evidence: Mac passes 13 reduced and 16 operator tests. Linux passes 15 tests. Windows passes 13 tests. Mac and Linux reconnect an enrolled client.

## 4 · active

Native migration and paired upload checks pass. Verify the paired transfer on Windows.

Evidence: Issue 2529 tests pass on Linux and macOS. The agent service exposes no persistent file command.

## 5 · completed

All enrolled host migration cases and paired transfers pass across the three systems. Agent provider tests cover files. The service exposes no persistent file command.

Evidence: The guide and specification 100 record private staging, restart, client trust and transfer results for issues 2517, 2529 and 2534.
