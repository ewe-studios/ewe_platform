---
description: "Run a vendored Firecracker host from the sandbox executable on Linux."
status: completed
created: 2026-12-07
has_features: false
has_fundamentals: false
related_specs: ["77-foundation-platform-sandbox", "92-sandbox-and-agent-rpc-closure"]
issue: 1598
---

# Specification 99. Vendored Firecracker host

The [final review](progress.md#archive-review-on-21-december-2026) closes all 12 requirements.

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
| Secure Hash Algorithm 256-bit (SHA-256) | A digest that checks the exact bytes of an artifact. |
| Stripped executable | An executable from which the build removes debugging information and unnecessary symbols. |

## Owner outcome

A maintainer installs the sandbox host and runs `ewe_sandbox create` or `ewe_sandbox run`.
The host starts its linked Firecracker monitor without a separate Firecracker installation.
The same commands work for guests with and without a network link.
The guest uses `agent_sandbox slave` from a lean build. [Scheduled issue](https://github.com/ewe-studios/ewe_platform/issues/1598)

The installer runtime, vendored source, and generated driver API must come from one stable Firecracker revision.

The owner approves implementation on 2026-12-10.
The public 0.0.8 package uses the external runtime.
The owner approves the linked Linux package for the next release after its acceptance checks.
The separate GNU linked preview remains available for nonpublishing verification.

## Evidence and design limits

| Evidence | Effect on the proposal |
|---|---|
| The external installer used Firecracker 1.15.0 before this work. | Keep 1.15.0 as the minimum supported external runtime. |
| The previous driver API used 1.19.0-dev. The installer used a different revision. | Use one verified stable revision for both. |
| The Firecracker library exports `api_server`. The upstream binary owns startup and the monitor run loop. | A small tracked adapter must expose startup to the private child. Validate it against the unchanged upstream binary. |
| Upstream startup sets the logger and panic hook. It also registers signals, configures file descriptors, and loads seccomp. | Run startup inside the child before the sandbox controller installs its own process-wide services. |
| The upstream build can use an empty seccomp filter for debug builds or targets with no matching filter. | Prove which filter the release embeds and uses. Require an active filter for each supported release target. |
| Upstream KVM initialization checks the interface version and required capabilities. | The controller checks device access before launch. The child must still report compatibility errors from upstream startup. |
| The existing driver checks the external executable, builds a launch plan, and uses the API socket. | Retain the existing configuration and monitor control path. Change how the plan selects the executable and arguments. |

The [shared release pin](../../../backends/foundation_sandbox/specs/firecracker-release.toml)
identifies Firecracker 1.18.0 at upstream commit `eaf83bb718a559d324613d566eaf776b31a62340`.
The installer, source submodule, and generated driver select that commit.
The [vendored API record](../../../backends/foundation_sandbox/specs/README.md) lists the upgrade checks.
The [stable startup](https://github.com/firecracker-microvm/firecracker/blob/eaf83bb718a559d324613d566eaf776b31a62340/src/firecracker/src/main.rs)
defines the initial process settings and monitor run loop.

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
Mark modified upstream files. [License](https://raw.githubusercontent.com/firecracker-microvm/firecracker/eaf83bb718a559d324613d566eaf776b31a62340/LICENSE) · [Upstream notices](https://raw.githubusercontent.com/firecracker-microvm/firecracker/eaf83bb718a559d324613d566eaf776b31a62340/NOTICE)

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
Use the pinned upstream jailer for default linked launch.
Keep direct launch subject to administrator policy.

The GNU C library (glibc) build uses the same production filters as the stable MUSL release.
Each build selects the upstream JavaScript Object Notation (JSON) file for its architecture.

| Linked release target | Verified upstream input | SHA-256 |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | `x86_64-unknown-linux-musl.json` | `e165d4a31f03c7e8398622fe11078f506f7e0191b7f9272c2d583274f3f51656` |
| `aarch64-unknown-linux-gnu` | `aarch64-unknown-linux-musl.json` | `9b73ffb7d5d76c4ba29b4cd7437b9c28bda14627b997a8a4046a3033785b2a96` |

Dark Tower runs the AMD64 tests.
The Apple M5 runs Arm64 Debian Linux 6.12.121 with nested virtualization.
The Arm64 test requires KVM interface version 12 and a successful empty virtual machine creation.
Both systems check seccomp mode 2 and an active filter for each monitor thread.

The upstream jailer uses filesystem isolation, a dedicated identity and control groups (cgroups).
The staged linked host uses the existing process boundaries and private network helper.
The administrator provisions the protected launch root, host identities, and delegated resources.
The staged package verifies filesystem, identity, and resource isolation.
Routine operation by a delegate without administrator permissions is deferred.

[Upstream production host guidance](https://raw.githubusercontent.com/firecracker-microvm/firecracker/eaf83bb718a559d324613d566eaf776b31a62340/docs/prod-host-setup.md)

### Networking and cleanup

Preserve the current helper contract for private namespaces, TAP creation, and frame transport.
The helper starts the same host executable in the private monitor role inside the guest network namespace.
Prefer a private helper role in the same executable if it preserves the helper's privilege and process boundary.
Verify whether a separate packaged helper is necessary before selecting the release layout.
[Current helper](../../../backends/foundation_sandbox/src/native/firecracker_network.rs)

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
| Lean embedded guest and standalone slave | Stripped bytes and compressed initramfs bytes. |
| Guest image with the same workload | Logical byte count, allocated byte count, and compressed transfer bytes. |

Record the build flags, target, checksums, and compression settings beside the measurements.
Measure package and image changes separately.
The Linux release has the full operator archive and a lightweight standalone `agent-sandbox-slave` asset.
The full archive includes the operator with linked host drivers and verified runtime assets. Each isolated driver process uses the operator executable.
Install each version into a separate directory and verify all its files before replacing the command link.
The [package plan](full-operator-package.md) defines the archive and runtime checks.
The standalone slave serves commands inside containers and guest operating systems.
It uses the `slave-cli` feature and excludes the host operator.
Use the operator release tag for both assets. Supply a checksum for each asset.
The operator also embeds its lean boot guest. The standalone slave is a separate download.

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
| Public interface | `ewe_sandbox create` and `ewe_sandbox run` work. The private role remains absent from public help. |
| Build matrix | Linux x86-64 and Arm64 compile and boot. Unsupported targets and the lean guest exclude Firecracker from their dependency graphs. |
| Shared stable revision | The installer runtime, vendored source, and driver API derive from the same stable release commit. |
| Drift rejection | CI fails if any revision or digest differs, or if API regeneration produces a difference. |
| Runtime and generated API | The runtime accepts every generated operation used by the driver. The test records the shared release and commit. |
| Kernel refusal | A host without usable KVM rejects the launch before a monitor starts and gives a specific error. |
| Network continuity | Two guests boot and serve requests. The host reaches both published ports. The second works after the first stops. |
| Process lifecycle | Successful starts, startup errors, signal exits, timeout, and controller exit account for each child and clean its resources. |
| Security policy | Release builds load the expected seccomp filter. The release records the selected jailer or equivalent process constraints. |
| Lean guest | The guest boots, enters `agent_sandbox slave`, and runs a command through the normal sandbox connection. |
| Packaging | Each Linux release stages its operator archive and standalone slave assets under one tag. The report records individual executable and image sizes. |

## Decisions (owner, 2026-12-12)

| # | Question | Decision |
|---|---|---|
| 1 | Linux library baseline and package inputs | Debian 13 with GNU C Library (glibc) 2.41 on x86-64 and Arm64. The permanent two-executable rule supersedes the separate libkrun runner. Link private libraries statically where supported. Keep the guest independent of host libraries. The host kernel minimum is Linux 6.1 Long Term Support (LTS). Arm64 also requires Kernel-based Virtual Machine (KVM) application programming interface (API) version 12. Runtime packages: `e2fsprogs`, `libc6` 2.41 or later, `libgcc-s1`, `python3`, `curl`, `ca-certificates`, and `openssl` 3.5 or later for signed releases. Correct the Firecracker guest-config pin to 1.18.0 and the libkrunfw config pin to the 5.5.0 source. |
| 2 | Release verification and protected update | Sign `operator-release.json` with ML-DSA-65. The private key stays in the 1Password vault `ewe-platform-release`, item `ewe-platform-release-signing-key`, key ID `58299b457800e7e0a3a6b696b5c5f2fa09f1fbef28d334ffc1058c16108f14cc`. A read-only service account serves the continuous integration (CI) release job. The installer verifies the signature before extraction, verifies every member, switches one `current` symlink atomically, records the install, and supports a verified `--rollback`. A lower version is rejected unless `--allow-downgrade` is given. Old versions stay unless `--prune --keep N` is given. A runtime setup failure keeps the verified package and reports the error. Limits are options: archive 256 MiB, member 256 MiB, manifest 1 MiB, lock 60 seconds, download 300 seconds with 3 retries. |
| 3 | Public release tag | The owner authorizes each tag. No tag is authorized yet. |

The limit values in decision 2 are the researched defaults. The owner can change them.
The signing script and the installer verification are separate implementation tasks.
