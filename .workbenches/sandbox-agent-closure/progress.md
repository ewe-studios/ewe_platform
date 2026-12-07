# Closure progress

The secure client, agent host separation, and Firecracker example have separate worker assignments.
The sections below record the Cloudflare stream repair and the current Firecracker proof.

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
| Firecracker command-line demo, commit `af4e4543c` | Both guests pass the hosted runtime checks. [Hosted proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002/job/146633983907) |
| Agent feature combinations | Compile the agent service with its optional model dependency disabled. [Issue 1560](https://github.com/ewe-studios/ewe_platform/issues/1560) |
| Sandbox feature combinations | Identify why the Linux runner terminates Clippy with signal 9. [Issue 1561](https://github.com/ewe-studios/ewe_platform/issues/1561) |
| Key service emulators | Verify workflow selection when a change touches only a provider crate. [Issue 1562](https://github.com/ewe-studios/ewe_platform/issues/1562) |

## Firecracker example

The earlier example proves startup, command output, file transfer, and graceful shutdown on the hosted Linux runner.
[Hosted proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47804407120/job/146578467011)

The two-guest command-line example replaces the earlier fixture-based example.
The build job makes and uploads the image and kernel. The Linux runtime job downloads and verifies them.
The runnable proof checks both Python services, guest Internet access, and independent cleanup.

The first two-job run builds a 536870912-byte ext4 image from an empty directory.
The build installs Python 3.12.3 and Ubuntu certificate package 20240203.
The runtime verifies the download and boots Linux 6.1.155 in both guests.
Both guests pass the Python file check, domain lookup, public certificate check, and Hypertext Transfer Protocol (HTTP) response check.
Host requests to the published ports fail during the TCP handshake.
TCP means Transmission Control Protocol.
[Two-job run](https://github.com/ewe-studios/ewe_platform/actions/runs/47815196750)
[Verified build artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/47815196750/artifacts/16059731429)

The relay fix waits for the guest TCP handshake before sending data.
The runtime also checks each server inside its guest before testing its published port.
The diagnostic run uses the image and kernel from the verified build and compiles the current sandbox programs.
[Diagnostic run](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002)

The diagnostic verifies the artifact and passes all two-guest runtime checks.
Both services reply from both the guest and the host. The second service survives the first stop.
Both guests stop cleanly. Their published ports and run directories are gone.
[Hosted runtime proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002/job/146633983907)
[Diagnostic artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002/artifacts/16060162372)
The separate clean run builds both artifacts again and downloads them in a fresh runtime job.
[Clean build and runtime run](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113)

## Key management emulator filters

The emulator workflows select changes to their matching provider crates and shared dependencies.
All 17 scheduling cases pass, and both workflows pass syntax checks.

## Cloudflare product stream

The wire test uses the Worker boot limit for Create and the Worker call limit for Exec.
Each limit applies to response headers and body reads.
All eight product tests pass on the hosted runner, including the wire stream test. [Hosted proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47805838513/job/146583579771)
