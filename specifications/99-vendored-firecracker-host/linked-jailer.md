# Confine the linked Firecracker operator with the upstream jailer

The owner approves implementation and verification of this plan.
The linked operator starts its own static executable under the upstream jailer.
Jailed launch is the default for the linked Firecracker operator.
The Firecracker request can explicitly select the existing direct launch with
`--unjailed`. The host administrator must allow direct launch before it accepts
that request. A remote caller cannot grant itself that permission.
The existing external monitor remains a separate operator configuration.

## Launch and install

Use the Firecracker release pin for the matching Linux jailer.
Verify its archive and its executable for each supported architecture.
The pinned release is 1.18.0 at revision `eaf83bb718a559d324613d566eaf776b31a62340`.

| Architecture | Jailer SHA-256 digest |
|---|---|
| AMD64 | `ddadbaa15b5c942271a83b7040ca7259c8ccf92a9e08d44cce0b86fa407ba460` |
| Arm64 | `7ea8f46abdc6f1d1a0b58ce89ce6ca38be8a292a43d7e61cf88275318263c540` |

SHA-256 means Secure Hash Algorithm 256.
The normal install stages a verified same-version jailer on Linux.
The administrator supplies the approved privilege boundary and protected launch paths.
No persistent privileged service is added to the host.

Use the running executable identity, including when the operator starts through a symlink.
Copy its bytes to immutable protected staging when the jailer cannot use the running path safely.
The jailer performs the final copy into its own root.
Verify that the copied executable is the same static build.
If the running build needs a dynamic loader, report that requirement before privileged launch.
Do not search for a different operator or fall back to an external monitor.

The jailer supplies the guest identifier and its timing arguments before the retained arguments.
Use those fields to enter the private `ewe_sandbox firecracker` role.
Ordinary operator argument parsing remains available.
The private role accepts only the intended launch arguments and preserves the upstream syscall filters.
The jailer closes inherited descriptors and clears the environment.
Use jail-local paths for approved input files and the monitor's Application Programming Interface (API) socket.

## Launch policy

A create, run, or deploy request carries the Firecracker launch choice through
the public library and the host protocol. A request without a choice uses the
host default. A linked host selects the jailer for that default.
A request that selects direct launch must select Firecracker. The host rejects
the request before starting another driver or changing an existing deployment.

The host decides whether to allow direct launch. The direct path keeps the
existing linked executable, guest disk, kernel, network and syscall filters.
Missing jail configuration, unsupported executable format, and failed jailer
setup stop the default launch. Only an accepted explicit request uses direct
launch.

The staged static operator proves confinement. The normal release must retain
the full operator feature set, including libkrun. The release choice needs
separate acceptance.

## Supervision

Assign each guest a distinct filesystem root, user, group, and Linux control group (cgroup).
Use the configured memory, processor and process limits.
Join the intended network namespace when the caller requests host networking.
Follow the actual monitor's process identity if the jailer exits before monitor readiness.
Keep the existing socket readiness and guest configuration sequence.
On shutdown, keep normal guest stop and bounded monitor cleanup.
Clean only the resources owned by the launch on failure, timeout or controller exit.

```mermaid
sequenceDiagram
    participant O as Running linked operator
    participant J as Upstream jailer
    participant F as Same build in Firecracker role
    O->>J: Provide verified executable and private guest constraints
    J->>F: Copy, confine, and run the executable
    J-->>O: Identify the real monitor process
    F-->>O: Answer on the expected API socket
    O->>F: Configure and start the guest
```

The operator and the jailed monitor use the same executable build.

## Verification

1. Test a static linked executable with the pinned upstream jailer in an isolated Linux fixture.
2. Test ordinary parsing, the exact upstream argument order, and invalid private invocations.
3. Verify executable matching through a symlink and after replacement of the original path.
4. Verify setup failure for a dynamic-only development build and missing jailer capabilities.
5. Boot two real guests with distinct roots, identities, and limits on Kernel-based Virtual Machine (KVM).
6. Check the actual monitor processes, syscall filters, and resource limits.
7. Stop one guest while the other responds. Then stop the second guest.
8. Verify startup failure, cancellation, and controller exit cleanup.
9. Verify the static and ordinary builds independently. Record any driver or architecture restriction.
10. Update the linked operator guide and record verified Linux AMD64 and Arm64 evidence.
11. Run normal CLI create and run. Verify that each default launch uses the jailer.
12. Run explicit direct launch on a host that allows it. Verify the same guest and syscall filters.
13. Reject explicit direct launch on a host that denies it and for an inapplicable driver.
14. Remove or damage the jailer. Verify that the default fails and never selects direct launch.
15. Verify deploy sends the same launch choice and cannot bypass host policy.

[Upstream jailer](https://raw.githubusercontent.com/firecracker-microvm/firecracker/eaf83bb718a559d324613d566eaf776b31a62340/docs/jailer.md) · [Upstream host guidance](https://raw.githubusercontent.com/firecracker-microvm/firecracker/eaf83bb718a559d324613d566eaf776b31a62340/docs/prod-host-setup.md)

## Verify the full staged operator

Build a static linked operator and a GNU libkrun runner from one revision.
Use private package paths. Keep the Linux guest executable separate from the host runner.
Verify the runner, libraries, and firmware with the package manifest.
Keep the executable and library directories under administrator control.

Verify archive extraction on a host with no global libkrun installation.
Use the installed operator and ordinary Firecracker and libkrun driver selection.
Check the monitor executable, confinement, and the libkrun runner's library mappings.
Boot and stop each guest, then check that the runtime resources are gone.

Use these tests to decide the supported Linux library baseline.
The existing public downloader and release selection remain in force until separate approval.

### Proposed release and installer changes

The proposed linked package baseline is Debian 13 with its standard GNU C library and compiler runtime.
Keep the existing ordinary user installation for client use and authorized direct launch.
Restrict the protected prefix and its parent directories when an administrator enables jailed launch.

1. Build both Linux architectures from the same pinned operator and libkrun inputs.
2. Keep the independently verified lightweight slave under the same release tag.
3. Generate a manifest for the tag, architecture, roles, sizes, and file digests.
4. Verify the archive and its manifest before extracting any executable.
5. Verify each regular file and validate relative links within the archive.
6. Stage the complete package in a protected, versioned prefix.
7. Publish the executable link atomically. Keep the previous release available for recovery.
8. Keep the old prefix while an operator or its guests can still use it.

Resolve the packaged runner from the actual running operator's installed directory.
Verify the runner and libkrun against the selected package's manifest.
Pass the verified absolute library path to the runner. Keep its loader environment clear.
Check that the firmware resolves within the protected package.
Reject a missing or changed packaged member before launch.
Keep the ordinary user installation and administrator-enabled direct mode available.

Use unpublished release fixtures to test a fresh install, upgrade, rollback, and altered archives.
Verify the same running executable when the operator is invoked through a link.
Test one guest on each driver and architecture from the installed package.
Keep the public archive, package defaults, and release tag pending owner approval.

## Select the launch mode for Sandboxfile build guests

Issue [#1834](https://github.com/ewe-studios/ewe_platform/issues/1834) records the approved build guest correction.
Build instructions such as `ADD` start a normal sandbox.
Keep the host launch default for that sandbox.
Let the operator request direct Firecracker with `image build --unjailed`.
Pass the request through the public image builder into the sandbox specification.
Only select Firecracker for an explicit direct request.
Apply the existing host authorization to every real build guest.
The built image does not record a launch mode.

Use the ordinary image build command in the release proof.
The linked GNU preview passes its explicit direct flag into the build command.
No other package changes its default.
Build a real ADD instruction and run the copied program with both modes.
Check a denied direct request and keep the default jailer refusal for a dynamic-only preview.
