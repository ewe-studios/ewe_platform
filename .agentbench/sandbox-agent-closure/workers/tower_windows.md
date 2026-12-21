# tower_windows

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Run Windows storage verification on Dark Tower with verified sccache settings.

## 1 · waiting

Dark Tower is reachable. The stopped disk-image trial is the only pinned Windows guest with its storage and scoped key present. Its owner and image digest match the verification record. Waiting for the coordinator to confirm guest release. No guest or cache changes.

## 2 · verifying

The coordinator approved the idle, stopped disk-image guest. Its image digest and saved Secure Shell host key both match. The guest reports Windows Server 2022 and x86_64-pc-windows-msvc. The sccache 0.18.0 server reports a 10 GiB local disk cache. Its counter records two wrapper requests. The first probe used an uncacheable output option. The second probe and locked foundation_storage tests use cacheable compiler arguments. The exact e71e2848d archive is uploading.

## 3 · verifying

The cacheable Rust probe reports two executed requests, one miss and one hit. The repeated compile recreates the removed library. Cache read and write errors are zero. The archive digest matches inside the Windows guest. Locked foundation_storage tests now compile through the verified wrapper.

## 4 · verifying

Both foundation_storage integration tests pass on Windows for e71e2848d. Cargo added 148 wrapper requests and 121 Rust cache misses with no cache errors. The coordinator requested the focused native project storage tests. They now run with deployment-registry-files and default features disabled. The guest will return to its stopped state after the tests and idle check.

## 5 · verifying

The first focused project build stops at Windows error 206. Cargo supplies 295 dependency search paths in a command that exceeds the Windows process limit. The retry disables the experimental Cargo build directory layout in its process environment. It keeps the configured sccache wrapper and the same checked source.

## 6 · completed

Windows Server 2022 on Dark Tower passes both foundation_storage tests and all five focused native project storage tests at e71e2848d. The source archive digest matches on Mac, Tower, and the guest. A duplicate Rust compilation confirms one sccache hit and one miss. The core Cargo build adds 148 wrapper requests with zero cache errors. The focused project retry records 506 requests and zero cache errors. Its process sets CARGO_UNSTABLE_BUILD_DIR_NEW_LAYOUT=false to avoid Windows error 206. Medium issue #2511 records the first failure and workaround. The guest has no active build or second Secure Shell session before shutdown. Docker confirms the guest returns to its stopped state.

Evidence: .tmp/tower-windows-e71e2848d/windows-foundation-storage.log, windows-project-storage.log, windows-project-storage-retry.log, windows-idle.log, windows-shutdown.log; archive SHA-256 53b9c2e5de86299e50de02b1829e4523fac87fcfaae687cfa867e34e30de9453; https://github.com/ewe-studios/ewe_platform/issues/2511
