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
| Firecracker example, commit `30e924c34` | The hosted Linux example passes. [Hosted proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47804407120/job/146578467011) |
| Agent feature combinations | Compile the agent service with its optional model dependency disabled. [Issue 1560](https://github.com/ewe-studios/ewe_platform/issues/1560) |
| Sandbox feature combinations | Identify why the Linux runner terminates Clippy with signal 9. [Issue 1561](https://github.com/ewe-studios/ewe_platform/issues/1561) |
| Key service emulators | Verify workflow selection when a change touches only a provider crate. [Issue 1562](https://github.com/ewe-studios/ewe_platform/issues/1562) |

## Firecracker example

The terminal example checks guest startup, command output, file transfer, and graceful shutdown.
The Sandbox E2E workflow runs the same example with Linux hardware virtualization.
The hosted example checks command output, file contents, a zero exit status, and removal of the run directory.
[Hosted proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47804407120/job/146578467011)

The two-guest command-line example replaces the earlier fixture-based example.
The build job makes and uploads the image and kernel. The Linux runtime job downloads and verifies them.
The runnable proof checks both Python services, guest Internet access, and independent cleanup.

The full hosted run checks the build and the two guests.
It replaces the earlier build-only run and includes the same image checks.
[Two-job Firecracker proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47812754581)
