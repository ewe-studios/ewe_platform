# One host, multiple drivers, and prebuilt guest artifacts

The owner approves this plan and assigns implementation. Product verification remains open.

## Terms

- A driver starts and stops a sandbox on the execution host.
- A guest image supplies the Linux filesystem and programs.
- A kernel starts the Linux guest in a virtual machine.
- A release manifest lists each artifact, its compatible drivers, architecture, version, and checksum.

## Operator workflow

1. Install the released operator on the Linux or macOS execution host.
2. Run `ewe_sandbox install` on that host.
3. Start one control plane with `ewe_sandbox serve --address 0.0.0.0 --port 7070`.
4. Register that host once through the signed invitation workflow.
5. Select a driver per sandbox, or let the host select a compatible driver.
6. Execute later commands by sandbox name.

```sh
ewe_sandbox create --host dark-tower --name web --driver docker --image alpine:3.22
ewe_sandbox create --host dark-tower --name build --driver firecracker --image ewe/alpine:3.22.8 --kernel-name ewe/linux-kernel:6.1.155
ewe_sandbox exec --name build -- uname -r
```

The service enables every supported native driver that the host can run by default.
Check actual host capabilities before selection. Show which drivers are usable and why a driver is unavailable.
For automatic selection, use the existing platform preference among drivers compatible with the request.
An explicit driver must satisfy the request. Report an error if it cannot.
A service started with `--driver docker` accepts only Docker requests.
Keep the existing ordered driver list available for explicit configuration.
The selected driver belongs to the sandbox for its lifetime.

## Release and installation

Build the guest from a versioned Sandboxfile and each supported kernel from a versioned Kernelfile.
Publish the resulting artifacts and manifest with the matching operator release on GitHub.
The Rust release library generates the catalog from the standard asset definitions.
Register catalog generation as a task in `foundation_ci` through `foundation_tasks`.
The release workflow calls this task with the release tag and staged asset directory.
Verify each archive checksum before writing the catalog and its checksum.
Check the generated catalog with the installer and the release attachment validator.
Use one typed catalog for generation, installation, and publication.
Keep the shared catalog data independent of the sandbox transport and its Protocol Buffers compiler.
The installer and continuous integration (CI) task use the same data types.
The task streams file checksums and publishes both verified catalog files.
Generation requires both guest architectures and both kernel variants for each architecture.
Staged installation can select the assets for one execution host.
Catalog version 2 adds logical image and kernel names. The installer still reads version 1.
Keep the archive and checksum filenames.
Reject invalid tags, missing sidecars, and checksum mismatches before changing the previous catalog.
Cover supported Linux and macOS hosts on AMD64 and Arm64.
Select guest architecture and kernel format for the execution driver.
For example, macOS can run a Linux guest through libkrun.
Docker uses the kernel supplied by its runtime.

Use the public installation library to stream and verify the matching release assets.
Install them under the configured sandbox directory. The default is `$HOME/config/ewe_sandbox`.
Register `ewe/alpine:3.22.8` and `ewe/linux-kernel:6.1.155` in the stores that the runtime actually queries.
Keep driver-specific kernel variants under the logical kernel name where formats differ.
An interrupted or corrupt download must preserve the last verified installation.
A repeat installation reuses matching verified assets. Explicit directory overrides still work.

## Acceptance

```gherkin
Scenario: Use two drivers through one port
  Given Dark Tower can run Docker and Firecracker
  When the Mac creates one named sandbox with each driver through the same registered host
  Then each sandbox runs a command with the requested driver
  And both sandboxes stop cleanly

Scenario: Select automatically
  Given one enabled driver cannot satisfy a request
  When the client omits the driver
  Then the host selects the first compatible usable driver in its preference order

Scenario: Respect a restriction
  Given the service enables Docker alone
  When the client explicitly requests Firecracker
  Then the service rejects the request before creating a sandbox

Scenario: Boot published artifacts after installation
  Given a supported execution host has a clean home directory
  When the operator runs install and creates a virtual machine using ewe/alpine:3.22.8 and ewe/linux-kernel:6.1.155
  Then the guest reports its expected kernel and runs a program from the released filesystem
  And the operator needs no manual download, import, architecture lookup, or path export
```

Check each supported architecture and platform separately.
Record local builds, downloaded release assets, and successful guest boots as separate results.
The public guide explains what install fetches and how each recipe produces its release artifact.

## Names for project-built artifacts

Use the `ewe/` namespace for every standard image and kernel published by the project.
Use the same logical name in the catalog, installer, recipe, and runtime.
Name each guest after its distribution and pin its distribution version.
The current Alpine recipe uses Alpine 3.22.8.
A published Debian guest uses `ewe/debian:<distribution-version>`.
Keep the upstream version, operator release tag, and content digest separate.
Name each project kernel `ewe/linux-kernel:<upstream-version>`.
The current Firecracker recipe selects `ewe/linux-kernel:6.1.155`.
The current libkrun recipe selects `ewe/linux-kernel:6.12.62`.
Use the driver and guest architecture to select a compatible artifact for the requested kernel version.
A Sandboxfile can select the installed image with `FROM image:ewe/alpine:3.22.8`.
User-built image names remain available outside the standard namespace.
Resolve catalog names to verified artifacts before constructing local storage paths.

Given a clean home directory with the standard release assets installed,
when the user builds a Sandboxfile with `FROM image:ewe/alpine:3.22.8`,
then the builder selects the verified project image.

Given the user selects `--kernel-name ewe/linux-kernel:6.1.155`,
when the selected driver boots the guest,
then it loads the compatible verified project kernel.
