# Deploy a directory, program bundle, or guest disk

**Status:** Approved for implementation. Acceptance is pending.

## Contract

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
  And the Mac receives the expected response at the reported address
  When the developer repeats the deployment
  Then it targets the same named sandbox

Scenario: Send a built program
  Given the registry uniquely identifies the existing web sandbox
  When the developer deploys a compatible program archive with --name web
  Then the slave starts the verified program in that sandbox

Scenario: Boot a built guest
  Given builds/guest.ext4 and builds/amd64/vmlinux match the target driver
  When the developer deploys the disk and explicit kernel to a new named sandbox
  Then the guest reports the selected kernel version and serves the expected response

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

[Specification](../../requirements.md)
