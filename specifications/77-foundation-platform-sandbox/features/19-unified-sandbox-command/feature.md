---
feature: "One sandbox command for host and guest"
status: "in-progress"
priority: "high"
depends_on: ["06-programs-rpc-provider", "09-libkrun-driver"]
crates: ["foundation_sandbox"]
---

# Feature 19. One sandbox command for host and guest

The owner approves the feature and its implementation on December 7.

## Glossary

- The host runs the command that creates a sandbox.
- The guest runs programs inside the sandbox.
- A driver starts the guest using a host runtime.
- Kernel-based Virtual Machine (KVM) provides hardware virtualization on Linux.
- A target identifies the operating system and processor for an executable.

## User story

An operator installs the sandbox tools with `agent_sandbox install`.
The operator uses the same command name on Linux, macOS, and Windows.
Each target gets its own executable.
The host creates a guest. Guest startup invokes the Linux build as `agent_sandbox slave`.

```mermaid
sequenceDiagram
    participant Operator
    participant Host as Host agent_sandbox
    participant Driver
    participant Guest as Linux guest
    Operator->>Host: install
    Host-->>Operator: Report installed tools and host capability
    Operator->>Host: create or run
    Host->>Driver: Start guest using selected driver
    Driver->>Guest: Start agent_sandbox slave
    Operator->>Host: exec
    Host->>Guest: Run command
    Guest-->>Operator: Return output through host
```

The host selects the driver. The guest agent serves commands after boot.

## Command contract

1. Publish only `agent_sandbox`. Update existing callers to use its subcommands.
2. Define `install`, `slave`, `krun`, and `fc_net` in Clap alongside the existing host commands.
3. Parse the role before starting worker threads. Help and argument errors must work without virtualization.
4. For host commands that need Valtron, use `#[valtron]` and the same context for host services and the executor.
5. Preserve command output, exit codes, explicit driver selection, and existing remote connections.
6. For `slave`, block the child-exit signal before starting threads. Preserve guest initialization and the unpack child path.
7. For `krun`, run the libkrun guest in a child process. Preserve its probe mode and macOS signing requirements.
8. For `fc_net`, run the Linux network helper in a child process. Preserve inherited descriptors and Firecracker arguments.
9. Select Firecracker by default on Linux. Select libkrun by default on macOS. Accept both `--driver krun` and the existing `libkrun` spelling.
10. Report the selected driver's missing requirements. Preserve explicit alternate drivers and remote service use on Windows.
11. Update boot images, driver launches, packages, and examples to use the new command and role.
12. Keep the guest build static and specific to its processor. Include only the dependencies the guest needs.

## Installation

Install the tools on the machine where the runtime executes. Check the operating system and processor before selecting artifacts.
Verify downloads against pinned checksums before activating them. Preserve a working installation if an update fails.
A second install must recognize valid files. Host discovery must find the installation without manual path settings.

On Linux, check KVM access, the network device, and namespace support for Firecracker.
Install its matching release, the Linux guest executable, and the system tools required by the selected operation.
Cover the image and kernel build prerequisites used by the Firecracker example.
On macOS, install and verify the native libkrun runtime and the signed host executable.
On Windows, check the selected supported runtime or configured Linux host. Report any missing execution host and the next setup step.
Use the existing installer and artifact code where it meets these requirements.

## Acceptance scenarios

- Given a Linux host with KVM, when the operator installs and runs the demo, then two Firecracker guests serve distinct replies.
- Given a macOS host, when the operator creates a guest, then libkrun starts the Linux guest agent.
- Given a Linux host with libkrun, when the operator selects `--driver krun`, then that driver boots the guest.
- Given a Windows client, when the operator checks or installs its runtime, then the result identifies the actual execution host.
- Given a guest, when it starts `agent_sandbox slave`, then it serves a command and collects the child exit status.
- Given a missing host capability, when installation finishes, then its report identifies the missing requirement.
- Given a corrupt download, when the operator retries installation, then the previous installation still works.
- Given the public executable, when the operator requests help, then Clap lists the supported host and guest roles.

Record executable paths, target architectures, test names, and test results. Record any missing platform proof in the specification progress file.

## Proposed installation task

A task is a named operation with typed arguments. The `foundation_tasks` crate registers and runs tasks.
Register the sandbox installation operation once in a sandbox task set.
Expose the task as `agent_sandbox install`. Other host subcommands can call the same operation with typed arguments.
Pass the existing host context into the task. Preserve its process, output, and cancellation services.
Keep platform selection, download verification, and capability checks in the sandbox installer.
Keep guest startup independent of the host task runner.

```mermaid
flowchart LR
    A[agent_sandbox install] --> T[Sandbox installation task]
    B[Other host subcommands that need installation] --> T
    T --> I[Platform installer]
```

Both callers use one installation operation.

- Given a registered task, when the operator requests install help, then the command shows its typed arguments.
- Given both entry paths, when each checks the same host, then each reports the same result.
- Given a failed capability check, when the task finishes, then the command reports the failure and returns a failure status.
- Given a guest build, when the guest starts, then it serves commands without host installation dependencies.

## Check sandbox drivers before the first guest boot

Status: owner-approved.

Expose driver diagnostics through the public sandbox library. The command selects drivers and prints each report.
Accept `agent_sandbox doctor --driver=firecracker`, `--driver=libkrun`, and `--driver=all`.
Keep existing doctor invocations working. Report platform or build limitations for explicitly requested drivers.
A single-driver check returns failure when that driver is unavailable.
The all-driver check reports each driver and succeeds when at least one is usable.

On Linux, report access to the Kernel-based Virtual Machine (KVM) device and the network tunnel device at `/dev/net/tun`.
Report whether the helper can create the required namespaces and attach a virtual Ethernet (TAP) interface.
Report availability of the `unshare` command separately from permission to perform the required namespace operation.
Use the existing driver probes and network helper. Release all temporary resources after the probe.
Keep checks specific to the selected platform and driver.
The macOS libkrun report checks the Apple host's requirements.
Use one doctor command on the published Firecracker guide before its guest boot example.

```gherkin
Scenario: An operator checks a Linux Firecracker host
  When the operator runs agent_sandbox doctor --driver=firecracker
  Then the report shows virtualization access, tunnel device access, namespace creation, and TAP attachment separately
  And the report identifies the failing requirement when access is denied

Scenario: An operator checks all drivers
  When the operator runs agent_sandbox doctor --driver=all
  Then each driver receives a separate result
  And an unavailable driver does not hide a working driver
```

Test individual selectors, all-driver selection, unsupported hosts, and denied device access.
Verify the published command on Linux and the libkrun command on Apple Silicon.

### Run the released Firecracker sample

Show the sample command directly after the Firecracker doctor command.
Pipe the script to Bash with `curl -fsSL`.
Load the sample from the stable sandbox release selected by the installer. Test the exact published command.
The current sample requires AMD64 Linux and uses the installed binary to boot a real guest.
Verify the guest prints `Hello from a Firecracker guest.` and the sample removes its temporary files.
Ensure the documented sequence can find the installed binary in the current shell after first installation.

### Keep the published guide aligned with the stable release

Use the current supported command names and options from the latest stable sandbox release.
Verify each published invocation against the binary that the default installer selects.
Publish new syntax only after a stable binary supports it.
When a release changes command syntax, update the site examples and its sample script together.
Exercise the installation and Firecracker guide in order on a supported Linux host.
Fail the guide check if the binary rejects a documented command or option.

### Select release assets for the guide

Publish both scripts as assets of each stable sandbox release from `master`.
Provide stable project site addresses for the installer and the sample.
Resolve the sandbox release by product tag and release status.
Exclude drafts, prereleases, unrelated product releases, and tags outside the history of `master`.
Serve the matching release assets through the stable entry points.
Use the same release selection for the scripts, command checks, and default binary download.
Keep explicit tag selection available for users who need a specific version.
Test selection when a newer unrelated product release exists.
