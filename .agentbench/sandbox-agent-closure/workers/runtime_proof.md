# runtime_proof

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Verify specifications 77 and 92 driver and installation evidence against the current issue states and release checks.

## 1 · completed

Verified live issue states: #1828, #980, #1636, and #1624 are closed; PR #1710 merged at 31f1bb5 on Dec 10. #1828 close only resolves private probe loading; Task 01 still lacks its full clean Linux/macOS install and Windows behavior matrix. #980 has a Dec 13 closure comment and Apple Silicon verification for on-change, always, and manual paths. Spec 92 records the physical Linux Arm64 Firecracker two-agent boot on an Apple M5 Linux host with KVM, exported kernel 6.1.155, isolation/stream/survivor/cleanup checks and disk digest. Together with Linux AMD64 Firecracker/libkrun and Apple Silicon libkrun evidence, this covers the four feature-16 driver/processor combinations. Current master run 49325908318 succeeded at ff0e58a; its sandbox-e2e job and downloaded Firecracker demo job passed, while the separate two-agent job was skipped. bash -n passed for ci/package_sandbox.sh, ci/build_sandbox_libkrun.sh, ci/build_sandbox_release_assets.sh, and scripts/sandbox/install-release.sh. Python compile checks passed for select_sandbox_tag.py, verify_sandbox_guest.py, and sandbox_preset_native_manifest.py. Remaining gates: Task 01 full platform package/install matrix and current preview release acceptance; Spec 92 feature 12 aggregate Plan and open #1561 powerset issue are separate, outside the five requested issue records.

Evidence: GitHub issue/PR/run queries; specifications/92-sandbox-and-agent-rpc-closure/progress.md#arm64-firecracker-acceptance; specifications/92-sandbox-and-agent-rpc-closure/features/16-two-agent-kernel-demo/feature.md; specifications/77-foundation-platform-sandbox/progress.md; bash -n and python3 -m py_compile commands
