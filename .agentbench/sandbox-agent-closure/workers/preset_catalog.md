# preset_catalog

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Verify release inputs against the integrated source. Keep production publication separate.

## 1 · active

The disk bundle duplicates the separate Worker archive. Four handoff tests pass after the staging correction. Verify the remote fix. Keep #2076 open pending source-matched private inputs and a verified release.

## 2 · waiting

Pull request #2488 delivers the producer fix at f11be3fbd. GitHub confirms six files. The worker reports 50 initial checks and 12 focused checks with simulated commands. Issue #2076 remains open. Verify same-revision disks, kernels, image digests, Worker archive, manifests, signed catalog, installation, cache and guest startup.

## 3 · active

The owner directs continued work. Resume the approved checks on the assigned branch. Keep local builds small and proceed with independent tasks when blocked.

## 4 · active

Verify release inputs against the integrated source. Keep production publication separate.

## 5 · waiting

Use the shared worktree only after the integration owner releases the assigned files. Never change branches or commit independently. On c857fd780, 22 release checks and 51 Python checks pass. Source-matched release artifacts remain unavailable.

## 6 · active

Check release inputs at 1a8476910 against c857fd780. Keep publication separate.

## 7 · blocked

Issue #2076 needs packages, kernels, disks, image digests and a signed catalog from one revision. Installation and boot checks depend on those inputs.

Evidence: At 1a8476910 no release run supplies matching artifacts. At c857fd780 the 22 Rust checks and 51 Python checks pass.

## 8 · blocked

Check the latest hosted release and run the approved local preset checks for issue 2076. Keep publication separate.

## 9 · blocked

Keep issue #2076 open. The latest hosted run skips private version 6 inputs. The draft lacks preset and signing assets. The approved release must supply all preset inputs and the signed catalog from one source revision. Then verify installation, catalog cache, guest startup and agent reply.

Evidence: All 12 focused Python tests pass on macOS arm64 at integration revision 2af85dafb. Run 49345326158 uses b9b978b8c and lacks sandbox-preset-inputs. Draft 0.0.10 targets a69e6e61e and has 36 assets without a preset catalog or manifest signature. No newer Release binaries run appears.

## 10 · waiting

The new production run supersedes the earlier draft.

Evidence: Run 49664915875 must produce the version 6 inputs before catalog verification.

## 11 · waiting

Both production native presets pass static verification. The signed catalog waits for image upload.

Evidence: Run 49664915875. Both archive hashes, all four disk and guest digests, agent permissions and processor types match.

## 12 · verifying

All seven production preset inputs match the tagged source. Check the final catalog and signature separately.

Evidence: Job 153041198852 succeeds. Artifact 16948836357 contains the four native rows, two Docker rows and Worker row.

## 13 · completed

The authorized production workflow publishes version 0.0.10. Independent signature, inventory and public installation checks pass.

Evidence: Release run 49664915875 at 4ccd0f2fd. All 23 payloads match. The version 6 catalog contains seven verified entries. Issue 2076 closes.
