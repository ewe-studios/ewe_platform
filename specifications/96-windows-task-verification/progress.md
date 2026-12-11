# Specification 96 progress

## Verification transfer

Specification 90 delivers its five feature plans.
This specification tracks the remaining native Windows task and guest runner evidence.
The package and guest checks await exact native results.
The resource staging suite remains in [Specification 91](../91-windows-resource-staging/requirements.md).

## Existing hosted guest runs

The Windows guest job at `9ffbcce04` stops after Secure Shell (SSH) banner timeouts.
It exits with status 1. It supplies no passing guest evidence.
[Earlier Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/46144693172/job/140979052622)

The Windows image stage passes at `75e90cb4b`. The runner has hardware virtualization through `/dev/kvm`.
The host log reaches Windows Boot Manager. The guest never answers an SSH banner.
The SSH probe returns 255. The wait command exits with status 1 after three hours.
The run has no guest command or runner evidence.
The just-in-time (JIT) runner jobs do not run in this SSH check.
[Windows guest job](https://github.com/ewe-studios/ewe_platform/actions/runs/46263493070/job/141359951996)
[Guest provisioning issue](https://github.com/ewe-studios/ewe_platform/issues/444)

A public hosted job at `b9711eceb` runs on native Windows Server 2025.
It runs `cargo test --profile uat -p foundation_tasks --no-fail-fast -- --nocapture`.
The second command adds `--features install,scripts` before the test separator.
The default suite passes 19 tests. The second suite passes 24 tests.
Both suites pass discovery, typed dispatch, one-argument paths, bounded streams, exit status, and full child-tree cancellation.
The additional package and entry-point checks remain a separate gate.
[Native Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/46289479646/job/141431971499)

## Additional native package checks

The scoped audit at `35c32d0d4` passes on Windows Server 2025.
The User Acceptance Testing (UAT) recipe for `foundation_ui_native` passes the default, `app`, and `tasks` settings.
The `tasks` setting passes all 41 integration tests and one documentation test. One documentation example is ignored.
[Native UI Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/46292103431/job/141450130544)

The configured Windows recipes still exclude the macro and platform packages.
The macro package cites [issue 531](https://github.com/ewe-studios/ewe_platform/issues/531).
The platform package still cites [closed issue 526](https://github.com/ewe-studios/ewe_platform/issues/526).
Keep the package and command-line checks open until an exact native run verifies them.

## Windows version probes

The integration guest at `b174d8596` reached Rust toolchain version collection.
Windows PowerShell 5.1 stopped on an informational line from `rustup --version`.
The earlier master guest stopped at the Git version probe.
The new guest captures native output and checks the native exit code.
The targeted run must still verify fresh provisioning and the PowerShell 5.1 process fixture.

[Issue #444](https://github.com/ewe-studios/ewe_platform/issues/444)
[Integration guest run](https://github.com/ewe-studios/ewe_platform/actions/runs/48443565467)
