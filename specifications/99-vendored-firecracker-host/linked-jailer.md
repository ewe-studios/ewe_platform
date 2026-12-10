# Confine the linked Firecracker operator with the upstream jailer

The owner approves implementation and verification of this plan.
The linked operator starts its own static executable under the upstream jailer.
The existing external driver remains an explicit separate mode.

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

[Upstream jailer](https://raw.githubusercontent.com/firecracker-microvm/firecracker/eaf83bb718a559d324613d566eaf776b31a62340/docs/jailer.md) · [Upstream host guidance](https://raw.githubusercontent.com/firecracker-microvm/firecracker/eaf83bb718a559d324613d566eaf776b31a62340/docs/prod-host-setup.md)
