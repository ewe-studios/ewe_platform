# guest_linux

Worktree: .worktrees/sandbox-agent-closure

Workbench: sandbox-agent-closure

## Assignment

Verify #2668 and the approved Linux sandbox package checks. Use Dark Tower first. Use Kiri on the Mac if necessary.

## 1 · active

Verify #2668 and the approved Linux sandbox package checks. Use Dark Tower first. Use Kiri on the Mac if necessary.

## 2 · completed

Verify strict sandbox Clippy on Linux for #2668, #2669 and #2670.

Evidence: Kiri runs the Linux x86_64 project image with the pinned Rust toolchain at 5678b4761. All 38 depth-one selections and 16 named checks pass. The named checks include the isolated guest-services case. Dark Tower does not resolve from this host. The check containers are removed. Logs are under .artefacts/issue-2668-linux.
