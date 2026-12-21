# tower_release

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Run the Linux release and agent guest proof on Dark Tower using the integrated source and matching signed inputs.

## 1 · blocked

Dark Tower AMD64 Linux passes all 15 focused release checks at 1cb37713d. Earlier staged version 6 catalogs name differently tagged disk archives. The same-revision signed Firecracker proof needs a complete release candidate. Two older Linux images reject the current manifest secret object. A separate probe with the earlier string field passes the same capabilities request in an existing isolated Linux container.

Evidence: EweStore/workspace-tests/foundation-diskimage.erRYisad/preset-v6/tower-release-1cb37713d.LutVwC2L/{focused-complete.log,container-probe-adfff17030d0.log,compat-preview-probe.log}. Existing image sha256:adfff17030d087325b35bb6f8a93d2c21872330fbcb125e2806a1d6a09fa63f6. Docker used no network or pulls and removed the test container.

## 2 · waiting

Wait for the matching signed release files before the installed guest check.

Evidence: The release rehearsal passes. Dark Tower passes 40 isolated installer tests on the follow-up branch.

## 3 · verifying

The signed inputs are available. Check public installation and guest capabilities on Dark Tower.

Evidence: Production job 153069869181 publishes the verified version 6 catalog, guest, kernel and preset archives.

## 4 · completed

Public Linux installation and signed guest inputs pass. The hosted boot passes. No local jail root is configured.

Evidence: Dark Tower default installation exits in 434 seconds. Firecracker retry takes six seconds. Hosted job 153053413688 returns release-probe-model.
