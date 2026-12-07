---
description: "Run a vendored Firecracker host from the sandbox executable on Linux."
status: under-review
created: 2026-12-07
has_features: false
has_fundamentals: false
related_specs: ["77-foundation-platform-sandbox", "92-sandbox-and-agent-rpc-closure"]
issue: 1598
---

# Specification 99. Vendored Firecracker host

## Glossary

| Term | Meaning |
|---|---|
| Host | The Linux system that runs the sandbox controller and its child processes. |
| Guest | A virtual machine (VM) that runs its own Linux kernel. |
| Kernel-based Virtual Machine (KVM) | The Linux interface that lets a program use processor virtualization. |
| Virtual machine monitor (VMM) | The Firecracker process that runs and controls one guest. |
| Application programming interface (API) socket | A local socket that accepts Firecracker configuration and control requests. |
| Private child role | An internal entry in the executable that requires a launch from its controller or network helper. |
| Network helper | A process that creates and serves the private network for one guest. |
| TAP device | A virtual Linux Ethernet device that passes frames between the guest link and a program. |
| Secure computing mode (seccomp) | A Linux filter that limits the system calls a process can make. |
| Vendoring | Keeping a fixed copy of upstream source in this repository. |
| Root filesystem | The files that the guest uses after it starts. |
| Initial random-access memory filesystem (initramfs) | The temporary set of files that the guest kernel uses during startup. |
| Stripped executable | An executable from which the build removes debugging information and unnecessary symbols. |

## Owner outcome

A maintainer installs the sandbox host and runs `agent_sandbox create` or `agent_sandbox run`.
The host starts its linked Firecracker monitor without a separate Firecracker installation.
The same commands work for guests with and without a network link.
The guest uses `agent_sandbox slave` from a lean build. [Scheduled issue](https://github.com/ewe-studios/ewe_platform/issues/1598)

The installer runtime, vendored source, and generated driver API must come from one stable Firecracker revision.

This specification is under review.
The current installer, release files, and external Firecracker path remain the delivery path during review.

## Evidence and design limits

| Evidence | Effect on the proposal |
|---|---|
| The installer pins the Firecracker runtime to `1.15.0`. The upstream release points to commit `7db02adc28eaeb5f54a0d4a8c312e7e9954070b6`. | This is the current installer baseline. The release must use the shared stable pin. |
| The generated API uses commit `778a26c0594c80025ed798088a66c2511ba618de`, version `1.19.0-dev`. | This differs from the current installer runtime. Regenerate the driver API from the shared stable pin. |
| At both pins, the Firecracker library exports `api_server`. The binary owns startup and the monitor run loop. | A small tracked adapter must expose startup to the private child. Validate it against the unchanged upstream binary. |
| Upstream startup sets the logger and panic hook. It also registers signals, configures file descriptors, and loads seccomp. | Run startup inside the child before the sandbox controller installs its own process-wide services. |
| The upstream build can use an empty seccomp filter for debug builds or targets with no matching filter. | Prove which filter the release embeds and uses. Require an active filter for each supported release target. |
| Upstream KVM initialization checks the interface version and required capabilities. | The controller checks device access before launch. The child must still report compatibility errors from upstream startup. |
| The existing driver checks the external executable, builds a launch plan, and uses the API socket. | Retain the existing configuration and monitor control path. Change how the plan selects the executable and arguments. |

The [installer runtime pin](https://github.com/ewe-studios/ewe_platform/blob/39752cbac41d1b5ea08c8ca81583c4d2c5781513/backends/foundation_sandbox/src/native/install/artifact.rs) supplies version and artifact digests.
The stable release has its own [library](https://raw.githubusercontent.com/firecracker-microvm/firecracker/7db02adc28eaeb5f54a0d4a8c312e7e9954070b6/src/firecracker/src/lib.rs), [startup](https://raw.githubusercontent.com/firecracker-microvm/firecracker/7db02adc28eaeb5f54a0d4a8c312e7e9954070b6/src/firecracker/src/main.rs), and [seccomp build](https://raw.githubusercontent.com/firecracker-microvm/firecracker/7db02adc28eaeb5f54a0d4a8c312e7e9954070b6/src/firecracker/build.rs).
The development pin and current driver are documented in the [vendored API record](../../backends/foundation_sandbox/specs/README.md), [upstream library](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/src/lib.rs), [upstream startup](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/src/main.rs), [seccomp compiler](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/build.rs), [KVM initialization](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/vmm/src/vstate/kvm.rs), and [sandbox driver](../../backends/foundation_sandbox/src/native/firecracker/driver.rs).

## Proposed structure

```mermaid
flowchart LR
    Operator["Operator"] --> Controller["Sandbox controller"]
    Controller --> Capability["Host capability checks"]
    Controller -->|"guest without networking"| Monitor["Private VMM child"]
    Controller -->|"networked guest"| Helper["Network helper"]
    Helper -->|"same host executable"| Monitor
    Controller -->|"private API socket"| Monitor
    Monitor --> Guest["Guest with lean slave entry"]
    Helper <-->|"guest frames"| Controller
```

The controller starts one Firecracker monitor per guest and adds a helper when the guest needs networking.

### Source and build

Keep the pinned upstream source under `infrastructure/`.
Record one stable release and its exact upstream commit in a shared machine-readable pin record.
The record supplies the installer runtime, vendored source, and driver API generation.
Record the verified archive and executable digests by architecture.
Record the upstream API description path and digest, and the dependency lock inputs.
Convert the API description from that commit and regenerate the driver code.
Continuous integration (CI) must reject a different runtime or source revision, an incorrect digest, or stale generated output.
CI must also reject a change that updates only part of the pin record or its derived files.
Keep local patches in a separate ordered list. For each patch, record its purpose, affected files, and upstream status.

Keep upstream license and notice files with the source.
Review notices for bundled dependencies and build inputs.
Include the applicable licenses and third-party notices in the release.
Mark modified upstream files. [License](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/LICENSE) · [Upstream notices](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/NOTICE)

Use an optional Linux host feature and target-specific dependencies.
Its first supported targets are Linux x86-64 and Arm64.
Keep unsupported targets and guest-only builds free of the linked Firecracker dependency.
Inspect each dependency graph. Align shared versions under the repository dependency rule.
Pin git dependencies with the source bundle when an offline build requires them.
[Upstream package and dependencies](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/Cargo.toml)

### Startup and isolation

The driver checks Linux and opens `/dev/kvm` for reading and writing before launch.
A networked guest also needs the Linux tunnel device and the permitted namespace operations.
Return a typed failure for absent permissions, an unsupported kernel interface, or a missing capability.
Leave no guest process or run directory after preflight fails.

The host feature starts the same executable with a private monitor role.
The proposed role receives a bounded launch request through an inherited channel.
Validate the role and parent before startup. Reject a direct public invocation.
Keep public command help and command names as they are.

The monitor starts with one approved guest identity, API socket, log destination, and set of resources.
Pass only the descriptors and settings that this guest needs.
Reuse upstream argument validation, signal handling, exit status, and seccomp setup.
Keep the upstream initialization order in the adapter.
Report readiness through the existing socket and check the child exit status before the readiness deadline.

Retain a verified production seccomp policy on each release target.
Set limits for logs, open files, memory, and child shutdown time.
Review the upstream jailer or an equivalent set of constraints before enabling production use.
User and network namespaces alone do not establish equivalence.
[Upstream production host guidance](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/docs/prod-host-setup.md)

### Networking and cleanup

Preserve the current helper contract for private namespaces, TAP creation, and frame transport.
The helper starts the same host executable in the private monitor role inside the guest network namespace.
Prefer a private helper role in the same executable if it preserves the helper's privilege and process boundary.
Verify whether a separate packaged helper is necessary before selecting the release layout.
[Current helper](../../backends/foundation_sandbox/src/native/firecracker_network.rs)

The controller owns each guest lifecycle and its resources.
For a networked guest, the helper waits for the monitor and forwards its exit status.
On a normal stop, use the existing monitor control and wait for the child.
On timeout or parent failure, stop the affected processes and collect their exit status.
Remove each guest's sockets, network resources, and transient files.
Keep the other guest active if one guest stops.
Exercise cleanup after cancellation at each launch stage.

### Guest packaging and measurements

Build `agent_sandbox` for Linux with only the `cli,slave` features and default features disabled.
Use its `agent_sandbox slave` entry at guest startup.
Verify that the guest dependency graph excludes the host controller and Firecracker.
Boot the guest with the release kernel and a representative root filesystem.

For each supported architecture, build these artifacts from the same commit, toolchain, and release settings.

| Artifact | Measurements |
|---|---|
| Existing host and existing external Firecracker package | Stripped bytes per executable and compressed bytes for the install. |
| Linked host and any required network helper | Stripped bytes per executable, shared libraries, and total compressed bytes. |
| Lean guest and optional slave-only executable | Stripped bytes and compressed initramfs bytes. |
| Guest image with the same workload | Logical byte count, allocated byte count, and compressed transfer bytes. |

Record the build flags, target, checksums, and compression settings beside the measurements.
Measure package and image changes separately.
Publish a second guest executable only after the owner reviews its measured benefit and maintenance cost.

The older demo at commit `af4e4543c` used `agent-slave` and the external Firecracker path.
Its hosted build reports a 536,870,912-byte image and a 259,322,742-byte upload bundle.
The bundle includes the kernel and other artifacts. Individual executable measurements remain open.
[Older hosted demo](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113)

### Upgrade procedure

Check the new upstream source, dependency changes, release notices, and security advisories.
Update the shared pin, installer artifacts, vendored source, and generated driver API in one change.
Check the installer artifact and source digests. Regenerate the driver API from the new commit.
Reapply each recorded patch or remove it when upstream includes it.
Compare startup, supported targets, signals, exit codes, and seccomp changes with the last pin.
Check the selected stable runtime with every generated call that the driver uses.
Record request and response compatibility against the API description from that same revision.
Rebuild on both Linux architectures. Run the full acceptance table and refresh the measurements.
Keep the previous supported release available until the upgrade passes.

## Acceptance

| Check | Required result |
|---|---|
| Linked host | An installation without an external Firecracker binary boots a guest with no Firecracker download or extraction. |
| Public interface | `agent_sandbox create` and `agent_sandbox run` work. The private role remains absent from public help. |
| Build matrix | Linux x86-64 and Arm64 compile and boot. Unsupported targets and the lean guest exclude Firecracker from their dependency graphs. |
| Shared stable revision | The installer runtime, vendored source, and driver API derive from the same stable release commit. |
| Drift rejection | CI fails if any revision or digest differs, or if API regeneration produces a difference. |
| Runtime and generated API | The runtime accepts every generated operation used by the driver. The test records the shared release and commit. |
| Kernel refusal | A host without usable KVM rejects the launch before a monitor starts and gives a specific error. |
| Network continuity | Two guests boot and serve requests. The host reaches both published ports. The second works after the first stops. |
| Process lifecycle | Successful starts, startup errors, signal exits, timeout, and controller exit account for each child and clean its resources. |
| Security policy | Release builds load the expected seccomp filter. The release records the selected jailer or equivalent process constraints. |
| Lean guest | The guest boots, enters `agent_sandbox slave`, and runs a command through the normal sandbox connection. |
| Packaging decision | The report includes individual executable sizes, guest image sizes, and the decision on separate guest publication. |

## Open decisions

1. Which stable revision should supply all three inputs, and does its generated API cover the operations the driver needs?
2. Which smallest startup patch preserves upstream behavior and supports both target architectures?
3. Which target environment and jailer-equivalent constraints meet the release security requirement?
4. Can the network helper use the same executable without changes to privileges, descriptors, or cleanup?
5. What measured savings justify a separately published guest artifact?
6. Which Linux Arm64 host can provide real KVM for the acceptance run?
