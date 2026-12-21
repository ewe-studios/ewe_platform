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

## 3 · blocked

The private multi-platform image is verified. Production signing requires the matching version 6 catalog. Keep the draft unchanged.

Evidence: Specification 92 records the index and both image digests. The protected upload runs only on release tag push.

## 4 · active

The rehearsal passes. The owner authorizes production at master revision 4ccd0f2fd. Resolve hosted failures separately.

Evidence: Release run 49664915875 follows the signed tag. Pull request 2518 has six failed checks.

## 5 · waiting

Wait for all packages and the protected image upload.

Evidence: The signed tag selects 4ccd0f2fd. Run 49664915875 passes the plan and Linux Arm64 package.

## 6 · waiting

Both Linux packages pass. Wait for the remaining platforms and the protected upload.

Evidence: Release run 49664915875 uses the signed tag at 4ccd0f2fd.

## 7 · waiting

The reviewer approves the upload. The image push succeeds. Version 6 input assembly waits for a runner.

Evidence: Run 49664915875 passes four package jobs and both native preset jobs. All four kernel hashes match.

## 8 · completed

The authorized production workflow publishes version 0.0.10. Independent signature, inventory and public installation checks pass.

Evidence: Release run 49664915875 at 4ccd0f2fd. All 23 payloads match. The version 6 catalog contains seven verified entries. Issue 2076 closes.
