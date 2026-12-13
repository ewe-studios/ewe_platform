# Firecracker sandbox command-line example

The owner approved a command-line walkthrough on December 7.
It builds a guest image with Python and an HTTP service, then builds a Linux kernel from pinned source.
An ext4 image is a file that holds a Linux file system.
Kernel-based Virtual Machine (KVM) is the Linux feature that runs the guests on the host processor.

```mermaid
sequenceDiagram
    participant Build as Build job
    participant Store as Run artifact store
    participant Proof as Linux KVM job
    participant One as First Firecracker guest
    participant Two as Second Firecracker guest
    Build->>Build: Install Python into an empty directory and build an image
    Build->>Build: Compile the pinned Linux kernel
    Build->>Store: Upload kernel, image and digests
    Proof->>Store: Download the artifacts
    Proof->>Proof: Verify the digests
    Proof->>One: Create with the downloaded image and kernel
    Proof->>Two: Create with the same image and kernel
    One->>One: Resolve a domain and make an HTTPS request
    Two->>Two: Resolve a domain and make an HTTPS request
    Proof->>One: Check the first service over guest loopback
    Proof->>Two: Check the second service over guest loopback
    Proof->>One: Read the first service reply
    Proof->>Two: Read the second service reply
    Proof->>One: Stop and check cleanup
    Proof->>Two: Read the service reply again, then stop
```

Two guests use the same downloaded image. Each guest gets a separate writable layer.

1. Create an ext4 image from a fresh directory containing Python, its certificates, and the service source.
2. Build the kernel from a pinned Linux source archive. Record its release and configuration inputs.
3. Upload both build outputs with their digests. Download them in a second hosted job.
4. Start two Firecracker guests through the command-line program. Select their image and kernel paths explicitly.
5. Run the installed Python interpreter and perform a file round-trip in both guests.
6. Resolve and reach an external HTTPS endpoint from each guest.
7. Run both guest HTTP services at the same time.
   Check each service locally in its guest. Then reach each published port from the host.
8. Stop the first guest. Check that the second service still responds. Stop the second guest and check both run directories.

See the [example guide](../../backends/foundation_sandbox/examples/firecracker-sandbox-demo/README.md).
