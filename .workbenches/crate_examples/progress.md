# Current task

The owner approves the [placement map](tasks/01-move-examples/task.md) on 14 December 2026.
The Gallery storage change passes its browser checks before the move.
The team records the file inventory and package contents before changing the paths.
Keep both local Gallery servers running during the move.

## Move verification, 14 December 2026

The [placement task](tasks/01-move-examples/task.md) remains open.
The [move checkpoint](https://github.com/ewe-studios/ewe_platform/commit/6a8ecf6169be1ad44433babaf41e2b58e9e07233) moves 564 tracked files.
Every original path has one destination with the same file mode.
The root example directory and its Git entries are gone.

The Apple Silicon Mac checks all 34 independent manifests and 155 workspace packages.
All 1,081 original Cargo targets remain present.
Gallery adds a build script. The resource library adds a browser package test.
The package lists of all 16 publishing parents match the earlier lists.

The [master merge](https://github.com/ewe-studios/ewe_platform/commit/0014cce4b8fd93f7dc456a15764971f80d964eb5) adds a worker persistence check.
The [check](../../backends/foundation_ai_agentrpc/examples/cf-agent-rpc/test/worker-persistence.mjs) keeps its exact contents under the new example directory.
The syntax check and release workflow check pass.

### Gallery browser checks

The Mac passes 11 unit checks. The first headless run passes 123 of 125 acceptance checks.
The two mode orders fail during startup. One isolated run misses the Red thumbnail.
[Issue 2233](https://github.com/ewe-studios/ewe_platform/issues/2233) tracks the two-tab failure.

On Dark Tower Linux, Chromium 152 times out on four of six background screenshots.
All six checks pass when the driver selects the tab before input and capture.
The driver verifies that the other tab stays hidden.
Both independent browser database checks pass with the same SQLite worker.
They cover concurrent access, cursor release, owner exit, rollback and browser restart.

The full Linux Gallery suite passes 125 of 125 checks with tab selection.
[Issue 2235](https://github.com/ewe-studios/ewe_platform/issues/2235) records files left after the last screenshot.
The test now closes the restarted browser before the profile goes out of scope.
Three further runs pass both mode orders and leave no profile files.
The browser library compiles all 11 test targets with browser checks enabled on Linux.
Both browser protocol implementations compile. The default test suite passes 23 checks.

The Mac passes both mode orders with the new Gallery builder.
The Mac performance check completes. A later Mac startup run passes 24 of 26 checks.
Both two-tab checks reach the readiness deadline again.
The same 26 startup checks pass with diagnostic logging on Linux and the Mac.
The readiness deadline remains 15 seconds.
The Mac takes 246 milliseconds to reload the Local tab and 4.469 seconds to reload the Remote tab.
Three further runs pass both mode orders. Remote reloads take 375 to 1,343 milliseconds.
A temporary Linux failure after the second tab opens verifies the error details.
Both tabs share one origin with one held Web Lock and one pending Web Lock.
[Issue 2233](https://github.com/ewe-studios/ewe_platform/issues/2233) remains open. The later runs do not explain the earlier readiness failures.

### Standalone builds

All six Cloudflare manifests build for WebAssembly on the Mac.
The counter example builds on the Mac.
The [introductory example](https://github.com/ewe-studios/ewe_platform/issues/2237) builds for WebAssembly on Dark Tower Linux.

The [template macro](https://github.com/ewe-studios/ewe_platform/issues/2238) resolves MiniJinja from the package library.
[Both example programs](https://github.com/ewe-studios/ewe_platform/issues/2239) pass their output checks on Linux.
The [syntax check](https://github.com/ewe-studios/ewe_platform/issues/2243) covers valid and invalid input for both template engines.
All 12 package library tests pass.

The Mac worktree now has the pinned llama.cpp submodule at `5b1ba66b5`.
The [backend initialization fix](https://github.com/ewe-studios/ewe_platform/issues/2241) restores all four applications.
[Static linking](https://github.com/ewe-studios/ewe_platform/issues/2242) includes the hash library for multimodal builds.
All targets in the [llama.cpp example workspace](../../infrastructure/llama-cpp/examples/.workspace/Cargo.toml) build on Dark Tower Linux.
Each of the four applications prints its help text. These checks do not run a model.

### Automation

The Mac passes all 76 Rust automation checks and all 150 Python checks after the master merge.
The Linux platform runner passes both Todo command alias tests with the pinned submodule.

### Open checks

Keep the diagnostic output if the Mac readiness issue returns. Repeat the full Mac Gallery checks.
Refresh the Todo browser assets after workspace changes.

## Todo fixture responses on 14 December 2026

The [recovery proxy check](checks/todo-recovery-proxy/check.md) now verifies fixed replies for [issue 2285](https://github.com/ewe-studios/ewe_platform/issues/2285).
The test fixture checks the forwarded request without returning any of its contents.
The isolated regression and actual Rust replay fixture pass on macOS.
The hosted CodeQL analysis must verify the finding on the new revision.
