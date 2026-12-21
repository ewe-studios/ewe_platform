# Deploy a directory, program bundle, or guest disk

**Status:** Verified for the native directory, built bundle, and explicit guest paths, and for four hosted formats. The [local Workerd readiness check](../../progress.md#local-owner-and-readiness-checks) passes. [Current acceptance record](../../progress.md#specification-100-acceptance-on-20-december-2026).

Project files and deployment records use the shared [deployment storage plan](../../deployment-storage.md).
The client and control plane each open their own repository and virtual filesystem for the verified identity.

## Command contract

| Proposed command | Input and action |
|---|---|
| `ewe_sandbox deploy --host tower --name web .` | The client reads the local Sandboxfile and sends the workload. The host creates or updates the named sandbox. |
| `ewe_sandbox deploy --name web ./builds/web.tar.gz` | The client resolves the sandbox name and sends the local program archive. The running slave starts the verified program. |
| `ewe_sandbox deploy --host tower --name web --rootfs ./builds/guest.ext4 --kernel ./builds/amd64/vmlinux` | The client reads both local files and sends one guest bundle. The host driver boots the verified pair. |

These forms apply to every supported client and public library caller.
The caller supplies local files or readable streams. The host needs no access to the client's filesystem.
With remote `create --kernel PATH`, the execution host reads `PATH`. That command performs no file transfer.
The existing `deploy project` and `deploy cloudflare` subcommands serve separate deployment operations.
The general workload forms above still require implementation and remote acceptance.

## Artifact requirements

Every workload deployment has a `Sandboxfile`. A directory with a `Sandboxfile` defines the build context and program startup command.
A `Kernelfile` defines an optional custom guest kernel. A Dockerfile can supply the base filesystem.
A manifest identifies the artifact kind, target architecture, checksum, and startup command where applicable.
Confirm compatibility before sending payload bytes. Verify the complete upload before replacing or starting a workload.
A running slave accepts compatible program bundles. The host driver boots guest disks and kernels.
Select the build architecture from the target. Report the address reachable by the calling client for a published service.

A program archive uses a compressed tar file with paths relative to its declared program root.
An ext4 disk contains the Linux guest filesystem. The kernel and disk remain distinct files inside the guest bundle.
The upload associates each artifact with its kind, length, digest, and target architecture.
The kernel build manifest supplies the expected release string for the guest boot check.
The client sends artifact bytes as a stream. The receiver checks length and digest before activation.
The recipe selects the base and target requirements. The selected host must support those requirements.
Built artifacts carry the originating Sandboxfile or a verifiable reference to it.
A preset supplies its own Sandboxfile. A raw disk or archive must resolve to its recipe before deployment.
Publish versioned regular-host bases on GitHub. Include a Python base with its interpreter and documented target architectures.
Pin the selected base digest in build metadata. Verify a clean Python build using only the declared release base and project files.
Review the release catalog, wire format, transfer resumption, and manifest encoding before implementation.

## One upload for a custom guest

When the project supplies both recipes, send one gzip-compressed tar archive (.tar.gz).
First send a small requirements summary. The control plane checks its driver, kernel format, architecture, and guest disk support.
For deployment into an existing slave, also check the slave's capabilities for the requested operation.
A new guest has no running slave at this point. Its host driver checks the guest requirements.

After acceptance, package the selected kernel, guest disk, and generated artifact manifest together.
Include the originating Sandboxfile or equivalent manifest information that verifiably identifies the recipe.
Include the Kernelfile or its verified identity in the build record.
Stream the archive as one payload. Network chunks belong to that same upload.
The receiver stages the archive and verifies the complete stream and each declared member before activation.
Only then does the host driver boot the verified kernel with its matching disk.

## Acceptance

```gherkin
Scenario: Deploy a local Python program
  Given a project contains server.py and a Sandboxfile declaring Python, startup, and a service port
  When the developer runs ewe_sandbox deploy --host darktower --name web .
  Then the host creates web if needed and starts the declared service
  And the requesting client receives the expected response at the reported address
  When the developer repeats the deployment
  Then it targets the same named sandbox

Scenario: Send a built program
  Given the registry uniquely identifies the existing web sandbox
  When the developer deploys a compatible program archive with --name web
  Then the slave starts the verified program in that sandbox

Scenario: Boot a built guest
  Given the disk and kernel exist only on the client and match the target driver
  When the developer deploys the disk and explicit kernel to a new named sandbox
  Then the host boots the transferred disk and kernel without a shared filesystem
  And the client verifies the selected kernel release and the service response

Scenario: Send a custom guest as one deployment bundle
  Given a project contains both a Sandboxfile and a Kernelfile
  When the target driver accepts the requirements
  Then the client sends exactly one payload containing the kernel, guest disk, and manifest
  And the receiver verifies the bundle before the driver boots the guest

Scenario: Reject a damaged bundle
  Given an existing workload and a replacement bundle with a mismatched kernel digest
  When the receiver verifies the archive
  Then the driver never boots the replacement and the existing workload remains available

Scenario: Reject an incompatible deployment
  Given the target cannot run the selected architecture or guest kernel
  When the client checks the deployment
  Then it reports the unsupported requirement before uploading

Scenario: Interrupt an upload
  Given a compatible target
  When the connection closes before the upload completes
  Then the host never starts the incomplete workload
```

[Delivery plan](plan.md) · [Specification](../../requirements.md)
