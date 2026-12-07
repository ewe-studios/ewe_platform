# Closure progress

The secure client, agent host separation, and Firecracker example have separate worker assignments.
The next verification task covers the current Cloudflare stream failure.

| Check | Observation |
| --- | --- |
| Sandbox proof | The December 7 native sandbox job passes. The Cloudflare product stream test times out. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/47773457576) |
| Cloudflare failure | Seven product tests pass. The raw stream test fails at the client deadline. [Issue 1559](https://github.com/ewe-studios/ewe_platform/issues/1559) |
| Live key management | The December 6 workflow skips the live test step. Real-account verification remains open for this run. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909) |
| Firecracker networking | The required Linux test connects from the guest to the host. Issue 1095 closes with this evidence. [Issue 1095](https://github.com/ewe-studios/ewe_platform/issues/1095) |
| Container model host | The container model host depends on the serving command and service supervision. [Issue 1276](https://github.com/ewe-studios/ewe_platform/issues/1276) |

The workflow limits its token to repository read access. [Issue 1038](https://github.com/ewe-studios/ewe_platform/issues/1038)
The Worker readiness check uses a service probe. [Issue 1045](https://github.com/ewe-studios/ewe_platform/issues/1045)
The demo table matches the names and states of all six buttons. [Issue 1366](https://github.com/ewe-studios/ewe_platform/issues/1366)

## Active checks and repairs

| Item | Next proof |
| --- | --- |
| Firecracker example, commit `30e924c34` | Check the example step on the Linux runner. [Hosted run](https://github.com/ewe-studios/ewe_platform/actions/runs/47804407120) |
| Agent feature combinations | Compile the agent service with its optional model dependency disabled. [Issue 1560](https://github.com/ewe-studios/ewe_platform/issues/1560) |
| Sandbox feature combinations | Identify why the Linux runner terminates Clippy with signal 9. [Issue 1561](https://github.com/ewe-studios/ewe_platform/issues/1561) |
| Key service emulators | Verify workflow selection when a change touches only a provider crate. [Issue 1562](https://github.com/ewe-studios/ewe_platform/issues/1562) |

## Live Google Cloud key cleanup

The provider records only versions of keys it creates in the live test.
The provider rejects existing key names and checks both versions during cleanup.
A failed cleanup keeps its local record for a retry.
The live test waits for the ownership checks before it creates resources.
[Issue 1566](https://github.com/ewe-studios/ewe_platform/issues/1566)

The pending provider revision must use generated key and version payloads.
The hosted package check also requires a shorter deployment function.
[Hosted package check](https://github.com/ewe-studios/ewe_platform/actions/runs/47808946439/job/146596733380)

The simulated requests found a missing `cryptoKeys` path segment in the create call.
[Issue 1582](https://github.com/ewe-studios/ewe_platform/issues/1582)
The repair adds that segment and reuses generated Cloud KMS message types for the REST body and version state.
The provider extracts emulator startup to keep live ownership checks separate from local process management.

The package audit detects a cycle through the emulator and deployment test dependencies.
Move the vendored protocol generator into a crate that has no backend or deployment dependencies.
Keep the existing generated module path as a public re-export. Run the unchanged package check.
[Issue 1586](https://github.com/ewe-studios/ewe_platform/issues/1586)

The generated types no longer introduce a package publishing cycle. The hosted publish dry run passes.
Windows converts the vendored source line endings during checkout and fails the exact-byte manifest check.
The Git attribute preserves the original protocol bytes on each host.
[Publish dry run](https://github.com/ewe-studios/ewe_platform/actions/runs/47826900947/job/146665708786)
[Issue 1592](https://github.com/ewe-studios/ewe_platform/issues/1592)
