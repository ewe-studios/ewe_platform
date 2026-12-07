# Firecracker sandbox example

The owner approved implementation on December 7. The example runs from the terminal.
Its design asset is the sequence below.

A micro virtual machine (microVM) is a small virtual computer with its own Linux kernel.
Kernel-based Virtual Machine (KVM) is the Linux feature that runs the guest on the host processor.

```mermaid
sequenceDiagram
    participant Example
    participant Manager as Sandbox manager
    participant Guest as Firecracker guest
    Example->>Manager: Create from a pinned Linux image
    Manager->>Guest: Boot and connect to agent-slave
    Example->>Guest: Run echo
    Example->>Guest: Write a file
    Guest-->>Example: Stream the file contents
    Example->>Manager: Stop and check cleanup
    Manager->>Guest: Request shutdown
```

The example checks the guest response at each step.
See the [run instructions](../../examples/firecracker-sandbox-demo/README.md).

1. Add a Cargo example to the sandbox crate. Use its Firecracker driver and artifact store.
2. Check the output of a guest command. Write a file and verify its contents as they arrive.
3. Stop the sandbox after success or failure. Check for a graceful exit and removal of its run directory.
4. Document the Linux prerequisites and invocation. Run the same command in the hosted KVM job.
5. Fail the job when any example step fails or the host cannot run the guest.
