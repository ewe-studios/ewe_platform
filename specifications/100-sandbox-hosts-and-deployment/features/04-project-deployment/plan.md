# Remote workload delivery plan

Feature 04 defines the public `foundation_sandbox` operation and the `ewe_sandbox deploy` command.
The general workload command and its remote acceptance test remain open.

1. Resolve the sandbox name and host. Ask the driver to check the recipe requirements before sending workload bytes.
2. Build for the selected target, or open the client’s prebuilt files. Verify their association with the Sandboxfile.
3. For a custom guest, package the disk, kernel, and manifest in one compressed archive.
4. Stream the upload through the authenticated control plane connection. Report progress to the caller.
5. Stage the archive on the host. Check its length, member lengths, and digests before activation.
6. Give a verified program bundle to the running slave. Give a verified disk and kernel to the host driver.
7. Return the sandbox name and reachable service address. Keep the existing workload available after an incomplete or damaged upload.

Review the wire format, manifest encoding, release catalog, and transfer retry rules before implementation.

## Staged activation with progress

The owner approves this two-call sequence on December 10, 2026. Keep the `ewe_sandbox deploy` command and the existing upload procedure compatible.
Hypertext Transfer Protocol version 1.1 (HTTP/1.1) supports request streaming without simultaneous response streaming in the native Connect transport.
Use two calls so a client does not need a full-duplex transport, which can send and receive at the same time.

```mermaid
sequenceDiagram
    participant Client
    participant Host
    Client->>Host: Stream the workload to staging
    Host-->>Client: Return a receipt after verification
    Note over Client,Host: The connection can reopen
    Client->>Host: Request activation with the receipt
    Host-->>Client: Send progress and heartbeats
    Host-->>Client: Send one final result
```

The host verifies the upload before it issues a receipt. Activation uses a separate response stream.

- Issue a short-lived, opaque receipt after the host verifies the upload. Claim it once, atomically, before activation.
- A receipt can identify an existing deployment for a read-only status check by its authenticated owner.
- A status check must never start, retry or replace a deployment. Reject a second activation with the same receipt.
- After acceptance, the host continues deployment if the caller stops waiting. Keep the host execution and stall limits in force.
- Bind the receipt to the authenticated client credential and staged content. Require the same credential on both calls, including after reconnect.
- Managed mutual Transport Layer Security (mTLS) exposes the trusted certificate fingerprint in the per-call principal. Display names can repeat.
- Use a server-assigned identity for the validated bearer credential. Clients with the same configured token share that identity.
- The Unix listener currently exposes no peer user identity in the call context. Add verified operating-system peer identity for these calls.
- Reject a missing identity, wrong caller, expired receipt, or replay before activation. Clean abandoned stages and preserve the running workload.
- Reuse Create progress while resolving artifacts and starting the guest. Send heartbeats while the host waits for work to advance.
- Measure download progress with bytes received. Heartbeats keep the connection alive but do not reset the download stall timer.
- Enforce the caller’s total deadline across both calls. Progress and heartbeats do not extend it.
- Keep the old remote procedure for existing clients. A client must not automatically retry activation through the old procedure.

Run the existing directory deployment command against a Firecracker host with an empty default kernel cache.
Verify download progress, a heartbeat, a successful guest response, and cleanup after a download longer than the nominal idle budget.
Then stall a download while heartbeats continue. Check the stall error. Repeat with a shorter total deadline and active download progress.
Use a fresh connection with the same credential to activate. Check rejection with a different credential and with a replay.

## Filesystem isolation fixture

A virtual filesystem (VFS) gives each caller a separate view of its files.
Inject two VFS instances with distinct roots on one machine.
Only the client root contains the input disk and kernel.

1. Confirm the host cannot open either client file through its VFS.
2. Run the public deployment operation through the control plane.
3. Read the staged files through the host VFS. Compare each digest with the corresponding client digest.
4. Repeat the storage checks with a non-native backend.

## Sandbox file access audit

Use the filesystem types from `foundation_nativeapis` in the sandbox host context.
Replace the sandbox-owned `HostFs` trait and its test substitute with foundation types.
Extend `foundation_nativeapis` when a required filesystem operation is missing.
Sandbox code uses the existing database and key-value traits and types from `foundation_db`.
Implement sandbox-specific storage behavior in `foundation_sandbox`.
Keep sandbox-specific operations, such as host registration, separate from general storage operations.

Trace sandbox file operations through the injected foundation VFS.
Include settings, credentials, logs, cache discovery, project inputs, archive extraction, and guest staging.
Preserve private permissions, link checks, locks, and atomic replacement where the operation requires them.
Record native driver and operating system operations that require a native handle.
Test each repaired path. Add a source check for new file access outside the designated adapters.

## Acceptance on separate machines

Use a registered client and a Firecracker host with separate filesystems.
Keep the source files on the client. Give the test service a distinct response.

1. Deploy the project directory. Request the service from the client and check its response.
2. Deploy the client’s prebuilt disk and kernel to a second sandbox. Use the command in the [feature](feature.md).
3. Check the service response and kernel release inside the second guest.
4. Repeat with an incompatible target. Verify that the client sends no artifact bytes.
5. Interrupt an upload and damage a separate upload. Verify that the existing service still answers after each failure.

A Mac client and Dark Tower provide one test arrangement. The public command uses the same contract on every supported client.

## Replace the disk of a named guest

The owner approves same-name disk replacement on December 10, 2026.
A guest is one running virtual machine. A named deployment points to one guest on the selected host.
The control plane preserves this point of access during transfer and verification.

~~~mermaid
sequenceDiagram
    participant C as Client
    participant H as Control plane
    participant O as Running guest
    participant N as Candidate guest
    C->>H: Send a complete replacement archive
    H->>H: Verify lengths and digests
    H->>N: Start verified disk and kernel
    N-->>H: Report readiness
    H->>H: Publish the candidate as the named guest
    H->>O: Retire the previous guest
    H-->>C: Return the replacement identifier
~~~

The control plane publishes the new guest after readiness.

1. Accept a replacement only for a guest owned by workload delivery. Record its current identifier.
2. Verify the full archive in private storage. Keep the running guest reachable while this work continues.
3. Start the candidate with a new identifier and without the public name. Wait for guest and service readiness.
4. Publish the candidate only if the recorded previous identifier still owns the name.
5. Update the host's durable name binding before retiring the previous guest.
6. Update the saved client route after the client receives the result.
7. Return the current identifier when the client retries the same archive.

If upload, verification, candidate start, or publication fails, preserve the previous guest and its service.
Clean the candidate and its private files if the control plane cannot publish the candidate.
If retirement fails after publication, retain the new name binding and record the old identifier for cleanup.
If the client loses the receipt, a retry with the same archive returns the committed identifier.

Test a changed archive, an identical retry, a damaged archive, and an interrupted transfer.
Test a candidate that cannot boot and one that cannot answer the service readiness request.
Test two uploads for the same name. Verify that the losing upload cannot remove the winning guest.
Test restore around each durable write. Verify that exactly one guest owns the public name.
On Dark Tower, fetch a distinct service response before and after cutover. Check that failure preserves the first response.

## Build the release Python base

The release adds the exact name `ewe/python:3.12.16` for AMD64 and Arm64 Linux guests.
The recipe uses the official `python:3.12.16-alpine3.25` image from Docker Hub.
The recipe pins the multi-platform manifest digest.
Verify the platform manifest and configuration digests for both architectures.
Use the existing layer reader for whiteouts, file modes, and links.
The builder applies the verified layers and recipe metadata without starting a guest.
A recipe with a RUN instruction uses the ordinary guest build.
The release script checks the executable machine type in each exported disk.
The catalog matches each guest by exact name and architecture.
Keep the old Alpine name, archive, and catalog read support.
Reject duplicate artifacts and a Python archive without its matching upstream architecture.
The installer verifies the archive and its image digest before it registers the name.
It commits the selected architecture's release names together with its kernels.
The project build records the selected base disk digest in its output manifest.

| Identity | Secure Hash Algorithm 256 (SHA-256) digest |
| --- | --- |
| Multi-platform image | `5d6f524024bca435ef0e1202bdc601fa883718491fc0a53bd139d08aeef2d419` |
| AMD64 manifest | `fbf2c61c22a913e496b04e7cba07834d2b927f92970b5d2b68fdb1f648773474` |
| Arm64 manifest | `c26342aa191b679dec5a5487644bf0b706422596fe34947dfed43fe1ea861018` |
| AMD64 configuration | `12ac3d9505bf9f341417bbd1483585202bc0b3d8bb83376b71c6e8362b8fcfe8` |
| Arm64 configuration | `14dd6748857d2faf9ce022e3487dc479fb717628cc8aef6de5c04a7bd4e2a116` |

Rebuild from the pinned manifests and the recipe for each architecture.
The catalog records the checksum of each produced archive.
The disk formatter can change filesystem identifiers and timestamps between builds.

Use the installed image in a project with `FROM image:ewe/python:3.12.16`.
Verify both staged release archives before release publication.
On clean guest hosts, install the staged catalog and build a project with only that base and its files.
Confirm Python reports version 3.12.16. Deploy the project through the ordinary authenticated route and verify its service response.
This disk supports Linux virtual machine (VM) guests.
[Official Python image tags](https://hub.docker.com/_/python/tags?name=3.12)

## Permanent receipt history for issue 2578

On 16 December 2026, the owner approves permanent receipt history in each control plane's `foundation_storage` repository.
The native host and Cloudflare Worker use their existing verified storage pairs.
Each host reserves a receipt identifier in durable storage before it issues the receipt.
A repeated identifier cannot authorize another upload. An unavailable or corrupt record stops the operation.

```mermaid
flowchart TD
    A[Verify the caller and upload] --> B{Reserve a new identifier}
    B -->|Collision or storage error| C[Reject and clean up the new upload]
    B -->|Success| D[Issue one short-lived receipt]
    D --> E{Claim once before expiry}
    E -->|Success| F[Activate once]
    E -->|Expired or already used| G[Reject activation]
    F --> H[Owner can read status]
    H --> H
```

The permanent record prevents reuse. It does not extend the activation lifetime.

- Retain the identifier or its digest after consumption, failure, expiry, cleanup and restart.
- Store only the minimum information for uniqueness and authorized status lookup. Never store raw credentials or upload bodies in the history.
- Preserve the existing receipt format and caller checks. A read must never start or resume a workload.
- Force identifier collisions after claim, expiry and restart. Verify one winner under concurrent issuance.
- Verify that a different owner cannot read status. Verify that a stopped workload remains stopped.
