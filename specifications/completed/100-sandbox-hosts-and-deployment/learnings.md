# Design evidence

## Archive review on 21 December 2026

A virtual Windows client verifies the software path. The [external workbench](../../../.workbenches/sandbox-external-verification/WORKBENCH.md) keeps the physical client and offsite checks separate.

## Reopen the same storage after restart

The control-plane key selects the storage scope. A saved agent instance identifies a record inside that scope.
A second service identity would duplicate the existing selection.
The host restart policy determines whether a stopped process starts again.
The native tests expose two fixture errors. The Arm64 test kernel needs the correct header ([#2503](https://github.com/ewe-studios/ewe_platform/issues/2503)).
The staging check must compare canonical paths on macOS ([#2507](https://github.com/ewe-studios/ewe_platform/issues/2507)).

## Personal Worker creation and recovery for #2462

A project lock covers one local store. Two clients with separate stores can both observe an unused Worker name.
The [Cloudflare creation example](https://developers.cloudflare.com/terraform/additional-configurations/link-workers/) sends only the Worker name.
The [pinned provider definition](../../../artefacts/cloud_providers/cloudflare/openapi.json) gives `createWorker` conflict status 409 and code 10040 for an occupied name.
The generated request previously required the identifier and timestamps that Cloudflare assigns.
The first build compiled the old dependency before the build script regenerated it.
The next build reads the corrected generated source. Keep both generated files with the correction.
The [request correction](../../../artefacts/cloud_providers/cloudflare/overlays/worker-create.json) separates the request from the Worker response.

An empty Worker may appear in the script list before its first deployment.
Check the immutable identifier and deployment state before choosing the upload operation.
The first upload must include the initial Durable Object migrations.
A project saves its receipt before the first upload. A retry checks the same identifier and name.
Only a successful creation gives the caller a handle to release a new empty Worker.
If the creation response is lost, the client has no identifier for safe cleanup. The administrator must check the account.

## Personal deployment readiness

The first readiness test dropped the request body reader while the client sent its request.
The corrected fixture retains that reader until the exchange finishes.
Check the personal key and host identifier before listing guests. A matching address alone cannot prove ownership.
Resolve the complete secret set after checking the receipt. The provider otherwise pushes images before it notices a missing secret.
An occupied-name check and a later upload are separate operations. A concurrent creator can claim the name between them.

## Independent Worker lockfiles

A new optional dependency affects each nested package that enables its feature.
The Worker reader enabled `web-sys` through `wasm-bindgen-storage`.
The original wrapper check did not exercise every nested consumer.
Compare the affected dependency lists and run locked metadata after combining the branches.

## Native storage bindings

One directory name cannot detect an exchanged repository or filesystem.
The first marker stored only the digest as identity evidence. It could not distinguish two identities with the same digest.
Each half now binds the exact serialized personal key, its digest, the role, the project and the half name.
The personal key includes the version, account, normalized owner email and plane name.
A digest selects a directory. A matching digest and byte count cannot replace full key equality.
A new manager compares both markers before it releases either handle.
It reads only the expected marker length and rejects a different size.
Provisioning stages both halves under one lock and publishes them with one rename.
Reopening never creates a missing half or repairs a revoked marker.

## Store pairing checks

A shared Rust key type cannot prove that two handles belong to the same key value.
The service adapter must verify both values and current authorization before returning a pair.
The test adapter initially reopened a revoked binding. Checking authorization on every open fixes the fixture.

## Database wrapper verification

The old wrapper returned no tag after a write. It pulled the next upload byte before the backend consumed the first.
A range or stream could trigger a whole read. Native R2 listing returned an unsupported error through the wrapper.
The recording store rejects whole-object operations. A separate loopback R2 test exercises production backend selection.
The first two-way progress fixture mistook the chunk length for body bytes. Its server now acknowledges decoded chunks.
The caller withholds the upload tail until the server reads data. The server withholds the download tail until the caller reads data.

## Personal Cloudflare plane identity (2026-12-15)

A client alias can differ from the provider plane name. The complete identity selects the plane record before credential access.
The digest alone does not establish ownership. Compare the complete saved key and the returned Worker identity.
A readable Worker subdomain verifies account reachability. The read does not prove permission to create a container or change an Access policy.
Cloudflare requires additional token metadata permission to read token policies. The owner has not selected that permission.
[Cloudflare token details](https://developers.cloudflare.com/api/accounts/tokens/methods/get/)

## Deployment storage architecture (2026-12-15)

Issue #2465 identifies wrapper defaults that collect uploads and read whole objects. Check each transfer direction separately.
Native R2 overrides all six omitted methods. Worker R2 inherits the whole-object read.
[Issue #2474](https://github.com/ewe-studios/ewe_platform/issues/2474) tracks that separate Worker limitation.
A count of completed chunks cannot show when the first chunk arrives. Hold the tail until the receiver confirms progress.

The Mac Worker testbed initially failed because `rust-lld` could not locate `libLLVM.dylib`.
Setting the outer Cargo process library path did not resolve the failure.
For the successful run, `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER` selects a temporary launcher named `rust-lld`.
It sets `DYLD_LIBRARY_PATH` to the pinned Rust toolchain’s `lib` directory and runs that toolchain’s linker with unchanged arguments.
No global settings changed.
[Storage task and proposed checks](../../../.workbenches/sandbox-agent-closure/tasks/07-deployment-storage/task.md)

The verified deployment identity must select both its record repository and virtual filesystem.
Using one contract does not mean the client and control plane share one data store.
They use separate data with the same identity boundary.
The Cloudflare account-owner-plane key remains account-first and versioned.
Same paths and names remain isolated when owner or account differs.
On restart, each side must reopen through the saved verified identity.
Provider-owned roots prevent a caller from selecting another identity's files.
Each host type's manager owns whether it stages or streams and its ordering, recovery, and cleanup.
The generic pairing contract has no universal deployment workflow.
The owner selected `foundation_storage` for the backend-neutral generic contract.
Sandbox and AgentRPC adapters wrap `foundation_db` and `foundation_nativeapis` capabilities.
They reuse `foundation_vfs` traits and extend reusable foundation capabilities when needed.
Keep concrete dependencies outside the generic core to prevent cycles.
Apply the same identity isolation tests to service adapters.
Do not claim that every adapter streams. Test bounded streaming for selected streaming adapters.
Sandbox and AgentRPC use one verified personal plane key with separate repositories and files.
Task 07 now defines the approved core signatures. Both services now use the existing personal control-plane key.

## Cloudflare owner key decision (2026-12-15)

The owner identity must include the provider account because owner and plane names can repeat across accounts.
Its canonical fields are account identifier, normalized owner email, then control-plane name.
Use a new versioned, length-prefixed encoding. Reject every previous encoding. Authentication cannot restore an obsolete identity.
The configured account is the default, and a command override must not change the environment.
Access is optional and does not define ownership. A saved host alias selects a registered identity.
Creation requires owner email in either authentication mode. Existing-plane registration reads its authenticated owner binding.

The existing demo exports a guest disk and checksum. [Guest build guide](../../../examples/sandbox-agent-demo/README.md)

The separate Python example runs ordinary web services. [Python service](../../../examples/firecracker-sandbox-demo/server.py)

The mesh already supplies a private network connector. [WireGuard connector](../../../backends/foundation_wireguard/src/native/overlay_connector.rs)

Existing examples prove local components. The remote travel scenario requires a separate Mac-to-host run.

## Operator and package compatibility

The new operator uses the same command parser and installation task as the existing entry point.
The existing release archives keep their internal file name. The installer exposes both command names.
The macOS check compares the executable bytes and verifies the signature on the new path.

## Worker builds and host identity

The image manifest keeps the service ports from the recipe. Old manifests omit the list and still load.
Check the packaged command list with the full operator feature set. A smaller local profile omits image commands.

Wrangler's binary module name can start with `./`. Preserve that name in the upload.
The local Worker runtime executes both a JavaScript handler and a handler that imports WebAssembly.
An authenticated probe can return the stable host identity while its network address changes.
The registry stores references to credentials in a separate private store.
Store the identity and routes in the user's configuration directory.
The local socket can stay in the temporary run directory.
Provide the registry directory through the operator context. This keeps the public host configuration compatible.
The typed name conflict maps to the Connect `already_exists` error.
The operator can send a default root request to the selected driver.
The driver resolves the root on the host that runs the sandbox.

The mesh bootstrap seed authenticates the shared bootstrap channel.
A device-bound invitation still needs proof of the device key.
A correct handshake can arrive from a different User Datagram Protocol (UDP) port.
Use the verified packet to update that peer's stored address.
A cookie reply does not authenticate its sender. Keep the stored address when the driver sends a cookie.
The first macOS fixture reads the socket before it receives the datagram.
The corrected fixture waits for the driver to read the datagram with a two-second limit.
[WireGuard endpoint issue](https://github.com/ewe-studios/ewe_platform/issues/115)

The old listener tries to delete its path after any failed connection.
Only a socket with a refused connection can be a stale listener.
An occupied path that holds a regular file remains in place.
Check the original socket identity before cleanup. A replacement file can occupy the same path.
[Listener issue](https://github.com/ewe-studios/ewe_platform/issues/1692)

Wrangler 4.168.0 supplies the module names, formats, bytes, bindings, and processor time limit.
The dry-run output omits Durable Object migrations.
With container rollout disabled, the dry run includes the container name and class.
Keep the migrations, routes, and secret references in the deployment plan.
The prepared runtime bundle excludes source map files.
Stage module data in local files with names that are independent of the logical module names.
Let the multipart reader process each chunk before it receives more data.
The project task creates a private stage for the verified modules. Release that stage when the task returns.
Wrangler requires a qualified registry reference in its container configuration.
Reuse the image reference parser to qualify a local Docker tag for the configuration.
Keep the original local tag when the Rust task deploys the image.
[Wrangler image reference issue](https://github.com/ewe-studios/ewe_platform/issues/1698)

Wrangler can include the provider's default Durable Object code update strategy in the artifact.
Cloudflare defers this update for up to 300 seconds by default.
The Rust deployer uses the same default. Check the artifact for the default and reject overrides.
[Cloudflare code update settings](https://developers.cloudflare.com/durable-objects/deployments/durable-objects-code-updates/)

A multipart upload sends named parts within one request. A delimiter separates the parts.
Module data can contain a fixed delimiter value. Generate a fresh value for each upload.
The direct Cloudflare upload methods use the context that the library caller supplies.
[Multipart delimiter issue](https://github.com/ewe-studios/ewe_platform/issues/1690)

## Worker class relocation

The Worker export names identify existing Durable Objects.
Keep the state keys and migration tags when class behavior moves to a library crate.
The sandbox-only plan uses the Worker build that excludes the agent dependency.
Stage the container record before the index claims its name.
The index checks and writes the name together. A failed claim prevents the container launch.

## Portable address reporting

Read the destination before each update. A lost acknowledgement can leave the remote address ahead of the saved state.
After restart, the reporter repairs the saved state from the destination. It does not repeat a completed update.
The gateway source reads one address from a configured Hypertext Transfer Protocol Secure (HTTPS) endpoint.
The local fixture proves that the reporter reads the response in fragments and handles the status before the body.
The standalone service claims the state file lock before discovery starts.
The HTTPS destination reads the current address with GET. A 404 response means the address is absent.
The destination uses PUT for an update. The reply must contain the same address before the reporter saves it.
The local tests use a fixture for both request methods and verify the bearer credential.
Strict Clippy reports `format_push_string` in the existing project template.
The combined test target also reports existing fixture style violations.
The service requires the explicit `gateway-https` source. The planned `router-wan` source still needs a confirmed router protocol.
The outside-network handshake remains unverified.

## Cloudflare address records

The nested response schema discards the record address and proxy mode during generation.
The provider overlay preserves those fields. A typed single-record update changes the address and proxy mode.
The existing general update still accepts all fields for other record formats.
Read by exact record name and address family. Refuse an update when more than one record matches.
The generated file check reserves the zones crate for generator output. Keep handwritten tests in the sandbox crate.
The batch API still emits an empty patch item. Track its correction separately.
[Batch record issue](https://github.com/ewe-studios/ewe_platform/issues/1695)

## Native device enrollment and reconnect

The existing mesh bootstrap uses a shared seed for each join, including a join after restart.
Its seed expiry applies to the mesh. It does not provide per-device invitation admission.
A paired device proves possession of its private key during the WireGuard handshake.
The host checks the encrypted confirmation before it records the device.
The device key and invitation secret serve different purposes.

A host with several peers cannot choose a tunnel by a saved network address after a peer moves.
The initial handshake contains a peer key. Later packets contain a tunnel receiver index.
The driver uses this information to select a tunnel. The tunnel authenticates each packet before it updates the endpoint.
The new regression fails on the prior driver when the authenticated client uses a new port with a second peer registered.
[Endpoint routing issue](https://github.com/ewe-studios/ewe_platform/issues/115)

## Dark Tower control-plane access

The name `dark-tower-ssh` is a shell function. A bare Secure Shell (SSH) lookup cannot resolve it.
The helper can forward a private Unix socket from the Mac to a temporary control plane on Dark Tower.
The first Docker trial creates the sandbox and removes it. Its `/bin/printf` command returns 125.
The retry uses the Alpine shell's built-in `printf`. It verifies the exact output and a clean stop.
The Docker daemon provides an independent check for removal of the test container.

## Direct control plane on the local network

The TCP listener requires a bearer credential. TLS encrypts the request and verifies the host certificate.
The host service uses a certificate authority created for this connection.
The certificate identifies the Dark Tower local area network (LAN) address.
The operator transfers trust data and the host credential through the administration connection.

The host registry stores only certificate blocks as trust data.
It refuses certificate files that include other private data.
The client uses the selected certificate authority without the default root set.
It disables redirects so the credential stays with the selected endpoint.
The service keeps its identity in a stable file outside the build and runtime directories.

## Issue invitations while the control plane runs

The invitation command needs the persisted signing identity.
Opening the running server's trust database in the issuing process caused an access error.
The issuer now reads the identity while the server retains its database connection.
The Linux check issues an invitation while the listener runs and verifies enrollment with a fresh client.

Strict OpenSSL verification rejects the original generated leaf certificate because it lacks the issuer key identifier.
The same root passes strict self-signature verification.
The replacement adds the issuer key identifier for new leaf certificates.
The upgrade keeps an existing valid leaf until it expires. [Certificate issue](https://github.com/ewe-studios/ewe_platform/issues/1705)

An overlong Docker socket path also caused a guest startup timeout.
The same client and listener complete the Docker lifecycle with a short state path.
[Docker path issue](https://github.com/ewe-studios/ewe_platform/issues/1706)

## Default storage and Unix socket length

A long state path can exceed the native Unix socket limit even when the state files are valid.
Keep the durable records under the configured root. Use a private short runtime directory when a socket path needs it.
The real Linux Docker check confirms that a long home path no longer prevents the guest from starting.
[Docker socket path issue](https://github.com/ewe-studios/ewe_platform/issues/1706)

The official v0.0.8 installer and the repository installer use different command options and executable names.
Keep release instructions pinned to the installer that provides those options.

## Listener address and advertised endpoint

A wildcard bind selects interfaces. The advertised endpoint names the server for certificate verification.
A specific advertised endpoint lets a managed wildcard listener bind while preserving its certificate identity.

## Enrollment command boundary

The boundary check rejects duration construction in the command adapter.
Keep seconds in the command arguments. Convert them in native enrollment.
The existing duration-based enrollment method serves both paths.

## Vault Transit workflow output

A short-reading pipeline can close before the shell writes all captured output.
The workflow now checks the captured string directly.
## Readiness on a WireGuard route

A user-space WireGuard stream has no operating-system socket descriptor.
The transport uses the route's readiness notification for TLS reads and writes.
The focused Linux suite passes the same saved-name operations over both authentication modes.

## Release assets and driver selection

The execution host must resolve a named image before it selects a driver.
A client can send `linux-build` before it has any local image.
The server resolves that name in its installed image store.
It selects a compatible driver or reports why the requested driver cannot run the image.

A release checksum verifies each archive before the installer changes the active tags.
The image store verifies the guest disk, and the kernel store checks the driver and architecture.
A staged catalog gives the release pipeline the same verification path before it publishes the assets.
A server with one configured driver rejects new sandboxes that request another driver.
The service keeps registered drivers available to restore their existing sandboxes.

### Build and verify the release catalog

An Arm64 hosted runner has no Kernel-based Virtual Machine (KVM) access.
The pinned Alpine recipe only changes image metadata. It can format the verified base on the host.
Recipes that change files or run programs still use the existing virtual machine build path.
The same metadata recipe succeeds with Docker as the only configured driver.

An operator that embeds the release tag can select a public catalog.
The package build needs that catalog before publication.
Use an untagged bootstrap operator to produce the artifacts.
The tagged boot test installs the catalog from staged files before the publisher uploads it.


## Unpack completion and kernel preflight

The unpack child can wait for input after every byte has been sent.
No process shows a write descriptor. The readiness selector can still hold a reference.
The parent now shuts down the write half of an unnamed Unix stream before it waits for the child.
The existing read and write readiness paths still park while the peer is busy.

Driver selection now checks an explicit kernel before it creates a sandbox record.
Docker refuses a custom kernel. Firecracker and libkrun use their existing kernel resolvers.
The automatic selection loop can try the next compatible driver when a required kernel is unavailable.

## Installer feature boundaries


The installer profile can run without the image store feature.
The release image preparation method must use the same feature limits as its caller.
The installer test sets the catalog field only when the build includes that field.
The local installer calls a separate macOS libkrun preparation function.


### Simulated stream keepalive

The first response frame can arrive before the guard schedules its first timer.
If both clocks move in that interval, the guard can first wait after the new time.
The test now observes the first guard deadline with the injected timer before it advances time.

### Package doctor selectors

- Clap prints descriptive possible values on separate lines.
  The old package assertion required a comma-separated list and failed after the option checks.
  Check the selected driver reports to keep release acceptance independent of help layout.

### Shared Rust release catalog

The sandbox transport build requires the Protocol Buffers compiler.
The shared catalog package keeps it outside the continuous integration task dependencies.
Logical names describe verified upstream versions. Archive files keep flat, release-specific names.

### Operator lint coverage

The strict operator profile checks deployment, enrollment, image, and private route code together.
The public deployment error still contains the outcome and the provider error.
The affected public functions document their large error value.
Image tests use the test context to make unique work directories.

### Windows archive paths

Shell tools on Windows can print different forms of the same absolute path.
Compare paths inside the extracted package and report errors from operator help.

### Registration before writing local state

The short command and explicit managed command use the same enrollment function.
Validate the invitation and its secure origin before the command opens its registry.
Check explicit bearer endpoints before reading the token file.

### Tagged Windows package verification

The Windows operator connects to a separate execution host.
The local catalog installer is available on Unix hosts with image support.
The packaging check must use the install options supported by its target platform.
[Failed Windows package job](https://github.com/ewe-studios/ewe_platform/actions/runs/48294412094/job/148278921372)

### Local control plane discovery and diagnostics

A network listener and the default Unix socket use separate bind paths.
A durable record lets the next command authenticate with a different local private key.
A stopped owner leaves a distinguishable stale record. A malformed record stops local resolution.
Existing enrollment state keeps its identity, trust, and certificate.
On Linux the preferred default route excludes unrelated bridges without relying on interface names.
Error variants give useful pre-guest diagnostics without copying remote error text or guest payloads.

An earlier guest rejects a new command option before it starts.
The launch uses an optional diagnostic environment field or kernel setting that the earlier guest can ignore.
The default launch keeps the existing guest settings.

### Cloudflare Create progress

The existing WebAssembly Create path collects stage events before it opens the response stream.
The Durable Object response already owns its transport work.
Drive container start in that request so that each progress event reaches the client when it occurs.
A shared executor can poll another request's input or output and violate Cloudflare's ownership rule.
[Durable Object request ownership issue](https://github.com/ewe-studios/ewe_platform/issues/1515)
A local TCP proxy confirmed that the client and upstream sockets close.
The local Durable Object did not report an abort with the experimental forwarded signal.
[Cloudflare disconnect cleanup issue](https://github.com/ewe-studios/ewe_platform/issues/1733)

### Native create progress and deadlines

The native control client used the unary reply limit while the host fetched two artifacts before sending headers.
On a cold cache it disconnected after five seconds, before the host made a guest record.
A heartbeat shows that the connection is live. It gives no proof that work advances.
The client tracks silence, advancing work, and the caller deadline separately.
The artifact driver sends the first bytes immediately. It limits later byte updates to four per second by default.
A cancelled download removes its own staging directory. A completed cache entry remains available.
[Cold Firecracker create](https://github.com/ewe-studios/ewe_platform/issues/1730)

## Remote workload transfer

Remote create sends a kernel path that the execution host resolves. Remote workload deploy must transfer client-owned bytes before guest boot.

### Windows registry files

The native file adapter returned Unsupported from offset operations on Windows.
The sandbox mapped the underlying errors to generic storage and credential errors.
Windows offset operations also move the operating system handle cursor.
The adapter keeps the virtual cursor independent of that operating system cursor.
Mode bits alone do not establish Windows privacy. Inspect the file access rule before using a credential.

### Linux sandbox feature check

The generated Firecracker application programming interface groups contribute to 57 named sandbox features.
The inherited unrestricted powerset cannot complete in the observed hosted job.
The declared profiles cover the operator, drivers, registry, installer, and guest.
The package keeps its existing macOS, Windows, and WebAssembly profiles.
[Failed Linux sandbox job](https://github.com/ewe-studios/ewe_platform/actions/runs/48294421613/job/148277405529)
The Windows native application programming interface default excludes native file tests.
The Windows matrix selects the native file feature explicitly.

### Hosted sandbox nested lock check

A metadata check without dependency resolution did not detect stale nested dependencies.
Run full locked Cargo metadata for every tracked nested lock.
The three updates preserve all existing dependency versions.
[Hosted Plan failure](https://github.com/ewe-studios/ewe_platform/actions/runs/48307088623/job/148329617061)

### Hosted sandbox boot check

The operator creates the persistent record store directory on first use.
The directory itself cannot identify a running sandbox or a leaked record.
Check the record entries and runtime directories before and after boot.
[Hosted boot job](https://github.com/ewe-studios/ewe_platform/actions/runs/48305847898/job/148336337305)

### Native filesystem path policy

User settings can name paths outside the current working directory.
A trusted entry point can open a filesystem with native path syntax.
A project, guest, or transfer receives a rooted filesystem instead.
The same directory handle keeps the path policy of the filesystem that opened it.

### Static Linux release guest

The packaged guest enables the command line and guest services without the control plane.
Gate the public host-client exports with the module that defines them.
Verify the release guest feature set separately from the operator feature set.

### Sandbox settings filesystem

Legacy path selection is a filesystem operation even when the returned value is a path.
The native entry point owns direct access to operating system paths.
Tests can supply memory storage to verify settings without reading files from the host.
The added native filesystem feature edges require three nested lock updates.

### Native metadata without following the final link

The scoped filesystem checks containment on the parent.
It inspects the final pathname without following a link.
A final pathname must contain one native path component.

### Managed credential directory checks

- Managed credential setup previously used two filesystem adapters for one directory.
- Opening a scoped VFS from the injected host VFS shares the existing offload pool.
- Check the credential directory before opening a file. Check the intermediate SSL directory to reject link traversal.
- Keep the private listener lease and diagnostic rotation in the remaining storage audit.

### Diagnostic append and rotation

- Keep the exclusive lock across the size check and write to prevent conflicting rotations.
- Rename the link entry at the previous log path. This leaves the link target unchanged.
- Unix checks ownership and mode on the opened file handle. It rejects links and special files.
- Windows creates new files with protected owner access. The existing file keeps its access settings.
- Keep the synchronous tracing writer at its existing input and output boundary.

### Limit the bytes read from a recipe

- A size check before opening the file leaves time for the file to grow.
- Apply the size cap to the read operation. Reject a regular file that exceeds the cap.
- Keep the native path representation so the recipe path can contain non-text bytes on Unix.

### Workload delivery staging

The host cannot read the client input path through its own virtual filesystem.
The host reads staged artifacts through its injected filesystem and checks their hashes before activation.
A rejected archive never reaches the driver or the running slave.
The slave needs an existing private directory before it applies an archive.
The native service keeps its injected filesystem from server startup through the request.
An unauthorized upload can affect the error of the next call through the same connection.
[Connection error after an unauthorized upload](https://github.com/ewe-studios/ewe_platform/issues/1741)
The guest stops a program when the caller drops its execution stream.
The deployment service retains the stream through readiness and until the sandbox stops.
The Firecracker driver takes the bound socket from the control plane. This removes a second bind.
The Python server sends an HTTP version 1.0 reply without a connection-close header.
The workload relay opens a fresh connection for each request.
[HTTP version 1.0 connection reuse](https://github.com/ewe-studios/ewe_platform/issues/1743)

### Feature 04 client transfer

An unqualified new name uses the local host when no saved route exists.
The client checks the actual kernel header before upload. This caught a bad byte literal in the first candidate.
The staged archive retains the expected size and digest for each guest member.
A memory filesystem fixture and a physical Firecracker boot test answer different questions.
The first checks file isolation and byte integrity. The second checks the installed driver and guest runtime.
A service address for a remote client requires an authenticated relay through the saved control plane.
The first Python directory upload sent 394 bytes. The client timed out while Firecracker started.
The workload activation receipt needs the configured activation window after the last request byte.
[Upload activation timeout](https://github.com/ewe-studios/ewe_platform/issues/1742)

### Record publication through the virtual filesystem

- Create the replacement in the record directory. Keep the previous record until the rename succeeds.
- Use injected randomness and exclusive creation for temporary record names.
- Bound record reads and writes. Reject symbolic links during list and remove only the named record entry.
- The record store owns sandbox lifecycle data. It keeps the existing record names and format.

### Publish a package with a workspace path dependency

- The hosted dry run failed because the inherited logging dependency specified only a local path.
- Cargo removes local paths from the packaged manifest. The dependency needs a published version.
- The registry lists version 0.0.4. The local logging crate has the same version.

### Protect the lease file and keep existing lock files

- Open the lock entry without following its final symbolic link.
- A legacy Unix lease can keep mode 0644. The owner must match, and only the owner can write.
- A new lease uses owner-only permissions or the Windows owner access list.
- Map a lock held by another writer to the existing busy result.

### Cloudflare timing fixture

- The hosted audit runs a distinct Cloudflare test feature profile.
- Check that the settle interval contains the timing tolerance before subtraction.

### Preserve the saved managed enrollment identity

- Open the trust directory under the VFS scope before checking for a legacy identity.
- Check the identity entry without following a symbolic link.
- Keep using the legacy record when it exists. This preserves the server certificate that enrolled clients already trust.

### Time the storage fault after reservation

- The Create response starts preparation when the client polls the stream.
- The old fixture blocked the first write before the initial reservation could complete.
- Apply the fault only to updates after the first record is present. This tests that Create completes without waiting for a later flush.

### Bound the native API feature matrix

- The hosted runner stopped Cargo Hack after it passed the five named Clippy profiles.
- The package powerset setting controls build, Clippy, and test expansion.
- Use explicit profiles to keep the supported paths within the runner limits.

### Preserve archive file boundaries

- Keep the staging tree private and its parent paths trusted.
- Reject absolute archive paths and traversal through links made by the archive.
- Open the final output entry without following a link. Check its type before truncation.
- Keep filesystem writes bounded by the archive chunk limit. Preserve native path bytes.

### Keep credential parsing bounded and preserve input paths

- Run synchronous file parsers on the native VFS input and output pool.
- Cap the bearer token line with the configured message limit. A pipe remains a valid input.
- Confine explicit TLS file reads to their selected parent directory.
- Run listener usage tests in real child processes with separate configuration roots.

### Default kernel during directory deployment

The staged release catalog and the pinned default kernel use separate cache entries.
The cold directory deployment reaches artifact preparation after the complete upload.
The same deployment passes after the isolated host receives the verified default kernel entry.
An explicit prebuilt kernel can boot from its transferred bundle.
[Cold default-kernel timeout](https://github.com/ewe-studios/ewe_platform/issues/1753)
### Preserve staged download cleanup

- Close the download file before committing or removing its staging path.
- The creation result owns cleanup. A queued write holds that ownership until its file closes.
- Write one network chunk at a time. Keep the existing digest and size checks before publication.
- Publish a complete entry with one rename. Another complete entry can win the same cache location.
- The physical image test contexts must hold the filesystem used during settings discovery.
- Retain the test manager until each guest stops. Its drop policy stops all controlled guests.

### Keep image leases on the existing file

- A guest disk lease must lock the existing regular file. Creating or replacing a path could lock a different file.
- Try a copy-on-write clone first. Copy sparse ranges when a clone fails. Fall back to a sequential copy.

### Native driver file access

The same file handle holds the writable guest disk lock until the sandbox stops.
A private lock-file operation cannot replace the lock on the guest disk.
Docker reads the size and tar bytes from the same open file.
The launch guard must own the Firecracker run directory before preparation starts to write files.
The Linux Kernel-based Virtual Machine (KVM) probe opens a character device.
The driver resolves the device through its injected filesystem before it uses the operating system call.
[Sandbox filesystem boundary](https://github.com/ewe-studios/ewe_platform/issues/1739)

### Keep archive and diagnostic file operations asynchronous

- Decode one archive operation on the background pool. Wait for its acknowledgement before decoding the next operation.
- Await each filesystem operation on the caller. Keep the staging directory alive until its file handles close.
- Hold the diagnostic file lease through each append or rotation. A canceled request does not cancel an append already in progress.
- Test the route counts and request stream roles together when the control service changes.

### Read native slave configuration after the runtime starts

- The process entry makes the native filesystem after it blocks child signals.
- Read named credentials and guest service manifests before listeners accept calls.
- Keep the run directory through startup. The staged directory cleans up after a failed or canceled start.

### Streamed activation with an empty kernel cache

The Firecracker boot timer started before the cold default-kernel download.
Moving kernel resolution before boot exposed the 60-second wait for the upload reply.
A diagnostic client with a longer wait finished the transfer with the preflight fix.
The production path separates verification from activation and reports work through a response stream.
The transport supports request streaming and response streaming in separate calls.
A receipt belongs to the authenticated credential, which can open a new connection.
Progress resets the download inactivity timer only when the byte count increases.
Heartbeats show that the host can still reply during preparation.
The explicit total deadline also applies while download bytes advance.
A slow package build can leave the preflight connection idle until the host closes it.
Open a new connection before upload. Reject a change in the verified host identity.
[Connection after slow packaging](https://github.com/ewe-studios/ewe_platform/issues/1757)
The native macOS baseline at `2d10b99a0` completes the small project.
The large guest reaches 28,850,034 packed bytes, then its preflight connection closes.
The signed `44d2e96ee` client sends the same guest with a fresh authenticated connection.
It confirms the repair with a physical boot, authenticated fetch, and cleanup.
The first native package run uses a warm cache. The second starts without a cached default kernel.
Both the native client and the Linux container receive progress across a cold kernel download.
[Signed Apple Silicon package](https://github.com/ewe-studios/ewe_platform/actions/runs/48351773132/artifacts/16312461958)
The program switch keeps a host task until it completes cleanup.
If the caller disconnects before readiness, the task stops the candidate and restores the previous program.
[Cold kernel timeout](https://github.com/ewe-studios/ewe_platform/issues/1753)

### Selected guest authority

A physical virtual machine and its public sandbox name have different lifetimes.
The existing Firecracker launch policy does not preserve its process after the host exits.
Recovery verifies the stored disk and kernel before it starts a new process from the selected generation.
The host records the current generation and its prior identifiers under a private write lease.
A digest of each exact name keeps case-distinct names apart on case-insensitive file systems.
The manager holds a name reservation until it publishes the verified candidate.
The client can use the prior saved identifier to recover after a lost result.
A completed retry requires the same approved host identity and the exact saved name.
[Same-name guest replacement](https://github.com/ewe-studios/ewe_platform/issues/1747)

### Keep the upload filesystem independent of driver paths

The server keeps verified uploads in the supplied asynchronous filesystem until the receipt is used.
A typed activation operation owns those files without adding a second filesystem interface.
An incomplete request is removed before any native guest materialization.
A bounded copy checks each guest member again before the driver receives its native path.
The copy task retains both stage directories until every submitted write ends.
Dropping the activation response cancels further copying and leaves cleanup with the copy task.
[Sandbox filesystem boundary](https://github.com/ewe-studios/ewe_platform/issues/1739)

### Native paths and publication recovery

Directory listing preserves native file names and returns paths in the caller's namespace.
Metadata inspection can keep the final link while modification time follows it within the filesystem scope.
A failed publication rollback can retain its guarded stage so the prior file remains available for recovery.

### Native probe fixture writers

The Windows audit found a direct filesystem write in the shared fake process spawner.
The integration fixture can own the native write and pass its output callback to the spawner.
The existing source check still covers shared modules.

### Kernel and portable output publication

A publication job keeps the output locks and staging directories alive until commit or rollback completes.
If rollback fails, the stage retains the prior output for recovery.
The slave initial file system streams the executable into the archive with a bounded buffer.
The archive digest checks detect a source change during publication.

### Private installer staging

The installer retains the existing tools lock and stages each operation in a private directory.
A failed checksum or symbolic link leaves the previous executable in place.
The verified file keeps owner-only execute permissions when it replaces the old file.

### Native image staging

File enumeration keeps native path bytes.
Sandboxfile ADD verifies the canonical build boundary and keeps source paths in the injected filesystem namespace.
The filesystem pool reads one decoder chunk at a time so archive imports can keep backpressure.
Image cleanup recognizes generated work names and preserves unrelated files.
[Sandbox filesystem boundary](https://github.com/ewe-studios/ewe_platform/issues/1739)

### Durable Object record compatibility

The Foundation DB blob interface keeps object-safe access to the existing byte records.
The storage fixture keeps a populated record when an update fails and returns an empty list for a missing record.
The retired-driver fixture retains its exact record bytes.
The Worker index still uses its existing ordered storage query.
The local runtime still skips the internal index test's container section under issue #1526.

### Cloudflare Create expiry

The direct workerd connection receives an abort event.
The local Wrangler proxy leaves the container active with the signal bridge alone.
The Durable Object idle alarm previously cleared itself when Create had no durable sandbox record.
The pending Create record gives that alarm ownership of the temporary container across object restart.
The alarm checks for a committed sandbox record before it destroys an expired pending container.
[Cloudflare disconnect cleanup](https://github.com/ewe-studios/ewe_platform/issues/1733)

### Short socket folders and test fixtures

Private short socket folders retain the existing owner and mode checks.
A configured symbolic link to the host registry still opens the selected registry.
An invalid invitation still fails before the registry is created.
The libkrun fixture verifies the short socket, simulated exit, and run directory cleanup.

### Native runner file preparation

The runner reads its input before it calls the native library on the original process thread.
The library holds one contiguous guest executable buffer until the guest exits.
The runner still accepts the same positional configuration path.
The test reports a malformed configuration through the established usage exit code.

### Isolate image acceptance fixtures

The failed oversized import left no image, but the fixture listed other images from the operator cache.
A private image store lets it prove that the failed import publishes nothing.
Docker export rewrites the spelling of the mount table link.
The comparison keeps all file hashes and attributes, and checks the equivalent link target.
The sparse-image test started a second runtime around the shared integration runtime. The test now uses the shared runtime.

### Use names supported by the test filesystem

The hosted Apple File System (APFS) returned an illegal byte sequence error while creating two test fixtures.
The Mac uses a non-ASCII Unicode name. Linux still verifies invalid byte preservation.

### Control filesystem helpers need a control build

The Windows build omitted a driver helper needed for slave registration.
The Unix image store and named slave also use helpers when the build has no guest driver.

### Keep the transport message format

The combined filesystem and inter-process communication profile covers the daemon dispatcher and transport tests.
Checked timestamp conversion prevents truncation. The message keeps its existing flag fields.

### Group small reads into bounded unpack requests

The previous import sent each Docker read as a separate remote procedure call. The old proof still transferred data at 250 seconds.
The sender now fills one configured chunk, preserves offsets, and flushes the last partial chunk.
The proof watchdog stopped the old test. The worker removed the confirmed test container and its private work image.

### Keep diagnostic writes out of the frame loop

The frame loop hands off at most one pending snapshot and continues forwarding frames.
Exit, forced stop, and failed launch wait for the final diagnostic write before directory removal.
Tests verified the final snapshot, rejected a link at the log path, and preserved its target.

### Keep fixture dependencies and errors explicit

Image listing, Docker, and nested driver tests need the same injected filesystem as the operator.
The provider wait can report a typed input/output (I/O) error before the slave becomes ready.
TLS file and parser failures report a fixed usage message. It omits credential paths and contents.

## WireGuard invitation and device state

The invitation admits a device once. The running host then uses its saved peer keys.
Replace the authorized peer set without changing any bootstrap seed.
Check the packet source and destination against the peer addresses in this mode.
The device can use a new User Datagram Protocol (UDP) port after it restarts.

## Reuse of an overlay connection address

A restarted stack reused its first TCP port while the host kept the previous connection.
The second seeded client timed out before it could open another overlay stream.
Derive the first port and sequence state from injected randomness.
Keep the same test seeds to replay the check.

## Separate WireGuard enrollment and management

The direct listener serves enrollment and authorized peer binding.
An enrolled device reaches management through the overlay.
The client certificate must match the peer assigned to the overlay address.
Process restart keeps the saved host and device keys.
Invitation expiration prevents enrollment. Device revocation prevents management.

### Child process log boundary

The process launcher needs a native output descriptor to pass to the child.
The native file system opens that descriptor with append mode.
The launcher preserves the caller's current directory for relative log paths.

### Guest name server file verification

The default network mode has no guest name server configuration.
Docker provides its own resolver file in the simple container fixture.
The Firecracker test selects host networking and reads the guest file.
The observed address belongs to the host-managed DNS proxy.

### Shared WireGuard device names

Each client selects its own host alias. Two clients can select the same name and have different keys.
The host uses the public peer key as the unique revocation selector.
The stored certificate binding and the client's saved routes keep their existing formats.

### Native and container WireGuard verification

The LAN control path succeeded from the native Apple Silicon executable.
The Linux operator in a Mac container had intermittent bootstrap and initial tunnel probe failures.
An instrumented attempt verified peer installation, WireGuard authentication, overlay TCP, certificate authentication, and the probe.
Another instrumented attempt stopped before peer binding. The cause of the container failures remains open.
The outside-network check requires a reachable UDP listener through the router and a client on a separate network.
The native post-expiry request timed out on one stock attempt. Its first failing stage remains unproven.

## Local image exports stay out of ordinary program uploads

The old archive includes the generated disk even when it sends only a program.
A sparse local disk grows during unpack and the second activation can exhaust guest storage.
The physical Python preview sends 17,660,342 bytes before the repair.
An upload without the output sends 412 bytes and succeeds twice.
The repaired physical test keeps the project and its output together and sends 549 bytes.
The larger fixed archive includes a deliberate application file in the output directory.

An empty exporter lock identifies files from a partial export.
Without a lock, only the consistent disk, build record, and checksum identify a copied export.
An isolated file with a generated-looking name can be an authored input.
Do not remove the whole directory from the archive.

### Router WAN protocol

A bounded NAT-PMP address request on Tower returned a public IPv4 address.
The gateway received no mapping operations.
The protocol does not supply IPv6. Use the configured HTTPS source when NAT-PMP is unavailable.

## Build a Python release image without hardware virtualization

The release worker can apply verified Open Container Initiative (OCI) layers without running a guest.
The pinned recipe applies layer contents and changes command metadata.
A recipe with a RUN instruction still needs a guest.
The existing layer reader applies whiteouts, permissions, and links.
The formatter creates the disk from the staged files.
The result records the platform manifest identity and the emitted disk checksum.

The AMD64 package proof uses the user namespace build on Tower.
The Arm64 recipe proof uses a native Linux container with the exact cross-built operator.
The nested Arm64 host gets a local network lease, but external Transport Layer Security (TLS) requests time out.
It uses the checked upstream Firecracker executable and staged archives for the physical test.
The operator checks the executable against the source pin before it installs the guest assets.
The named test verifies stop and an empty authenticated list.

### Windows access control entry bounds

The Windows access control list (ACL) reports the bytes in use.
Check the entry and its security identifier (SID) within those bytes before calling the Windows SID function.
The macOS cross-build lacks Windows system headers for a native dependency. Use the hosted Windows test for runtime evidence.

### Child process handoff

The launch thread must remain alive because Linux ties the parent-death signal to the thread that starts the child.
Open child output before sending the launch request.
Keep ownership until the caller claims the child. A canceled delivery then stops and reaps the child.

### Address reporter package boundary

The package checks the operator command list after extraction.
The installed command and the standalone program use the same reporter startup.
A completed secure connection only proves the transport. Check the destination acknowledgement and saved state for delivery.
The client resolves the saved WireGuard hostname on each connection.
The saved peer and secure control identity remain in effect when the resolver returns another address.

Close the guest command input when the fixture supplies commands to its shell over standard input.
The regression confirms the changed address, rejection, restoration, and sandbox cleanup.

### Windows private-file reopening

New Windows files applied and verified an owner-only access control list (ACL).
The existing-file path checked the type and reparse attribute but omitted the ACL check.
Verify the ACL on the same open handle used for later file operations.

### Guest archive boundaries

The archive receives a streaming reader after the caller selects the guest root.
Use the rooted native virtual file system (VFS) for ordinary files, links, and whiteout removals.
The Linux kernel still owns special nodes, file ownership, timestamps, and extended attributes.

### Early guest mount execution

Process identifier 1 (PID 1) mounts the guest file systems before the global executor starts.
The synchronous mount callbacks drive file work through a scoped executor.
Opening the mount path preserves existing directory modes and resolver contents.

The host reads the Linux route table and the guest reads its kernel command line.
The Firecracker and network probes open kernel device nodes.
The Unix listener checks its socket inode before cleanup. These operations use native kernel interfaces.

| Source at the start of this closeout | File operation and boundary |
| --- | --- |
| `cli/slave.rs` | Read the Linux kernel command line during guest startup. This is a kernel pseudo-file. |
| `native/driver_files.rs` | Resolve device paths through the native VFS. Open KVM and network devices through their kernel descriptors. |
| `native/images/build/steps.rs` | Read ordinary image source metadata through the injected native VFS. The returned native metadata supplies mode bits. |
| `native/serve.rs` | Read Linux routes and manage the Unix socket inode. The socket uses mode 0600 and guarded unlink. Compare type, device, and inode before removal. |
| `native/slave/mod.rs` | Create ordinary mount paths through the native VFS. Call the kernel to mount the file systems. |
| `native/slave/pid1.rs` | Read the Linux kernel command line before the guest runtime starts. |
| `native/slave/root.rs` | Create or keep the ordinary resolver file through the native VFS. |
| `native/slave/serve.rs` | Release the Unix socket path when the guest stops. Track the guest replacement check in [#1798](https://github.com/ewe-studios/ewe_platform/issues/1798). |
| `native/unpack.rs` | Apply ordinary archive entries through the native VFS. Apply special nodes and Linux metadata through kernel calls. |

### Confirm named routing through the installed command

The two-host output alone cannot prove that an ambiguous command had no effect.
The fixture checks a guest marker on each host after the ambiguous command.
Different saved replies also prove which sandbox handled each qualified request.

### Guest Unix socket shutdown

A moved listener still accepts a shutdown request through its new path.
Use that request to verify that cleanup preserves the entry at the original path.
The socket type, device, and inode must match before the process removes the entry.

## Cloudflare native program delivery

An ordinary Exec stream owns the guest process group. Dropping it stops the program.
Workload startup drains bounded execution events in the guest and keeps existing process accounting.
The execution host stops that process with the guest.
Cloudflare represents a successful HEAD response with an empty body.
The adapter returns its status and headers with an empty stream.
A later fetch reads the Python service response in a separate authenticated request.
Durable Object batch insertion needs a JavaScript object with enumerable keys.
A JavaScript Map can yield a successful empty batch. The index now writes both changed entries atomically.

### Separate Mac startup and WireGuard transport time

An independent Mac curl client failed its TLS handshake while the Python TLS check passed.
Use the signed operator and the verified peer identity for the product verdict.
The first 45-second harness stopped before enrollment returned. A longer replay completed enrollment.
A stopped client process cannot establish that the transport failed.

A warm help command only loads the executable and parses arguments.
It does not measure registry, certificate, or peer setup.
Compare fresh name probes before and after equal idle intervals to separate the invitation age from launch delay.
[Issue #1794](https://github.com/ewe-studios/ewe_platform/issues/1794) remains open.
The stock Create client can miss terminal progress after the server creates a guest.
Compare the server result and a fresh authenticated List before retrying Create.

### Preserve the installed operator name in the Mac fixture

The packaged `ewe_sandbox` path links to `agent_sandbox`.
The fixture followed that link before starting the process.
The compatibility command then required an explicit connection.
Preserve the installed command name when starting the process.
The corrected fixture verifies the saved route before name-only Exec and Stop.

A two-peer Linux fixture moved Create onto the overlay before Lookup.
Both managed mutual Transport Layer Security and explicit bearer credentials returned terminal Create results.
An earlier run reproduced issue #1808 on the physical Mac and Tower path.
The December 12 stock replay completed four local and four saved-route calls with the same final events.
The stock Docker launcher expects the combined operator's `slave` subcommand.
The separate guest executable in run 48435304479 does not accept that subcommand.
Use the matching combined Linux operator inside the Ubuntu test image to compare Create event delivery.

## Verify Cloudflare program compatibility before upload

A program recipe that names Alpine does not declare that it needs Python.
A prepared runtime declares its base reference and the executable names that its image supplies.
The client reads the recipe before packaging. The project checks the requirements before staging.
The receiver checks the claim before reading artifact chunks.
Activation checks that the uploaded Sandboxfile matches the claim.
The existing reference parser accepts an image digest without a tag.
Use that form in both the provisioning manifest and the program recipe.

## Count the guest startup procedure in the contract

StartWorkloadProgram adds one unary method to the guest route table.
Verify the route table and the separate request streaming list when a method changes.
A method that starts a durable program receives a bounded unary request.

### Use native path operations in the existing synchronous boundary

Guest process identifier 1 prepares mount entries before the global executor starts.
The archive worker applies tar entries in order and reads each file in bounded blocks.
These paths need native path bytes and link checks.
The Foundation synchronous adapter can call the same checked operations as the asynchronous file system.
An archive whiteout removes a child whose native name is not valid UTF-8.
The source guard still rejects future drives.

### Concurrent firmware trace output (#1822)

A shared `strace -f` output file may split one system call across unfinished and resumed lines.
The path appeared on the unfinished line, and the file descriptor appeared on the resumed line.
A regular expression that needs both fields on one line missed successful library loads.
Separate trace files retain both fields on one line.
The guest architecture, completion marker, exit code and runtime directory checks still run.

### Native WireGuard byte-count trace

The successful replay paired an instrumented Mac with each of two Tower builds.
The trace logged overlay data, the Hypertext Transfer Protocol (HTTP) body, decoder frame lengths, and Create event polls.
In the first Create of each run, the final decoded payload was 318 bytes.
The next-event poll returned ready after that frame.
The trace kept timestamps and byte counts. It did not record encrypted payloads, keys, or invitations.

The stock List failure occurred before Create, after about two minutes without a client connection.
The comparison also completed stock List after invitation expiry.
An expired invitation cannot alone account for the observed delay.
A separate earlier stock Create stopped after its 30-second idle limit despite the server flushing its terminal frame.
The successful traces do not locate the loss in that earlier run.

### Custom connector deadline

The standard Hypertext Transfer Protocol (HTTP) path already bounds connection setup.
The custom connector path sent no timeout, which let the Rustls handshake wait without a deadline.
The regression records the exact value and uses a silent local peer to exercise the handshake.
This setup bug cannot explain a Create response that already delivered progress over an authenticated connection.

### Saved connection startup observations

Most of the successful stock List time elapsed before Tower received the handshake initiation.
The failed stock List lacks a corresponding stage trace.
These results do not locate its deadline in the overlay, Transport Layer Security (TLS), Probe, or List.
The terminal Create failure has a different known boundary, after the server flush and before the Mac receives the final event.

### Project Worker address activation

An explicit route in the generated provider API requires an existing DNS zone.
The account `workers.dev` address uses a different provider operation.
The publication authority selects that operation and checks the account subdomain before module upload.
It checks that the resulting address remains inside the registered project scope.

### Exact catalog bytes and native preset disks

The installer hashes the bytes it parses. A separate check and read can observe different file contents.
The release installer publishes the catalog and applicable image and kernel names together.
A Firecracker preset points to the same kernel archive and checksum as the installed release kernel.
The offline Arm64 image build needs an explicit kernel name before its file-copy operation probes a guest.
A verified artifact boot checks architecture and command execution. It does not check the ordinary preset or service route.

### Offsite WireGuard enrollment prerequisite

The gateway grants and removes short UDP leases for the isolated Tower listener.
A mapping response confirms the router state. An outside client must still prove packet delivery and an authenticated request.

A fresh client requests its certificate and binds its public key through the signed invitation's Hypertext Transfer Protocol Secure (HTTPS) origin.
The client opens the WireGuard tunnel before it saves the verified registration.
A new offsite runner therefore needs a private route to the enrollment listener and a secure one-time invitation channel.
After enrollment, the runner can discard that route and verify a saved list over the exposed UDP port only.
This check can use a disposable runner identity. A separate check covers a Mac that changes networks.

### Feature 05 hosted authority and cleanup

The configured Wrangler OAuth profile can read the account's Worker subdomain.
The authority reuses that credential for the generated provider operations.
A project principal and policy scope restrict each candidate name.
The two hosted requests return separate expected bodies.
A provider read of each removed candidate returns HTTP 404.
The credential input is private and the test unlinks it before publication.

### Feature 06 native relay and credential checks

The agent ingress in this preset uses clear-text Hypertext Transfer Protocol version 2 (HTTP/2).
The control plane uses the existing HTTP/2 transport for that private connection.
The public client uses the authenticated control-plane route.
Docker publishes the guest port on a host loopback address selected by the engine.
The return route keeps that address private.
Firecracker preserves its existing public-only external network policy.
The test model provider therefore uses a disposable HTTPS Worker for Firecracker.
The owner-only secret read does not create a missing file.
The model reference is bound to its declared provider and destination.

The separate delayed shutdown observation is tracked in [issue #1838](https://github.com/ewe-studios/ewe_platform/issues/1838).

### Test the saved route before network travel

The Mac could reach the private issuer but Tower received no packets from the initial public address route.
The observed timeout establishes a local public-route failure on that fixture.
It does not show whether a remote client can reach the public port.

The isolated fallback enrolled through the LAN and kept the verified certificate authority and identity.
Only its UDP destination changed. A normal LAN-only literal address does not follow the client outside.
For a later test, release the mapping before the final lifetime ends to obtain a deletion acknowledgement.

### Hosted sandbox output and fixture checks

The Vault integration test passed before the workflow error. With
`pipefail`, a test log larger than the pipe buffer can fail the guard after
`grep -q` finds the expected text and closes the pipe. Shell patterns
check the complete output without a pipe. The repaired guard requires
both the named test and the one-pass summary.
[Vault job](https://github.com/ewe-studios/ewe_platform/actions/runs/48505918859/job/149011810439)

The Cloudflare stream-limit job compiles the full integration test binary.
Two ordinary program fixtures lacked the new preset field. They select no
preset explicitly. The exact stream-limit test now compiles and passes.
[Cloudflare job](https://github.com/ewe-studios/ewe_platform/actions/runs/48505918859/job/149011810846)

### Publication authority endpoint paths

A URL parser adds a slash to an HTTPS origin. The publication remote
procedure call (RPC) client adds its own slash before each procedure name.
The original request reached the native authority with two adjacent slashes.
It returned HTTP 404 before upload. The client now removes the endpoint's
trailing slash. The product Worker then reaches the authorized procedure.

A successful cleanup response does not prove removal if the publication
and cleanup operations overlap. The provider still listed the candidate
after the caller timed out and the authority returned cleanup success.
The provider returned HTTP 404 after a separate removal request.

### Inherited writable image locks

A forked child inherits the open file description that owns an exclusive lock.
A close-on-exec flag closes the file at exec and leaves the pre-exec interval exposed.
A direct Rust test held the child alive and reproduced contention after closing the parent file.
An explicit unlock released the same lock before the child exited.

The macOS fork test does not compile the Linux Firecracker plan.
The Linux sandbox test compiles that plan and needs the lock guard's debug implementation.
The provider profile compiles two explicit driver matches outside the ordinary release package.
Checking the profile caught the missing Cloudflare Worker case.

### Separate host suspend from offsite packet delivery

The first phone-hotspot attempt overlapped a Tower suspend. A second attempt kept Tower awake and showed the same request timeout.
The second trace showed that the operator's WireGuard socket received no packets during that request.
This measures delivery to the listening socket. It does not identify where packets stopped before that socket.
A router lease and matching outside IPv4 addresses do not prove inbound packet delivery.

### Separate endpoint inventory from authentication

The previous launcher only published discovery for managed enrollment through `--address`.
A verified legacy HTTPS endpoint could therefore work through a named registration but fail for bare List.
The new private record lists management sockets and authorities without copying credentials.
A local certificate and an already authorized bearer profile keep their own verification paths.
The server reserves discovery before it restores guests. A second instance cannot overwrite the active record.

### Verify the ordinary service through a fresh process

A valid registered bearer profile proves that the prior TLS service accepts authorized requests.
The previous bare List failed because the service had no private socket and published no local discovery record.
The upgrade opens the private socket and keeps the established bearer path.
Read the successful bare command from the user's normal interactive shell to verify command lookup and discovery together.

### Cloudflare port readiness

The failing container answered its slave Info call on port 1024.
The Worker did not reach its port fetch.
The request-owned HTTP transport used the asynchronous send method.
The sandbox port client only supported the exchange task, so each readiness probe returned an error before sending bytes.

The generic transport now shares the response split for a fixed request body.
The sandbox adapter supplies the existing port operation on the caller's task.
Ordinary web fetch keeps the same response handling.
The four unrelated ConnectRPC WebAssembly lint findings match the baseline and remain tracked in issue #1832.

### Windows named pipe access

Windows Server 2025 build `10.0.26100.0` allowed the owner to exchange bytes through a protected local pipe.
A second local account received access denied. A competing first-instance bind also received access denied.
The native probe confirmed the expected server process and removed its temporary account.
These results apply to the operating system interface.
The product still needs an authenticated stream adapter and installed-operator acceptance.
[Native Windows test job](https://github.com/ewe-studios/ewe_platform/actions/runs/48533473920/job/149110755250)

### Sandbox runtime profile verification

The runtime has one field when the operator transport features are absent.
An explicit initializer under the field's feature condition avoids a redundant default update in these builds.

### Separate packet delivery from peer authentication

The successful local control shows that the interface capture can detect WireGuard handshake datagrams.
The offsite capture has no inbound packet to correlate with the failed List.
There was no client-side capture, so the test does not locate the loss between the Mac and Dark Tower's interface.
The gateway mapping request has no field for a remote source address.
The production receiver selects the enrolled peer by its static key and updates the endpoint after an authenticated packet.
The earlier Tower test matched two independent public address observations to the gateway reply.
This hotspot trial compared the saved route to its gateway reply and used an independent observer to confirm the Mac changed networks.
A later read-only Tower check matched both observers again. It cannot establish the address at the time of the hotspot test.

### Read the route for the exact destination

The default network interface remained Wi-Fi after the switch to the phone hotspot.
The route to the Tower public address used a virtual network interface instead.
A capture on the Wi-Fi interface could miss WireGuard datagrams that enter this interface first.
The virtual interface capture proves packet submission to the existing tunnel. Physical transmission beyond that interface remains unverified.
The Tower network interface saw no corresponding packet, so this test does not exercise WireGuard peer roaming at the host.
The result does not distinguish tunnel egress, upstream transit, and gateway handling.

### Worker publication lifetime after disconnect

A cancelled publication request could drop a provider write that had already begun.
A cleanup request could then reach the provider before the write completed.
The provider could create the candidate after cleanup reported success.

The authority now owns the verified modules and the provider write.
The publication request waits for a result. Cleanup waits for the receipt's operation.
Distinct script names establish scope.
An overlapping upload test checks that a second receipt can complete while the first receipt waits.
The fixture tracks live provider candidates separately from the expected requests.
Repeated cleanup must neither issue a new delete nor leave a candidate in that inventory.
The Durable Object serializes expiry with activation so the alarm cannot remove a selected candidate.
The native regression controls the provider response with two signals and does not require account credentials.

### Windows private management endpoint

The private pipe name is scoped to one Windows account and settings directory.
The client checks that discovery names its locally derived pipe before it opens a connection.
The pipe transport checks the serving account. The management probe also checks the recorded host identity.
A stale discovery record cannot authorize another process or select a different transport.

### Compare publication dispatch and provider latency

The authority returned successful preflight responses in seven and five milliseconds.
The streamed Publish did not reach the authority until ten seconds after the second preflight.
The fixed-body Cleanup arrived at the same moment. Provider turnaround was under one second.
The evidence locates the first delay before authority request handling.
The Workerd streaming transport needs an independent repair and a typed request-stream regression.

### Port source ownership in the native profile

The port constructor cloned the source for its client and stored the original in a WebAssembly-only field.
Linux dropped the original without consuming it, which failed strict lint.
The client now consumes the original. Only WebAssembly clones the source.
The transport tests cover streaming responses, typed errors, unsupported request streaming, and timeouts.

### Verify Windows local management with two accounts

The test grants a client access to a pipe owned by the other account.
The connected-handle owner check rejects that pipe before request data is sent.
The native stream also cancels pending operations and releases the name for a new listener.
The copied operator exercises discovery, a competing start, and restart in a separate settings directory.
[Native Windows test job](https://github.com/ewe-studios/ewe_platform/actions/runs/48552676618/job/149178674883)

### Controlled provider replies in publication tests

The Windows audit observed a deadline during the scripted publication.
The paused-write fixture received a delete before its expected provider query.
The earlier Linux assertion did not distinguish this fixture failure from an out-of-order cleanup.

The fixture now verifies generated request paths and streamed module bytes directly.
It controls the provider response before the test cancels the authority caller.
A separate real HTTP connection still verifies caller authentication and successful route activation.

### Run both stream directions in the active Worker request

The old stream scheduled its Fetch and protocol tasks outside the active Worker request.
The authority received Publish only when the deadline woke those tasks.
Driving each direction from the call delivers the request before the deadline.
The request body stays bounded, and the native regression verifies that a deadline drops the input stream.

The native strict lint passes. The WebAssembly build and live Workerd check pass.
The baseline and candidate report the same four pre-existing diagnostics under strict WebAssembly lint.
A client transport deadline and a Durable Object selection are separate events.
A delayed authority response can still change the selected Worker after the caller leaves.

### Check the activation deadline before selecting a replacement

The Worker request can stop waiting while the Durable Object still waits for the publication authority.
Passing the original abort signal alone did not prevent late selection in the Workerd replay.
The Durable Object also checks its remote procedure call deadline after publication settles and before it changes selection.

### Confirm the public route from the native authority

Cloudflare can return status 404 before a deployed route serves requests.
The removed candidate returned the exact plain-text error 1042 and a Cloudflare ray identifier.
It returned no error type header.

A request between Workers on the same zone can also report error 1042.
The native authority checks from outside the Worker runtime to avoid that result.
It matches the routing diagnostic and allows an ordinary application status 404.
It caps the error-body read and follows no redirects.

The Rust fixture must use the Cloudflare deployer's package version in its source recipe.
A build dependency has a separate version in the same manifest.
The source snapshot check rejects a recipe that selects that different version.

[Cloudflare Worker errors](https://developers.cloudflare.com/workers/observability/errors/) · [Cloudflare diagnostic headers](https://developers.cloudflare.com/support/troubleshooting/http-status-codes/cloudflare-error-headers/)
It cleans only the candidate associated with the interrupted receipt.
A receipt that already completed selection remains available for retry.
[#1880](https://github.com/ewe-studios/ewe_platform/issues/1880)

## Check an unsupported command on its native host

A successful image-list test on Windows verifies the explicit unsupported-platform result.
The test uses the same operator command as on hosts with image support.
The Windows operator still supports local management through its protected pipe.
[Native Windows log](https://github.com/ewe-studios/ewe_platform/actions/runs/48562511184/job/149227150132)

### Verify the model separately from preset placement

The first Workers AI model returned code 5028 because it was deprecated.
The replacement model streams actual text through the hosted binding and the native saved route.
The test checks the typed terminal frame and nonempty text instead of asserting fixed mock fragments.
The native test separates the client, control, ingress, and model credential scopes.
The hosted model receipt proves native preset inference. The Cloudflare named preset now deploys through the project task and serves the model; see the live pass in [progress](progress.md#live-cloudflare-named-preset-on-master-3f39418f3-2026-12-12).

The Arm64 package refuses a copy of its binary outside the product package.
It also rejects a package under a world-writable parent directory.
Use the complete package under a private mount in the disposable Linux host.
The installer verifies the pinned Firecracker binary in its managed cache before it attempts an external download.
The operator's configured executable can pass the driver probe while the installer still needs that managed binary.
The virtual Linux host times out to GitHub and to the hosted model endpoint over Hypertext Transfer Protocol Secure (HTTPS).
The arm64 guest route still returns local capabilities. Record its transport timeout at ChatStream separately.

### A short local socket path needs its state directory

A fresh configuration can have a valid socket path and no state directory.
The default listener binds before the manager creates that directory.
A long checkout uses a private temporary run directory. That path already exists when binding starts.
Use a fresh short path in the tampered-record fixture to exercise the ordinary state directory.
Create the implicit socket parent at server startup. Preserve the client discovery behavior and caller-supplied socket paths.

### Closing a lock descriptor may leave a forked copy open

A child can inherit an open file description until it executes its own program.
Closing the parent's copy cannot release the lock while that child retains its copy.
The owned guard unlocks explicitly before it closes its file handle.
The regression holds the child alive until after the parent tries to acquire the lock again.

### A Managed OAuth grant belongs to one Access resource

The protected endpoint gives clients the resource metadata address.
Discovery verifies the resource and the Access team before it registers a public client.
A callback carries a one-use code and state.
The native adapter keeps the callback on loopback and omits callback URLs from logs.
The shared client compares the returned resource with the saved resource before it uses renewed credentials.

### Feature 05 personal Access identity

The script listing has a display name and an immutable Worker tag.
An Access destination needs the tag.
The provider returns the Access audience after the Worker exists.
The initial Worker version therefore needs a closed authentication gate before the final version can serve.
The Worker verifies the assertion independently of the opaque native OAuth access token.
The initial policy address stays with Access. It is absent from the Worker configuration.
The permanent owner identity includes the Cloudflare account identifier, normalized owner email, and control-plane name, in that order.
The key uses a versioned, length-prefixed encoding. A local host alias is only a selector.
Owner email is required when creation makes a personal plane in either token or Access mode. Access stays optional.
Existing-host registration reads its authenticated owner binding. Later commands use the saved alias and do not ask for owner email again.
The configured `CLOUDFLARE_ACCOUNT_ID` is the default. A command-only `--account-id` override does not change the environment.
Verify account access and required operations before mutation. Do not read, write or migrate old personal keys.

### Keep provider budgets in the shared native setup

The Cloudflare deployment adapters use the same configured boot budget for provider requests.
Reusing its native setup keeps the command interface and the provider budget separate.
A standalone demo lock needs the same direct dependency edges as its Worker manifest.

### Select preset artifacts for the execution platform

The catalog must match the architecture that runs the preset.
Cloudflare uses Linux x86-64 regardless of the client platform.
Docker and Firecracker still require an exact architecture match.
See [Cloudflare image requirements](https://developers.cloudflare.com/containers/get-started/#the-container-image).

### Use one archive list for the catalog and attachment tasks

Firecracker preset rows reference their disk and kernel archives.
Cloudflare rows reference the Worker module archive and a registry image.
The archive checks use the same artifact list in catalog generation and attachment.
The local simulation checked uploaded digests for each file and its checksum file.

### Identify the native Cloudflare client

The Workers edge applies Browser Integrity Check before it sends a Managed OAuth challenge.
A default client receives HTTP status 403 with error 1010.
The same application returns status 401 and its resource metadata with a product user agent.
The operator sends that identity during discovery, grant renewal, and authenticated Worker requests.
The application and its Access policy do not change.
[Cloudflare error 1010](https://developers.cloudflare.com/support/troubleshooting/http-status-codes/cloudflare-1xxx-errors/error-1010/)

### Verify the saved personal Worker credential

Start a fresh operator process after browser sign-in to test the saved credential.
Send an anonymous request to the same List operation to confirm the access policy.
The registered client received an empty list. The anonymous client received status 401.
The browser can run on the Mac while the operator runs on Dark Tower.
Forward only the browser callback port to the operator during sign-in.

### Windows module upload readiness

Windows sockets can report that a read would block between module chunks.
The native server now waits on its configured asynchronous timer before the next socket read.
The sender checks source inactivity before it sends another chunk.
This preserves the idle error when the authority closes a stalled request.
The whole publication still has a separate deadline.

### Select a program preset from the installed release

The original resolver accepted one service name and one agent manifest.
A plain Python program exposed that restriction.
A trusted catalog row now supplies the startup arguments and the allowed project file.
The host compares the client row with its own catalog.
The host also verifies the file checksum, port, and arguments before starting the program.
The client selects a usable driver that has a compatible catalog row.
An explicit image tag remains available for projects that use their own base image.

### Verify the enrolled user

A successful sandbox list proves that Access accepted a credential. It does not identify the browser account.
Match the allowed login against the exact Access application, intended email, and callback time.
An isolated browser profile and separate client directory allowed the second user to choose their own account.
Cloudflare accepted a policy update with a stale conditional request header. Use one authoritative registry for grants.

### Recover after the provider accepts a grant

A provider can accept an email before its response reaches the Worker.
Persist the email before the request. On restart, verify or repeat that update before accepting the next grant.
A private sign-in can also change while a client waits for a renewal response.
The credential store compares the saved value before replacing or removing it. A stale request preserves the latest sign-in.

### Distinguish an owner from a signed-in guest

Cloudflare verifies a user's email for one Access application.
The protected Worker supplies the owner binding. Both emails differ when a guest accepts an invitation.
Compare the host key, signed-in email, application identifier, and audience before saving a renewed credential.
The same test can inject a memory credential store. A file path in the OAuth exchange would prevent that substitution.

### Reject obsolete personal registrations

A name-only record cannot distinguish owners or accounts. Signing in does not make it a current binding.
Only a verified current registration can resolve a saved alias. Leave previous routes and credentials untouched.
The Worker can reuse the native policy client after its generated dependencies build for WebAssembly.

### Select saved routes by host identity

Two owners can use the same host name and sandbox name.
Select the saved routes by both host name and verified host identity before resolving the sandbox.
A host name alone cannot distinguish these routes.

### Verify the candidate before publication

A verified catalog can refer to a private test registry.
Checking its archive inventory proves local file integrity. Public installation also requires a reachable image registry.
A draft release can retain a file from a previous upload. Check the complete remote inventory before publication.

### Select transports for the complete Worker

Cargo combines dependency features across the application. Native networking in one provider selected a threaded executor throughout the Worker.
A standalone provider build missed this conflict. The combined agent Worker exposed it.
Preserve each group's optional adapters when the generator rewrites its feature list.

### Prepared Worker release archives

A matching checksum identifies bytes but cannot prove that a Worker can use them.
The release reader expects one regular file named `worker.multipart` in a compressed tar archive.
The release task checks the main module and archive members before publication.
The project publisher must also validate the module bindings against its own deployment plan.

The public module publisher compiles in each feature profile.
Its injected timer requires no control-plane implementation.
The full operator tests enabled the control feature and missed the narrower build failure.

### Share personal grants across client devices

Use one Durable Object for each application and policy. All owner clients send grant requests to that object.
Bind its credential to the individual Access application and managed policy.
A successful client response follows provider readback. Keep existing restrictions when an owner repeats a grant.
During live deployment, the identity route briefly returned HTTP 500 before both sessions reached the new version.

## Sandbox Cargo features

The Firecracker driver selected every generated operation group. The generator can keep one provider feature while other clients retain individual groups.

## Embedded release catalog

A release operator can resolve a named preset before its first installation.
The package build embeds the exact catalog file that it publishes.
The installed catalog stays authoritative after installation.
The archive source still uses the release tag, so the embedded catalog verifies the same files.

### Database host storage

The file registry keeps personal hosts in one record for each host name and owner digest.
The database schema uses the same fields in its primary key. Two owners can share one host name.
A non-personal host and a personal host cannot share a name. The insert checks enforce this rule.
Preserve the conditional route revision check when removing the personal host migration.

## Target-namespaced presets

Two Cloudflare forms need separate catalog keys. A Worker and a container have different deploy paths.
One key with two variants cannot hold both forms for one base name.
Version 6 requires the agent preset and both libkrun presets. The external preset producer owns those artifacts.
A libkrun-only install must stage preset images. A Firecracker driver condition hid that path.
Rejecting versions 4 and 5 requires a version 6 catalog with the client upgrade.

The implementation confirmed these points.

- `PresetPlatform` was an alias. Five target keys need a distinct enum, because the Worker and
  container keys must hold the same base name in separate lists.
- The native resolver must check the reported driver before it builds a guest manifest. A Cloudflare
  target has no native guest manifest, so it must leave the native path before that step.
- `DriverId::Libkrun` was missing from the driver map. It fell through the catch-all branch.
- The installer gated preset image staging on the Firecracker driver. A libkrun-only install then
  skipped every preset image. The staging loop must select the entries by the requested drivers.
- The personal Worker path always created Access resources. The token mode needs the same plan
  without Access bindings and keeps the `SANDBOX_TOKEN` secret.
- The token mode needs the control-plane token for its readiness check. The token comes from the
  project Worker secret store, not from the account token.
- The release producer selects the libkrun presets outside this repository. Record the requirement
  in the workflow input; do not edit that producer run here.
- The Cloudflare preset deployer inputs are the Worker modules and the registry image with its
  digest. The native workload archive is never used for this path.
- The registered project task now applies those inputs. The next section records the details.

### One authoritative grant set for each Access policy

A provider read-modify-write from independent client registries loses a concurrent grant.
A client-local lock does not exclude another process, and the provider can accept the stale write.
Store the complete requested email set in the policy's Durable Object before the provider call.
Apply the complete set, then re-read the set and repeat when another grant changed it.
New emails only grow the set, so the repeat always finishes.
A failed provider call recovers on the next grant because the email is already in the durable set.
Do not expose a separate client-side policy writer; it bypasses the one serialization point.

### Verify an invitation before the registry opens

The file-backed enrollment helper took a future for the host files.
It awaited that future before it verified the signed invitation.
That future creates the registry directory.
An invalid invitation left an empty registry directory behind.
The fix verifies the invitation and its endpoint first, then awaits the files.

A control-plane test must set `EWE_SANDBOX_CONFIG_DIR` to its own directory.
Otherwise the control plane uses the user registry, which the running operator service also locks.
A try-lock conflict then reports "the host registry is busy".
The registry and its `.server.lock` are process-wide shared state.

An artifact download test needs the host effect bundle.
Install `foundation_core::env::system` in the test context before the store downloads an archive.
Without it, the timer lookup returns "the sandbox host is not configured".

## Cloudflare preset project deployment

The registered project task applies the preset artifacts. These facts shaped it.

- The release modules archive holds one prepared Worker upload named `worker.multipart`.
  The catalog digest covers the compressed archive. `extract_worker_upload` checks the digest
  and writes the upload to private staging storage.
- The upload is the same Wrangler dry-run multipart artifact that `prepare_wrangler_output`
  reads. A release upload has no approved plan when the task reads it. The deployment crate
  therefore adds `prepare_release_worker`, which returns the bundle without a plan. The task
  then sets `plan.worker.main` from the returned entry module.
- The pinned image is a registry reference. `cloudflare_project_host` required a local Docker
  image and rejected every registry image. The deployer already supported
  `ContainerImage::Registry`. The new `cloudflare_project_host_for_image` accepts both forms and
  skips the Docker inspect for a registry image.
- The project task needs the installed catalog. `run_native_tasks` now stores a `SandboxHost`
  built by `HostConfig::discover`. The cache path then follows the operator settings.
- The task keeps the plan bindings, migrations, routes and secret references. Model credentials
  stay Worker secret references. The credential source reads their values at execution.
- The native workload archive is not read in this path. The client workload path still rejects a
  Cloudflare preset and names the project task command.

The new tests use a stub authority. They check the pinned image, the verified modules, the
secret reference, the digest rejection before the authority runs, the wrong project and the
missing credential.

### Split a long fixture test for strict Clippy (#2023)

A fixture test can exceed the `too_many_lines` limit before the strict profile runs it.
Move each archive, catalog, and install step into a named helper. Keep the test short.
The install helper returns the image store, so the test keeps its two assertions.

### Standalone native transport profiles (#1980)

The transport helpers are not dead in the operator build. They are unreachable only because the standalone `native-lan` and `native-wireguard` profiles compile no operator role.
Gate each helper, type, constant, and trait import on the role feature that reads it: `deploy-cloudflare-cli` for the CLI, `installer-runtime` for the installer.
Do not add a blanket `allow(dead_code)`. The item list is narrow enough to gate.
The `AsyncVfsFileSystem` trait import is needed only for `remove_async` in the listener publication clear path, so it follows `deploy-cloudflare-cli`.
A gate can expose a second unused item. Rebuild the standalone profile after each gate and fix the next item.
The `workload-delivery` powerset profile also compiled the `guest_upload` test helper with no caller. The helper needs the `testing` feature (#2042).
After the fix, the powerset checks both standalone profiles and no longer needs their exclusion.

### A registry preset needs no Docker Engine (#2007)

A Cloudflare preset always maps to `ContainerImage::Registry` with a digest.
The task connected to Docker Engine before it resolved the catalog entry.
Move the connection behind an image check. A local image needs inspection.
A digest-pinned registry image needs no local Docker.
An optional client keeps the boundary typed. A missing client for a local image is an input
error. It is not a silent fallback.

### Verify a preset Worker without the sandbox probe

The `agent_rpc` Worker serves only `ewe.agent_rpc.v1.AgentService`.
The sandbox control-plane `Probe` call fails against it after a valid deployment.
Select the verification from the preset form. A Worker preset keeps the address, placement and
`repository@digest` image readback checks and skips the control-plane probe. The container form
keeps the probe.
The live test on master `3f39418f3` passed both deployments and removed every resource.
[Evidence comment](https://github.com/ewe-studios/ewe_platform/issues/1939#issuecomment-7648888118)

### Release producer for the version 6 preset set

The Worker preset needs a prepared Wrangler upload, not a source directory.
Wrangler writes the multipart artifact. The release packages that artifact as one gzip tar member.
A preset Wrangler configuration without a container binding lets the dry run finish without Docker.
The release kernels are the only kernel source. The producer supplies the agent disks.
Check a digest-pinned image at manifest construction. A later catalog check is too late
for a clear producer error.
A missing Worker archive needs its own message. A generic checksum error hides the missing step.

### Load the complete preset catalog after package assembly

The Linux package build ran before assembly of the complete preset catalog.
The tagged binary could embed version 3 and select it before the published catalog.
The package now keeps its release tag and loads the catalog for that tag during setup.
The staged proof checks the cached catalog against the verified release asset.


### Keep registry failure details private

The Docker progress stream can contain a signed upload address.
Classify the known registry failure before returning the deployment error.
Return its stage and category. Leave the Docker message out of the diagnostic.

### Batch Domain Name System record patches

The generated batch item used an empty shape because the source combines a record union with an identifier.
A partial patch must omit absent fields. A JSON null can carry a different meaning.
The overlay declares the writable fields and marks the optional properties for omission.

[#1695](https://github.com/ewe-studios/ewe_platform/issues/1695)

## Browser login settings at the command boundary

The command parses the browser login time in seconds.
The browser adapter constructs the duration using the configured sandbox limits.

## Windows operator dependency and compile checks

The Windows filesystem creates its staging directory without Unix file modes.
Only the Unix HTTP receive path constructs the shutdown readiness helper.
The libkrun loader belongs to the Linux and macOS operator roles.

### Hosted route probe headers

The default Python user agent receives HTTP 403 with Cloudflare error 1010.
Using the operator's own user agent and cache-control header reproduces the initial HTTP 404 with error 1042.
Cloudflare omits the error type header on that response.
The application can also return HTTP 404, with its own body after the route is ready.

[#1881](https://github.com/ewe-studios/ewe_platform/issues/1881)

### Named deployment after Access enrollment

The bearer control plane can start, pass its authenticated probe, and register in the client.
The current named client requires a verified Cloudflare Access session.
Personal Worker provisioning omits the legacy token. The workload handlers still require that token.
The verified identity must reach both handlers through the internal Worker dispatch boundary.

[#2167](https://github.com/ewe-studios/ewe_platform/issues/2167)

### Line endings in generated Cloudflare packages

The Windows checkout can convert the generated Rust source and package manifests to carriage return and line feed.
The shared-types assertion and drift checker compare exact text.
A checkout with automatic conversion reproduces the missing enumeration assertion.
The Git attributes keep line feed for the Cloudflare source and manifest files.

[#524](https://github.com/ewe-studios/ewe_platform/issues/524)

### Verified Access workload ownership

The personal provisioning path removes the legacy sandbox token.
The earlier Worker accepts the signed assertion but fails staging when the Durable Object reads the missing token.
The Worker now derives the workload owner from the verified issuer and subject with the installed project identity.
A private request carries the derived owner into the Durable Object. The public entry removes an inbound copy of this header.
The active workload keeps the owner after the temporary receipt expires.
The replacement checks the previous workload's owner before selecting a new route.

[#2167](https://github.com/ewe-studios/ewe_platform/issues/2167)

## Native acceptance review on 15 December 2026

The current Dark Tower tests check host identity after restart and reject an ambiguous saved name.
The installed two-host proof checks guest markers before and after the ambiguous command.
Together they cover the named routing cases in Feature 03.
The WireGuard fixtures exercise the saved identity in both local transport modes.
They cannot establish inbound reachability from a second network.

The project authority fix passes a native Windows rerun.
A current package test must still use the released executable on a physical Windows client.
The Linux fixture results do not replace that check.

The EweStore build mount remains available when the home filesystem is full.
The isolated lane uses its own source, temporary files, and build output.

## Distinct local Cloudflare projects with one workload name

Separate project indexes let both owners activate the same name.
A name lookup returns the sandbox from its own project. The access assertion also binds the owner to that sandbox.
The test checks the reply after a denied stop to verify the other subject did not change the service.

## Match the Rust Worker recipe to the preview operator

The native Worker builder requires the version of the Cloudflare deployment crate in the operator.
The current preview uses version `0.3.0`. The earlier guide used version `0.2.5`, which the current builder rejects.
Use the operator's bundled version when you prepare the Rust source directory.

[#1784](https://github.com/ewe-studios/ewe_platform/issues/1784)

## Bound the Windows package proof

The version 0.0.10 Windows rehearsal artifact passes a native client workflow in the existing Dark Tower guest.
A guest loopback Secure Shell (SSH) forward provides the route to the isolated Linux control plane.
The route supports signed enrollment and an authenticated request from a fresh Windows process.
The result verifies the Windows operator in a virtual machine. The physical Windows client check remains open.
A router mapping and a client-side send do not establish delivery to the target listener.
The previous offsite capture ends before a WireGuard peer handshake can start at Tower.

## Personal Worker restart on 15 December

The verified plane selects both storage providers. The sandbox still needs the guest identifier to open the correct record.
The agent still needs the principal and session identifiers. Changing those keys would hide existing data after restart.
The local fixtures check that a wrong binding fails and that the correct binding can reopen the saved data.

## Worker read limits on 16 December 2026

A stalled source checks cancellation. A stalled consumer checks whether the reader requests too much data.
The test subtracts consumed bytes from emitted bytes after each source request.
The peak counts outstanding payload bytes. It excludes memory that the runtime uses for other purposes.

## Paired native transfer on 16 December 2026

The test reads the staged file length before the source sends each chunk.
The difference between bytes sent and bytes written never exceeds one chunk.
The measurement covers the staging interface. It does not measure the memory of the whole process.

## Native directory validation on 16 December 2026

Use absolute paths to select host directories. Use relative paths inside an already scoped filesystem.
Passing the host path again adds the same directory twice and prevents workload recovery.
The registry records the identity and both canonical directories before the manager writes the directory bindings.
A pending record permits recovery for that exact pair. A complete record requires both directory bindings.
An older enrollment can have its own trusted identity. Replacing that identity can break existing client registrations.

### Native listener lifetime

The background task owns the listener while it sends the completion signal.
A waiting task can resume before the background task releases the listener.
Release the listener first so a successful wait also confirms that the listener is closed.

## Separate client registries on 16 December 2026

A host name alone cannot select the client registry during cleanup.
Each stop and list operation needs the same registry as its deployment.
A failed list command can yield empty output. Check its exit status before accepting an empty list.

## Enrollment and native storage

The enrollment identity lets existing managed clients recognize the host.
The registry identity selects the state and cache directories.
Replacing either identity can disconnect clients or select the wrong data.
Confirm both identities before binding different values. Verify the saved values again on restart.

## Transfer limits and service coverage

The chunk size controls how much data the receiver handles at once.
The archive size limit determines whether the receiver can start the transfer.
The personal agent service opens both stores and uses the repository.
The service has no persistent file command. Provider tests exercise the filesystem.
Encrypted history continues to use the separate archive service.

## Private staging on Windows

Windows rejects the Unix permission operation before the first read.
Check the staging result before measuring the largest chunk. This reports the cause of a failed upload.
Native stores now set owner access when they create the directory.
The staging task keeps responsibility for cleanup when a caller cancels the request.

## Test discovery on 16 December 2026

Cargo also compiles a top-level test source as an independent target.
The shared test pool only exists inside the registered target.
Moving the source into a module directory preserves the tests and removes the extra target.

## Deployment receipts and status

A deployment receipt authorizes one activation. The owner permits read-only status checks with the same receipt.
The native interface currently accepts the receipt only for activation. Use the deployment list for recovery.

The caller's response stream previously drove native activation. Dropping that stream also dropped the activation future.
The host now runs the activation independently. A slow client can miss progress updates without blocking the final result.
The host logs the error code if execution fails after the client leaves.

The Worker reads the caller deadline but needs a timer to end the response wait.
A container creation limit alone does not cover program installation and service readiness.
The upload lifetime controls admission. The host execution limit controls accepted work. The result lifetime starts at completion.
One alarm serves the container and the receipt. Schedule the earlier deadline without changing the stored container expiry.

Dropping the outer activation future cannot retract a selection write that another task already schedules.
The host checks its deadline after it obtains the write lock and verifies the expected deployment.
Once the write starts, the host must observe the actual result to avoid a false timeout.

## Receipt replay on 16 December 2026

A test can pause kernel preparation after the host claims a receipt.
A second client then tests concurrent reuse without a timed sleep.
After a forced failure, an empty deployment list alone cannot prove that only one attempt ran.
The preparation counter verifies that condition.

The Worker script already serializes termination with activation. Container termination used the generic control handler without that lock.
The container path now holds the activation lock through the control response for that object.

## Receipt storage checks on 16 December 2026

The offline test gives each handler a separate lock and alarm.
Only the simulated storage stays the same.
The second handler reads the active claim from storage before it can start another activation.

## Native receipt restart on 16 December 2026

Reconnecting a client leaves the original host process alive.
The new test waits for that process to exit before it starts a second listener.
A successful upload after rejection shows that the second listener can still deploy a workload.

## Transfer measurements on 16 December 2026

A receiver can process the first chunk while the sender waits for an acknowledgment.
This proves early delivery. The sender itself limits outstanding bytes in this test.
Use an independent source counter to detect reads that continue when the consumer stops.

## Worker upload cleanup on 16 December 2026

Check the stored prefix before releasing the next part. Compare storage keys after rejection and after the cleanup alarm.
A rejected request alone cannot prove that the service removed the partial file.

## Native R2 source counters on 16 December 2026

A counter at the application read boundary can detect a complete download before the first consumer poll.
Subtract the response header and keep each chunk outstanding until the caller verifies its bytes.
The parser can retain a partial batch across consumer polls. Include its fill size when checking the maximum.

## Initial route errors on 16 December 2026

The provider and the application can both return status 404.
The provider can omit the error type header. Check the bounded provider message and ray header before retrying.

## Verification scope on 16 December 2026

Local route tests verify propagation retries. Task 05 also requires two independent owners on the hosted service.
On Windows, the portable WireGuard tests exclude native mesh code. They cannot verify the default socket implementation.

## Token selection on 16 December 2026

The saved account, owner and plane select the database and file storage.
The Worker checks a separately supplied credential. Separate storage does not guarantee separate credentials.
The local check confirms that each plane needs its own token value.

## Cloudflare errors on 16 December 2026

An account read cannot establish write access. A successful transport status can carry a provider rejection.
Check the provider result before the next operation. Keep the first confirmed deployment identifier when a later step fails.
A diagnostic can report a partial deployment. Recovery after restart also requires the verified host record.

## Receipt identity and deployment identity on 16 December 2026

A receipt authorizes one activation. Its identifier can differ from the identifier of the selected deployment.
An existing compatible deployment can satisfy a new request. Store both the receipt association and the exact result.
Keep the reservation when the upload expires or the host removes temporary files.
A read checks the authenticated owner and the stored deployment. It cannot start a workload.
The status of a stopped deployment stays inactive even if another deployment uses its name.
A host cannot reconstruct receipts that it discarded before the upgrade.
Programs can share the same sandbox identifier. Use the receipt association to distinguish the current program from its predecessor.
A shared replay check verifies status, activation rejection and reservation rejection for each terminal state.

## WireGuard invitation and response timing on 16 December 2026

Invitation expiry and a saved host connection have separate lifetimes.
Use a fresh client process for each check before and after invitation expiry.
A delayed final response and a silent connection require different checks. The client must accept the first and time out on the second.
A test waiting for the shared pool cannot start its service. Start the service watchdog after the pool becomes available.

## Docker push completion on 16 December 2026

The local image identifier and the published manifest digest identify different objects.
A Docker push can report its manifest digest in an auxiliary object or in a status message.
The client must read through the last item because the daemon can report a later error.
Check the registry against the confirmed digest. A tag alone can select another manifest later.

## Personal provisioning recovery on 16 December 2026

A denied read before a change and a missing reply after a change require different actions.
A known refusal permits retry. A lost reply can leave an unknown resource. Stop until the operator can verify its identity.
Save each confirmed identifier before another request. Keep the most recent verified release separate during recovery.
A Worker address can serve successive deployments. A delayed sign-in must confirm only its original deployment identifier.

## Shared builds on 16 December 2026

A second build can replace the operator during invitation expiry. Keep a private copy for each replay.
A readiness callback wakes the Create stream when progress arrives. Unsupported sources terminate without a polling fallback.

## Personal Worker registration on 19 December 2026

Both original Workers lack the account binding. Their physical names differ from the current identity format.
Changing only the code cannot make the existing names valid. A new name selects separate storage.
Each upload must match the final project bindings and container name.
A successful Kiri version check does not prove that the engine can inspect the local guest image.

## Cloudflare deployment identifiers

The initial upload returns a compact version identifier in the deployment field.
The deployment detail operation accepts a separate identifier. Adding dashes to the version identifier still returns status 404.
The active deployment lists the exact uploaded version at 100 percent. Check that relationship before continuing.

## Published guest verification

The first Worker retry retains the upload receipt and checks the active version before continuing.
Kiri returns the saved repository digest for the published tag and an empty list for the local image identifier.
Both references select the same image. Check both the image identifier and repository digest on the published tag.

The live retry confirms the published tag. Tests reject a moved tag, missing digests, and a digest from another repository.

## Namespace diagnostics and container recovery

Cloudflare can return null diagnostic lists for a successful namespace request. Only that operation needs a schema change.
A failed preliminary read can leave a pending container step. An empty application list cannot prove that no write occurred.

## Namespace page counts and pending writes

Cloudflare returns the record total and page size without a page total. Validate the counts across all pages.
The operator reserves each write after the preliminary reads. A lost write response blocks recovery.
The recovery command requires evidence that a preliminary read failed before the original creation request.

## Live registration after recovery

The second Worker initially offers no managed sign-in challenge. Issue #2660 tracks the diagnostic.
After the challenge appears, the original command completes registration without another recovery confirmation.
An unknown alias tests local routing. It cannot prove how a remote endpoint handles a signed request from another owner.

## Sign-in evidence

A callback timeout cannot distinguish an incomplete sign-in from an Access denial.
Use the verified exact-email policy and the permitted-owner delivery check for hosted acceptance.

Use the permitted owner's own project to check email delivery. Verify the exact email in that project's allow policy first.
Cloudflare sends a code only if the policy permits the address. The browser displays the same message for blocked addresses.
The second project passes the delivery check in a temporary client on macOS. The first project's policy excludes the second owner.
The owner reports no code for the first project. Cloudflare enforces this email policy before authentication.
The hosted check sends no signed cross-owner request. Keep the local signed fixture for Worker authorization.
[Cloudflare one-time code behavior](https://developers.cloudflare.com/cloudflare-one/integrations/identity-providers/one-time-pin/)

## Rust Worker selector version

The native builder compares the recipe version with the deployment crate version before it builds the modules.
The preview crate uses 0.4.0. The old 0.3.0 example fails this check.

## Shared syntax types in the build

The update to syn 3 changes the syntax types that the macros use. The formatter prettyplease 0.2.37 expects syn 2.
The workspace needs the same syntax types at this boundary. Issue #2695 records the build failure.

## Named Worker publication and interruption

A lost upload response cannot establish whether the provider accepts a script.
The control plane lists pending receipts separately from inactive scripts that the client can remove.
The owner can abandon a pending receipt after the upload ends. The server protects the selected script.
The client checks each destination before using its local provider credential. The server confirms readiness before selection.
The WebAssembly fetch client needs the response event type and a wrapped stream to keep the response asynchronous.

## Rust project isolation

The shared output directory in a manual check gives two distinct projects the same compiled Worker.
The normal builder uses private snapshots. Both examples return the correct reply when each snapshot uses its own default build directory.
The test removes both temporary build directories after verification.

## Stop and pending uploads

A stop request cannot establish that a pending provider upload ends.
The control plane rejects stop and kill for a pending candidate. Only explicit abandonment can retire that pending receipt.

## Independent cleanup checks

The client compares the cleanup list with its saved selection before it removes any resource.
A valid provider destination can still refer to the active Worker. Issue #2706 covers this case.
Check the driver before stop. A Python container does not need provider cleanup. Issue #2707 covers this case.

## Simulated host identities

The saved alias test omits the personal host key from the simulated response. The client correctly rejects that incomplete response.
The fixture must report the account, owner and plane. The negative case changes only the reported owner.

## Verified host routing

The corrected fixture confirms Linux routing on the [rerun](https://github.com/ewe-studios/ewe_platform/actions/runs/50649758604).
Issue #2720 is closed. Use the complete account, owner and plane key for each registration.
The [remote workload guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md) uses separate registered hosts.

## Operation history and lost confirmations

A client can send an event again after it loses the control plane response.
The control plane accepts the same event and rejects changed details at the same sequence.
Client evidence cannot mark a remote operation complete. A verified ready result can restore a missing selection event.
Keep the original operation and workload on the task. A recovery claim cannot reopen a completed task.

## Hosted update prerequisites

The provider plane name comes from the verified owner binding. The local alias comes from the saved registration.
The project template also contains a placeholder name. The operator rejects that name before a provider write.
After the first session renewal, the operator reaches the account subdomain read and reports transport status zero.
An authenticated native client reads the subdomain response with the same transport and redirect policy.
The generated subdomain request also succeeds in a read-only check with the operator's compiled dependencies.
The protected update succeeds on a retry with the same verified inputs. The transport status alone does not identify the earlier failure.
The earlier second-owner callback ends without confirmation. A new approved prompt renews that saved session.
A temporary Access error can interrupt a later workload request while the selected service stays ready.
Read both saved aliases before retrying. The first Rust service stays active, and only the second service needs replacement.
Check exact candidate scripts and pending receipts after stopping the workloads. An empty workload list checks selection only.


## Verified remote command checkpoints

The native service and the Worker index save intent before they report a
remote step. They validate the original operation and the exact sandbox
identifier before a write. This check prevents a task for one sandbox from
changing another sandbox with the same caller.

A completed fetch response head confirms its HTTP status. The client records
stream completion separately. A root fetch can read the same verified
generation through a linked task. History keeps the status.

A Worker cleanup acknowledgment confirms an inactive receipt in the control
plane ledger. The client records the separate provider result. Both facts
describe complete cleanup.


## Native image build task evidence

The HTTP application constructor creates an empty request context. An
in-process service test bypasses this step. The native listener must inject
the verified state store into requests. Only the Unix socket carries the local
caller. Network authentication supplies a separate verified caller.

A caller can reuse an image build receipt with changed input. The service
rejects that submission. Recovery must compare the original admission
fingerprint before reading the accepted result or requesting cancellation.
The input fingerprint identifies the verified build metadata. The receipt
can remain stable across a lost response.

Local command fixtures need the same task registry bundle as the operator.
Without it, task intent fails before the image command reaches its assertions.

## Named workload formats

The sandbox Durable Object also stages Worker modules. Its presence alone cannot confirm a named Linux runtime.
Use the configured program runtime for Linux support. Use the verified publication origin and project identity for Worker support.
An older probe can omit the format field. Require acceptance of the exact request in the authenticated preflight.
A Wrangler recipe can produce JavaScript alone or include a separate WebAssembly module.
Check the prepared bundle against the refreshed host response before upload. Stop if the advertised formats disappear.
[Named workload capability check](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-named-workload-capabilities-locally)


## Task timing follows existing evidence

Task sequence numbers give the order of events from each writer. A wall clock
can change independently on either machine. Record times from the injected
clock and use the event sequence to find the last step.

A local retry updates its claim and timestamp together. The operation journal
still ends at the previous checkpoint. This keeps a pending cleanup visible
until the retry confirms the retired resource's outcome.

A request deadline gives the time limit of one observed call. Provider write
recovery still needs a verified receipt and provider state.


## Hosted list history requires compatible builds

The preview operator verifies the saved registration before it sends a named list.
The previous hosted Worker version serves ordinary lists through the previous operator.
The new operator reports a task synchronization failure against that older Worker.
The matching `b701efb0d` update makes the list and its task record available through the saved alias.

Compare the ordinary list result, the saved client record, and the confirmed control plane result.
A repeat read advances the client revision when it saves the synchronized record.
On both projects it advances from 10 to 11. Both event sequences, the remote revision, and the single server result stay the same.
Keep timing separate for each writer. A writer reports the times that it observes.
The hosted list check creates no workload and needs no recovery claim.
[Hosted list history guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md#check-hosted-list-history)


## Acceptance boundaries for the current release

A paired workload proof checks aliases, workload formats, and isolation inside two existing planes.
It does not replace the separate personal plane creation matrix in [#2462](https://github.com/ewe-studios/ewe_platform/issues/2462).
The local storage matrix reopens four full identity keys with the same guest name and file path.
It complements hosted provisioning recovery and the local signed authorization and token rejection checks.

A provider read can establish access to one account resource.
It does not establish permission for a later write.
The plan allows an operation to proceed when Cloudflare provides no advance permission check.
The local denial fixture retains the protected bootstrap if Access application creation fails.
An update reads the saved Access application and verifies its policy before it stages a version.
The hosted Task 08 proof uses the prior command, which passes the owner email from its verified receipt.
The new local path resolves the alias and checks the current owner registration before it requests a provider change.
Ordinary workload commands already use the saved alias. Reopening an obsolete identity is outside the approved contract.
[Permission checks](features/05-cloud-hosts/plan.md#permission-checks-on-16-december-2026) · [Saved-alias update issue](https://github.com/ewe-studios/ewe_platform/issues/2763)

Use the route receipt that matches the requirement.
A local WireGuard restart confirms saved credentials. A router address reply confirms only address reporting.
An offsite check needs a matching inbound packet and an authenticated command.
Windows virtual-machine evidence and physical Windows client evidence describe different checks.
Feature 08 defers mobile, browser relay, and private Cloudflare transport.

The named Worker readiness check retries provider markers 1022 and 1042 before selection.
An application can return status 404 from a ready route. The service fetch preserves that response and body.
A replacement that reaches its readiness deadline leaves the prior service selected.
A new protected control plane can return status 404 before Access sends its verified challenge.
These are separate checks with separate deadlines and evidence.
[Named Worker readiness](https://github.com/ewe-studios/ewe_platform/issues/1881) · [Access readiness](https://github.com/ewe-studios/ewe_platform/issues/2751)


## Central client contract and runtime coverage

Separate host and credential stores keep the client independent of its execution platform.
The recording transport can confirm which registered plane receives a command.
The native fixture uses two SQL databases. The Workerd fixture uses two stores in one Durable Object database.
Both fixtures supply a transport that checks the complete identity and the matching synthetic credential.
A credential insert fails when the adapter counts index entries as changed table rows.
Workerd reports two writes for one row in an indexed table.
The SQLite change count excludes index entries. The adapter samples it before and after the synchronous statement.
[Central Worker runtime issue](https://github.com/ewe-studios/ewe_platform/issues/2766) · [Affected-row issue](https://github.com/ewe-studios/ewe_platform/issues/2770)


## Hosted saved-alias update

The saved alias resolves the full verified account, owner, and plane for an existing project.
Both protected projects accept a new Worker version with their existing sessions.
The provider readback checks the exact previous active version and all existing resource identities.
The alias-only command needs neither the owner email nor a new browser sign-in.
A new plane still requires the owner email.
[Protected update guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md)


## Reconcile a confirmed provider publication

The hosted task records the published Worker before the client starts selection.
A client interruption can leave the client Running and the control plane Waiting.
The control plane requires the verified workload name when it authorizes task-bound activation.
The receipt status supplies its name when the owner and receipt identifier are verified.
An expired receipt and an unbound upload cannot authorize the task.
The 600-second receipt admission period also limits how long recovery can wait for a new Worker build.
An expired candidate needs confirmed provider settlement and explicit cleanup of its exact receipt.
A fresh disposable task verifies the corrected path. Both writers retain their prior events and complete once.
[Receipt authorization fix](https://github.com/ewe-studios/ewe_platform/issues/2791) · [Typed error follow-up](https://github.com/ewe-studios/ewe_platform/issues/2794)


## Hosted task cancellation and contention

Cancel reconciles the confirmed publication for the interrupted task before it removes the exact inactive candidate.
Both history writers record cancellation and retain the earlier events. The control plane records no selection.
Two simultaneous resume commands on the same client contend for the durable local task write lock.
One command succeeds. The other cannot open the task for a concurrent operation.
The control plane records one recovery claim and one completed selection.
Independent client registries use separate local locks. The Workerd test verifies their shared control plane claim.
A hosted independent-client test needs another verified registration for the same owner.
[Recovery guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md#check-hosted-cancellation-and-contention)


## Owner identity acceptance boundaries

The four-key storage fixture verifies account, owner and plane isolation without another provider account.
The local token and Access fixtures verify rejection of foreign credentials.
The two independently hosted owner projects verify the ordinary workload and protected update commands.
The approved plan removes obsolete identity keys without migration.
The shared task claim fixture verifies independent competing claims. The hosted same-client run verifies the local operation lock and one remote selection.
Physical Windows and offsite authenticated access remain separate acceptance records.
[Identity acceptance review](progress.md#owner-identity-acceptance-review-on-21-december-2026)


## External acceptance transfer

The owner separates physical Windows and outside-network verification from this release scope.
The public Windows package passes signature and checksum verification on the Mac.
Physical Windows installation and operation still need a physical client and an available Dark Tower host.
The previous outside-network attempt did not reach the Tower listener.
The transferred check needs an approved inbound route and an enrolled client on an independent network.
The [External verification workbench](../../../.workbenches/sandbox-external-verification/WORKBENCH.md) retains both conditions and their evidence.
The local competing-claim test and hosted same-client test cover the current recovery scope.
An additional hosted independent-client test needs a second verified registration for the same owner.
Feature 08 remains deferred.
