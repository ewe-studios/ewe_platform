# Verify the generated counter

This check follows the [starter plan](../../plans/starter-tests.md).
The desktop generator remains separate in [issue 2250](https://github.com/ewe-studios/ewe_platform/issues/2250).

## 14 December 2026

- The generator registers unit, integration and acceptance tests. It writes only the selected host drivers.
- Each project has an `application/TESTING.md` guide. Cargo ignores device and browser tests until the operator selects them.
- The contract uses the application title, the Increment button and counts zero, one and two.
- Browser builds use the runtime inside the Rust package. The archive check supplies its own external package lock.

## Results

The source checkout supplies the candidate Rust dependencies through local Cargo patches.
The checks do not establish that every dependency is available on the public registry.

| Check | Result |
| --- | --- |
| Generator integration tests | 11 pass on macOS and 11 pass on Linux. They include concurrent creation and cleanup after failure. |
| Fresh projects | Seven projects cover web, each mobile target and all targets together. Each mobile selection uses both host modes. |
| Generated checks on Linux | 14 unit tests and seven integration tests pass. The mobile acceptance drivers compile separately from their host runs. |
| Embedded templates | Cargo includes all 84 template files. The unpacked crate generates the same combined on-device sources as the command. |
| Chromium on Linux | The web-only project and both combined projects pass. Each run captures all three states. |
| Apple project files | Four project files pass the property list check. The generated server test passes Swift type checking. |

The isolated `component_explorer` uses the server starter. Its generated counter runs separately from the existing component cases.
The comparison preserves the existing application, web entry point and project settings. It does not change the paused switch case.

The optional runtime archive check passes online and offline on Linux.
Chromium also completes the generated scenario using the archive build.

## Native host checks

The release packages lack the negotiated server entry point. See [issue 1731](https://github.com/ewe-studios/ewe_platform/issues/1731).
The Apple project uses the checkout Swift package in a temporary verification copy.
The simulator build produces the application and test runner.
The Mac load exceeds 500 during startup with three simulators active.
The operator stops only the dedicated test simulator.
A fresh iPhone SE simulator with iOS 27 runs the server starter in 119.93 seconds.
The Apple test result reports one pass. The Rust server receives exactly two increment actions.
The driver exports all three screenshots under `ios-server`.
[Issue 2253](https://github.com/ewe-studios/ewe_platform/issues/2253) is closed.

The generated Android server project passes on a dedicated Android 16 emulator.
The test checks the title and all three counts in 27.14 seconds.
A local Rust application server receives two increment actions.
The verification copy uses local Android source packages and the released 0.1.2 native library.
The project installs no test commands in its release application.

## Additional checks

The Linux build passes strict Clippy checks for both generator packages and the combined sample.
With no device selected, explicit Android and Apple tests each fail with the required setting.
The combined application dependency tree excludes the browser and native testing tools from normal builds.

A source comparison finds 26 unchanged files and 11 application-specific differences.
Ten new starter files are absent from the current explorer.
The worktree stores the comparison, test logs and captures in `.artefacts/foundation-ui-platforms/starter-tests/`.

The Android on-device project builds both declared native library variants.
A dedicated Android 16 emulator runs the application with local Rust actions.
The first run needs two unrelated system dialogs dismissed.
A second run passes without intervention in 12.86 seconds and captures the title and all three counts.
The worktree keeps both Android results and all three browser capture sets separately.

## Prepare the Apple application before testing

A clean on-device project first fails with Xcode exit code 65.
The generated driver now runs the existing Rust preparation task before Xcode loads the project.
The task builds both Apple library variants. Xcode skips the duplicate preparation phase.
Server projects omit the task.
All 11 generator integration tests pass on macOS after this change.

The on-device check starts without generated bindings.
The driver creates the application library, application and test runner.
The operator interrupts the Xcode test when simulator startup overloads the Mac.
The same application then runs on a separate, already active test simulator.
Two direct taps on Increment produce 0, 1 and 2 in order.
The worktree keeps screenshots and accessibility snapshots under `.artefacts/foundation-ui-platforms/story-mobile/ios-starter-local-*`.
This proves the application interaction separately. The complete on-device Xcode run remains unverified.
See [issue 2261](https://github.com/ewe-studios/ewe_platform/issues/2261).
