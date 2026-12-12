# host_specs progress

12 December 2026 · 49 issues · [Shared backlog](../../../../.workbenches/resumables/sandbox-ai-rpc.progress.md)

Use `release-producer` on branch `fix/two-sandbox-executables`. Integrate through pull request 2121.
The tables use original issue titles from GitHub.

## Current work

Dark Tower boots both guest types and verifies firmware repair. Three startup tests pass for #1707.

The static Dark Tower operator reports 1024 virtual processors. The #2116 fix is verified on topic `080058803` and awaits integration.

## Dark Tower on 12 December 2026

The static operator at `6cbd2e4ec` boots a jailed Firecracker guest and a libkrun guest.
Two clients enroll and list hosts while the listener runs. Strict certificate checks pass for both clients and the server.
Master retains the tested enrollment, certificate, and Firecracker startup code. Issues #1704, #1705, and #1707 are ready for closure review.

Draft #2121 contains the package fixes for #2118 and #2120. All eight release tool tests pass on Dark Tower.
The full Apple Silicon package check passes with the Cloudflare command included for #2120. Verify the hosted signed release before closure. See the [sandbox guide](../../../../backends/foundation_sandbox/docs/guides/how-to-run-local-sandboxes.md).

## Evidence log

Record the issue, machine, revision, check, result and next action after each batch.
Link the user guide for each sandbox workflow. Report any shared file before you change it.
Keep blocked issues open. Confirm the remote change and GitHub state before you mark an issue complete.


### Operator and release packages

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#2120](https://github.com/ewe-studios/ewe_platform/issues/2120) | high | Draft verification passed | Include Cloudflare administration in the sandbox package smoke check |
| [#2118](https://github.com/ewe-studios/ewe_platform/issues/2118) | high | Draft verification passed | Accept the canonical sandbox guest asset in the signed release gate |
| [#2116](https://github.com/ewe-studios/ewe_platform/issues/2116) | low | Topic verified | Report the native libkrun virtual processor limit on Linux |
| [#2102](https://github.com/ewe-studios/ewe_platform/issues/2102) | high | Check evidence | Keep Sandbox releases private until signature verification passes |
| [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) | high | In progress | Hosted preset catalog and worker archive do not match the version 6 catalog contract |
| [#2058](https://github.com/ewe-studios/ewe_platform/issues/2058) | low | Queued | Windows operator profile reports libloading as an unused dependency |
| [#1848](https://github.com/ewe-studios/ewe_platform/issues/1848) | low | Queued | Expose the installed sandbox operator version |
| [#1845](https://github.com/ewe-studios/ewe_platform/issues/1845) | high | Queued | Install the required LLVM linker for static sandbox packages |
| [#1842](https://github.com/ewe-studios/ewe_platform/issues/1842) | high | Queued | Supply Linux UAPI headers for the static sandbox release operator |
| [#1840](https://github.com/ewe-studios/ewe_platform/issues/1840) | medium | Queued | Public Sandbox Pages installer still serves the old sample-script path |
| [#1828](https://github.com/ewe-studios/ewe_platform/issues/1828) | high | Draft offline repair verified | Use the trusted private libkrun library directory during the host probe |
| [#1666](https://github.com/ewe-studios/ewe_platform/issues/1666) | medium | Queued | Released v0.0.8 guest rejects Sandboxfile ADD |
| [#1665](https://github.com/ewe-studios/ewe_platform/issues/1665) | medium | Queued | Let automated sandbox installs authenticate release metadata |
| [#1663](https://github.com/ewe-studios/ewe_platform/issues/1663) | low | Queued | Firecracker build reports an unused network error helper |
| [#1660](https://github.com/ewe-studios/ewe_platform/issues/1660) | low | Queued | Gate the SandboxHost CLI import for macOS installer builds |
| [#1701](https://github.com/ewe-studios/ewe_platform/issues/1701) | low | Queued | Gate the sandbox host import by its command users |

### Firecracker startup and recovery

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1598](https://github.com/ewe-studios/ewe_platform/issues/1598) | Unspecified | In progress | Build a self-contained sandbox host with vendored Firecracker source |
| [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580) | low | Queued | Firecracker cannot reattach an existing guest after a daemon restart |
| [#1430](https://github.com/ewe-studios/ewe_platform/issues/1430) | medium | Queued | foundation_sandbox: the test host cannot find the agent-fc-net binary |
| [#981](https://github.com/ewe-studios/ewe_platform/issues/981) | low | Queued | foundation_sandbox: the kernel name resolves only the pinned Firecracker name |
| [#1792](https://github.com/ewe-studios/ewe_platform/issues/1792) | medium | Queued | Keep the Firecracker demo build usable when a runner has no Ubuntu package sources |
| [#1686](https://github.com/ewe-studios/ewe_platform/issues/1686) | medium | Queued | Keep KVM permissions during the hosted sandbox agent demo build |
| [#1707](https://github.com/ewe-studios/ewe_platform/issues/1707) | high | Master evidence verified | Preserve durable sandbox state during the Firecracker startup sweep |

### Enrollment and readiness

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1704](https://github.com/ewe-studios/ewe_platform/issues/1704) | high | Master evidence verified | Issue sandbox invites while the service runs |
| [#1705](https://github.com/ewe-studios/ewe_platform/issues/1705) | high | Master evidence verified | Set the issuer key identifier on managed enrollment certificates |
| [#1594](https://github.com/ewe-studios/ewe_platform/issues/1594) | medium | Queued | Legacy native enrollment helper omits the required nonce |
| [#1967](https://github.com/ewe-studios/ewe_platform/issues/1967) | low | Queued | Host credentials reuse the error-message size limit |
| [#1808](https://github.com/ewe-studios/ewe_platform/issues/1808) | medium | Check evidence | WireGuard Create stream can miss the ready guest update |
| [#1250](https://github.com/ewe-studios/ewe_platform/issues/1250) | medium | Queued | create_with_progress has no readiness, so the create stream waits on a timer |
| [#1794](https://github.com/ewe-studios/ewe_platform/issues/1794) | medium | Check evidence | Diagnose intermittent saved WireGuard probe timeout |

### WireGuard transport

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#2095](https://github.com/ewe-studios/ewe_platform/issues/2095) | low | Queued | foundation_wireguard reports unused native dependencies without features |
| [#1249](https://github.com/ewe-studios/ewe_platform/issues/1249) | low | Queued | foundation_nativeapis: the TUN data plane does not build for musl (ioctl request type) |
| [#529](https://github.com/ewe-studios/ewe_platform/issues/529) | medium | Queued | foundation_wireguard: does not compile on Windows (Unix-only fd and socket paths) |
| [#331](https://github.com/ewe-studios/ewe_platform/issues/331) | low | Queued | foundation_wireguard dataplane_tests has unused imports on non-Linux hosts |
| [#225](https://github.com/ewe-studios/ewe_platform/issues/225) | low | Queued | wireguard poll timeouts are constants instead of configuration |
| [#224](https://github.com/ewe-studios/ewe_platform/issues/224) | low | Queued | wireguard RelayFrame encode panics on a payload over 2048 bytes |
| [#222](https://github.com/ewe-studios/ewe_platform/issues/222) | low | Queued | foundation_wireguard build reports an irrefutable if let warning in netio |
| [#115](https://github.com/ewe-studios/ewe_platform/issues/115) | medium | Queued | foundation_wireguard + netstack: tunnel flapping, misrouting, dead endpoint discovery, socket lifetime, const limits |

### Host creation and builds

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1736](https://github.com/ewe-studios/ewe_platform/issues/1736) | high | Check evidence | macOS sandbox Create tests hang in the CLI profile |
| [#1629](https://github.com/ewe-studios/ewe_platform/issues/1629) | high | Queued | Malformed sandbox create arguments break dependent package builds |
| [#1626](https://github.com/ewe-studios/ewe_platform/issues/1626) | medium | Queued | Sandbox Clippy fails in feature combinations without the CLI |
| [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) | high | Queued | Sandbox finite feature profiles expose strict Clippy failures |
| [#1572](https://github.com/ewe-studios/ewe_platform/issues/1572) | medium | Queued | Local sandbox run requires a remote address |

### Platform dependencies

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#447](https://github.com/ewe-studios/ewe_platform/issues/447) | high | Queued | Dependencies: a stale rust-version makes the resolver hold back security fixes, so Dependabot fails on every run |
| [#2056](https://github.com/ewe-studios/ewe_platform/issues/2056) | low | Queued | Windows build reports an unused mut in the native staging directory helper |
| [#2057](https://github.com/ewe-studios/ewe_platform/issues/2057) | low | Queued | Windows build leaves ShutdownRequested unused in the HTTP server |
| [#1820](https://github.com/ewe-studios/ewe_platform/issues/1820) | low | Queued | Investigate Cargo dependency metadata mismatches between shared target snapshots |
| [#1693](https://github.com/ewe-studios/ewe_platform/issues/1693) | medium | Queued | Install the Protocol Buffers compiler for Linux diagnostic tests |
| [#1588](https://github.com/ewe-studios/ewe_platform/issues/1588) | medium | Queued | Installer Linux test helpers fail the strict lint gate |
