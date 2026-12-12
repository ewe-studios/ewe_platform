# Specification 95 progress

## 29 November 2026

The owner transfers the unfinished warning-free Rust audit from Specification 69.
The [results table](requirements.md#results-on-29-november-2026) records the completed commands.
The Reactor fix is in pull request 1384. Strict lint and the Reactor suite pass.
The workspace and standalone checks continue from the existing command records.
The hosted package audit supplies additional evidence as each job completes.
[Tracking issue 1389](https://github.com/ewe-studios/ewe_platform/issues/1389)

## Hosted continuation

The local replay records 62 distinct warning-free workspace commands.
The dedicated Feature 12 WebAssembly check and the standalone wire example also pass.
The shared target serializes the build commands. The feature changes rebuild several large dependency sets.
The storage guard stops only the local audit process trees when free space reaches 19.9 GiB.
The Reactor correction passes strict Clippy and 22 tests. One documentation test stays ignored.

The [pull request checks](https://github.com/ewe-studios/ewe_platform/pull/1384/checks) cover the planned package jobs. New commits supersede earlier pull request runs.
The [targeted run](https://github.com/ewe-studios/ewe_platform/actions/runs/46277099085) adds Arrow, Compact, Signals, and Theme.
These jobs remain in progress. Direct check and strict Clippy rows stay pending without matching command logs.

## 30 November 2026

The local replay resumes when external storage has space again.
It uses the same shared UAT target and skips the recorded passing commands.
The direct platform check succeeds with C++ diagnostics from its model bindings dependency.
[Bindings issue 1395](https://github.com/ewe-studios/ewe_platform/issues/1395)

The targeted hosted run completes successfully. It has 22 passing jobs and two skipped jobs.
The four Linux package jobs supply the warning evidence described below.
Each verifies a default strict all-target lint and build with zero compiler warnings.
The optional test recipes have separate results. Direct checks and optional lints stay pending where the transcript has no matching command.
[Targeted hosted output](https://github.com/ewe-studios/ewe_platform/actions/runs/46277099085)

The three platform WebAssembly libraries also pass their direct checks and strict lints.

The ordinary Todo check invokes the existing browser target override.
The local run stops at that producer. The other direct commands continue on the shared target.
[Shared target issue 1396](https://github.com/ewe-studios/ewe_platform/issues/1396)

The independent replay records 122 direct passes and three additional hosted passes.
The remaining local warnings affect the platform bindings and four feature-specific lint findings.
The isolated C++ syntax check passes with warnings treated as errors.
The platform Cargo reruns wait for the shared target lock.
The Linux-only preload recipe and both Todo commands still need evidence.

The CI recipe correction passes both strict lint variants.
The work now has 124 direct passes and three additional hosted passes.
The planner suite passes all 17 selected tests.

The platform bindings rebuild with zero warnings in the direct check.
The strict all-target platform lint also passes with zero warnings.
The in-memory ConnectRPC transport passes strict lint with the `testing` feature.
The CI recipe correction is `4ea25807b552253549e19d41e4660d2c5b9d8ce3`. Issue 1397 is closed.
The in-memory transport test passes. Its fix is `3eeed4037c7e43be80d78825beea11ddc4116c87`. Issue 1400 is closed.
The bindings fix is `5afd74ef7de6d20e09042a80b3c82f68a75d791b`. Issue 1395 is closed.

The Mach transport passes strict lint. Nine existing native tests pass.
The new multicast test times out because forwarding reuses the received Mach header.
The send path sets the outgoing port rights. The rerun passes all 10 native tests.
[Mach forwarding issue 1405](https://github.com/ewe-studios/ewe_platform/issues/1405)
The final strict lint passes. The Mach correction is `4f675536019651823b0cec1a31e97e6145c7cc72`.
The Todo browser producer generates a debug receipt with three WebAssembly stages.
The Todo host check and strict lint consume the receipt and pass without warnings.
The producer correction is `ec0946b882ee1cc0a20b1df8a1c60dcf6ef6f9fe`.

The virtual file system correction passes strict lint with the HTTP object-store feature.
The NetIO variant also passes strict lint. All four focused task tests pass.
The virtual file system correction is `b1e74f1b83b802fc9185bb89678d6775a06302e7`.

The audit has evidence for 134 of 136 workspace commands.
It records 131 direct passes and three additional hosted lint passes across 38 packages.
All four standalone check and lint pairs pass. The Feature 12 WebAssembly check also passes.
The Linux preload check and lint remain open.
[Linux preload issue 1237](https://github.com/ewe-studios/ewe_platform/issues/1237)

## Pull request audit replay

The pull request audit at `beef6f5b` reports strict test-target and runner failures.
The pull request audit is [46299906053](https://github.com/ewe-studios/ewe_platform/actions/runs/46299906053).
The master audit at `8104e902` is [46334328602](https://github.com/ewe-studios/ewe_platform/actions/runs/46334328602).
Master also reports the reference planner failure and the virtual file system readiness lint.
The branch already corrects readiness. Master commit `b785bf46b` corrects the older lifetime errors.

The Linux package job runs the exact preload check and strict lint for the remaining two rows.
The Todo package job prepares its browser receipt before it starts each host build phase.
[Shared target issue 1396](https://github.com/ewe-studios/ewe_platform/issues/1396)

The latest failure triage continues in the related issues.
[Reference planner 1417](https://github.com/ewe-studios/ewe_platform/issues/1417)
[Standalone formatting 1418](https://github.com/ewe-studios/ewe_platform/issues/1418)
[Process exit status 1419](https://github.com/ewe-studios/ewe_platform/issues/1419)
[ConnectRPC fixture 1420](https://github.com/ewe-studios/ewe_platform/issues/1420)

The standalone formatting check and the ConnectRPC all-target strict lint pass.
The process suite passes all 16 tests. The guest runner passes all four Secure Shell fixture tests.
The CI reference planner passes all 41 affected tests.
The full Python suite passes 153 of 154 tests. The inherited agent clock guard accounts for the remaining failure. [Issue 1180](https://github.com/ewe-studios/ewe_platform/issues/1180)
The manifest contract schema and consumer copies pass after the merge.
The workflow passes Actionlint. The CI package passes strict all-target lint.

Pull request 1384 merges at `10250ad42`.
The earlier Linux CI package job passes both variants with 42 and 43 integration tests.
[CI package job](https://github.com/ewe-studios/ewe_platform/actions/runs/46352419396/job/141629930458)
The merged audit is [46355917545](https://github.com/ewe-studios/ewe_platform/actions/runs/46355917545).
Its Todo and Linux preload results remain open.

The macOS CI runner selects the shared target and prepares the Todo browser receipt before host tests.
Four WebAssembly package builds complete and the debug receipt is present.
All 25 executable host tests pass. The combined command fails in Rustdoc with E0463.
The separate Todo `--doc` command exits zero and finds no documentation tests.
A repeated combined command reproduces E0463 after all 25 executable tests pass.
The issue is closed. The separate command still provides a workaround.
[Toolchain issue 1394](https://github.com/ewe-studios/ewe_platform/issues/1394)

The continuation Linux CI package job passes the new browser profile fixture in both feature variants.
It records 43 default integration tests and 44 tests with the Cloudflare Objects feature.
[Continuation CI package job](https://github.com/ewe-studios/ewe_platform/actions/runs/46358071110/job/141649669909)

The CI runner prepares compact browser assets for the release and agent Cargo profiles.
The agent profile inherits release. The user acceptance test profile inherits development.
A CLI fixture passes for all three profiles. It checks the receipt option and preparation order.

The first Linux NativeAPIs job reaches the preload test targets after the lifetime correction.
Its all-target lint fails on an explicit drop of a single-thread executor guard.
That failure skips the two exact preload commands.
[First Linux NativeAPIs job](https://github.com/ewe-studios/ewe_platform/actions/runs/46352419396/job/141629941124)

The test now ends the guard's scope while the file system remains alive.
The focused guard test and all-target HTTP object-store lint pass on macOS.
The workflow checks both exact preload commands before the all-target lint.
Actionlint passes. The exact Linux results remain open.
[Guard scope issue 1431](https://github.com/ewe-studios/ewe_platform/issues/1431)

The Linux Todo job at `436f3321` passes build, Clippy, and test.
The runner prepares browser assets for all three phases.
The job records all 25 executable tests and a successful Rustdoc phase with zero documentation tests.
[Linux Todo job](https://github.com/ewe-studios/ewe_platform/actions/runs/46352419396/job/141629946826)

## 12 December 2026

The Linux replay on Dark Tower closes the two remaining `foundation_nativeapis` recipes.
The host is `x86_64` Linux 7.2.3. The toolchain is `nightly-2026-09-20`.
The checkout is `~/Dev/ewe_platform-audit` on branch `fix/ui-audit-vfs-preload` from master `f7eb34f8c`.
It uses its own `target` directory.

The first test replay fails in `canceled_staging_write_closes_the_file_before_cleanup`.
`NativeFile::write_all_at_async` moved only the file handle into the offload closure.
Rust 2021 then dropped the staging-directory guard before the queued write ran.
The correction keeps the whole tuple alive, like the read and write paths already do.
[Staging guard issue 2067](https://github.com/ewe-studios/ewe_platform/issues/2067)

### Test recipe

```
$ cargo test --locked --profile uat -p foundation_nativeapis --features vfs-preload
...
test canceled_staging_write_closes_the_file_before_cleanup ... ok
...
test result: ok. 0 passed; 0 failed; 5 ignored; 0 measured; 0 filtered out; finished in 0.00s

=== exit code: 0 ===
```

The run executes 29 test binaries.
283 tests pass, none fail, and five documentation tests stay ignored.
The transcript starts at `04:48:16 UTC` and exits at `04:48:33 UTC`.

### Strict lint recipe

```
$ cargo clippy --locked --profile uat -p foundation_nativeapis --all-targets --features vfs-preload --no-deps -- -D warnings
    Checking foundation_nativeapis v0.0.18 (/home/darkvoid/Dev/ewe_platform-audit/backends/foundation_nativeapis)
    Finished `uat` profile [unoptimized + debuginfo] target(s) in 9.42s

=== exit code: 0 ===
```

The transcript has no warning.
It starts at `04:48:43 UTC` and exits at `04:48:53 UTC`.

Both required commands pass. [Linux preload issue 1237](https://github.com/ewe-studios/ewe_platform/issues/1237) and [tracking issue 1389](https://github.com/ewe-studios/ewe_platform/issues/1389) close.
