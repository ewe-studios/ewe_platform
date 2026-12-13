# Run two agents with kernels and images built locally

Status: owner approved implementation on 2026-12-08.

## Goal

On Apple Silicon, use libkrun to start two guests from a built kernel and guest image.
Create an agent instance in each guest and receive a streamed reply from each instance.
Stop the first guest. Send another request to the second guest, then stop the test stack.
On hosted Linux, prove the same result with Firecracker and Kernel-based Virtual Machine (KVM) support.

## Terms

- KVM means the Linux virtual machine interface available through `/dev/kvm`.
- Remote procedure call (RPC) means a request to a named operation on an agent service.
- Application programming interface (API) means the model provider interface called by the agent.
- A fixture is a test program that gives known replies. It does not perform model inference.
- A manifest is the JSON configuration for one agent service.
- A Kernelfile defines a kernel build. A Sandboxfile defines a guest image build.

## Proposed design

```mermaid
flowchart LR
    K[Kernelfile] --> B[Linux build container]
    S[Sandboxfile] --> B
    B -->|checked kernel and root image| H[Native sandbox driver]
    H --> A[Guest A: slave and agent service]
    H --> C[Guest B: slave and agent service]
    M[Agent manifests] --> A
    M --> C
    H -->|agent client through Exec| A
    H -->|agent client through Exec| C
```

The Linux container builds the files. The native driver runs the two agent services.

1. Run the local demo with libkrun on Apple Silicon. Use Docker for Linux builds and checks.
2. Run a separate hosted Linux path with Firecracker and the same guest manifests and service checks.
3. Use a Kernelfile to pin source, configuration, architecture, format, and a unique kernel release suffix.
4. Build the Arm64 Linux `Image` and x86-64 Linux `vmlinux` for each driver.
5. Use a Sandboxfile to install the architecture-specific guest program, agent service, Connect client, and certificates.
6. Export the Sandboxfile image to `./builds/guest.ext4`. Verify its digest and the matching kernel before boot.
7. Launch through `agent_sandbox` and the public sandbox library. Select the built kernel and image explicitly.
8. Give each guest its own agent manifest, writable store, and fixture reply.
9. Run the Connect client through `agent_sandbox exec` against each guest's loopback service.
10. Use the generated agent service types and consume chat events as a stream.

### Short reader example

Status: owner approved this revision on 2026-12-09.

The reader starts in `backends/foundation_sandbox/examples/sandbox-agent-demo` on native AMD64 Linux with Firecracker.
The directory has one Kernelfile, one Sandboxfile, one Dockerfile, and one build script.
The Dockerfile builds the Ubuntu base and installs Python and certificate authorities.
It compiles the agent service and client when matching release assets are unavailable.
Its tools stage supplies a matching Linux sandbox operator and guest executable.
A compatible installed operator can also supply the sandbox command.

The script builds the Docker base, then invokes the kernel and image build commands.
The Sandboxfile consumes the local Docker image and adds the demo files.
The image export is `builds/guest.ext4`. The kernel goes in the matching architecture directory.
The guide shows how to boot both files and run one service command.
The guide identifies the model endpoint as a local fixture.

Keep the two-service acceptance, kernel and image identity checks, and cleanup in the continuous integration directory.
Keep the existing libkrun build and boot coverage there.
Update the hosted release check to read the example Kernelfile from its new location.
Run the reader build and the separate two-guest acceptance from the same files on Dark Tower.

### Library changes

- Fix [#1633](https://github.com/ewe-studios/ewe_platform/issues/1633). Libkrun currently ignores an explicit kernel.
- Extend Kernelfile build and validation with four driver and architecture profiles. Arm64 produces a raw Linux `Image`.
- Use one typed kernel selection for both drivers. Resolve the artifact once with its architecture, format, and digest.
- Carry the resolved kernel through the libkrun launch configuration to the native runner.
- Resolve the version-compatible `krun_set_kernel` symbol for explicit selection and check its result before guest entry.
- Return an error for an absent symbol, wrong architecture or format, unsupported driver, or failed kernel setup.
- Preserve libkrun's bundled kernel only when the request omits a kernel.
- Keep the CLI a caller of public kernel build, image build, and sandbox operations.

### Libkrun boot contract

The [libkrun 1.19.8 header](https://github.com/containers/libkrun/blob/v1.19.8/include/libkrun.h) defines raw format as zero.
Its external-kernel call takes a host kernel path, format, optional initial RAM filesystem, and optional command line.
Its [external-kernel example](https://github.com/containers/libkrun/blob/v1.19.8/examples/external_kernel.c) selects a raw image on Arm64.
Use `arch/arm64/boot/Image`. Verify the Arm64 image header and reject an Executable and Linkable Format (ELF) file.

The existing runner uses libkrun's block-root setup and configures the slave with `krun_set_exec`.
The [1.19.8 startup code](https://github.com/containers/libkrun/blob/v1.19.8/src/libkrun/src/lib.rs) provides `/init.krun` on a virtual root.
It appends the configured executable and arguments to the Linux command line.
First test the external image with no custom command line or initial RAM filesystem.
This retains the default init path and the block-root transition.
If that cannot boot, record the failure and revise the plan before adding a second init path.

Start from the matching libkrun firmware kernel configuration.
Check built-in virtual file system, virtual block, socket transport, ext4, and the console.
Check the Arm64 page size and Linux boot protocol against the tagged loader.
Use a separate Firecracker configuration with its existing initial RAM filesystem and first-process slave entry.
Do not use one driver's kernel binary for the other driver.

The fixture serves an API reply with two known text events. Each guest receives a different reply.
This proves the real agent and provider client path. It does not claim model inference.
The real provider mode uses a separate manifest and the operator's account.
Do not log provider credentials, add them to images, or upload them with artifacts.

## Verification

### Scenario: Two isolated agent services

Given the native driver supports its explicitly selected kernel
And the kernel and guest image pass their checksum checks
When the entry point starts both guests
And each guest reports the expected architecture, exact kernel release suffix, and built image marker
And the client creates an instance in each guest
Then the instance identifiers differ
And the guests retain different values at the same writable file path
And each instance receives its own expected text events and a final result
When the entry point stops the first guest
Then the first agent service cannot answer
And the second guest retains its written value
And a new turn on the second instance still returns its expected text events
When the entry point stops the second guest
Then both guests exit and their processes and run directories are removed.

### Scenario: Explicit kernel cannot boot

Given an explicit wrong format, architecture, or unsupported libkrun interface
When the entry point requests a guest
Then the request fails with the kernel error
And no guest starts with a bundled kernel.

### Scenario: Local Docker engine has no KVM device

Given the Kiri Docker engine has no KVM device
When the Firecracker entry point checks the project container
Then the manifest and tool checks pass
And the entry point reports the missing device before it tries to boot
And no guest is created.

## Evidence to keep

- Record the exact source revision and the project image identity.
- On Kiri, record the container checks and the observed missing KVM device.
- On Apple Silicon, record native libkrun identity and the two Arm64 guest release strings.
- On hosted Linux, record Firecracker identity and the two x86-64 guest release strings.
- Record the image marker and the verified host digests for each driver.
- Record both guest and instance identifiers, the text event counts, and cleanup.
- Report fixture and real provider results separately.

## Required native boot matrix

| Driver | Guest architecture | Kernel format | Runtime host |
| --- | --- | --- | --- |
| libkrun | Arm64 | Raw Linux Image | Native Apple Silicon |
| libkrun | AMD64 (x86-64) | ELF vmlinux | Native Linux AMD64 |
| Firecracker | Arm64 | Raw Linux Image | Linux Arm64 with KVM |
| Firecracker | AMD64 (x86-64) | ELF vmlinux | Linux AMD64 with KVM |

The tagged [libkrun loader](https://github.com/containers/libkrun/blob/v1.19.8/src/vmm/src/builder.rs) uses its raw branch on Arm64 and its ELF branch on AMD64.
Run the kernel and image identity checks on each pair. Record unavailable runtime hosts as open checks.
A cross-build alone does not verify a guest boot.
