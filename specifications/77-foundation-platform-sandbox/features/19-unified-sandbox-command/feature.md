---
feature: "One sandbox command for host and guest"
status: "in-progress"
priority: "high"
depends_on: ["06-programs-rpc-provider", "09-libkrun-driver"]
crates: ["foundation_sandbox"]
---

# Feature 19. One sandbox command for host and guest

The owner approves the feature and its implementation on December 7.

The worker for [specification 100](../../../100-sandbox-hosts-and-deployment/progress.md)
also owns this feature. Changes to the released command go through pull request #1617.
The new operator name and named host workflows go through draft pull request #1687.

## Delivery status

| Requirement | State |
| --- | --- |
| One host dispatcher and guest startup | The hosted Linux sandbox and Cloudflare suites pass with the repaired slave fixture. |
| Public typed operations | The inventory below identifies the remaining operation gaps. |
| Platform packages | All four host packages pass the integrated check. |
| Stable installer and shell setup | Release v0.0.8 passes the recorded installer checks. |
| Direct Firecracker command | The site shows the v0.0.8 command. The current integration artifacts also boot with the direct command. |
| Driver diagnostics | Keep the guide compatible with the current release. Verify the new selectors before publication. |

## Glossary

- The host runs the command that creates a sandbox.
- The guest runs programs inside the sandbox.
- A driver starts the guest using a host runtime.
- Kernel-based Virtual Machine (KVM) provides hardware virtualization on Linux.
- A target identifies the operating system and processor for an executable.

## Public library operations

Every sandbox command calls a public, typed Rust library operation.
A Rust application can request the same behavior with the same feature flags and platform support.
Reuse the existing service, provider, and task interfaces when they already provide the operation.

The command adapter parses arguments, configures the host context, calls the operation, and presents its result.
Keep the binary entry point limited to calling the adapter and returning its exit status.
Put execution, validation, driver selection, and deployment behavior in library code.
Library callers supply typed inputs and receive values, streams, or typed errors.
Waiting operations use the existing asynchronous interfaces.
A library caller can use each operation without parsing command arguments, capturing terminal output, or starting the sandbox executable as a client.

Inventory each supported command and process role against its public entry point.
Include installation, diagnostics, serving, guest startup, sandbox lifecycle, execution, images, kernel builds, and platform deployment.
For each gap, expose the existing behavior through the library and call it from the command adapter.
Verify the public surface from an external crate test. Keep command tests for argument parsing, presentation, and exit status.

### Command inventory

| Command or role | Public operation | State or next check |
| --- | --- | --- |
| `install` | `native::install::run` takes an `InstallRequest` and a `TaskContext`. | Return structured driver checks through the task service. |
| `doctor` | `native::host::local_manager` builds the control plane. `SandboxProvider::probe` returns driver reports. | The driver selector proposal awaits owner approval. |
| `serve` | The command uses the control plane factory and the typed `bind_control` and `serve_bound` operations. | The adapter supplies signals and terminal output. |
| `create` | The command calls `SandboxSpec::select_creation_target` and `SandboxProvider::create_with_progress`. | The command preserves explicit driver selection. |
| `run` | `SandboxRun::create` and `execute` expose create progress, live command events, and the cleanup result. | Linux checks normal exit, failed startup, and forced cleanup. |
| `exec`, `list`, `stop`, and `kill` | `SandboxHandle::exec` and the provider's lifecycle methods. | Keep printing and exit conversion at the command boundary. |
| File calls | `SandboxHandle::read_file`, `write_file`, and `unpack`; the service also supports streamed upload calls. | Use the public calls for file operations. There is no top-level file command. |
| `image create`, `image list`, and `image rm` | `ImageStore::create_from_directory`, `list`, and `remove`. | Keep image selection and presentation in the adapter. |
| `image import` and `image build` | `ImageImporter::import_with_progress` and `ImageBuilder::build_with_progress`. | Reuse the typed registry and image options. The adapter reads user input and credentials. |
| `slave` | `native::slave::Slave` serves the guest protocol. The startup entry takes `SlaveArgs` and returns an exit status. | Separate typed startup and shutdown results from bootstrap and exit presentation. |
| Internal unpack child | `UnpackSessions` manages streamed file uploads. The archive extractor takes a reader and typed settings. | Keep the child protocol as an adapter around the extractor and its typed result. |
| `krun` | `KrunLibrary::load`, `probe`, and `run` already return typed results. | Keep configuration file decoding and result printing in the adapter. |
| `fc_net` | `probe_helper` checks the guest network. `run_helper` starts Firecracker and relays its frames. | The packaged boot and the typed input check pass on Linux. |
| `kernel build` | Feature 20 exposes `ArtifactStore::build_kernel` with typed options. | Verify the typed operation and command adapter with the Feature 20 proof. |
| `deploy cloudflare` | `cloudflare_on_native_host` accepts a `CloudflareAccount` and a `CloudflareDeployment`. | See the provider verification in feature 22. |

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

1. Publish `agent_sandbox` as the operator command. Publish the Linux slave separately as described below.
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

### Firecracker build tools

Status: owner-approved.

Use `agent_sandbox install --driver firecracker --build-tools` on AMD64 Ubuntu.
This option selects the existing build tool packages for a Firecracker kernel and guest file system.
The rename replaces the previous option. It preserves package selection and host checks.

```gherkin
Scenario: An operator selects the Firecracker build tools
  Given an AMD64 Ubuntu Firecracker host
  When the operator passes --build-tools to install
  Then the installer selects the existing build tool packages
  And install help identifies AMD64 Ubuntu Firecracker build tools

Scenario: A remote host check does not install local build tools
  When the operator passes --build-tools with --connect
  Then the installer rejects the argument combination
```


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

## Install the latest release from the project site

Status: owner-approved. Verified on Apple Silicon macOS.

Publish the release installer at a stable path on the project site.
The installer must download the binary from the official GitHub release assets.
Keep the release installer and the site copy in sync.
Use this command on the installation page:

```sh
curl -fsSL https://ewe-studios.github.io/agent-sandbox/install-release.sh | bash
```

- Select the latest stable sandbox release by default. Keep the optional `--tag` and `--bin-dir` arguments.
- Verify the archive checksum and the applicable executable signature before replacing the binary.
- Run the installed executable by its absolute path. Use the local install operation on supported execution hosts.
- Preserve client installation on client-only hosts. Explain where to install the runtime on these hosts.
- Detect the user's shell independently of the Bash process that runs the installer.
- Add the chosen binary directory to the persistent search path for Bash, Zsh, or Fish.
- Preserve existing configuration and avoid duplicate entries when the user repeats the command.
- Honor shell configuration directory settings and quote custom installation paths.
- Report runtime installation errors and return failure when required host setup fails.
- Show the help command for a new shell. Give the absolute command for immediate use in the current shell.

```gherkin
Scenario: An operator installs the latest release
  Given a supported execution host with a temporary user directory
  When the operator pipes the published script to Bash without arguments
  Then the script installs the verified sandbox executable
  And it runs the local installer from that exact path
  And a new interactive shell can run agent_sandbox --help

Scenario: An operator selects a release and repeats setup
  When the operator supplies --tag and repeats setup for Bash, Zsh, or Fish
  Then the script uses the selected release both times
  And each shell retains its existing settings and a single effective path entry
```

Test the published command, custom paths, each shell, and a failed runtime installation.
Use isolated user directories. Record which hosts pass a real runtime installation.

## Release the operator and guest executables

Status: owner-approved.

The operator installs `agent_sandbox` on each supported host.
Every operator package uses the same Cargo feature profile and public command list.
The library selects platform adapters and reports which operations the host supports.
Unsupported local operations identify the required execution host.
Existing installer and managed guest selection remain available.

An operator who builds a Linux container can download `agent-sandbox-slave` separately.
The release includes static AMD64 and Arm64 slave executables and their checksums.
Both executables use the same release tag as the operator package.
The slave uses the shared startup parser, signal setup, and unpack child.
It supports image build file operations and declared guest services.
It exposes no host install, deployment, image, or kernel command.

A stable sandbox tag points to a commit on master.
Its draft release contains the four operator archives, two guest executables, and installer.
Each file has a SHA-256 checksum.
The release becomes public after GitHub reports the expected digest for every file.
A retry keeps matching uploads and completes the missing files.

```gherkin
Scenario: Inspect the operator package
  Given a released host archive on Linux, macOS, or Windows
  When the operator verifies the archive and requests command help
  Then each host advertises the same public commands
  And an unsupported local operation identifies its platform requirement

Scenario: Use the standalone Linux slave
  Given an AMD64 or Arm64 Linux container
  When the operator verifies and starts the matching slave from that release
  Then the slave serves the guest protocol and runs a command
  And the slave exposes no host operator commands
  And the guest libraries support image ADD and declared services

Scenario: Run a program with the packaged Firecracker operator
  Given the released Linux operator and an empty project directory
  When the operator builds the Kernelfile and Sandboxfile
  And the operator starts Firecracker with those files
  Then the guest reports the kernel release from the Kernelfile
  And the program prints its expected output

Scenario: Resume a sandbox release
  Given the stable tag and release build files
  When an asset upload fails
  Then the release stays a draft
  When a retry verifies all asset digests
  Then the release becomes public
```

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

### Run the released Firecracker example

Show the installed command immediately after the Firecracker driver check.
Use the command directly on AMD64 Linux with Kernel-based Virtual Machine (KVM) access.

```sh
agent_sandbox doctor --driver-order firecracker
agent_sandbox run --driver firecracker -- /bin/echo 'Hello from a Firecracker guest.'
```

These commands use the stable v0.0.8 release.
The run command boots the default guest and prints the exact reply.
Verify guest shutdown and removal of its run directory.
Ensure the current shell can find the installed command after the first installation.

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
