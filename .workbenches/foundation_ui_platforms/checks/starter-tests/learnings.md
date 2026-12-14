# Starter test findings

## 14 December 2026

The shared counter code can pass all unit tests while the browser package fails to build.
The old browser template locked runtime version 0.1.13. The source checkout requires version 0.1.14.
The browser builder already embeds the matching runtime. Removing the default lock avoids an unnecessary registry dependency.
[Issue 2249](https://github.com/ewe-studios/ewe_platform/issues/2249) tracks the failure.

Check the command output and the packaged generator separately.
A list of archived paths alone cannot show that the installed generator can render them.
Compare a fresh project from the archive against a project with the same name, targets and host.

A successful browser run on a combined project tests the browser only.
A mobile build proves compilation. A mobile interaction requires the selected simulator or emulator to show each state.

The mobile host commands need an active Valtron executor. The browser previously started one internally.
Each acceptance process now starts one executor for all its selected drivers.
The Xcode test bundle also needs an explicit simulator platform.
Use exported screenshots to detect an empty test run even when Xcode returns success.
[Issue 2253](https://github.com/ewe-studios/ewe_platform/issues/2253) records the startup failures.

The optional archive check uses a loopback server. Package manager version 12 rejects a remote archive from a different host.
Select the loopback registry for that command. This preserves its remote access policy and the archive integrity check.
See [issue 2255](https://github.com/ewe-studios/ewe_platform/issues/2255).

The Mac uses a symbolic link for the Cargo registry.
The Android binding generator fails to resolve templates across that link.
The isolated check selects the same cached UniFFI 0.32.2 source by its actual path.
The project keeps its standard Cargo home and target.
See [issue 2101](https://github.com/ewe-studios/ewe_platform/issues/2101) and [issue 2254](https://github.com/ewe-studios/ewe_platform/issues/2254).

The upper boundary test covers the public 32-bit increment function.
The on-device Rust starter still uses a 64-bit counter with a different upper boundary.
The basic interactions agree. [Issue 2256](https://github.com/ewe-studios/ewe_platform/issues/2256) tracks the separate boundary behavior.

Android system dialogs can cover the selected application during a cold emulator start.
The driver waits for the title, action and count in the requested package.
Repeat the complete scenario without intervention before reporting a clean result.

The Apple simulator can start slowly during concurrent builds.
The dedicated iPhone SE simulator completes the test as the load falls.
The Apple test result and server action log confirm that the driver changes the count twice.

Xcode resolves the application library before it runs the build phases.
A clean on-device project fails with exit code 65 when the library is absent.
The test driver must run the existing preparation task first. Server projects have no application library.
See [issue 2261](https://github.com/ewe-studios/ewe_platform/issues/2261).

The development shell selects Cranelift, a compiler backend that rejects the simulator target.
Use the LLVM backend for the preparation command in this configuration.
[Issue 1458](https://github.com/ewe-studios/ewe_platform/issues/1458) tracks the separate application build.
