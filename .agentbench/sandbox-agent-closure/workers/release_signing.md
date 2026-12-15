# release_signing

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Verify the draft source, catalog and release files. Sign matching files with the existing trusted release key. Keep the release in draft.

## 1 · active

The owner approves a new private Docker Hub destination. Verify each image before upload.

Evidence: Run 49611141049 selects the new private repository. The draft catalog lacks version 6.

## 2 · active

The private Linux x86-64 image passes the Ubuntu startup test. Check Arm64 separately.

Evidence: Docker Hub confirms the exact digest in the specification 92 progress record. The protected catalog still needs both registry references.
