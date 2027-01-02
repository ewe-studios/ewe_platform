# Progress

## Archive review on 21 December 2026

[Features 01 through 07](#current-scope-closure-on-21-december-2026) pass. The owner defers [Feature 08 for WireGuard](features/08-cross-platform-wireguard/feature.md).
The [external workbench](../../../.workbenches/sandbox-external-verification/WORKBENCH.md) retains physical Windows and offsite verification.

## Worker storage verification

The sandbox and agent services use the verified personal control-plane key with separate storage providers.
The sandbox keeps the existing guest and workload part keys. The agent keeps the existing principal and session identifiers.
All 131 Cloudflare tests pass on Apple Silicon. Nine check sandbox storage. They cover restart, binding mismatches, damaged files and existing receipts.
Five agent storage tests pass. They reopen four identities on disk and reject missing, foreign or exchanged data.
The local Worker accepts the correct principal after restart. It rejects a different principal and reopens the original records.
The local agent fixture omits optional archive sealing. Live provider acceptance remains open.
The [operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#reopen-a-personal-deployment) describes the client check.

## Personal plane storage on 15 December 2026

The owner confirms that the existing control-plane identity selects the database and virtual filesystem.
The [storage plan](deployment-storage.md) keeps the existing identifiers inside each service.
The native adapter tests use fresh managers to reopen both client and control-plane files.
On Apple Silicon, 23 focused checks pass for storage, restart, staging and recovery.
The tests reject incomplete pairs, changed files and interrupted uploads.
The revised fixtures use the correct Arm64 kernel header and compare canonical paths on macOS.
The checks leave production restart policy unchanged.

## Concurrent personal creation for #2462

The [original story](../../../.workbenches/sandbox-agent-closure/stories/04-deploy-to-a-named-host/STORY.md) records implementation approval on 9 December 2026.
The direct and project commands reserve the Worker before an image push or a script upload.
The project records the Worker identifier before the first upload. A retry checks the stored identity.
A failed receipt write or direct deployment triggers a check of the new Worker before cleanup.
The client keeps a deployed Worker. It refuses cleanup if the identifier or name changes.

[Project provisioning and recovery](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-after-a-creation-conflict)
and [direct deployment](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md) describe the operator steps.
On Apple Silicon macOS, the sandbox deployment selection passes all 41 tests in 23.96 seconds.
The wider selection passes 96 tests in 23.76 seconds with the same binary. It includes the first 41 tests.
It covers target selection, registration, named routing, project deployment, cloud identity, presets, and address reporting.
The checks use local fixtures. They do not establish offsite reachability, published package availability, or live Cloudflare acceptance.

```sh
mise exec -- cargo test --locked -j 2 --profile uat -p foundation_sandbox --no-default-features \
  --features "testing operator-cli" --test mod -- --test-threads=1 \
  deploy:: personal cli::entry::cloudflare host_client:: address_reporter:: preset:: \
  cli::entry::create_target cli::entry::named_create cli::entry::hosts_add cli::entry::ewe_sandbox_displays
```

The local Cloudflare provider suite passes all 26 tests in 71.46 seconds on the same Mac.
Two clients submit the same name. The fixture returns one success and one conflict.
The client rejects a different identifier or name. Only the empty reservation receives a delete request.
The first upload includes the migration. The next upload reuses the Worker without repeating the migration.
A changed Worker tag stops the next upload. No check uses a live provider account.

```sh
mise exec -- cargo test --locked -j 2 --profile uat -p foundation_deployment_cloudflare \
  --no-default-features --features "zones cloudflare_access" --test container_api -- --test-threads=1
```

## Personal deployment checks for #2462

Direct creation now requires the owner email. A command can override the configured account.
Both personal token paths check the complete personal identity before listing guests.
Project provisioning resolves the retained Worker secrets after the account and receipt checks.
It resolves all required values before staging the upload or changing a provider resource.

The [deployment guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md) covers the direct command and alias registration.
On Apple Silicon macOS, all 39 deployment tests pass in 21.90 seconds with the authentication changes from `5e810cc12`.
The wrong owner produces zero list requests. The correct identity produces one.
The demonstration script passes syntax and offline name checks. No live resources were created.
The earlier occupied-name check could not prevent simultaneous creation. The reservation checks above cover that race locally. Live acceptance remains open.

```sh
mise exec -- cargo test --locked -j 2 --profile uat -p foundation_sandbox --no-default-features --features "testing operator-cli" --test mod deploy:: -- --test-threads=1
```

## Worker reader dependency checks

The integrated Worker reader for #2474 uses the existing `web-sys` package.
Nine additional lockfiles now list it under `foundation_db`.
Locked Cargo metadata passes for all 17 selected manifests on macOS.
The checks include the 11 authentication locks, the Worker reader fixtures and other affected consumers.

## Native Sandbox store verification

The [Task 07 manager](../../../.workbenches/sandbox-agent-closure/tasks/07-deployment-storage/task.md#native-sandbox-adapter) uses the personal identity from `aff6d03ba` and the storage contract from `f49045279`.
All seven project deployment tests pass on Apple Silicon macOS.
The complete file registry profile passes all 50 tests. Strict Clippy passes on all targets with dependencies excluded.
Four new cases exercise restart, unauthorized selection, missing or exchanged halves and equal digests with different identity fields.
The #2462 regression failed on the digest-only marker at `19d9f37b1`.
The repaired manager checks the complete key on both halves and leaves rejected markers unchanged.
The tests recreate each manager against persistent files on disk.
Locked metadata passes for the linked Firecracker host, Worker, sandbox example and agent example.
The identity worker owns the personal provisioning call after the account check.
Hosted access and live control-plane recovery remain separate checks.

```sh
mise exec -- cargo test --locked --offline -p foundation_sandbox --profile uat --no-default-features --features deployment-registry-files --test mod -- project_deploy:: --test-threads=1
```

## Storage contract implementation

The new `foundation_storage` package exports `DeploymentStore` and `DeploymentStoreProvider`.
Only `foundation_vfs` is a direct runtime dependency. The test adapter uses `MemoryFs`.
Two contract tests pass on Apple Silicon macOS with `cargo test --locked --profile uat -p foundation_storage`.
The fixture checks role and key isolation, reopening, missing handles, exchanged bindings and revocation.
The tests reopen shared in-memory data. Persistent restart and service integration require the actual service adapters.
The database wrapper passes the all-target check and strict focused Clippy with the native R2 test profile.

## Database wrapper implementation for #2465

The wrapper selects one blob backend and forwards all ten methods.
The six missing overrides now preserve streaming reads, streaming writes, ranges, entity tags, conditional writes and ordered listing.
All 20 native blob contract tests pass on Apple Silicon macOS with the command below.
A fifth provider test checks progress. The loopback server and caller each receive data before the other side releases the final byte.
Four new cases cover conditional versions, upload progress, lazy reads and ranges, and all six operations through local R2.
The Worker reader remains separate under #2474. The next change adds the storage contract.

## Deployment storage contract review (2026-12-15)

[Task 07](../../../.workbenches/sandbox-agent-closure/tasks/07-deployment-storage/task.md#approved-rust-contract) proposes an asynchronous provider and a paired store.
The storage worker owns wrapper issue #2465 and separate Worker read issue #2474.
The owner explicitly approves Task 07 implementation under pull request #2475 on 2026-12-15. Both services now use the existing personal control-plane key.

On Apple Silicon macOS at `cb2efad8a`, all 15 existing native blob contract tests pass.
The command uses the assigned target and shared compiler cache.

```sh
mise exec -- cargo test --locked -p foundation_db --profile uat --no-default-features --features r2 --test blob_contract_tests -j 3
```

These tests exercise concrete stores. They do not prove wrapper dispatch or peak memory use.
On the same Mac, all eight local Worker tests pass with `wasm-bindgen` 0.2.130 and local Wrangler.
The suite includes the direct R2 contract, conditional writes and multipart upload.
The nested test package uses a temporary link to the assigned MacSSD target.
The command below needs the local linker setup in [#2478](https://github.com/ewe-studios/ewe_platform/issues/2478) on this Mac.

```sh
mise exec -- cargo run --locked -p foundation_testbed --no-default-features --features wasm \
  --profile uat --bin wasm-testbed -- test bindgen-wrangler backends/foundation_db/integration/wasm_cf
```

[Issue #2479](https://github.com/ewe-studios/ewe_platform/issues/2479) tracks the two build warnings.
The Worker tests do not prove bounded reads or wrapper behavior. Both issues #2465 and #2474 remain open.

## Remove obsolete personal plane keys (2026-12-15)

The owner removes migration and compatibility from the Cloudflare identity plan.
Both authentication modes require the current account, normalized owner email and plane name.
The [removal inventory](features/05-cloud-hosts/plan.md#remove-obsolete-cloudflare-identity-paths) covers production paths and successful adoption fixtures.
The owner approves implementation under [#2475](https://github.com/ewe-studios/ewe_platform/issues/2475).
The first [#2462](https://github.com/ewe-studios/ewe_platform/issues/2462) increment uses the complete key for local registration and the provider receipt.
The native client selects a verified alias before it loads a plane credential.
Token credentials bind the account, owner, plane, and address. Access credentials retain the original verified grant scope.
An obsolete digest does not select a registration file or credential. Existing records remain in place.
Apple Silicon passes 14 host client checks, six managed sign-in checks, and two creation command checks.
The locked default and reusable WebAssembly Worker checks pass.
The local Access fixture passes on Apple Silicon with Wrangler 4.170.0.
The Worker returns each account's key, rejects cross-application sign-in, and rejects an omitted account binding.
See [the local identity check](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#check-personal-worker-identity-locally).
Account permission proof, separate provider bearer values, and paired store integration remain open.
See [the Cloudflare user guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#register-a-host-protected-by-cloudflare-access).

## Cloudflare owner identity specification update (2026-12-15)

The owner approved an account-first identity for personal Cloudflare control planes.
Feature 05 now defines a versioned, length-prefixed key with account, normalized owner email, and plane name.
The configured account is the default. A command-only account override does not change the environment.
Access remains optional. Owner email is required only when creation makes a personal plane.
Runtime implementation and acceptance remain pending under issue #2462.

## Deployment storage architecture plan (2026-12-15)

The storage worker owns `foundation_storage` and issue #2465 in `foundation_db`. Implementation awaits explicit approval.
[Storage task and proposed checks](../../../.workbenches/sandbox-agent-closure/tasks/07-deployment-storage/task.md)

The owner approved one storage contract for local, Cloudflare, and remote deployments.
The plan defines host-specific `DeploymentManager` selection and typed `DeploymentStoreProvider` pairing.
Each verified identity receives a paired repository and virtual filesystem.
The client and control plane use separate data stores under the same contract.
Each host manager owns its staging or streaming choice, operation order, recovery, and cleanup.
The plan includes equal-path isolation, restart, and selected-adapter bounded-streaming acceptance.
The owner selected `foundation_storage` for the generic contract.
Sandbox and AgentRPC adapters use capabilities from `foundation_db` and `foundation_nativeapis` and reuse `foundation_vfs` traits.
The generic core stays backend-neutral without a dependency cycle or required concrete backend.
Sandbox and AgentRPC use one verified personal plane key with separate repositories and files.
The later Task 07 approval settles the core signatures. Both services now use the existing personal control-plane key.

[Deployment storage plan](deployment-storage.md)

## Approval and assignment

The owner approves implementation of all seven features on December 9, 2026.
The assigned worker owns implementation, verification, and delivery on branch
`spec/100-sandbox-hosts-and-deployment`.
The draft pull request targets `docs/sandbox-operator-guide` (pull request #1617).

## Delivery

| Feature | State | First required evidence |
| --- | --- | --- |
| 01 Operator and target | In progress | Install the release and select the default or explicit driver. |
| 02 Host registration | In progress | Pair a device and reconnect from a second network. |
| 03 Named routing | In progress | Resolve a saved name and reject an ambiguous name. |
| 04 Project deployment | In progress | Start a Python service and verify the selected guest kernel. |
| 05 Cloud hosts | In progress | Deploy the native and Wrangler Worker examples and verify container isolation. |
| 06 Presets | In progress | Deploy the agent service and receive a streamed response. |
| 07 Address reporter | In progress | Report a change, retry a failure, and use both destinations. |

Start with the operator and host registry, then add named routing.
Continue with host planning, verified artifact transfer, cloud deployment, presets, and address reporting.
Verify the end-to-end cases on the named hosts before recording runtime acceptance.

## Operator name

The updated installer verifies the published macOS Arm64 v0.0.8 archive and installs both executable names.
Both commands report their own names in the installer help.
The download-only option leaves runtime setup to the next command.
Hosted package checks pass on all four targets. Named host driver selection awaits its runtime check.

## Current implementation

- The same release archive supplies both installed operator names.
  [Package verification](https://github.com/ewe-studios/ewe_platform/actions/runs/48161162766)
- The host registry saves a verified identity and a credential reference.
  The first native command registers an authenticated Cloudflare endpoint.
  WireGuard enrollment and outside-network acceptance are pending.
  The Linux and macOS tests move an existing peer to a new User Datagram Protocol (UDP) port.
  A forged packet leaves the saved address unchanged. An authenticated keepalive can change it.
  The corrected macOS fixture passes ten consecutive runs.
  [Linux verification](https://github.com/ewe-studios/ewe_platform/actions/runs/48182214759)
  [WireGuard endpoint issue](https://github.com/ewe-studios/ewe_platform/issues/115)
- A saved route holds the host identity and sandbox identifier.
  The registry checks duplicate names and the route lookup checks the selected identity.
  The operator uses these records for named create, execute, and stop requests.
  The host resolves the selected driver's default root before it starts the sandbox.
  The macOS tests check a registry restart, an ambiguous name, and the selected driver's default root.
  The complete named command snapshot passes the hosted Linux checks.
  The Unix listener tests preserve an existing file and a file that replaces its socket.
  [Unix socket issue](https://github.com/ewe-studios/ewe_platform/issues/1692)
  The first Linux diagnostic stops before tests because the Protocol Buffers compiler is absent.
  The second diagnostic finds two candidate type errors. The local changes correct both errors.
  The next retry mixes two versions of the host session type. The complete session snapshot passes.
  [Named host and operator checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48178246833)
- The Sandboxfile parser recognizes both pinned Worker build selectors.
  The image manifest preserves the nonzero Transmission Control Protocol (TCP) ports that the recipe declares.
  All 24 macOS recipe tests pass.
  The hosted Linux recipe tests pass with the full operator feature set.
  The same build lists every public command in the release package contract.
  [Recipe and command verification](https://github.com/ewe-studios/ewe_platform/actions/runs/48186231535)
  The guest compatibility test checks the architecture, driver, and disk support before transfer.
  Project planning, the single guest upload, and guest runtime acceptance are pending.
- The portable reporter validates the manifest and checks the last acknowledged address.
  Twelve local tests pass. They cover retry timing, restart, public addresses, and destination selection.
  The secure gateway fixture checks a fragmented response and failure status.
  The Cloudflare suite passes all 18 tests. It includes the portable reporter and the generated Domain Name System (DNS) types.
  The destination rejects ambiguous records and verifies the address and proxy mode in the response.
  The generated output check passes.
  The standalone service passes all 21 address reporter tests on macOS.
  It reads the manifest and uses a locked state file. The default replaces the manifest extension with `.state.toml`.
  Run `sandbox-address-reporter --manifest <path>` with the following gateway fields in the manifest.

  ```toml
  [discovery]
  source = "gateway-https"
  family = "ipv4"
  url = "https://gateway.example.net/address"
  ```

  The gateway returns one public address as plain text over Hypertext Transfer Protocol Secure (HTTPS).
  The approved `router-wan` source and outside-network check remain pending.
  [Cloudflare record issue](https://github.com/ewe-studios/ewe_platform/issues/1689)

## Cloudflare Worker publication

The Rust deployer uploads prepared modules to the selected Worker.
The local network tests verify the first upload and the next version update.
They check module names, formats, bytes, and the selected bindings.
The two image choices keep the agent bindings and migration order.
The sandbox-only plan names two classes and builds with the `entry` feature.
The local runtime returns the expected JavaScript response and the WebAssembly result `42`.
The Cloudflare crate passes all 52 tests.
Each Worker upload gets a fresh multipart delimiter from the deployment context.
The shared encoder and the direct Cloudflare upload checks pass on Linux.
[Cloudflare upload checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48181372791)
[Shared upload checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48182773697)
The Rust adapter streams the Wrangler artifact and keeps each module name, format, and byte.
Six local tests check the artifact reader, its limits, and the top-level route table.
Strict Rust lint passes for these tests and the adapter.
The generated sandbox-only project accepts the genuine artifact through `tasks deploy --wrangler-output`.
The task finishes artifact validation before it looks up the deployment credential.
The malformed artifact fails at the multipart boundary check. Both runs remove their staging directories.
The `wrangler-config` task renders the same project plan for the built Worker module.
Wrangler 4.168.0 reads the generated file. The deploy task accepts its artifact and reaches credential validation.
Three product tests check the two image choices, migrations, and the configuration for a built module.
All six existing image reference tests pass through the original library import path.
[Wrangler route issue](https://github.com/ewe-studios/ewe_platform/issues/1691)
[Wrangler update strategy issue](https://github.com/ewe-studios/ewe_platform/issues/1697)
The live deployment and container isolation checks remain pending.

## Cloudflare Worker crate boundaries

The Worker keeps its existing export names while the sandbox and agent crates supply the class behavior.
The combined Worker builds for WebAssembly.
The sandbox-only release builds with locked dependencies and excludes the agent crate.
The local runtime verifies index insertion, listing, and deletion.
The legacy migration fixture verifies that a saved session can stream a reply after migration.
The authenticated Worker entry rejects an invalid token and streams the authorized model reply.
The separate sandbox-only Worker starts a Linux AMD64 Python container in Wrangler.
It lists the container, receives the expected HTTP reply inside it, and streams the result through Exec.
The Stop request ends that container.
The index checks and claims a name during one guarded local storage operation.
Two simultaneous requests produce one sandbox and one `already_exists` response.
The index lists the original identifier. Its Python service answers before the test stops the container.

## Native device invitation verification

The local two-peer baseline completes a WireGuard handshake and exchanges data over an overlay socket.
The two-peer enrollment test now verifies an invitation before it opens the sandbox transport.
The invitation proof checks the device key, expiry, and the configured source address.
The host consumes the invitation after its registration callback succeeds.
The paired transport uses the device keys after enrollment.
All three invitation tests pass on macOS.
All four tunnel tests and the existing three-node mesh test pass.
The reconnect test adds a second peer. It rejects an invalid datagram before it accepts the new port.

The sandbox command still needs the invitation store, enrollment listener, and named WireGuard connector.
The outside-network proof still needs the production enrollment path and a second client network.

## Direct Dark Tower control-plane check

The Mac uses the existing Secure Shell (SSH) helper and a private Unix socket forward.
The released macOS operator passes its archive checksum check.
Dark Tower starts a temporary control plane from the existing Linux executable.
The control plane uses a separate state directory. Probe and List each return Hypertext Transfer Protocol (HTTP) status 200.

The Mac creates Alpine Docker sandbox `66967d8e6e29`.
The guest command prints `dark-tower-sandbox-proof` followed by one line feed.
Stop requires a clean exit and returns success.
The control plane lists no remaining sandboxes.
The Docker daemon reports no container with the sandbox's identifier label.
The server stops and removes its temporary directory.
This check uses the private socket. Feature 02 still needs WireGuard enrollment and reconnect.

## Authenticated local network connection

The Dark Tower user service is `ewe-sandbox-control.service`.
It runs the native control plane on `https://192.168.128.24:7070`.
Its private credential and host identity remain available after restart.
The service uses a certificate for the local area network (LAN) address.
The test does not change firewall rules or the user service login policy.

The Mac reaches the control plane directly over Hypertext Transfer Protocol Secure (HTTPS).
The Mac refuses an unrelated certificate authority before it sends the request.
The trusted connection returns status 401 for a missing or incorrect credential.
The correct credential returns status 200 and the host reports Docker ready.

The operator accepts `hosts add https`. It saves the certificate authority with the host address.
It stores the token in a private file and records only the credential reference.
The Linux candidate builds and the invalid trust test saves no host or credential.
The Linux operator creates sandbox `0d45efbb2151` by name.
A new client process verifies `dark-tower-native-lan` from the guest.
The clean stop removes the container. The unauthenticated registry test leaves no host record.

The first Linux build omits the sandbox guest-network connector.
The corrected build includes that connector. The service upgrade preserves the host identity.
The native Mac operator rejects an unrelated certificate authority and an incorrect token.
Each attempt leaves no registered host and no credential file.
The valid registration saves `dark-tower` in the Mac host registry.
The Mac creates the named Docker sandbox `lan-proof-03426fd6` with identifier `dcd9d90ea3d1`.
A separate Mac process uses the saved host trust and credential.
The guest prints `dark-tower-native-lan` followed by one line feed.
The clean stop succeeds. The control plane list excludes the stopped sandbox.
Docker reports no container with the sandbox identifier.
The Dark Tower service stays enabled, active, and available over the local network.

Strict Clippy still reports existing operator profile warnings.
[Operator profile lints](https://github.com/ewe-studios/ewe_platform/issues/1703)

## Managed enrollment on the native network listener

A Dark Tower candidate issues a signed invitation while it serves traffic.
A fresh Linux client enrolls and reopens its saved identity through mutual Transport Layer Security (mTLS).
It creates a Docker sandbox, receives the expected guest output, and confirms removal.
The existing service still accepts the explicit server certificate and bearer token.
The Linux managed test verifies the streaming lifecycle in five repeat runs.
The Linux mutual authentication suite passes all 23 tests.
A fresh server certificate passes strict OpenSSL verification from the Mac.
The protected operation returns HTTP 401 without a client certificate.
The managed service restarts with its earlier valid certificate. Its enrolled client reconnects.
The Mac enrolls a fresh registry from one signed string.
It rejects altered, expired, and reused invitations without saving a host or key.
Separate client processes create, execute in, and stop Docker sandbox `615e4daa82a5`.
The guest prints `dark-tower-managed-mtls` followed by one line feed.
The upgraded client also registers with explicit server verification and a bearer token.
Sandbox `3ab418b2bb2a` prints `dark-tower-explicit-bearer` followed by one line feed.
Docker removes both containers. The Mac removes both test registries.
The local two-peer WireGuard check passes with both saved authentication modes.

## Default storage and the Docker runtime

The Linux release-form operator installs its embedded guest below `$HOME/config/ewe_sandbox`.
The operator starts Docker in clean homes with short and long paths.
The client verifies `clean-home-docker` followed by one line feed and confirms Docker removes both containers.
Neither home uses sandbox path overrides. The existing Dark Tower services stay active.

The focused Linux suite passes 52 tests.
A saved registry reopens its original host, route, and credential without copying data.
The upgraded Mac command chooses `config/ewe_sandbox` in a clean home.
In the existing home, it reopens `dark-tower` without a registry override.
The original registry remains byte-for-byte identical.
Use Mac build digest `bd9fece70aa2a386b9c5a12c7f8c6a93e114b81236bdbe5b3b0eed7244906e11` to identify these checks.

The repository download script retrieves the published v0.0.8 package and sets the Bash path for both shell modes.
The official v0.0.8 script installs `agent_sandbox` and leaves the shell profile unchanged.

## Native listener arguments

The Linux listener checks pass 14 tests for native connections.
The command test accepts the new address, port, and driver flags and rejects conflicting arguments.
A wildcard listener with a verified advertised endpoint accepts managed enrollment and protected requests.
A host with several available addresses requires an explicit advertised endpoint.

The Linux WireGuard test closes the direct connection and reopens the saved sandbox name through the tunnel.
Both authentication modes run the expected guest command and stop that sandbox.
[WireGuard named lookup issue](https://github.com/ewe-studios/ewe_platform/issues/1708)

## Enrollment command boundary

Issue [#1765](https://github.com/ewe-studios/ewe_platform/issues/1765) tracks the failed command boundary check.
Native enrollment now converts the invitation lifetime from seconds.
The operator feature set passes all three boundary checks on macOS.
The managed enrollment test passes. The operator issues one-use invitations for 600 default seconds and 73 configured seconds.

## Vault Transit workflow check

Issue [#1773](https://github.com/ewe-studios/ewe_platform/issues/1773) tracks a false failure after the Vault Transit test passes.
The workflow accepts the successful test and rejects a failure, a skip, or a missing case.
The shell regression passes. The hosted Sandbox E2E job passes Vault Transit and the full sandbox run.
[Hosted result](https://github.com/ewe-studios/ewe_platform/actions/jobs/148544900150)
## Driver selection and staged release images

A Linux preview installs the recipe-built guest and Firecracker kernel into a clean home.
The installer registers the disk as `linux-build` and the kernel as `build-kernel`.
A signed invitation registers one wildcard HTTPS listener on Dark Tower.
The saved host runs a Firecracker guest with kernel `6.1.155` and a Docker container.
Each sandbox runs its expected command and stops.
A Mac with a clean home enrolls through the local network and repeats both sandbox lifecycles.
The Firecracker guest reports kernel `6.1.155`, and both sandboxes return the expected output.
The final sandbox list is empty, and Docker removes the test container.
The catalog and archives come from the local release staging directory.

The focused Linux tests pass 12 checks. They cover driver restriction, image selection, and a damaged archive.
A damaged archive leaves the previously verified image and kernel tags available.
Published-asset downloads and boots on the other platforms and architectures remain open.

### Build release guests and kernels

The release workflow builds a Linux guest and two driver kernels on each supported Linux processor.
A catalog identifies the release and records each archive checksum.
The publisher checks all archive and catalog digests before it makes a draft public.
The package check boots the installed release image with the named Firecracker kernel.

Dark Tower builds the AMD64 guest, Firecracker kernel, and libkrun kernel from the release recipes.
All three archive checksums and their internal checksums verify.
A tagged preview installs the staged AMD64 Firecracker artifacts into an empty home directory.
An enrolled client starts the named Firecracker guest and reads Linux 6.1.155 and the expected program output.
The same registered host also starts a Docker sandbox. The client stops both sandboxes.
A Linux test rejects a missing or incorrect catalog and verifies that a draft survives an upload failure.

The hosted package matrix and Arm64 runtime proof remain open.
The staged artifact proof does not publish the release.


## Post-merge sandbox checks

The exact master baseline fails all seven Linux Clippy profiles and the source-boundary test.
The initial repair passes all seven strict Clippy profiles and four Linux test profiles.
The two WebAssembly checks that needed a registry download pass on retry.
The hosted Windows and macOS package checks remain open.

A focused Linux suite checks the new kernel preflight and the unpack lifecycle.
The unpack test passes ten repeats with explicit input shutdown.
The earlier input pipe stalls in one of five isolated repeats.
[Unpack input shutdown](https://github.com/ewe-studios/ewe_platform/issues/1711)
[Kernel selection preflight](https://github.com/ewe-studios/ewe_platform/issues/1713)

## Installed package checks


The integrated Linux installer profile exposed three strict Clippy errors.
The repair keeps the staged release image support in the image feature profile.
[Installer profile checks](https://github.com/ewe-studios/ewe_platform/issues/1714)

Strict Linux Clippy and all nine focused installer tests pass.
Hosted macOS validation remains open.


### Cloudflare stream guard test

The exact Linux Cloudflare profile found an intermittent failure in the stream guard test.
The original test failed in two of twelve isolated runs.
[Stream guard verification](https://github.com/ewe-studios/ewe_platform/issues/1715)

Strict Linux Clippy and twenty isolated repeats pass.
All 423 tests in the Linux Cloudflare profile pass with four test threads.
The default run passes this regression, then stalls in separate control tests.
[Parallel control test issue](https://github.com/ewe-studios/ewe_platform/issues/1550)

### Package doctor selectors

- Package verification #1716 runs all three doctor selectors against the extracted operator.
  The check accepts an unavailable driver and requires the exact selected reports.
  Windows, macOS, and both Linux package jobs hit the old help-format check.
  The signed macOS preview package passed the new check. The exact hosted rerun uses `7d450fcfa`.
  [Prior package matrix](https://github.com/ewe-studios/ewe_platform/actions/runs/48277499313)
  [Nonpublishing rerun](https://github.com/ewe-studios/ewe_platform/actions/runs/48284497297)

### Shared Rust release catalog

The release task generates catalog version 2 and keeps version 1 readable.
The installer uses the versioned Alpine and Linux kernel names.
Two catalog library tests and three release tool tests pass on Linux.
The Rust task verifies all six real AMD64 and Arm64 archives and writes the catalog checksum.
The one-shot and saved named Firecracker guests report Linux 6.1.155 and Alpine 3.22.8.
A Sandboxfile rebuilds from the installed Alpine name.
The named guest stops and the host list is empty.
The Arm64 archive check uses the hosted package output.
[AArch64 package and archive build](https://github.com/ewe-studios/ewe_platform/actions/runs/48284497297/job/148243960554)
[Catalog correction](https://github.com/ewe-studios/ewe_platform/issues/1722)

The same lifecycle passes with the catalog built from all six real archives.
Catalog SHA-256 is `47827ffa76dd4af8610bd0676ff3c3e860531b796e17fa18495012abd4c4af41`.

### Extended operator profile

The Linux operator profile passes strict Clippy on all targets.
All 575 operator integration tests pass with four test threads.
[Operator lint findings](https://github.com/ewe-studios/ewe_platform/issues/1703)

### Windows package checks

The package extracts one operator and checks its relative file name.
Archive and help fixtures pass. The Windows hosted rerun remains open.
[Windows package issue](https://github.com/ewe-studios/ewe_platform/issues/1729)

### Secure registration command

A fresh Linux registry accepts a signed invitation with `hosts add NAME`.
A separate process lists the host by its saved name using mutual Transport Layer Security.
The explicit native registration command passes the same test.
Malformed input and plaintext explicit addresses fail before the registry is created.
The disposable listener and registry are removed.

### Tagged Windows package verification

The Windows package passes the archive, command alias, driver, image, kernel, and client connection checks.
The tagged build succeeds. Its final check expects a catalog option that the Windows client does not expose.
The revised packaging script checks the Windows client connection option and keeps the catalog check on Unix hosts.
The platform fixtures pass. Run the hosted package checks before publication.
[Windows package issue](https://github.com/ewe-studios/ewe_platform/issues/1729)

### Local control plane discovery and diagnostics

The current implementation uses the resolved configuration directory for local discovery and logging.
The first network start prepares the local certificate and publishes the endpoint after bind.
The default socket remains available when no discovery record exists.
Bare `hosts` reads saved names and also probes the discovered local listener.
Native `serve` appends startup and safe request stages to `logs/server.log`.
Independent control plane and slave levels default to DEBUG.

An isolated Linux build on Dark Tower verified the default and custom log paths.
Separate client processes found the Unix and mutual Transport Layer Security listeners.
The missing image test records the request name and failure stage without its environment value.
The log appends on restart and has mode 0600.
An isolated systemd user service also records startup and the failed create in the private file.
Named host output preserves a failed registration. A malformed discovery record blocks the local client.
The standalone slave trace goes to standard error. The managed listener removes its record at shutdown.
The loopback and wildcard listeners each pass implicit Docker create, execute, stop, and empty list.
The wildcard listener publishes the reachable address of the Linux default route.
The Docker guest receives its TRACE setting while the control plane log stays at DEBUG.
The installed Dark Tower binary and hosted matrix still need verification.
[Local sandbox operation guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md)

### Cloudflare Create progress

A typed client reproduced delayed progress against a local Cloudflare Worker with a real Docker container.
It received preparation and substrate start events about 3 microseconds apart after a four-second settle wait.
The request-owned candidate passes the WebAssembly build and the live client check.
The client received acceptance, a preparation heartbeat, and substrate start after 13.03 seconds.
It received one ready result and stopped the container.
The same Worker passes the missing token, wrong token, missing sandbox, and malformed identifier checks.
The deployed Worker check remains open.
A separate test closed the local client socket during preparation. The container stayed active.
[Cloudflare disconnect cleanup issue](https://github.com/ewe-studios/ewe_platform/issues/1733)
[Cloudflare container guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md)
[Cloudflare Create progress issue](https://github.com/ewe-studios/ewe_platform/issues/1732)

### Native create progress and deadlines

A native client receives acceptance, artifact progress, and guest stages on one response stream.
The four socket scenarios pass. They cover advancing bytes, repeated updates, silence, and a fixed deadline.
The artifact cancellation test removes the partial download and keeps a verified file.
An isolated cold Firecracker create reports its first bytes in one second.
It verifies the 44,279,576-byte kernel and 107,986,944-byte root file system in the same operation.
The guest is ready after 96 seconds. It reports Linux 6.1.155+ and Ubuntu 24.04.3 LTS.
The sandbox identifier is the only standard output from create. Stop leaves an empty list.
The Docker-hosted native control plane sends acceptance before guest readiness.
A real Docker guest runs its command and stops through that control plane.
The exact Linux operator profile passes strict lint and all 585 integration tests.
The isolated network test verifies the real root file system download.
The response-head timeout test passes on macOS. All 16 Connect RPC socket tests pass on Linux.
[Cold Firecracker create](https://github.com/ewe-studios/ewe_platform/issues/1730)

## Remote workload transfer

Feature 04 now specifies client-side paths and one remote guest upload. Implementation and remote boot acceptance remain open.

### Windows registry files

The Windows sandbox profile failed four file-backed tests with storage or credential errors.
The repair adds native Windows offset reads and writes.
The private file store requests a protected owner-only access rule before it writes data.
Focused tests cover cursor isolation and rejection of an inherited credential file.
Seven related Linux tests and strict native file system Clippy pass.
The access-control calls type-check for Windows. The Windows runner still needs to run the tests.
[Windows registry repair](https://github.com/ewe-studios/ewe_platform/issues/1734)

### Linux sandbox feature check

The hosted Linux job passes all seven explicit strict lint runs.
Cargo Hack exits on signal 9 before it lists any feature combination.
The sandbox package now uses its explicit feature profiles and includes the public operator profile.
The scoped planner accepts the change. The hosted three-platform run remains open.
[Linux sandbox feature check issue](https://github.com/ewe-studios/ewe_platform/issues/1735)
The Windows native application programming interface job runs the native file offset test. [Windows file issue](https://github.com/ewe-studios/ewe_platform/issues/1734)

### Hosted sandbox nested lock check

The hosted audit stopped before it scheduled any package tests.
Three nested Cloudflare workspaces needed the logging dependency entries.
All 40 tracked nested workspaces pass full locked metadata after the lock update.
[Hosted nested lock issue](https://github.com/ewe-studios/ewe_platform/issues/1737)

### Hosted sandbox boot check

The four platform package checks and release catalog assembly pass.
The packaged operator boots the default Firecracker guest. The guest prints the expected text.
The cleanup comparison flags the newly created record store parent and skips later boot checks.
The revised comparison checks record entries and other runtime directories. The fixture passes.
The hosted verification remains open.
[Hosted boot check issue](https://github.com/ewe-studios/ewe_platform/issues/1738)

### Native filesystem path policy

The native filesystem supports host paths for a trusted entry point.
Rooted instances keep the existing containment checks.
The Linux native filesystem suite passes all 22 tests. Strict lint also passes.
The sandbox settings and remaining storage migrations are open.
[Sandbox filesystem issue](https://github.com/ewe-studios/ewe_platform/issues/1739)

### Static Linux release guest

Both Linux package jobs fail before they build the guest archive. The host client export lacks the control feature gate.
The export now shares the module gate. The AMD64 musl guest builds with release options.
The hosted package verification remains open.
[Static guest build issue](https://github.com/ewe-studios/ewe_platform/issues/1740)

### Sandbox settings filesystem

Settings discovery reads the cache, registry, and program paths through the injected foundation filesystem.
The command and nested-host entry points construct that filesystem.
A memory fixture detects a legacy cache that exists only in its filesystem.
All 19 Linux host tests, strict operator lint, and the WebAssembly Cloudflare build pass.
The 40 tracked nested dependency graphs resolve with locked metadata.
The TLS, diagnostics, and remaining filesystem changes are open.

### Native metadata without following the final link

The native filesystem can inspect a link without reading metadata from its target.
The rooted test rejects access through a linked parent.
All 23 Linux native filesystem tests and strict lint pass.
The TLS and diagnostic paths will use the verified metadata operation.

### Managed credential directory storage

- The operator injects the native virtual filesystem (VFS) before it opens credential paths.
- The same VFS supplies settings discovery and scopes the managed credential directory.
- The VFS rejects final links and preserves the Unix owner and mode checks.
- The native VFS tests cover directory creation, missing paths, links, and unsafe modes.
- Linux passed 24 native VFS tests and 17 serve tests with this change.
- The Linux operator test verified managed TLS and local discovery cleanup across separate processes.
- Strict Clippy checks passed for the native VFS tests and all operator targets.

### Diagnostic log storage

- The listener opens the log and lock through the injected native virtual filesystem (VFS).
- The tracing writer holds the same exclusive lock across rotation, truncation, and append.
- Linux passed 25 native VFS tests, 18 serve tests, and the separate-process managed listener test.
- Strict Clippy checks passed for the native VFS tests and all operator targets.
- Run Windows diagnostics on the Windows host audit to verify the platform file access checks.

### Bound the Sandboxfile input read

- Image build opens the recipe through the injected native virtual filesystem (VFS).
- The read uses the configured recipe limit plus one byte to detect larger input.
- Linux passed 26 native VFS tests and the oversized-recipe command test.
- Strict Clippy checks passed for the native VFS tests and all operator targets.

### Workload delivery on the native control plane

The native receiver checks the target before it reads archive bytes.
It stages and verifies the upload in the injected virtual filesystem.
A test uses separate client and host roots. It checks both verified guest files through the host root.
Short uploads and a changed kernel digest preserve the pre-existing host file.
A separate Dark Tower run transfers one 14,880,155-byte archive and boots the verified disk and kernel.
The guest reports Linux 6.1.155 and Alpine 3.22.8. Stop leaves an empty list.
A native Docker project deploy starts a program and updates the same sandbox on a second deploy.
The native control plane reserves a private listener and links it to the sandbox identifier.
A Dark Tower Firecracker run transfers 28,850,034 bytes and returns ten consecutive authenticated Python responses.
The guest reports Linux 6.1.155 and Alpine 3.25.0. Stop leaves an empty list.
An identical guest redeploy returns the same identifier. A changed guest disk needs a new name.
The separate-machine acceptance remains open.

### Feature 04 client transfer

The public client selects a verified host and checks its capabilities before it sends an artifact.
The deploy command reads a project, program archive, or disk and kernel from the client.
The Linux public deployment test checks the guest disk and kernel digests on the receiver.
Separate memory filesystem roots isolate the client inputs, archive, and host storage.
The test rejects an incompatible target before upload. The receiver rejects damaged and incomplete uploads.
An isolated Dark Tower Firecracker run transferred one 14,880,155-byte archive.
A second same-machine run enrolled an independent client with a signed invitation.
It used managed Transport Layer Security (TLS) and a saved host name.
The guest reported Linux 6.1.155 and Alpine 3.22.8. Stop left an empty host list.
The Python directory test uses a Linux AMD64 base from Docker Hub.
The base digest is `sha256:fbf2c61c22a913e496b04e7cba07834d2b927f92970b5d2b68fdb1f648773474`.
The client sends the recipe and Python source. The program runs on an independent Firecracker guest.
Inside the guest, an HTTP request returns the expected text. Redeploy preserves the identifier.
Stop leaves an empty host list.
A managed TLS run uploads the Python guest and fetches `/os-release` twice with `deploy fetch`.
Both bodies match and show Alpine 3.25.0. Stop leaves an empty host list.
The stable managed TLS preview also serves the uploaded Python directory.
Two named fetch requests return the exact program response. Stop leaves an empty list.
The supported WebAssembly control and Cloudflare build check passes.
[Optional strict WebAssembly lint](https://github.com/ewe-studios/ewe_platform/issues/1744)
The separate-machine client runs Linux AMD64 in Ubuntu 24.04 with the matched Arch Linux runtime.
An Apple Silicon Mac runs that container under macOS 27.2.1 and OrbStack 2.2.5.
It uses a saved managed TLS host on Dark Tower.
The 404-byte Python directory upload initially times out at artifact preparation.
After the verified default kernel cache entry is copied, the same upload returns the expected Python response.
The 28,850,034-byte explicit guest upload returns Linux 6.1.155 and Alpine 3.25.0.
The client refuses the incompatible Arm64 kernel before any artifact upload.
Both sandboxes stop cleanly. The isolated host lists are empty.
A later signed Apple Silicon package passes both transfers with a warm and an empty default kernel cache.
[Cold default-kernel timeout](https://github.com/ewe-studios/ewe_platform/issues/1753)
The public Ewe Python base remains open.
[Remote workload guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md)

### Sandbox record files

- The native control plane opens its record directory through the injected virtual filesystem (VFS).
- Record writes use a new temporary file and publish it with a single rename.
- Linux passed 20 native host tests and the separate-process managed listener check.
- Strict Clippy passed for all operator targets.

### Sandbox package manifest

- Declare the published logging version in the workspace dependency.
- Linux passed locked metadata and the focused Cargo archive check with local workspace patches.
- The hosted publish dry run needs a new check with this change.

### Native filesystem leases

- Project records, host credentials, and listener discovery use a virtual filesystem (VFS) handle for the file lease.
- The VFS keeps its exclusive lock until that handle closes.
- A source check covers filesystem access in diagnostics, local credentials, and sandbox records.
- The VFS tests cover exclusive access, legacy permissions, and rejection of symbolic links.
- Linux passed 28 VFS tests, 21 native host tests, and nine registry tests.
- The managed listener check passed across separate processes. Strict operator Clippy passed.

### Cloudflare progress test lint

- The hosted Linux audit rejects unchecked duration subtraction in the Cloudflare progress test.
- The test now checks the timing subtraction and keeps the same tolerance.
- Linux strict Clippy passed for the hosted Cloudflare test profile.

### Managed enrollment state storage

- The enrollment service opens its state and trust directories through the injected virtual filesystem (VFS).
- Linux passed strict operator Clippy, 19 serve tests, and the separate-process managed listener check.
- The upgrade test compares the saved server certificate fingerprint before and after reopening the same state.
- The storage boundary check includes the enrollment source.

### Cloudflare Create storage fixture

- The Linux reproduction reaches the same 10-second timeout as the hosted Windows job.
- The fixed fixture lets the host persist the initial reservation and blocks later updates.
- Both storage tests passed in the exact Cloudflare profile. Strict Clippy passed.
- The hosted Windows audit passed the positional file test and four named credential tests.

### Hosted native API checks

- Disable the unbounded feature powerset for native API builds, Clippy, and tests.
- Keep all explicit runtime profiles and add the native virtual filesystem profile to strict Clippy.
- The Linux runner command passed all six strict Clippy profiles without Cargo Hack.

### Archive extraction through the native virtual filesystem

- Root filesystem downloads and staged releases use the same archive extraction.
- The extractor opens, writes, links, and changes permissions through the injected virtual filesystem (VFS).
- Linux passed 30 native VFS tests, 36 artifact tests, staged release installation, and the source boundary check.
- Both strict Linux Clippy checks passed.
- Cache publication and downloads still use the sandbox host filesystem interface.

### Operator credential files

- Read bearer tokens, explicit Transport Layer Security (TLS) files, and Docker credentials through the injected virtual filesystem (VFS).
- Open Cloudflare token files and resolve Worker entry paths through the same context.
- Linux passed 32 native VFS tests, 49 command tests, staged installation, and the source boundary check.
- Linux passed strict Clippy checks and the minimal command and provider compile check.
### Artifact downloads and staged cache writes

- Download and publish artifacts through the injected native virtual filesystem.
- Linux passed 34 native filesystem tests, 35 focused artifact tests, and the staged release install.
- Two physical Firecracker tests used a warm kernel cache. They imported an Alpine archive and built a Sandboxfile.
- Both guests ran commands and stopped. Issue #1753 tracks the separate cold kernel startup timeout.
- The native filesystem and operator passed strict Clippy checks. The storage source check includes the download module.
- The remaining sandbox host file interface covers image records, kernel publication, and other host file operations.

### Hosted release package verification

- Run 48317555360 passed the Linux AMD64, Linux Arm64, macOS, and Windows package jobs at commit 5331251e6.
- The workflow assembled the typed catalog and ran three installed Firecracker guests.
- The guests printed the expected messages and kernel version 6.1.155. Publication stayed disabled.

### Regular image locks and sparse file copies

- The native virtual filesystem opens and locks an existing image without a wait.
- File copies keep sparse ranges when the filesystem supports them. Copying over the same inode fails before truncation.
- Linux passed 36 native filesystem tests and strict Clippy.

### Native driver filesystem migration

Docker, Firecracker, and libkrun use the injected native filesystem for driver file access.
The native filesystem opens writable guest disks and gives each driver an exclusive file lock.
Driver simulation uses private native roots for fixture files and run directories.
Strict Linux lint passes for the operator, with all three drivers and testing enabled.
All 58 focused driver simulation tests pass.
Dark Tower verifies a Firecracker boot, ten authenticated fetches, and shutdown.
It also verifies a Docker workload update, identifier reuse, and shutdown.
The artifact store migration still owns the legacy filesystem argument used by the two virtual machine drivers.
Firecracker resolves the default kernel before the virtual machine boot deadline begins.
[Cold kernel timeout](https://github.com/ewe-studios/ewe_platform/issues/1753)
[Sandbox filesystem boundary](https://github.com/ewe-studios/ewe_platform/issues/1739)

### Hosted sandbox audit repair

- The contract includes 21 control routes. Workload upload is the only request stream.
- The listener tests use the command entry. An empty, absent or oversized token returns the usage status.
- Remove blocking future drives from archive extraction and diagnostics. Keep the original source boundary checks.
- Linux passed the four reported cases, 37 native filesystem tests, 35 artifact tests, and staged release installation.
- Linux also passed diagnostic rotation, rejected request logging, and both strict Clippy profiles.

### Named slave file access

- The named Linux slave opens its credential and run directory through the injected virtual filesystem.
- Registration and guest service configuration share the asynchronous file boundary.
- Linux passed the real named slave lifecycle, three guest service tests, four boundary checks, and strict Clippy.

### Streamed activation with an empty kernel cache

The deploy command uploads and verifies all archive bytes before activation starts.
The host gives one short-lived receipt to the authenticated client.
A new connection with the same certificate can use the receipt.
A different enrolled certificate and a replay both fail.

Dark Tower starts a Python project from a Linux AMD64 client on the Mac.
The client runs in OrbStack. The host starts with an empty kernel cache.
It downloads and verifies the 44,279,576-byte pinned kernel.
The client sees download bytes and a heartbeat after 209 seconds, with standard timeouts.
The authenticated fetch returns the exact program response. Stop leaves an empty list.
Separate native socket tests show that advancing bytes outlive the idle limit.
Repeated bytes and heartbeats cannot extend the idle limit or the caller's total deadline.
A physical Firecracker test proves rollback after the new program starts and then exceeds the caller's deadline.
The previous program resumes and serves the expected response. Stop leaves an empty list.
The same two-machine arrangement uploads a 28,850,034-byte guest after slow packaging.
It starts Linux 6.1.155, serves Alpine 3.25.0, and stops cleanly.
The stage call opens a new connection to the same verified host.
[Connection after slow packaging](https://github.com/ewe-studios/ewe_platform/issues/1757)
The signed native Apple Silicon package at `44d2e96ee` also passes both transfers.
An isolated Dark Tower host uses the verified warm kernel cache for this run.
The 404-byte project returns `F04 program from the Mac filesystem`.
The 28,850,034-byte guest reports Linux 6.1.155 and Alpine 3.25.0.
The client rejects an incompatible Arm64 kernel before upload.
Both named sandboxes stop. The list is empty and the test listener closes.
The archive checksum is `fc568a28d9a7ec274ee26a4f1363d6be32039306138ec4a6dbec2ab57573752a`.
The native operator checksum is `66ddc026bdc53fd02a8b2e4d7aa42a4eddda52166fcbee61f4758fbe58be6941`.
A second native run starts with an empty default kernel cache.
Dark Tower downloads and verifies all 44,279,576 bytes of the pinned kernel.
The native client reports 624 download updates and a heartbeat at 199 seconds.
Both workloads pass again with the default deadlines. The list is empty and the test listener closes.
[Signed Apple Silicon package](https://github.com/ewe-studios/ewe_platform/actions/runs/48351773132/artifacts/16312461958)
[Cold kernel timeout](https://github.com/ewe-studios/ewe_platform/issues/1753)
[Deployment commands](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md)

### Same-name guest replacement

The selected guest stays active while the host verifies and starts a candidate.
The host compares the previous identifier and publishes the ready candidate under the existing name.
The registry records the selected generation before the host retires the previous guest.
A Dark Tower test starts two different disks under one name.
The previous service still answers after an unready replacement fails.
A retry from the previous saved route returns the already selected guest.
The ordinary restart policy keeps the selection and waits for an explicit deploy.
A focused restart test relaunches the verified selection under the recovery policy.
A deliberate stop remains stopped under both policies.
[Same-name guest replacement](https://github.com/ewe-studios/ewe_platform/issues/1747)

### Injected upload staging on the native listener

NativeWorkloads accepts a caller-supplied asynchronous virtual filesystem.
The server keeps the upload there through receipt verification and issuance.
Program activation streams the verified archive from that filesystem.
Guest activation copies verified disk and kernel members to the native driver root.
The real Unix listener test uses an in-memory upload filesystem and a separate native root.
It checks both staged member digests before activation and both native member digests at launch.
A partial transfer leaves both roots clear. A failed launch removes its native files and preserves the selected guest files.
[Sandbox filesystem boundary](https://github.com/ewe-studios/ewe_platform/issues/1739)
[Deployment guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md)

### #1739 Native path operations

The virtual file system now provides path inspection, listing, modification time, bounded tail reads, and private path locks.
Linux passes 38 native filesystem tests and strict lint.
Artifact, install, and image callers still need to adopt these operations.

### #1758 Native probe fixture boundary

The fake process spawner accepts output writers from its integration fixtures.
Linux passes the two source checks, 11 libkrun tests, and 29 Firecracker tests on the selected source.
The hosted Windows rerun remains pending.

### #1739 Artifact storage and publication

Artifact and kernel storage now use the injected native virtual file system.
Kernel builds and portable exports stage and replace files through the same asynchronous publication path.
Linux passes strict operator lint, 36 artifact tests, and the staged release installation test.
Image store, installer, and host fixture migrations continue separately.

### #1739 Install tools through the virtual file system

Local installation uses the injected native virtual file system for executable staging, verification, and replacement.
Linux passes strict operator lint and both installer tests.
A fresh Tower home installs Firecracker 1.15.0 and the embedded guest from the candidate.
The staged catalog guest reports kernel 6.1.155 and Alpine 3.22.8.

### Native image files and caches

The image store, registry client, and build cache use the injected native virtual file system (VFS).
The image store publishes snapshots and tags only after it stages their contents.
The registry writes each blob through a private directory and checks its size and digest.
Image imports and Sandboxfile ADD stream bounded chunks through the filesystem pool.

The Linux operator profile passes strict all-target lint.
The run passes 79 image tests, 25 Sandboxfile tests, one release test, and 40 native VFS tests.
The legacy host file system field remains until the final host integration.
[Sandbox filesystem boundary](https://github.com/ewe-studios/ewe_platform/issues/1739)

### #1739 Use the Foundation DB record storage interface

The Cloudflare control plane now uses the Foundation DB byte storage interface.
The Worker retains its existing Durable Object keys and values.
Linux passes strict lint and the Cloudflare test selection.
The Worker WebAssembly check passes with all three affected nested lock files verified.
A local Worker creates two sandboxes, lists the surviving sandbox, and stops both.

### Cloudflare disconnect cleanup

The public Worker forwards the Create request signal to its Durable Object.
The Durable Object cancels the request and releases its listener with the response.
A durable pending Create record lets the idle alarm clean up a container if the runtime reports no signal.

Direct workerd reports abort and body cancellation after a socket close.
The local Wrangler Worker stops the observed Docker container with an 18-second idle budget.
The hosted one-slot Worker leaves the sandbox list empty after a client disconnect.
A second hosted Create reaches ready and stops on request.
The restart test expires a pending container and preserves an unclaimed container.
[Cloudflare disconnect cleanup](https://github.com/ewe-studios/ewe_platform/issues/1733)

### #1739 Remove the sandbox filesystem interface

The native control plane reads the Foundation virtual file system from its context.
The old host filesystem trait, native wrapper, and simulation fake are removed.
The short Unix socket path, host registry, doctor probe, and remote installer use injected storage.
Linux passes strict operator lint, source boundaries, the host, doctor, installer, and libkrun tests, and both Sandboxfile fetch regressions.

### Integrated package verification

Nonpublishing run 48351773132 passed at 44d2e96.
Linux Arm64, Linux AMD64, macOS Arm64, and Windows AMD64 packages passed.
Catalog assembly and the hosted installed-artifact boot passed.
The Firecracker boot reported kernel 6.1.155 and ran the program built from the released Alpine image.
The release attachment job skipped.

### #1739 Complete remaining managed file inputs

The address reporter reads its manifest and state through the injected virtual file system.
Project setup and deployment use the same filesystem for the selected roots, credentials, and Worker upload stage.
The guest runner uses this filesystem to read its configuration and executable input.
Linux passes strict lint, the reporter and deployment tests, the runner argument check, and the expanded source boundary.
A real libkrun guest runs with kernel 6.12.62 and Alpine 3.22.8.

### #1761 Reporter fixture lint

The reporter fixtures borrow the response JSON and show collection values when assertions fail.
The narrow reporter profile passes strict lint.

### Physical image fixture checks

The oversized import uses a private image store and verifies that failure leaves no image or work file.
The OCI and Docker export comparison accepts two equivalent spellings of the mount table link.
Both physical tests passed on Tower.
The cold Python test remained in the guest and was stopped after eight minutes.
Issue #1762 remains open for the Python fixture.
All 79 image integration tests passed in a single test thread.

### Native filesystem fixture names

A native Virtual File System (VFS) test now selects a filename supported by the platform (#1768).
All 40 Linux native filesystem tests passed. A physical Mac verified the selected name, read, listing, and link target.

### Native control without a guest driver

Windows slave registration now reads the injected filesystem directly (#1771).
The Linux control-only profile passes the locked build check and strict crate lint.

### Native filesystem transport lint

The native Virtual File System (VFS) inter-process communication profile passes strict lint (#1772).
All 40 native filesystem tests and 14 transport tests passed on Linux.

### Cold Python image import

The physical Docker image import uses a private image store (#1762).
It completed in 89.83 seconds. Python printed 1 in the Firecracker guest and returned status 0.
Two unpack tests and strict sandbox lint passed. The guest and private store were removed.

### Firecracker network diagnostics

Firecracker writes network diagnostics through the injected Virtual File System (VFS) (#1777).
Strict sandbox lint, 30 driver checks, and five boundary tests passed.
A real guest reached a local service through the Firecracker network on Tower.

### Hosted sandbox verification follow-up

All four release archives, the release catalog, and installed Firecracker boot passed at 2b5949a49.
Six strict Linux profiles and the image list test passed after the audit repair. Seven Docker and four nested driver tests passed on Tower.
The new hosted audit and sandbox end-to-end jobs must verify the updated source.

## Saved WireGuard peers

Four native peer tests pass on Linux.
Existing peer keys reconnect after the host and client restart.
A removed device cannot establish a new tunnel connection.
The sandbox command and physical Mac acceptance are separate.

## WireGuard process restart

The overlay stack selects its first Transmission Control Protocol (TCP) port and sequence state from an injected seed.
Seven network stack tests and five WireGuard tests pass on Linux with strict lint.
A fresh client process reconnects to the same running host.
[Issue 1788](https://github.com/ewe-studios/ewe_platform/issues/1788) records the timeout.

## WireGuard local network lifecycle

A Linux command in a Mac container used the native Dark Tower service.
The command enrolled once and reconnected after invitation expiry.
The same expired invitation was refused when a new client tried to enroll.
A fresh process returned the expected guest reply `mac-tower-wireguard-restart`.
Stop succeeded and the final list was empty. The server refused a revoked device.
Direct TCP management returned status 404. The fixture listeners and temporary credentials were removed.
The native Mac and outside-network checks remain open.
[Operator guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-connect-over-wireguard.md)

### Child process log files

Native process launch uses the injected native file system to open append-only child output.
Linux passed 21 native host tests and strict all-target operator lint.
Archive extraction and the guest name server file remain in the storage audit in [#1739](https://github.com/ewe-studios/ewe_platform/issues/1739).

### Guest name server file storage

The native guest uses the injected native file system for the name server file.
The file system preserves non-Unicode path bytes and the operating system error.
A physical Firecracker guest read its configured DNS proxy from `/etc/resolv.conf`.
The guest stopped, the list was empty, and the private fixture was removed.
The guest archive materialization audit remains open in [#1739](https://github.com/ewe-studios/ewe_platform/issues/1739).

### Selective WireGuard device revocation

A shared device name leaves all matching registrations active and lists their public keys.
An operator can revoke a single public key. A unique active device name remains valid.
Two isolated client settings verified that only the selected device loses access.
The other device used its saved sandbox name for a command and stopped the guest.

### Native macOS WireGuard connection

The signed Apple Silicon package from [run 48435304479](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479) enrolled on Dark Tower.
The test verified the archive checksum and code signature. Native enrollment passed on two isolated listeners.
On one continuous listener, fresh processes used the saved registration after the original invitation expired.
The client rejected a separate expired invitation. Name-only command and stop worked for the host default Docker guest.
Explicit Docker selection also stopped by name. The final sandbox list was empty.
A fresh process could not use the revoked enrollment. The fixture removed both machines' test state.
Direct TCP management returned HTTP status 404 on the Tower. The local network proof did not exercise router forwarding.
The full replay used bounded stage diagnostics on Tower. A prior stock replay timed out after expiry.
Track that stock failure in [#1794](https://github.com/ewe-studios/ewe_platform/issues/1794).

## Deploy a project after a local image build

Ordinary program deployment skips the portable image export in the project root.
A complete copied export needs a valid record, matching checksum file, and the recorded disk length.
The export lock identifies an interrupted export in its original directory.
Other files in `builds/` remain in the uploaded program.
The explicit disk and kernel command still transfers both selected files.

The standalone source passes the three workload client tests and strict lint on Linux.
The archive test covers a complete export, a marked partial export, and an unmarked authored disk.
Its original archive still contains the generated members and fails the comparison.

A separate physical check combines this fix with the staged Feature 04 Python base.
Firecracker 1.18.0 starts the installed image and reports Python 3.12.16.
The client builds its image and deploys that same project directory three times.
Each archive is 549 bytes. The service reads the authored file in `builds/`.
The repeat keeps the first sandbox. The third deployment creates a second named sandbox.
Both names stop, and the isolated host list is empty.
[Issue #1793](https://github.com/ewe-studios/ewe_platform/issues/1793)

## Package verification for the WireGuard preview

The nonpublishing release run uses source revision `24ad1f1b7d6a3bd9439a3978364ca71596e49b68`.
It passes the Linux AMD64, Linux Arm64, macOS Arm64, and Windows AMD64 package jobs.
The staged release catalog assembles and the installed Linux AMD64 image boots.
The guest reports Linux 6.1.155 and returns `Hello from your program.` from the Sandboxfile copy.
The signed macOS package is available to the native WireGuard test.
[Release package run](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479) · [Installed boot check](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479/job/148799231497)

### Linux router address discovery

The reporter now accepts `router-wan` with `ipv4` and reads the default gateway through injected effects.
On Tower, all 26 reporter cases passed, including a real address-only gateway exchange and a controlled destination.
Strict all-target lint passed for the reporter service profile.
The public DNS and independent client-network acceptance remain separate.

### Stock native WireGuard probe sweep

One continuously running stock Tower listener accepted three fresh native macOS probes before invitation expiry.
It accepted eight fresh probes after expiry and removed its fixture.
The prior intermittent timeout remains open in [#1794](https://github.com/ewe-studios/ewe_platform/issues/1794).

## Versioned Python release base

The preview catalog adds `ewe/python:3.12.16` for Linux AMD64 and Arm64.
The release job builds both disks from the pinned official Python Alpine image.
It checks each interpreter's architecture before packaging.
A project build records the exact installed base disk checksum in its output.

The catalog producer checks eight real archives and their checksum files.
The complete staged catalog has SHA-256 `383b247c965f4de746004878bdde327d63b51efdb9221b82809f1e355669d5fb`.
The consumer still reads version 1 and version 2 catalogs.
The schema tests, release tooling tests, and strict operator lint pass on Linux.

| Python artifact | AMD64 SHA-256 | Arm64 SHA-256 |
| --- | --- | --- |
| Archive | `807828a3582f8dd56b5cd91538a5937ce1a4a20393fe7d28efe780a6040658f0` | `67583ee5f6dbe6bb2067d33471d0e3766e02450a21a67b2454598ad53c833b9a` |
| Guest disk | `07d3d334982bef0966f327227270f9a9cd6553de226983400c8c7cfef2502bb5` | `377def04f0af38e5f62dcd3ca494bc90258fa5a07e8da93c57221557f4c0d66c` |

Dark Tower installs the complete catalog and boots the AMD64 image with Firecracker 1.18.0.
The interpreter reports Python 3.12.16.
A project builds from the installed digest, deploys through a saved managed TLS host, and returns the expected response.
Both named guests stop, and the authenticated list is empty.

A native Arm64 Linux container builds the pinned recipe without a guest.
An Apple M5 runs a Debian host with nested Kernel-based Virtual Machine (KVM) support.
The package verifies the staged upstream Firecracker executable.
A fresh install selects its Arm64 archives from the same complete catalog checksum.
The saved managed TLS host boots the Arm64 disk with Firecracker 1.18.0.
It reports `aarch64`, Linux 6.1.155, and Python 3.12.16.
The named guest stops, and the authenticated list is empty.

### Windows private-file access control

The native adapter validates the size and alignment of access control entries before it reads them.
The Windows test reopens a private file and rejects one with inherited permissions.
The Windows target compiler accepted the updated adapter. The native Windows runtime check remains pending for #1778.

### Prepare child output before launch

Open child output through the native virtual file system (VFS) before the process launch thread starts the program.
The launch thread takes prepared descriptors and returns an owned child delivery.
Tower ran 22 native host tests, 14 libkrun driver tests, four mount tests, and 12 unpack tests.
The process handoff test drops a delivery after its child starts and checks that the child exits.
The combined source `a0bb324b` passed all 31 Firecracker driver tests, including cancellation in each launch stage.
The package source `b75e49d0` passed both native package forms and the physical cancellation recovery on Dark Tower.

### Report an address from the installed operator

The native package exposes `ewe_sandbox address-reporter --manifest PATH`.
The package check validates the installed name and both file options.
Dark Tower used the archive to run at least two checks against a disposable authenticated endpoint.
The endpoint confirmed one update. The saved state matched the confirmation.
The unauthenticated check failed. The test changed no production records.
The verified operator SHA-256 digest is `c273da29ad16d5f93021166678cf2413bcf2ae1f44ce7449579b850a4e728cd7`.
The test removed the fixture data, endpoint, and disposable credential.
The packaged client also reconnected by name after a private resolver changed the host address.
It ran a Docker sandbox and rejected an unrelated host at a third address.
The linked guide gives the Linux check. The outside-network test remains open.

### Reopen private files on Windows

The hosted Windows test reached the new native test and accepted a file with inherited access.
The existing-file path now verifies access on the opened handle before it returns the file.
The test also checks that rejection leaves the original file unchanged.
A new native Windows run remains required before [#1778](https://github.com/ewe-studios/ewe_platform/issues/1778) closes.

### Apply a guest archive through the native file system

The archive loader uses the native virtual file system (VFS) for ordinary file changes and directory scans.
Whiteout processing reads one directory entry at a time. Archive writes use bounded chunks.
Tower passed the archive cases and a physical Firecracker Sandboxfile build with guest execution.

### Prepare guest mount paths through the native file system

The virtual file system (VFS) creates ordinary mount paths and checks the guest resolver entry.
Linux still mounts the kernel file systems through its mount operation.
Tower passed all four guest mount tests and ran a Firecracker guest with the current static guest program.
The reporter integration also ran three separate-file-system transfer checks.
These include a live control listener with memory staging and native driver materialization.

### Route an ambiguous name from the installed operator

Two independent Hypertext Transfer Protocol Secure (HTTPS) control planes ran on separate loopback ports on Dark Tower.
The archived operator enrolled them as `darktower` and `lab`. Each started a Docker sandbox named `build`.
The unqualified execution failed and listed both hosts. Neither sandbox recorded its command.
Qualified commands returned `reply-from-darktower` and `reply-from-lab` from the respective guest files.
Duplicate creation on `darktower` failed and the original reply remained available.
Both sandboxes stopped and both final lists were empty.
See [Enroll a Linux host](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-enroll-a-linux-host.md).

### Keep the guest listener socket ownership

The guest records the socket device and inode when it binds the path.
Shutdown uses the host's socket identity check before removing the entry.
The baseline deleted a regular file that replaced the socket path.
The repaired guest removes its own socket and preserves the replacement.
Both guest tests, five host Unix listener tests, and strict operator lint passed on Tower.

## Feature 05 Cloudflare native program delivery

The local Durable Object and Docker fixture verifies the typed delivery and service calls.
It reads a bodyless readiness response and a later Python response.
Concurrent verified receipts for one name select one candidate and remove the losing candidate.
Simulated time verifies expiration of disconnected receipt parts.

The ordinary client also passes against local workerd through a private Transport Layer Security (TLS) relay.
The client registers the endpoint, deploys the named Python program, and fetches `cloudflare-ordinary-cli-python`.
The repeat uses the same identifier. The client stops the program and the final list is empty.

The hosted test registers two independent projects in one Cloudflare account.
The two registration commands use the same syntax and different protected endpoint and token files.

```sh
ewe_sandbox hosts add cloudflare edge-a --endpoint https://edge-a.example.com --token-file /path/to/private/token-a
ewe_sandbox hosts add cloudflare edge-b --endpoint https://edge-b.example.com --token-file /path/to/private/token-b
ewe_sandbox deploy --host edge-a --name verified --timeout 180 ./project-a
ewe_sandbox deploy fetch --host edge-a --name verified /version
ewe_sandbox deploy --host edge-b --name verified --timeout 180 ./project-b
ewe_sandbox deploy fetch --host edge-b --name verified /version
```

| Registered project | Expected response | Observed response |
| --- | --- | --- |
| `edge-a` | `cloudflare-project-a-python` | `cloudflare-project-a-python` |
| `edge-b` | `cloudflare-project-b-python` | `cloudflare-project-b-python` |

The repeat on project A keeps its original identifier.
Project B returns its response after the client stops project A.
The client stops project B and both lists are empty.
Pinned Wrangler and Rust Worker publication through the project authority remains pending.

[Operator guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#deploy-a-program-to-a-registered-cloudflare-project)


### Hosted program fixture cleanup

| Project | Worker script | Worker deployment version | Container application identifier |
| --- | --- | --- | --- |
| `edge-a` | `ewe-f05-a-12bidaer` | `f665d643-bdc6-484a-aa03-62200d9251c8` | `a03c1c18-ae0e-433b-a7ad-31bd33443f8a` |
| `edge-b` | `ewe-f05-b-12bidaer` | `9d550467-b6a5-4146-8465-bf16f37eb8ee` | `a03394c8-530a-49f4-9ffa-f6225d1d456e` |

Both Worker deploy lists return a provider not-found result after removal.
The account container list omits both application identifiers.
Each fixture image query returns no entries.
The two image repositories used digest `sha256:60c3b1ba2be8c7e8b3db1c94d2e33008be810c5d225e150552c5089340196f86`.
The teardown removes both fixture credentials from the client and deployment scratch.

### Final source verification

The rebased program source passes strict Linux and WebAssembly (Wasm) checks.
Four local receipt, lifecycle, and preflight tests pass.
The final Worker bundle and static guest pass three local workerd and Docker fixtures.
The Python fixture verifies HEAD status 204, GET status 200, and an independent GET status 404.
The race starts with a named generation. Two replacement receipts compete, and only one succeeds.
The ordinary TLS client replay returns `cloudflare-ordinary-cli-python` and keeps its identifier.
The hosted run uses the program candidate before the final source rebase and lint corrections.

### Repeat the native WireGuard connection with matching packages

The Mac and Tower used the macOS Arm64 and Linux AMD64 packages for `24ad1f1b`.
The [package run](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479) supplies both archives.
The Mac used its existing local network. Tower used one disposable listener and its own configuration directory.
The Mac received a TLS 1.3 response before the signed client asked to enroll.

The first help command after an idle period took 14.786 seconds.
The next three help commands took 0.007, 0.006, and 0.006 seconds.
The system caches were not reset. All commands used the same signed file on the same external volume.

One instrumented replay recorded the following times after the Mac client process started.
The Tower clock events were compared with Mac process times.

| Time | Observed event |
| --- | --- |
| About 5.4 seconds | The invitation returned to the Mac. |
| About 41.3 seconds | Tower first accepted the client's bootstrap TCP connection. |
| About 47.8 seconds | Tower wrote the bound peer record. |
| About 60.9 seconds | Tower received the first WireGuard initiation and replied. |
| 75.7 seconds | The Mac received the enrollment result. |

All three pre-expiry probes in that replay passed.
The first post-expiry process did not return before its 40-second harness limit.
The Tower trace showed no new incoming WireGuard initiation during that interval.

Three uninstrumented enrollments then completed in 66.17, 4.85, and 17.42 seconds after invitation receipt.
All nine probes before expiry and all twelve probes after expiry succeeded.
The first probe after expiry took 27.85 seconds. The other eleven took 0.75 to 1.39 seconds.
The subsequent Create command returned an error after 5.702 seconds. The harness kept only a connection error category.
The fixture removed both private roots. The isolated listener no longer bound its port.

A separate replay used the same packages and a fresh listener on the same port.
The Create client received Accepted, SelectingDriver, and Preparing.
It exited with code 125 after 32.586 seconds.
It reported a silent stream and no progress for 30.010 seconds.
Tower recorded acceptance and reported the Docker guest ready 211 milliseconds later.
A fresh authenticated List showed the guest ready.
Listener shutdown removed the guest. The Docker inventory confirmed that its identifier was absent.
[Issue #1808](https://github.com/ewe-studios/ewe_platform/issues/1808) tracks this separate Create failure.
The earlier 5.702-second result remains unclassified.
The matching package completed Create through a separate Tower Unix listener.
The local command returned success, List showed the guest ready, and Stop left an empty list.

### Verify the stock installed operator name

The native Mac used the packaged `ewe_sandbox` command for three Create attempts.
Two attempts saved exactly one matching host and sandbox route each.
Separate name-only Exec processes returned the expected text.
Separate name-only Stop processes left both lists empty.

The third attempt missed the terminal update and saved no route.
An authenticated List found the ready guest.
Stop with the verified guest identifier left an empty list.
Both private roots and the disposable listener were removed.

### Verify private files on native Windows

The [native Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/48456559027/job/148857013858) tested `dc7df8fca03e31fa3ada41a97063f72ef95aec6f`.
The `private_windows_file_reopens_and_rejects_inherited_acl` and positional cursor tests passed.
[Issue #1778](https://github.com/ewe-studios/ewe_platform/issues/1778) is closed.

## Check a prepared Cloudflare program runtime

The earlier two-project run used a preprovisioned container that supplied Python.
Its program declared Alpine. That result proves scoped upload and name isolation.

The new guide separates image preparation and program upload.
The provisioning command records the container base and approved executable names.
The program recipe names the same pinned Python image and starts `python3`.
The project's Dockerfile checks Python 3.12.16 before it builds the runtime image.

A local workerd and Docker run used separate provisioning and program directories.
The ordinary client returned `cloudflare-ordinary-cli-python` and kept the identifier on repeat.
A different base, a different digest, and an unapproved executable each failed preflight.
The Worker log shows no additional stage requests during the three rejections.
An independent fetch returned the original response. Stop left an empty list.
This run verifies the runtime contract locally. Publication of Worker modules stays open.

## Check the guest startup procedure in the hosted suite

The independent Linux gate on `85a5cbcf` passes 451 tests and reports two failures.
This change updates the contract for the new unary StartWorkloadProgram procedure.
The guest router has 16 procedures. The host router has 23.
The test still restricts streamed requests to workload transfer.
The separate file system boundary failure remains open for the shared VFS repair.
[Hosted sandbox test job](https://github.com/ewe-studios/ewe_platform/actions/runs/48463940104/job/148871026655)

### Keep guest startup and archive file operations at their native boundaries

The [sandbox job](https://github.com/ewe-studios/ewe_platform/actions/runs/48463940104/job/148871026655) found future drives in two guest file operation paths.
[Issue #1816](https://github.com/ewe-studios/ewe_platform/issues/1816) tracks the repair.
Guest startup and archive workers use native paths through the Foundation synchronous file system adapter.
The asynchronous methods use the same primitives on the existing file system work pool.
The source guard, mount cases, archive cases and strict Linux checks pass.
A fresh static Linux guest runs the physical Firecracker Sandboxfile test in 99.93 seconds.
The [hosted Linux sandbox tests](https://github.com/ewe-studios/ewe_platform/actions/runs/48468715564/job/148887983854) passed 453 cases at `8c0e8f99b`.
They include the boundary guard and the native byte whiteout test. Issue #1816 is closed.

### libkrun trace receipt (#1822)

The [Linux sandbox job](https://github.com/ewe-studios/ewe_platform/actions/runs/48468715564/job/148887983854) passed all 453 integration tests at `8c0e8f99b`.
Its separate libkrun step booted Linux 6.12.109, printed the guest marker and returned exit code 7.
The firmware trace assertion failed after those checks.
The workflow now uses one trace file per process and requires a successful firmware library open.
Six physical Linux replays passed the new trace check.
The previous check failed in two of those six paired trials.
The [hosted libkrun job](https://github.com/ewe-studios/ewe_platform/actions/runs/48474947250/job/148908124594) passed at `1850c477e`.
It confirms the guest marker, Linux 6.12.109, exit code 7, the firmware open and runtime directory cleanup.
[Issue #1822](https://github.com/ewe-studios/ewe_platform/issues/1822) is closed.

### Native WireGuard terminal response checks

The exact 24ad1f1b package pair still shows an intermittent stock reconnect delay on the local area network (LAN).
One run enrolled in 12.783 seconds and completed three new-process List calls before expiry.
Its first List after the invitation expired exited 125 with a deadline indication at 58.524 seconds.
The harness did not keep the full error for that List call. It did not send Create.

A second stock run enrolled in 47.103 seconds.
Its first List after invitation expiry completed in 28.408 seconds.
All ten ordinary named Create calls then saved one route each.
New processes used only the name to run the guest command and stop it.
Each final List was empty. The fixture removed the client state and host instance.

An instrumented Mac client completed ten lifecycles against the diagnostic Tower server.
It completed ten more against the stock Tower package.
The former run used the original short wait and does not count as an expiry test.
The latter verified a fresh saved-host List after the 120-second invitation expired.
It took 33.952 seconds.
Both used the same native LAN topology, an enrollment-only listener, and the original 30-second Create idle limit.

The trace recorded timestamped byte counts through the decoder and the Create event poll.
Neither instrumented run reproduced the missing terminal event from [issue #1808](https://github.com/ewe-studios/ewe_platform/issues/1808).
The routes and guest state were removed after each run.
[Issue #1794](https://github.com/ewe-studios/ewe_platform/issues/1794) also stays open.

### Custom connector connection limit

The Linux regression showed that the HTTP task passed no connect limit to a custom connector.
The task now supplies the configured limit to the connector and the subsequent Transport Layer Security (TLS) handshake.
A local silent peer exercised the handshake wait with a 200-millisecond limit.
All nine focused network tests and the strict AWS-LC profile passed.
[Issue #1829](https://github.com/ewe-studios/ewe_platform/issues/1829) tracks this repair.
The saved-host List delay and the missing terminal Create event still require separate physical verification.

### Stock WireGuard socket trace

A separate test used the signed 24ad1f1b packages on the Mac and Tower.
After the invitation expired, a new List process completed in 14.335 seconds.
Tower received a 148-byte handshake initiation 12.808 seconds after the process started.
It sent the 92-byte response 2 milliseconds later.
It received the first protected packet 50 milliseconds after the response.
Clock alignment used the shortest measured round trip, 181 milliseconds.

A separate stock run traced only the Tower WireGuard socket.
Four ordinary Create calls completed, saved a route, and supported name-only Exec and Stop from new processes.
Each final List was empty and the test removed the fixture.
The test retained the 30-second Create silence limit.
The original intermittent failures remain open in [#1794](https://github.com/ewe-studios/ewe_platform/issues/1794) and [#1808](https://github.com/ewe-studios/ewe_platform/issues/1808).

### December 12 stock WireGuard replay

The signed packages from run 48435304479 used the same Docker guest on Dark Tower.
Four Unix socket calls and four saved WireGuard calls all showed the final `SlaveReady` event.
The Unix socket calls finished in 2.33 to 2.51 seconds. The WireGuard calls finished in 2.94 to 4.79 seconds.
A ninth call verified name-only Exec and Stop from fresh Mac processes.
After each stop, List showed no sandbox. Docker showed no container for any of the nine sandbox identifiers.
Two fresh Mac processes listed the host 122 seconds after invitation creation. They took 0.95 and 0.76 seconds.
The replay used the local network. Issues #1794 and #1808 remain open.

### Feature 05 prepared Worker publication

The native client builds a private copy of the project before it transfers the modules.
It preserves the selected tool version, source hash, module names, and each module hash.
The registered project checks the publication authority before the build or upload.
The authority owns the provider credential and the account scope.
Each receipt fixes a candidate script name. The project selects one ready candidate per workload name.

The local authenticated remote procedure call (RPC) test streams three-byte module chunks.
The provider fixture confirms script upload, scoped address activation, and exact script deletion.
The test denies deletion through a different project identity and verifies empty staging.
The native build fixture builds both exact recipe selectors and checks distinct JavaScript and WebAssembly modules.
The test does not publish a Worker in the provider account.
The hosted two-project publication, service response, disconnect expiry, and simultaneous activation receipts remain open.

### Feature 06 versioned service catalog

The catalog resolves `agent_rpc` and `ewe/agent-rpc:0.0.5` against the same platform entry.
The producer checks each referenced release archive and its checksum before it replaces the catalog.
Earlier operator catalogs remain readable.
The installer keeps the original verified catalog bytes and its checksum beside the activated assets.
A failed reinstall leaves the previous verified catalog and tags in place.

The staged Open Container Initiative (OCI) index contains both Linux architectures.
The test matches each image's executable to the binary used in its independent native service test.
Both native targets return three ordered model-fixture events and the terminal event.
The OCI archive remains private and has no published registry tag.

Real AMD64 and Arm64 Firecracker guests boot Linux 6.1.155 and execute the packaged agent binary.
The Arm64 archive SHA-256 is `b774088521e1a8ddb37d384ca9d7c0ed279c86b4d03f9239c046921870d52dd0`.
The bundled AMD64 operator installs a staged version 4 catalog and runs the exact named guest image.
That staged catalog covers Firecracker. The complete cross-platform release catalog and ordinary preset delivery remain open.

### Temporary WireGuard gateway lease

Dark Tower ran an isolated WireGuard service built from `81526b540ec60f695fa64c42dd35102204090bc0`.
After the User Datagram Protocol (UDP) listener bound port 42705, the router granted a 45-second lease on external port 42705.
The Network Address Translation Port Mapping Protocol (NAT-PMP) reply confirmed the same internal port and a 45-second expiry interval.
The router acknowledged immediate release with a zero-second lifetime.
The listener exited and the test removed its private settings directory.
The check requested only one temporary UDP mapping.

The router returned a globally routable Internet Protocol version 4 (IPv4) address.
Two external address services saw the same address.
These observations show no evidence of carrier-grade network address translation on the measured path.
No independently routed, enrolled client was available. Offsite handshake and authenticated sandbox access remain open.

### Feature 05 hosted publication through the native project authority

The test uses the signed Worker publication source and the configured account.
The caller uses an authenticated local Remote Procedure Call (RPC) to the native authority.
The authority uses an existing Wrangler OAuth profile for the provider call.
Each policy accepts the same workload name and rejects the other project before upload.

| Project | Provider candidate | Response | Provider read after cleanup |
| --- | --- | --- | --- |
| A | `ewe-f05-a-71137b3cb3db-candidate-da903ca8c551` | `proof-a` | HTTP 404 |
| B | `ewe-f05-b-71137b3cb3db-candidate-287163a28479` | `proof-b` | HTTP 404 |

Both candidates serve the expected body through the hosted Worker route.
Both project staging roots are empty after the authority removes the candidate.
The test uses sequential Wrangler-selector invocations.
The test creates no container application or registry image.
The full command-line path through Workerd and concurrent activation remain open.

A second test keeps both candidates live during publication.
It streams the Wrangler JavaScript module and the Rust Worker build modules to the two authorities.
The Rust modules include JavaScript and WebAssembly (Wasm).

| Project | Provider candidate | Response | Provider read after cleanup |
| --- | --- | --- | --- |
| Wrangler | `ewe-f05-a-c9f45ac28f80-candidate-cb0835104e37` | `proof-a` | HTTP 404 |
| Rust | `ewe-f05-b-c9f45ac28f80-candidate-e627ee89e214` | `f05-prepared-rust` | HTTP 404 |

Both foreign project calls fail before publication.
No Worker remains after the two authority cleanup calls.

### Feature 06 native preset lifecycle

The preview accepts `ewe_sandbox deploy --host fixture --name assistant --preset agent_rpc`.
The client and execution host use the same staged release catalog.
The client selects `ewe/agent-rpc:0.0.5` for the reported driver and architecture.
An authored `FROM ewe/agent-rpc:0.0.5` selects the same version.

| Execution driver | Artifact and actual service result |
| --- | --- |
| Docker AMD64 | The private registry serves the selected Open Container Initiative (OCI) digest. Both commands keep the same sandbox identifier. |
| Firecracker AMD64 | The staged disk boots with Linux 6.1.155. Both commands keep the same sandbox identifier. |

An independent authenticated request receives capabilities through the returned workload route.
Each successful deployment also returns the expected model fragments and terminal completion.
The Firecracker test denies a different provider address and a missing reference before upload.
The Docker test denies a missing reference before upload.
The existing named service stays reachable after each denial.
The test stops each sandbox and gets an empty final list.
The disposable model Worker returns HTTP 404 after cleanup.
The native presets have no public asset claim at this checkpoint.
Cloudflare preset activation and ordinary Arm64 service activation remain open.

A separate Mac connects directly to the Linux control plane with its trusted certificate and caller credential.
It reads the Docker agent through the exact returned route.
It receives the three model fragments and terminal completion before teardown.
The integration snapshot passes strict Linux checks, 20 workload tests, one preset parser test, and two file tests.

### Native Mac offsite preparation

The first LAN check used the public route on a disposable native Mac profile.
The router granted external and internal UDP port 60514 for 120 seconds.
The private issuer completed in 0.30 seconds. The public-route enrollment probe reached its deadline after 12.06 seconds.
Tower observed no successful input or output on the test WireGuard socket.
The router acknowledged deletion. The isolated listener stopped and its state was removed.

A second listener used port 34137. Native Mac LAN enrollment passed in 19.50 seconds.
A fresh named list passed in 1.29 seconds through the LAN route.
In that disposable registry, the test replaced only the UDP destination with the granted public endpoint.
It verified all other parsed fields and credential bytes, including the enrolled identity, were unchanged.
The Mac did not leave the LAN during the bounded window. No offsite handshake or sandbox request ran.
At 08:04:09 Coordinated Universal Time (UTC) the final lease expired. The deletion request returned NAT-PMP result 2.
Tower stopped the listener and removed its state. The Mac removed the temporary client profile.

### Sandbox end-to-end check repairs

The Linux slave stream-limit case passes on the local Linux host. The test
uses the hosted feature set `testing,cloudflare,slave`. Its two unrelated
program fixtures now set the optional preset field to `None`.
[#1844](https://github.com/ewe-studios/ewe_platform/issues/1844)

The Vault Transit test passed on the hosted Linux runner. The workflow
reported a failure in its output check after the test. This branch now uses
the check from `9189a05da`. The check accepts a long passing log and rejects
a skipped, missing, or failed test. Exact hosted verification is pending.
[#1773](https://github.com/ewe-studios/ewe_platform/issues/1773)

### Cloudflare publication authority address

The native authority test accepts an endpoint with a trailing slash.
The product Worker accepts preflight and stages the ordinary named workload
from the macOS operator. The same route previously returned HTTP 404
before upload. Full Worker activation remains open.
[#1846](https://github.com/ewe-studios/ewe_platform/issues/1846)

The hosted Vault Transit step passed at `24fcf6f37`.
The named test ran and Cargo reported one pass. A later push superseded
the other end-to-end jobs.
[Vault job](https://github.com/ewe-studios/ewe_platform/actions/runs/48511183172/job/149029572266)

The activation test timed out after it staged the module. The authority
reported successful cleanup, but the provider still listed one candidate.
The test removed it and confirmed HTTP 404. Keep the activation acceptance
open until cleanup and publication coordinate per receipt.
[#1847](https://github.com/ewe-studios/ewe_platform/issues/1847)

### Release writable guest image locks

The hosted Linux sandbox suite passed 455 tests and failed the writable image lock test (issue #1849).
The test could not reacquire the image lock directly after its owner dropped it.
The virtual file system now returns an exclusive lock guard to the Firecracker and libkrun drivers.
The guard releases the lock explicitly when the last owner drops it.
The regression keeps a forked child alive while the parent releases and reacquires the lock.
The exact native file system regression passed on macOS.
The Linux sandbox suite still needs a hosted replay.

The Linux Firecracker plan also needs a debug representation for the lock guard.
The Linux fork regression passes with this correction.
The writable image regression passes in the provider profile and the hosted Linux feature set.

The provider profile now handles published Cloudflare Worker records (issue #1860).
It reports the existing Cloudflare provider and the canonical Worker driver name.

### Phone hotspot WireGuard trials

The native Mac used the same disposable identity after it moved from the local network to a phone hotspot.
The private listener became unreachable, and an outside observer reported a different public IPv4 address.
The authenticated List started at 10:26:15 UTC and timed out. Tower suspended during that request.
The socket trace contained a 32-byte send and no successful receive in the bounded request window.

A second fixture used a temporary systemd inhibitor for sleep and idle. The sandbox service still ran as the normal user.
The Mac enrolled over the local UDP path and passed a fresh authenticated List in 1.32 seconds.
The fixture changed only the saved UDP destination. It checked the registered identities, certificate trust and credential bytes.
On the hotspot, a fresh process tried List at 10:41:49 UTC and returned a deadline error with exit 125.
Tower showed no suspend entry and received no datagrams on the test socket in the measured request window.
The positive local control had successful receives on the same socket.

The gateway acknowledged release of both UDP mappings. Both listeners and private states were removed.
The inhibitor released when its fixture ended. The tests changed no persistent power settings.
The outside-network handshake and authenticated request remain open.

### Local socket and authenticated network discovery

The native server publishes the versioned `.server.json` inventory after every bind succeeds.
It keeps the private socket when the operator requests a network listener. `--no-socket` disables it.
The client reads legacy `.server` records and uses the socket first when available.
It can also select an authorized HTTPS entry by transport.
Legacy TCP and WireGuard management appear in the inventory and retain explicit authorization.

A Dark Tower fixture used a private custom socket beside explicit certificate and bearer authentication.
It created a Docker guest through the socket, listed and executed it through HTTPS, and stopped it through the socket.
The contender with the same socket failed and released its network port. The first server remained available.
A network-only restart used the saved profile for bare List without a new enrollment.
Windows uses the supported network transport while [#1861](https://github.com/ewe-studios/ewe_platform/issues/1861) tracks a private local transport.

### Dark Tower service upgrade

Dark Tower runs the native operator built from `90ec3ef34f179927da004c439d5dfc05cae2fda3`.
Its SHA-256 digest is `a7a518787dac6df0bf007f275547738b3c4ea6fae1935a214a6e6acf571fed39`.
An authenticated List confirmed zero guests before the user service restarted.
A reversible user-service override preserved the existing state, port 7070, certificate, private key and bearer authorization.
The configuration directory published a mode-0600 `.server.json` with Unix and HTTPS management entries.
A fresh interactive shell passed bare List. Explicit HTTPS and the existing named profile also passed.
The old executable and service settings remain in a private backup.

### Keep Cloudflare slave requests in the Worker request

The hosted Cloudflare acceptance failed while the Linux container slave was listening (issue #1859).
The same failure reproduced with the pinned tools on a local Worker.
The WebAssembly container adapter now performs its own request-scoped port fetch.
It returns the response as a stream and preserves typed port errors.

A clean local Worker passed the ordinary create, command and stop case.
A separate traced run reported preparation 13.04 seconds before the started event and reached Ready.
The local probes left no containers or listeners.
The strict minimal WebAssembly sandbox check and four native transport tests passed.
The hosted Cloudflare suite still needs a replay.

### Windows local management feasibility

The native Windows Server 2025 probe passed in the `foundation_sandbox` audit for commit `4749fcc0c`.
It verified owner duplex input and output, cross-account denial, first-instance collision, and removal of the temporary account.
The product transport adapter, discovery, and the installed command tests remain open under [#1861](https://github.com/ewe-studios/ewe_platform/issues/1861).
[Native Windows test job](https://github.com/ewe-studios/ewe_platform/actions/runs/48533473920/job/149110755250)

### Sandbox runtime profile verification

Issue #1866 repairs the runtime initializer after hosted Linux job 149110755313 reported a strict lint failure.
Dark Tower passes strict all-target lint for `slave,cli,testing`, `cli,provider,testing`, `installer`, `libkrun,libkrun-runner,testing`, and `operator-cli,testing`.

### Observe offsite WireGuard packet delivery

A native Mac enrolled on the local network and completed an authenticated List with its disposable device identity.
The fixture changed only the saved UDP destination to the address and port returned by the gateway.
A capture of packet headers on Dark Tower confirmed that the local control test reached the selected network interface.
On the phone hotspot, the Mac's public IPv4 address changed and the private enrollment listener became unreachable.
A new process started List at 11:59:11 UTC. It reached its deadline and exited with status 125.
Dark Tower remained awake. During the observation window, its interface and WireGuard socket saw no inbound datagram for the fixture.
The gateway acknowledged a zero-lifetime request. The test removed its listener, capture, inhibitor, and disposable credentials.
Offsite authenticated access remains open.

### Compare both WireGuard packet observation points

A fresh local List passed from the signed native Mac client with a disposable enrolled identity.
Mac and Tower captures saw the corresponding 148-byte handshake datagrams on the local network.
The gateway and two independent public address services agreed on the Tower address.
The gateway held the same internal and external UDP port through lease renewals.
The saved client route used this address and port with the original enrolled identity and certificate.
The phone hotspot made private enrollment unreachable. The Mac route to Tower used an existing virtual network interface.
The signed client started a fresh List at 12:27:34 UTC. It reached its deadline after 19.884 seconds with exit 125.
The Mac capture saw two 148-byte outbound datagrams, at 12:27:45 and 12:27:50 UTC.
Tower's network interface and the WireGuard socket saw no matching datagram.
The sleep inhibitor remained in use and the journal had no suspend event in the observation window.
The gateway acknowledged release. Both captures, the listener, the inhibitor, and the disposable credentials were removed.
Authenticated offsite access remains open.

### Worker publication cleanup after disconnect

The project authority owns verified module files until the provider write completes.
Cleanup waits for the same receipt and rejects a later replay of the removed receipt.
The Durable Object also serializes activation and the expiry alarm for that receipt.
The name index still selects one candidate for a project.

The local native test pauses a provider write after it receives the module bytes.
It drops the publication caller, resumes the provider, and verifies ordered cleanup.
The same test fails before the fix because the provider receives deletion before publication finishes.
The seven native authority tests and the strict WebAssembly Cloudflare lint pass.
Ordinary deployment through two hosted projects remains a separate acceptance check.

### Windows private management endpoint

The Windows operator derives a private pipe from the serving account and the resolved settings directory.
The local discovery record lists that pipe only after it binds successfully.
A bare List and an explicit socket selection use the same private endpoint.
When a network listener is configured, HTTPS and the private pipe share one control plane.
The `--no-socket` option retains the existing network-only mode.
The native Windows audit runs the operator profile and the standalone command fixture.
The combined operator profile passes an all-target Windows GNU compile check.
The native Windows runtime and copied operator checks remain open until the hosted audit runs.

### Verify delayed Worker publication cleanup

The exact #1847 authority ran through ordinary Workerd and two separate native project policies.
Both projects registered on the installed command with independent fixture credentials.
In two live attempts, the first named deployment reached the publication path and returned a deadline before Ready.
Each authority completed cleanup. The provider returned zero candidate scripts for both scopes before fallback cleanup.
A second provider query confirmed empty scopes. The authority confirmed empty staging and removed all fixture credentials.
The timed repeat returned after 11.834 seconds. The authority received Publish and Cleanup together.
Both authority responses completed 547 milliseconds later.
The paired winner check stays open under [#1873](https://github.com/ewe-studios/ewe_platform/issues/1873).

The original native authority suite passes ten consecutive runs on macOS.
The overlap regression pauses the first provider upload, disconnects its caller, and starts cleanup.
The second receipt publishes while the first receipt still holds its lock.
First cleanup removes only the first candidate. The second candidate remains available.
Repeating cleanup for either receipt makes no extra provider delete request.
The simulated provider inventory and the staging directory are empty after both cleanups.
All eleven tests in the expanded suite pass. The overlap case also passes 25 consecutive runs.
[Operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects)

### Native Cloudflare transport lint

The Linux audit builds the package but fails strict lint in the `cloudflare,testing` profile.
The port transport now moves its source into the native client.
The WebAssembly build retains its separate source for direct requests.
The original strict Linux profile, minimal strict WebAssembly profile, and four transport tests pass.
[#1875](https://github.com/ewe-studios/ewe_platform/issues/1875)

### Verified Windows private management

The copied Windows operator passes bare List using the private pipe.
It passes with a private listener only and with a simultaneous authenticated network listener.
The test rejects a competing listener and a changed discovery record. It replaces stale discovery on restart.
The transport rejects a different account and a foreign-owned pipe. It releases pending operations before rebinding.
A sandbox created through the private pipe appears through the authenticated network listener.
The other Windows operator tests include three separate failures. The four Windows private management tests pass.
[Native audit of commit `7c76f4cd4`](https://github.com/ewe-studios/ewe_platform/actions/runs/48552676618/job/149178674883)

### Windows project publication fixtures

The native Windows operator profile ran the authority tests.
Two fixtures failed while they used the same local network runtime for the provider and the authority.
The scoped provider fixture now controls the provider replies through the network client interface.
The authenticated caller still uses a real local Hypertext Transfer Protocol (HTTP) connection.
The seven Linux authority tests and strict lint pass. A native Windows rerun remains pending.
[#1876](https://github.com/ewe-studios/ewe_platform/issues/1876)

### Stream Worker publication in its request

The WebAssembly Hypertext Transfer Protocol (HTTP) transport starts streamed Fetch in the active request.
The generated client drives the request sender and response receiver with the protocol tasks.
The request body still uses a bounded pipe. The caller still owns its deadline.
The native socket suite passes 16 tests. The native request suite passes 10 tests.
The new tests send across multiple pipe windows and confirm the deadline drops a pending input.
Local Workerd receives the typed archive stream and validates its digest for both ordinary client deployments.

The live provider test deploys two independent projects in 5.520 and 4.217 seconds.
Each named workload returns its own expected reply.
An unapproved replacement fails. Both previous deployments continue to serve their expected replies.
Both ordinary Stop calls succeed, and both later List calls return empty.
Provider readback finds no scoped candidates before fallback cleanup.
The authority leaves no staged archive. The fixture removes its credentials and configuration.
The Worker module digest is `4d23bba8d451e13ebc6dd3395dc4e2721c8b31bbc8c913b99579c205462404eb`.

The check retries transient provider status 404 during registration of the public route.
[Issue #1881](https://github.com/ewe-studios/ewe_platform/issues/1881) tracks that provider readiness gap.
A separate controlled replacement crosses the caller deadline before publication returns.
The canceled call still replaces the old winner in Workerd. [Issue #1880](https://github.com/ewe-studios/ewe_platform/issues/1880) tracks that lifecycle gap.

### Check a staged Worker route before selection

The disposable preset address returns HTTP status 404 when no Worker serves it.
Cloudflare's response contains a ray identifier and the text `error code: 1042`.
It omits the error type header.

The native publication authority checks the expected address before returning the candidate.
It sends no provider credentials and follows no redirects.
It retries the provider route error within the configured deadline.
An application response with status 404 passes the route check.
When the candidate stays unavailable, the authority removes it before returning an error.
The control plane can only select a candidate after the authenticated publication call succeeds.

Pinned Wrangler 4.170.0 serves plain JavaScript and JavaScript with a separate WebAssembly module on macOS.
A locked Rust Worker also serves its distinct reply through the same local runtime.
Thirteen native publication and build tests pass on macOS.
They cover the route timeout, cancellation, separate project scope, and both source snapshot selectors.
The route retry regression fails with zero probes if the authority skips verification.
The restored path passes with the two expected probes.
The ordinary operator proof requires two disposable registered hosted projects for all four source formats.
[Operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects)

### Keep the selected Worker after an interrupted replacement

A real Workerd test runs two registered projects and delays the second publication in project A.
It confirms that the expired request cleans publication 2 and the saved route still serves publication 1.
Both projects stop normally and return an empty list.
The 13 native Cloudflare routing tests pass.

The paired hosted test uses the ordinary operator and Cloudflare publication authority.
The tested WebAssembly module has SHA-256 `388cb9804ba9f6975e7644df81e0841d4477762366cd9783e0a931940b41946b`.
Both projects deploy and return distinct expected replies.
The operator rejects an unapproved replacement and reports a deadline for the deliberately delayed approved replacement.
The saved project A route still serves the first workload after the deadline.
Both Stop commands succeed. Both saved lists are empty. Independent provider readback shows zero live candidates in both scopes.
The fixture removes its temporary credential files and stops its local processes.
[#1880](https://github.com/ewe-studios/ewe_platform/issues/1880)

## Windows image list result

The exact hosted Windows check passes for commit cddc2f68.
The image-list fixture verifies exit 125 and the unsupported-platform message.
The operator profile passes all 285 tests.
The installed operator discovers its private pipe and preserves network authentication.
The pipe and the HTTPS listener use the same manager.
The account isolation and pending-operation cleanup tests pass.
[Windows test job](https://github.com/ewe-studios/ewe_platform/actions/runs/48562511184/job/149227150132)
[Image-list fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1877)

The macOS job also passes for the same commit.
It verifies the image-list success path in a 397-test operator profile.
[macOS test job](https://github.com/ewe-studios/ewe_platform/actions/runs/48562511184/job/149227150045)

The same native Windows operator run verifies cleanup of resources owned by the receipt.
It also verifies activation of the scoped workers.dev route.
[Authority fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1876)

### Feature 06 native preset with a hosted model

Dark Tower runs the ordinary named `agent_rpc` preset on an AMD64 Firecracker host.
The operator has SHA-256 `ee778b7b5b8ea4aabb826d3a0a67b5dd6e116259941b8e7fdb75cadcd4bc4943`.
It uses the installed version 4 catalog and selects `ewe/agent-rpc:0.0.5`.
The saved authenticated route returns capabilities, ten model text events, and successful terminal frames.
A disposable, bearer-protected Worker calls real Workers AI with `@cf/meta/llama-3.3-70b-instruct-fp8-fast`.
The exact `FROM` recipe keeps the sandbox identifier.
The operator refuses a different model endpoint and a missing credential before upload.
The first workload remains available after both refusals.
Stop succeeds, the saved list is empty, and the scoped process and credential checks pass.
Cloudflare reports that the disposable Worker is absent after deletion.

### Feature 06 ordinary Arm64 activation on Apple M5

An Apple M5 starts an isolated Debian 13 Arm64 host with nested virtualization.
The host verifies Kernel-based Virtual Machine (KVM) application programming interface (API) version 12 and creates a virtual machine.
Package run `48548562287` builds source `43cdf5535`.
The complete Arm64 Linux package checksum list passes. Its operator SHA-256 is `29505f93229cf209877cfa2753f3e52920aa81fabeedcf5eefe9c2703814b693`.
The installer verifies the staged Arm64 guest and kernel, and the prepositioned Firecracker 1.18.0 monitor.
The ordinary named preset deploys and its authenticated route returns capabilities and creates an agent instance.
The exact `FROM` recipe keeps the identifier. The same grant denial checks leave the service reachable.
Stop succeeds, the named list is empty, and the Linux host reports no Firecracker process before power-off.
The test removes the temporary disk, the duplicate package, and its credential files.

The Arm64 `ChatStream` call returns a typed transport timeout from the workload relay.
The outer Debian host also times out before receiving an HTTP response from the hosted model endpoint.
Arm64 hosted model streaming remains open. The successful Tower model receipt does not close it.
The named Cloudflare preset passed on x86_64 through the project task; see [the live pass](#live-cloudflare-named-preset-on-master-3f39418f3-2026-12-12). This Arm64 host did not run the Cloudflare path.
The second-preset scenario remains open because the catalog currently accepts only the agent service base.

### Create the implicit Unix listener directory

The Linux operator test exited before the control plane could publish a listener record.
The exact hosted image reproduced the startup error on Dark Tower.
The child exited with code 125. The kernel reported that the socket parent did not exist.
The server now prepares the implicit socket directory through its injected filesystem before binding.
The test still rejects a tampered record while the socket is available.
[#1888](https://github.com/ewe-studios/ewe_platform/issues/1888)

### Release owned file locks before child execution

A parallel sandbox test sometimes fails when it immediately reacquires a private registry lock.
The same device selection passes in isolation.
The Linux filesystem test reproduced the retained lock while a forked child remained alive.
The test passes with an explicit unlock when the owned guard drops.
The sandbox registry, publication and installer consumers now use the guard.
[#1890](https://github.com/ewe-studios/ewe_platform/issues/1890)

### Managed OAuth host registration

The shared Rust client supports Cloudflare Access discovery, authorization, and grant renewal.
The native operator uses a private credential file and a temporary loopback callback.
Its authenticated host probe completes before it saves a new registration.
A repeated sign-in can replace the grant only for the same saved host identity.

The portable contract tests verify provider metadata, callback state, key proof, grant rotation, and rejected resource changes.
The Linux socket test rejects the wrong host header and state before accepting the valid browser reply.
The shared code also compiles for WebAssembly.
A public Cloudflare Access browser sign-in remains a separate acceptance check.
The staged Linux profile passed 3 OAuth tests, 28 command-line tests, and 5 boundary tests.
Strict Clippy passed for all targets in that Linux profile.

### Feature 05 personal Cloudflare control plane

The installed operator loads the project's typed plan and its prepared Worker artifact.
It reserves a unique Worker name in the project registry before it uploads the script.
The staged script denies requests until the Access application supplies its audience.
The provider binds the Access application to the immutable Worker identifier.
The initial exact email allow rule and Managed OAuth registration are part of that application.
Redeploy reads the existing application and preserves edits to its policy.
The client registers the provider endpoint through Managed OAuth.

A native provider fixture verifies the initial policy, a read-only check after a policy edit, and rejection of another Worker destination.
A signed assertion test verifies the intended application and rejects the same assertion at a second application.
Hosted acceptance requires two disposable personal Workers and two approved identities.

The native operator passes strict all-target lint.
The existing container command checks and the missing-email check pass on Dark Tower.
The Worker passes strict WebAssembly lint with the nested lock.

### Verify the personal Worker integration checks

The Linux sandbox installer suite found provider timeout setup inside the personal Worker command.
The command now shares the native Cloudflare deployment client setup.
Strict Auth lint accepts the assertion type binding.
The Cloudflare demo lock records the Worker's direct Auth dependency.
The Linux installer profile passes its boundary scan and all 172 profile tests.
[#1903](https://github.com/ewe-studios/ewe_platform/issues/1903)

### Native Windows Managed OAuth and sandbox checks

Dark Tower booted a disposable Windows Server 2022 guest with the published platform launcher.
Rust reported the native `x86_64-pc-windows-msvc` host at revision `dc2425b8b3769b9cada00c7d293f8a0e5200fca9`.
All seven Windows sandbox test profiles passed.

| Features | Passed tests in the main integration target |
|---|---:|
| Defaults | 70 |
| `testing` | 182 |
| `cli,testing` | 205 |
| `operator-cli,testing` | 288 |
| `installer` | 100 |
| `cloudflare,testing` | 314 |
| `deployment-registry-files,deployment-registry-db-tests` | 78 |

The separate native Managed Open Authorization (OAuth) run passed all three contract tests.
The loopback case rejected the wrong host and state before it accepted the expected callback.
The test used an injected browser and provider.
An actual Cloudflare Access browser sign-in remains open.
The guest did not use the hosted account-provisioning precondition.
The [published launcher tag](https://hub.docker.com/r/ewestudios/ewe-platform-ci-windows/tags?name=hash-ead932daaece8b88c323) matches the exact Tower manifest.

### Preset execution architectures

The version 4 catalog requires both Linux architectures for Docker and Firecracker.
Cloudflare Containers requires Linux x86-64.
Catalog validation rejects a missing supported row and a Cloudflare Arm64 row.
The eight release tests and two producer task tests pass.
The version 3 operator release continues to use its guest and kernel catalog.
The version 4 preset assets remain staged.
See [issue #1884](https://github.com/ewe-studios/ewe_platform/issues/1884).

### Attach the preset release archives

The attachment task reads the validated version 4 catalog.
It checks each guest disk, kernel and Worker module archive and its checksum file.
The release tools tests cover missing checksums, digest mismatches and unlisted files.
A local publication simulation attached all 38 files for five preset rows.
The files included four previously built operator packages and the prepared preset archives.
The version 3 operator release uses its existing attachment set.
The public preset registry references and publication remain pending.
See [issue #1889](https://github.com/ewe-studios/ewe_platform/issues/1889).

### Personal Worker live provisioning and client discovery

The ordinary command creates a disposable Worker, container, and Access application.
Provider readback confirms the immutable Worker destination and one exact initial email policy.
The original client receives HTTP status 403 and Cloudflare error 1010 before Access discovery.
The operator now identifies its Cloudflare requests with its product name and version.
The same endpoint returns the Managed OAuth challenge and matching protected-resource metadata.
The repaired client completes dynamic registration and opens the system browser.
The first callback window expires before the client can save a credential.
Two authenticated deployments and the ordinary workload lifecycle still need hosted verification.
[#1909](https://github.com/ewe-studios/ewe_platform/issues/1909)
Provider readback confirms that the Worker, Access application, container, and registry image are absent.
The test removes its local private files. It saves no browser grant.
The exact source passes strict Linux lint and all three Managed OAuth tests.

### Personal Worker browser sign-in retry

The operator on Dark Tower opened Cloudflare Access in the Mac browser.
The operator completed sign-in and saved the host as `personal-test`.
A new operator process ran `ewe_sandbox list --host personal-test` and returned an empty list.
An anonymous request to the same List operation received status 401 and an Access challenge.
Cloudflare reported one email policy for the selected Worker.
After cleanup, Cloudflare returned status 404 for that Worker.
The test found zero matching Access applications, containers, or registry images.
The test removed its saved host credential and browser callback request.
This run covered one identity and one Worker. Two-Worker isolation and the workload lifecycle remain open.

### Windows Worker module uploads

Native Windows passed a module upload that continued for more than six seconds.
A stalled source returned its idle error. An active source also stopped at its configured total deadline.
See [issue 1926](https://github.com/ewe-studios/ewe_platform/issues/1926).

### Feature 06 second program preset

The version 5 catalog declares a project file, command arguments, and a port.
The preview client and host check the same program recipe before activation.
Dark Tower used the existing Python identity service and a digest-pinned Docker image.
Both the command selector and the versioned Sandboxfile returned `service-preset` through the saved service route.
The second deployment retained the first sandbox identifier. The operator removed the sandbox after verification.
The public 0.0.9 catalog contains the standard guest images and kernels.
The prepared preset catalog remains separate.
[Program guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-deploy-a-program-preset.md)

### Personal Worker email grant

The operator added a second exact email to one live personal Worker. A repeated grant left the complete policy unchanged.
The application kept its original user and restrictions. Cloudflare recorded separate allowed logins under both users.
The second user completed browser sign-in with an empty client registry. A fresh client process listed sandboxes on the protected Worker.
The shared project registry serializes administrative writes. Independently copied registries still require coordination.
Both users created a container sandbox, ran a command, and received their own expected output.
Both users stopped their sandbox. The protected list then returned zero entries.
The deployment allowed one running container, so the checks ran in sequence.
Issue #1935 tracks concurrent writes from independently copied registries.

### Personal Cloudflare grants and credential storage

The library verifies the signed caller email and computes the personal host key.
On Linux, two concurrent grant requests retained both emails.
After an interrupted provider update, a new coordinator recovered the pending grant.
A native credential store rejected stale replacements and removals.
The hosted grant route and independent client sign-ins still need a live test.

### Personal host registration and renewal

An independent memory registry and credential store completed sign-in and renewal on Linux.
A failed second renewal preserved the last sign-in and the host record.
The native registry separated two owners with the same name and a guest with access to both hosts.
Both command forms rejected an insecure endpoint and an obsolete bearer-token option.
The runtime check built the Worker for WebAssembly. Hosted provisioning and coordinated remote policy edits still need verification.

### Earlier registration and grant provider checks

The earlier registration adoption test no longer applies. Remove that fixture and verify rejection without modifying saved routes.
The Access policy client builds for WebAssembly. Three Linux tests confirmed policy preservation, application ownership, and repeat grants.
The generated client also builds for WebAssembly after the repair in issue #1944.

### Select an owner for a named host

The operator accepts `--host-owner` and `--host-user` for named sandbox operations.
Two Linux routing tests pass on Dark Tower.
Two simulated control planes each create a sandbox named `build` under the same host name.
Stopping one sandbox preserves the other route. The test uses separate host credentials.

### Rehearse the candidate preset inventory

The manual release workflow accepts a preset producer run. Its catalog task verifies the complete inventory before installation.
The Dark Tower fixture supplied five preset rows and 38 release files.
A clean Linux installation stored an exact copy of the candidate catalog.
Four release tool tests pass. Public preset image references and the hosted producer remain open under issue #1889.

### Compile the policy provider in the agent Worker

The generated Cloudflare clients use the Worker fetch transport on WebAssembly. Native hosts keep their threaded transport.
The complete sandbox Worker compiles with the typed Cloudflare Access client.
Five generator tests and three native provider tests pass. See issue #1952.

### Hosted preset release archive validation

The release task verifies the compressed digest and parses the prepared Worker upload before it replaces the catalog.
Four release task tests pass on Linux. One test gives invalid bytes their correct checksum and verifies that the previous catalog survives.
The live named deployment through the project publisher passed on master `3f39418f3`; see [the live pass](#live-cloudflare-named-preset-on-master-3f39418f3-2026-12-12).

The Firecracker artifact job builds the publication client without the control feature.
The client now uses its injected idle timer in that feature profile.
[Artifact job](https://github.com/ewe-studios/ewe_platform/actions/runs/48713130847/job/149741088710)

### Personal Worker grant verification

Two signed-in users reached the held Worker and received their distinct session identities.
Two separate owner clients concurrently requested the two existing email grants over HTTPS. Both requests succeeded.
The invited user's grant request returned HTTP 403. Provider readback confirmed both emails and the existing restrictions.
The test revoked the temporary policy credential. Its next application read returned HTTP 401.
The test restored the original Worker version.
These live requests used the existing email entries. The test fixture covers concurrent additions and restart recovery.

## Sandbox Cargo features

The Cargo feature audit removes 28 unused switches and 44 implied conditions. Seven representative build profiles pass on Linux. See [the feature inventory](feature-gates.md).

## Embedded release catalog

The tagged operator embeds the verified release catalog from the same package file.
Preset resolution reads the installed catalog first and the embedded catalog before the first installation.
The install command uses the embedded catalog and downloads each archive from the same release tag.
The package script checks that the tagged binary contains the release tag.
Install tests cover the catalog cache, the archive download, archive corruption, preset resolution before installation, wrong-tag rejection, invalid bytes, the catalog content tag, and the installed catalog preference.

### Database host storage

The client host registry and credential store now have a database adapter.
`DatabaseHostRegistry` and `DatabaseHostCredentials` use `foundation_db::DoSql`.
One contract test runs against the file adapter and the database adapter.
Registration, enrollment, and WireGuard enrollment accept supplied stores.
The native command still selects the file stores at startup.
CI runs the `host-registry-db-tests` feature on each operating system.

## Target-namespaced presets (2026-12-12)

The owner approved the target-namespaced preset feature and answered its open questions.
The catalog uses five keys: firecracker, libkrun, docker, cloudflareworker and cloudflarecontainer.
Versions 4 and 5 are rejected. Version 6 always requires the agent preset.
Version 6 also requires libkrun presets for both architectures. The external producer must supply them.
The Cloudflare owner identity is the versioned, length-prefixed tuple `(account identifier, normalized owner email, control-plane name)`.
Access is optional. Creating a personal control plane requires owner email in both token and Access modes.
Registration reads the existing plane's authenticated owner binding. Later commands use the saved host alias without asking for owner email again.
Access is opt-in with `--with-cf-access`. No `--no-cloudflare-access` flag exists.
A libkrun-only install stages the libkrun preset images.
A container preset needs no `program` recipe.
The specification is [target-namespaces.md](features/06-presets/target-namespaces.md).

Landed on the `feat/preset-catalog-access` branch:

- `PresetTarget` is a distinct five-value enum with the two Cloudflare keys.
- `PresetArtifacts::platform()` returns the exact target key, so one base can exist in both Cloudflare forms.
- Version 6 requires the agent preset for Docker, Firecracker, Libkrun and the Worker form.
- The container form needs no program recipe.
- The native resolver maps `DriverId::Libkrun` and dispatches Cloudflare targets before the native upload.
- A libkrun-only install stages the libkrun preset images.
- The installer no longer gates preset staging on the Firecracker driver.
- Cloudflare deployment and registration default to the control-plane token.
- `--with-cf-access` enables the Access policy, sign-in and grant path.
- The external producer requirement is recorded in the release workflow input and the learnings.

Checks on Dark Tower, feature branch head:

- `foundation_sandbox_release` `integration` tests: 13 preset tests pass.
- `foundation_ci` `integration` tests: 4 release-tool tests pass.
- `foundation_sandbox` `mod` tests: 8 preset tests pass with `--features operator-cli,testing`.
- The libkrun-only staging test and the three Cloudflare Access flag tests pass.
- Strict Clippy passes for the three crates with `--no-deps` and the preset feature profile.
- `cargo fmt --check` reports pre-existing diffs in unrelated crates. The changed files pass.
- The exact default-feature Clippy command fails on the baseline issues #1971, #1973, #1978 and #1979.

Remaining gaps:

- The registered project task now applies the Cloudflare preset artifacts. The live Cloudflare test
  passed on master `3f39418f3`; see [the live pass](#live-cloudflare-named-preset-on-master-3f39418f3-2026-12-12).
- The external preset producer must add libkrun presets for both architectures before the next rehearsal.
- The Windows guest check did not run. Another session held the Windows platform guest on Dark Tower.

### Concurrent grants from independent client registries

The grant operation stores the complete email set in the policy's one Durable Object.
Each grant writes its exact email to that durable set with a conditional write before it changes Cloudflare.
A bounded reconcile loop applies the complete set and repeats when another grant changes the set.
The policy update keeps every existing selector and every original restriction.
An interrupted provider call leaves its email in the durable set. The next grant applies it.
The direct client-side policy writer is removed, so administration has one route.
A test runs two independent coordinators over one store with two new emails.
It reads back both emails and every original restriction.
Checks: the grant tests and the deployment personal-access tests pass on Dark Tower. The pre-fix algorithm loses one email in the same test.

### Operator profile test isolation (#1992)

The Linux `operator-cli,testing` profile failed four tests on Dark Tower.
Signed enrollment awaited the host files future, which creates the registry directory, before it verified the invitation.
The file registry was shared with the running operator service, so the named slave test saw "the host registry is busy".
The installer test lacked the host effect bundle that the archive download needs.
The reserved alias test used a `--token-file` argument that the Cloudflare command no longer accepts.

Enrollment now verifies the invitation before it opens the registry.
Each test uses a private configuration directory and removes it.
The reserved alias test covers both the `https` and `cloudflare` commands.
The four tests pass on Dark Tower. See issue #1992.

### Master merge for pull request #1994 (2026-12-12)

The branch merged `origin/master` at `059c7e0fa` (pull requests #1989, #1995, #1997 and #2001).
The lowercase `specifications/completed/83-agent-rpc-serving-system/learnings.md` index entry was removed first.
That entry is a case duplicate of the tracked `LEARNINGS.md` file.

Conflicts and their resolution:

- `backends/foundation_sandbox/src/cli/hosts.rs`: kept master's shared unused-import and unused-async allowances. The token registration and `--with-cf-access` behavior are unchanged.
- `specifications/completed/100-sandbox-hosts-and-deployment/learnings.md`: kept both appended sections.
- `specifications/completed/100-sandbox-hosts-and-deployment/progress.md`: kept both appended sections.

Checks on Dark Tower at merge commit `290619a17`:

- `foundation_sandbox_release` `integration` preset tests: 13 passed.
- `foundation_ci` `integration` release-tool tests: 4 passed.
- `foundation_sandbox` `mod` preset tests, `operator-cli,testing`: 8 passed.
- The libkrun staging test, the Access flag tests, and the token-default test pass.
- Strict Clippy passes for the three crates in the preset feature profiles.
- The changed files pass `rustfmt --check`.

## Cloudflare preset project deployment

Landed on the `feat/preset-project-task` branch. This branch starts from `feat/preset-catalog-access`
(pull request #1994, now merged).

- `tasks deploy <name> --preset <selector> --preset-modules <archive>` resolves the Cloudflare
  preset from the installed release catalog.
- `--preset-form container` selects the container form. `--preset-catalog` selects another catalog
  file.
- The task verifies the Worker modules digest before any upload.
- The task applies the pinned registry image and keeps model credentials as Worker secret
  references.
- `cloudflare_project_host_for_image` accepts a digest-pinned registry image.
- The client workload path names the project task command for a Cloudflare preset. The native
  workload archive is not part of the path.
- The branch merged `origin/master` after pull request #1994 merged. The merge removed the
  duplicate lowercase spec 83 learnings entry.
- The merge removed the assertion for the deleted `DriverId::Nested` variant from the preset test.

Checks on Dark Tower, feature branch head:

- `cargo test -p foundation_sandbox --test mod --features deploy-cloudflare-cli,testing -- preset`
  passes 12 tests. Six tests are new. The other six are the existing preset tests and the project
  preset command test.
- The new tests check the pinned image, the verified modules, the secret reference, the digest
  rejection before any upload, the wrong project and the missing credential.
- Strict Clippy passes for `foundation_sandbox`, `foundation_deployment_cloudflare` and
  `foundation_sandbox_release` with `--no-deps`.
- The changed files pass `rustfmt --check`. `cargo fmt --check` reports pre-existing diffs in
  unrelated crates, as recorded above.

Remaining gaps:

- The live Cloudflare preset test passed on master `3f39418f3`; see [the live pass](#live-cloudflare-named-preset-on-master-3f39418f3-2026-12-12).
- The external preset producer must publish `agent-rpc-worker.tar.gz` in the release envelope. The
  test used the prior proof archive. #2076 stays open.
- The installed catalog cache is still absent. The test used the project catalog fixture. #2076
  stays open.
- The placement check compares the Cloudflare container image readback with `repository@digest`.
  The live test confirmed that form.
- The Windows guest check did not run. Another session held the Windows platform guest on Dark
  Tower.

### Skip the Docker client for a registry-only preset (#2007) (2026-12-12)

The project deploy task called `DockerClient::connect_with_defaults()` before it resolved a
Cloudflare preset. A digest-pinned registry image needs no local Docker inspection. On Windows
without `DOCKER_HOST`, the call failed before a registry preset deployed.

- `CloudflareRegistryProvider` and `cloudflare_project_host_for_image` take an optional Docker
  client. A local image without a client returns an input error.
- The task connects the Docker client only when the selected image is a local image. A preset
  image is a registry image with a digest, so the preset path opens no client.
- The preset path resolves the image before it decides whether to connect.

Tests on Dark Tower, feature branch head:

- Red evidence on `origin/master`: the new test target fails to compile with
  `expected DockerClient, found Option<DockerClient>`. The old signature forces a Docker client
  for a registry image.
- Green: `cargo test -p foundation_sandbox --test mod --features deploy-cloudflare-cli,testing -- preset`
  passes 15 tests. The three new `preset_engine` tests pass.
- Strict Clippy passes for `foundation_sandbox` with `deploy-cloudflare-cli,testing` and
  `--all-targets --no-deps -- -D warnings`.

Remaining gaps:

- The live Cloudflare preset test passed on master `3f39418f3`; see [the live pass](#live-cloudflare-named-preset-on-master-3f39418f3-2026-12-12).


### Split the libkrun preset install test (#2023) (2026-12-12)

Strict Clippy rejected the 229-line `libkrun_only_install_stages_libkrun_preset_images` test.
The test now uses focused helpers: `preset_disk`, `write_guest_archive`, `write_kernel_archive`,
`guest_preset_entry`, `docker_preset_entry`, `cloudflare_worker_preset_entry`,
`write_preset_catalog`, and `install_libkrun_fixture`.
The test keeps both assertions and the libkrun-only staging behavior.
The strict `operator-cli,testing --all-targets --no-deps -- -D warnings` run passes on Dark Tower.

### Standalone native transport profiles (#1980) (2026-12-12)

The standalone `native-lan` and `native-wireguard` Clippy profiles reported 31 and 32 dead items.
The operator CLI roles read the transport helpers.
A standalone library profile compiles no role, so the helpers stay unused.
Every helper, type, constant, and trait import is now gated on the role feature that reads it.
`deploy-cloudflare-cli` covers the operator CLI. `installer-runtime` covers the installer.
No blanket `allow(dead_code)` is added.
`ci/packages.toml` removes both features from `powerset-exclude`.
The `cli` feature stays excluded because it has no command role.
The `guest_upload` test helper now needs the `testing` feature, because only the serve tests call it (#2042).

Checks on Dark Tower at the merge commit, strict Clippy (`--all-targets --no-deps -D warnings`):

| Profile | Result |
| --- | --- |
| `--no-default-features --features native-lan` | pass |
| `--no-default-features --features native-wireguard` | pass |
| `--no-default-features --features "native-lan deploy-cloudflare-cli"` | pass |
| `--no-default-features --features "native-lan installer-runtime"` | pass |
| `--no-default-features --features "native-lan cli"` | pass |
| `--no-default-features --features operator-cli` | pass |
| `--no-default-features --features "operator-cli testing"` | pass |
| `--no-default-features --features workload-delivery` | pass |
| default features | pass |

The exact command `cargo clippy -p foundation_sandbox --no-default-features --features native-lan --all-targets -- -D warnings` also passes.

Remaining gaps:

- `cli` alone still does not compile, so the powerset keeps it excluded.
- The powerset itself was not run locally. The pull request CI runs it.

### Live Cloudflare named preset on master 3f39418f3 (2026-12-12)

Dark Tower ran the `agent_rpc` preset in the `worker` form through the project deploy task.
The run used master `3f39418f3d702fb74f1a249a887acc21d020ce85`. It includes #2087, #2080 and #2078.
The test used the version 6 project catalog fixture and the prior proof `agent-worker.tar.gz`.
The first deployment and its replacement both reached the model contract.
The first stream returned 3 text frames and one completion. The replacement returned 10 text frames and one completion.
Both returned the end frame. `GetCapabilities` reported `smollm2-135m-instruct`.
`DestroyInstance` returned 200 and the instance list was empty.

The preset-aware verification skipped the sandbox control-plane probe.
The address, placement and `repository@digest` image readback checks passed.
The earlier "verify the selected control plane" failure did not return.

Cleanup deleted the container application and the Worker. Both provider lists were empty.
The shared pinned registry image remains.

The installed catalog cache at `<config>/cache/verified-release/sandbox-release-catalog.json` is still absent.
The published `agent-rpc-worker.tar.gz` is still absent.
The test used the project catalog fixture and the prior proof archive.
[#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) stays open for the release producer.

[Evidence comment](https://github.com/ewe-studios/ewe_platform/issues/1939#issuecomment-7648888118)

### Release producer for the version 6 preset set (2026-12-12)

The release now builds and attaches the agent Worker archive.
The `sandbox-worker-archive` task packages a prepared Wrangler upload as `agent-rpc-worker.tar.gz`.
It writes the stable `.sha256` sidecar and verifies the multipart upload first.
The release workflow runs `worker-build` and `wrangler deploy --dry-run` with `wrangler.preset.toml`.
The archive and its checksum sit beside the catalog and the operator manifest.
The attachments task treats the archive as a fixed stable asset.

The `sandbox-preset-manifest` task writes the complete version 6 set.
It takes the Firecracker and libkrun disks from the producer manifest.
It adds the release kernels for both architectures.
It adds the Docker rows and the Worker row from digest-pinned images.
An empty, tag-only, or digest-free image reference fails the task.
The catalog task rejects a missing Worker archive and names a missing target and architecture.
The installed catalog cache path `<config>/cache/verified-release/sandbox-release-catalog.json` is unchanged.

Dark Tower built the real Worker with the pinned `worker-build` and Wrangler versions.
Wrangler wrote a valid dry-run upload.
The `sandbox-worker-archive` task packaged it as `agent-rpc-worker.tar.gz`.
The archive SHA-256 is `4e835e311f22bc6553f94acdffea60540d17a3aea6491548e8856a8de6eb28b9`.
The Worker build reported a Wrangler warning about the new `exports` entries. The upload is still valid.

Remaining gaps:

- The producer run must supply the Firecracker and libkrun agent disks and the two image digests.
- No real release run has published the archive yet.

### Require the complete preset catalog for a stable release

The stable Sandbox workflow requires a producer run and both pinned image references.
Draft staging and promotion both reject a catalog without the version 6 preset map.
The workflow keeps verified native preset archives for tagged runs and manual rehearsals.
The tagged operator loads its release catalog during setup.
The staged install compares the verified release catalog with the cached file.

The hosted proof still needs a producer run with both libkrun disks and the image references.
Dark Tower verified the older two Firecracker disk archives and the earlier Worker archive.
Those files are from a version 4 fixture.
See [issue #2076](https://github.com/ewe-studios/ewe_platform/issues/2076).

The eight release tool integration tests pass on macOS.
The tests verify the complete version 6 inventory and reject missing inputs.
The attachment test rejects a version 3 catalog before any draft write.


### Report the Docker push failure stage

A local Docker fixture sends a successful layer progress item and then a layer commit timeout.
The deployment publisher reports the timeout as retryable without displaying the signed upload address.
All seven native preset-engine tests pass on Apple Silicon.
[Registry push issue](https://github.com/ewe-studios/ewe_platform/issues/1937)

### Batch Domain Name System record patches

The generated Cloudflare request preserves each record identifier and the supplied fields.
A macOS test used the generated client and a local transport.
The previous request sent two empty items. The corrected request sent the address patch and structured service record data.
All 23 address reporter tests passed. No Cloudflare request was sent.

[#1695](https://github.com/ewe-studios/ewe_platform/issues/1695)

## Browser login settings at the command boundary

Apple Silicon passes the command boundary test and five managed browser access tests.
The browser login uses the same configured limits and checked duration as before.
[#2137](https://github.com/ewe-studios/ewe_platform/issues/2137)

## Windows operator dependency and compile checks

Windows GNU cross-checks pass for the native filesystem and HTTP libraries.
The Windows operator graph no longer selects the libkrun loader. Linux and macOS retain it.
The current hosted Windows package and physical client results remain open.
[#2056](https://github.com/ewe-studios/ewe_platform/issues/2056) · [#2057](https://github.com/ewe-studios/ewe_platform/issues/2057) · [#2058](https://github.com/ewe-studios/ewe_platform/issues/2058)

### Hosted Worker route response

The temporary JavaScript Worker uses a separate name and disables preview URLs.
Using the publisher's request headers, the first probe after deployment returns HTTP 404 with Cloudflare error 1042.
The response includes a ray identifier. It has no provider error type header.
The next probe returns HTTP 200 and the expected marker.
The application's separate error path returns HTTP 404 with its own body.
The deployment identifier is `c869b075-6940-4e86-afa0-5ae699dd1352`.
The Worker version is `ba267f19-ee5e-4d14-b88b-ff9c4fae4ced`.
Provider readback confirms no Worker scripts, Access applications, or container applications remain.
This check uses Wrangler for the provider deployment. The ordinary named command still needs the two control plane projects.

[Operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects) · [#1881](https://github.com/ewe-studios/ewe_platform/issues/1881) · [#1784](https://github.com/ewe-studios/ewe_platform/issues/1784)

### Hosted prepared Worker formats

Pinned Wrangler 4.170.0 publishes the prepared JavaScript with WebAssembly and locked Rust Worker artifacts.
The JavaScript with WebAssembly fixture returns `separate-module-proof` under version `eed2d3c2-e52e-4e1e-88f3-d53a9cccd324`.
The Rust fixture returns `rust-worker-proof` under version `0219a5a8-add2-42da-8b58-b61f23dad24a`.
The test disables preview URLs, deletes each Worker, and verifies the empty account inventories.
The ordinary named operator and the Python control plane still need their hosted project proof.

[Operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects) · [#1784](https://github.com/ewe-studios/ewe_platform/issues/1784)

### Paired hosted authority responses

The native publication authority uses two project policies with separate prefixes and principals.
Both policies publish the same workload name. Each hosted Worker returns its own marker.
The authority refuses a different project and an unapproved replacement tool.
A foreign cleanup request is denied. Both prior hosted replies remain available.
Both cleanup calls succeed. The staging directory and the provider inventories are empty.
The test invokes the native publication interface. The named client still requires two reachable HTTPS control planes.

[#1881](https://github.com/ewe-studios/ewe_platform/issues/1881) · [Operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects)

### Earlier hosted Python client identity

A verified Apple Silicon preview from `07eaaaa82` provisions a disposable Python 3.12.16 control plane.
The packaged Linux guest and Worker come from the same preview build.
The client registers it with a legacy bearer. The ordinary named Deploy returns exit 1 and requires Cloudflare Access.
The test removes the Worker, container application and owned registry image tags. Provider readback confirms their absence.

That preview strips the external bearer after it verifies the owner. Its handlers still require the bearer secret.
Master #2172 carries the verified Access principal to private stage and activation handlers.
The ordinary named program and two-owner proofs remain open. They require two reachable control planes and approved Access identities.

[Remote workload guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#register-an-access-control-plane) · [#2167](https://github.com/ewe-studios/ewe_platform/issues/2167)

### Cloudflare generator input on Windows

A Git checkout with automatic Windows line ending conversion reproduces the old shared-types assertion failure.
The corrected attributes preserve the original bytes of all 155 Cloudflare source and manifest files in that check.
All four Cloudflare generator tests pass on Apple Silicon and native Windows Server 2022.
Git 2.56.0 on Windows preserves line feeds in all 155 files. GitHub closes #524 after master verification.

[#524](https://github.com/ewe-studios/ewe_platform/issues/524)

### Verified Access workload ownership

The locked Worker build succeeds on Apple Silicon from master revision `60469ec6c` with the workload ownership change.
Two local Workers stage the same workload name with separate signed Access identities.
The check rejects a missing or malformed assertion, an expired assertion, an incorrect audience, and a different owner.
The public path discards a supplied private authority header. The private owner lookup is unavailable through that path.
Six native workload tests pass. They cover receipt and persistent owner checks, including a foreign issuer, subject, and project.

The configured operator session reads the account after refreshing its existing credentials.
The Access organization returns HTTP status 403 and provider error 10000. The identity provider inventory is empty.
The Worker and container application inventories are empty. This check creates no hosted resources.
An authorized Access team and two approved independent users remain necessary for the named Python acceptance run.

[#2167](https://github.com/ewe-studios/ewe_platform/issues/2167)

## Acceptance review on 15 December 2026

Dark Tower runs Linux AMD64 at source revision `ea2d46d9b`.
The first run passes 20 tests with the `testing native-lan native-wireguard` features.
It includes the two-guest Firecracker restart, host registry, enrollment, and WireGuard tests.
The second run adds `workload-delivery address-reporter` and passes 20 tests.
It checks command staging, verified transfer, replacement, and address reporting.

| Feature | Verified evidence | Remaining acceptance |
| --- | --- | --- |
| 01 Operator and target | A staged Linux operator and a clean Mac select Firecracker and Docker on Dark Tower. Both guest commands and stops pass. | Repeat with the current published Windows package and a physical Windows client. |
| 02 Host registration | Dark Tower passes managed enrollment, invitation rejection, and saved WireGuard credentials in both test modes. The earlier local network proof uses an installed Mac client. | A physical client must reconnect over a second network through the reachable router User Datagram Protocol (UDP) path. The stock intermittent timeout remains open under #1794. |
| 03 Named routing | The installed operator proof uses two Dark Tower listeners. It checks ambiguity without guest side effects, both qualified replies, and duplicate rejection. The latest native tests pass saved route selection after restart and equal names under different owners. | The native acceptance scenarios have evidence. A current Windows package and physical client remain separate checks. |
| 04 Project deployment | The separate Mac client proof deploys Python and uploads an explicit disk and kernel. The latest Linux receiver rejects short uploads and changed kernels. It checks separate filesystems and replacement cleanup. | The published Python base remains a release dependency. The Windows project authority fixture rerun already passes under #1876. |
| 05 Cloud hosts | Local owner and provider proofs remain in this record. | The Cloudflare lane owns the ordinary named deployment and the two authorized Access identities under #1784 and #2167. |
| 06 Presets | Dark Tower runs the ordinary named native agent preset and receives streamed model text in the earlier live run. | The version 6 hosted catalog and matching Worker archive remain open under #2076. |
| 07 Address reporter | Dark Tower passes the current address change, retry, restart, destination selection, and router fixtures. Earlier native evidence records a real address-only gateway exchange. | The reporter cases have evidence. An offsite WireGuard handshake is a separate acceptance check under Feature 02. |
| 08 Cross-platform WireGuard | The feature plan defers implementation and verification. | It does not block this specification. Physical mobile, browser relay, and private Cloudflare pairings remain in the deferred feature. |

The [native Windows rerun](https://github.com/ewe-studios/ewe_platform/actions/runs/48562511184/job/149227150132) passes 285 tests at `cddc2f68`.
It includes both project authority regressions from [#1876](https://github.com/ewe-studios/ewe_platform/issues/1876).
That audit covers the earlier Windows binary. It does not verify the current published package or a physical Windows client.

## Local acceptance for two Cloudflare project owners

Two local personal Workers activate the same named Python service.
Each owner resolves its own identifier and receives its own reply.
Foreign fetch and stop requests fail. Both owners stop their services after the check.
See the [Task 05 record](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md#verify-two-local-projects-with-the-same-workload-name).

## Local named host and Worker build checks, issue 1784

On Apple Silicon macOS, 19 native tests pass on source revision `3f45f342b`.
They verify saved route selection after restart, separate owner routes, signed project scope and rejection of changed module bytes.
With network access disabled, eight local checks verify workload handling and the JavaScript, WebAssembly, and Rust build paths.
The Rust preview recipe uses the operator's bundled Cloudflare deployment crate version, `0.3.0`.
The hosted four-format check still requires two registered projects and two approved Access identities in the same account.

[Task 05 evidence](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md#verify-named-cloudflare-routes-and-publication-scope-issue-1784) · [Operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md)

## Native Windows package and client verification

The packaged operator from [Windows job 151853148793](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158/job/151853148793)
runs on the existing Windows Server 2022 virtual machine on Dark Tower.
The job builds source `b9b978b8cc0b4a34e1715099bebabce824550673`.
The verified Windows archive SHA-256 is `ce9aace43d3d1ebcffa2c5e4286964dc65e54b76d1db9c2bc908d36fe4adf053`.
The extracted operator SHA-256 is `6e5c847e28d2b2dab294195c76ad71fc5f72d19e29bf7af9470702c83e73bc14`.

The Windows client verifies its version and reports that bare installation requires an execution host.
An authenticated remote installation check reports the matching Linux Docker engine and guest program as ready.
The signed enrollment and a fresh List pass through the guest's loopback Secure Shell (SSH) forward.
The client creates the Docker guest, matches a command reply, then writes, reads, and removes a temporary guest file.
It stops the guest and verifies its absence. Both test listeners and both forwards stop.

The publicly published Windows package is version 0.0.9.
Version 0.0.10 has a draft Windows package and a separate continuous integration (CI) rehearsal artifact.
The rehearsal gives native Windows virtual-machine evidence for the client path.

The native Windows disk image suite passes all 14 acceptance tests on master `b22af4aa4e412f4ad192b508faf9920f9029457f`.
It includes the fractional timestamp before the Unix epoch.
The exact source archive SHA-256 is `67eaff94924369bdcdf054d0e9c94d251ef4ba7e8a15d29c34662f589801a5eb`.
Current public package and physical Windows client acceptance remain open.
[Windows client guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-enroll-a-linux-host.md#windows-client)
· [Published package](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.9)

## Offsite WireGuard acceptance status

A native Mac previously tested from a phone hotspot with its enrolled device identity.
The capture sees two outbound handshake datagrams on a virtual network interface.
Dark Tower sees no matching ingress datagram. The saved, authenticated List reaches its deadline.
The earlier temporary router mapping is released. There is no active endpoint receipt for a repeat.
A repeat needs an approved inbound User Datagram Protocol (UDP) route and a client on an independent network.
Confirm receipt at the Tower listener and an authenticated List from a fresh client process.
The owner defers the offsite repeat while the other native checks finish.

## Worker read verification on 16 December 2026

All 15 local Workerd tests pass on Apple Silicon for [#2474](https://github.com/ewe-studios/ewe_platform/issues/2474).
Direct and wrapped reads keep at most two chunks outstanding. Both report a source error once and stop.
The local run uses the current Worker template with the WebAssembly test output.
[Issue #2514](https://github.com/ewe-studios/ewe_platform/issues/2514) tracks the stale path in the cached test runner.

## Paired native transfer verification on 16 December 2026

All seven paired storage checks pass on Apple Silicon macOS and Dark Tower Linux.
The receiver stages more than one mebibyte from the client store under a 32-kibibyte chunk limit.
The test checks cleanup after successful and interrupted transfers.
See the [remote workload guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md).

## Native host migration on 16 December 2026

The native manager checks the registry identity, state directory and cache directory together.
New hosts bind empty directories. Existing hosts use the [upgrade command](../../../backends/foundation_sandbox/docs/guides/local/how-to-migrate-native-storage.md).
The operator rejects a different saved enrollment identity before it publishes any binding.
The operator keeps the credentials and data in place. Migration of hosts with different enrollment identities remains open.

The Apple Silicon operator passes 23 checks for storage, records, commands, enrollment, cancellation, staging and restart.
All 12 image and release checks pass on the same Mac.
The smaller native command build passes all four migration checks.
The Linux guest build still compiles without the host operator.

### Native listener shutdown

[Issue #2520](https://github.com/ewe-studios/ewe_platform/issues/2520) tracks a race between the completion signal and listener shutdown.
The server releases the listener before it reports completion.
Dark Tower Linux passes five consecutive WireGuard checks with this change on top of `6b71efcbd`.
The tests retain the original direct connection refusal check.
Four isolated runs on the earlier master do not reproduce the timing issue.

### Native migration verification on 16 December 2026

Dark Tower Linux passes 715 tests on the source at `b996a2848`. No test fails.
One staged package test stays ignored. The run excludes 44 live and end-to-end cases.
The listener test also passes five isolated runs.
The Mac passes 23 operator checks and 14 checks with the smaller command build.
Dark Tower Windows passes all 15 checks on the migration source at `6b71efcbd` before the separate listener fix.
One connection times out on the first run. The isolated retry and full rerun pass.
[Issue #2521](https://github.com/ewe-studios/ewe_platform/issues/2521) tracks the timeout.
The compiler cache reports hits and no cache errors on Linux and Windows.

## Native control build dependencies on 16 December 2026

The native control feature now uses the file registry. Three nested locks add the existing `toml` dependency to the sandbox package.
The Worker, sandbox demo, agent example and linked Firecracker manifests pass offline locked metadata checks.
No package versions change.

## Local Worker checks on 16 December 2026

The [two-project guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects) assigns one registry to each client.
The macOS self-test checks four simulated formats, interrupted cleanup, a failed final list and duplicate directories.
The local Worker accepts the signed owner and rejects the wrong owner and invalid bindings.
The Worker build passes with the lock changes for [issue 2526](https://github.com/ewe-studios/ewe_platform/issues/2526).
The live check still needs both local client registrations.
The failed list regression covers [issue 2528](https://github.com/ewe-studios/ewe_platform/issues/2528).

## Enrolled host verification

The [migration guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-migrate-native-storage.md) covers existing installations with one or two identities.
The upgrade keeps both identities when they differ. It uses a saved enrollment identity alone only after confirmation.
The Mac passes 13 reduced checks and 16 operator checks. Dark Tower Linux passes 15 checks. Dark Tower Windows passes 13.
A client certificate from before the upgrade still works on macOS and Linux.
The ordinary listener returns the registry identity on both systems.
The tests also verify recovery after an interrupted upgrade and rejection of stale approvals.

## Paired transfer checks on 16 December 2026

The [transfer checks](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md) pass on macOS and Linux.
The host streams a large permitted archive in bounded chunks and removes interrupted staging files.
It rejects an oversized archive before reading the body. Both stores reopen with their original records and files.
These checks cover [issue 2529](https://github.com/ewe-studios/ewe_platform/issues/2529).

## Private workload staging on 16 December 2026

The [workload guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md) records the Windows transfer checks.
The operator creates a private staging directory before it reads the first chunk.
Windows passes both upload tests and both directory access tests. The child files inherit owner-only access.
Linux passes three sandbox checks and the directory check. The Mac passes all 43 native filesystem checks.
[Issue 2534](https://github.com/ewe-studios/ewe_platform/issues/2534) tracks the original Windows failure.
The Mac also passes four workload checks for paired transfer, rejection, corruption and separate filesystems.

## Test discovery on 16 December 2026

[Pull request 2518](https://github.com/ewe-studios/ewe_platform/pull/2518) merges native migration into master at `f12ea9fc9`.
The [provider tests](../../../backends/foundation_sandbox/tests/native_storage/mod.rs) now compile as part of the shared test target.
All eight pass on Dark Tower Linux with the hosted feature set and automatic target discovery.
[Issue 2539](https://github.com/ewe-studios/ewe_platform/issues/2539) records the duplicate target.

## Accepted activation on 16 December 2026

[Issue 2572](https://github.com/ewe-studios/ewe_platform/issues/2572) tracks the activation lifetime after a caller disconnects.
The [deployment plan](features/04-project-deployment/plan.md#staged-activation-with-progress) separates status checks from activation.
The native and Worker paths need separate verification. A second activation must never deploy the workload again.

Both [native activation checks](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-an-activation-after-the-client-stops-waiting) pass on macOS.
The client disconnects or reaches its own deadline before the host finishes.
A new connection finds exactly one ready deployment with the original name and content digest.
The host rejects a duplicate activation. The test stops the workload and verifies an empty list.
The separate host timeout test preserves the 330 millisecond client deadline and sets a 250 millisecond host limit.

Dark Tower Linux passes both activation tests and the one-use certificate test.
The full operator passes strict Clippy. The compiler cache reports 862 hits and no errors.

## Cloudflare activation on 16 December 2026

The [private service checks](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-activation-after-the-client-disconnects) pass with Kiri and Wrangler 4.170.0 on Apple Silicon.
One client disconnects after acceptance. Another receives a deadline error after two seconds.
The Worker finishes both deployments. Each owner retrieves the saved result through the original receipt.
Each program keeps its unique startup marker. Reading the result after stop leaves the deployment stopped.
Nine workload tests and 20 control tests pass. They cover cancellation before claim, late admission and both alarm orders.

## Native deployment selection on 16 December 2026

Two controlled timing tests reproduce [issue 2572](https://github.com/ewe-studios/ewe_platform/issues/2572) before the fix.
A deadline before the permanent write prevents later selection. After the write starts, the host reports its actual result.
The [native deployment checks](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-an-activation-after-the-client-stops-waiting) pass on macOS and Linux.
One earlier run reaches the client deadline before the first progress event. The unchanged test passes on rerun.
All five final macOS tests and nine Dark Tower tests pass. Both configurations pass strict Clippy.
The Linux compiler cache reports 1,259 hits and no errors.

## Receipt replay on 16 December 2026

The [native activation checks](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-an-activation-after-the-client-stops-waiting) pass all seven cases on macOS.
Two clients use one receipt. The host rejects a second request during startup and after an injected failure.
Each case counts one preparation attempt. All five earlier cases retain their original assertions.
[Issue #2578](https://github.com/ewe-studios/ewe_platform/issues/2578) tracks a different risk if a future upload receives an old identifier.

The [local Worker check](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-activation-after-the-client-disconnects) reproduces issue #2572 on the earlier build.
A stop during accepted container startup returns status 400 before selection.
With the fix, both stop and forced termination return status 200 and leave no selected workload.
Nine offline workload tests pass. The Mac uses Kiri and the local linker workaround from #2478.

## Receipt storage checks on 16 December 2026

All 11 [offline Cloudflare workload tests](../../../backends/foundation_sandbox/tests/cloudflare/workload.rs) pass on macOS for #2572.
A fresh handler rejects a second claim during activation and after the first handler cancels the operation.
After completion, only the original caller in the original project receives the saved result.
The [guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-activation-after-the-client-disconnects) distinguishes these checks from hosted verification.

## Native receipt restart on 16 December 2026

All eight [activation checks](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-an-activation-after-the-client-stops-waiting) pass on macOS and Dark Tower Linux.
The parent test runs the child helper twice. The normal test list skips this helper.
Both processes use the same host identity, socket and storage directories.
The second process rejects the old receipt before another upload. Its new receipt starts the workload.
The check uses normal random numbers. It does not force the collision in [#2578](https://github.com/ewe-studios/ewe_platform/issues/2578).

## Transfer evidence review on 16 December 2026

The [storage checklist](../../../.workbenches/sandbox-agent-closure/tasks/07-deployment-storage/task.md#transfer-evidence-review-on-16-december-2026) identifies two verification gaps.
The database checks need a full download and digest under repeated consumer stalls.
The Worker checks need to verify cleanup before activation after a failed transfer.
The two checks have separate owners and test files.

## Database downloads on 16 December 2026

All 22 [database contract checks](../../../backends/foundation_db/tests/blob_contract_tests.rs) pass on macOS.
The wrapper reads the full object with at most one 64 kibibyte window outstanding.
The native R2 loopback check verifies all bytes and the digest under a sender limit.
[Issue 2589](https://github.com/ewe-studios/ewe_platform/issues/2589) retains the distinction between progress and an independent native read limit.

## Rejected Worker uploads on 16 December 2026

The [local Worker check](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-a-rejected-upload) accepts a 64 kibibyte part on macOS.
Oversized, corrupt and short uploads return one error and no receipt. The same name accepts a valid retry.
Dark Tower passes all 13 workload tests, including the paired storage tests for [issue 2590](https://github.com/ewe-studios/ewe_platform/issues/2590).
The first part reaches storage before the source supplies the next part.
The service removes rejected parts and receipts. A disconnected transfer cannot activate before or after expiry.

## Native R2 read measurement on 16 December 2026

The [independent read test](../../../.workbenches/sandbox-agent-closure/tasks/07-deployment-storage/task.md#independent-native-r2-read-measurement) passes on macOS.
All 23 blob contract tests pass. The native test uses the normal storage provider and network parser.
The complete body stays available during stalls. Outstanding bytes never exceed the configured batch plus one parser fill.
Dark Tower Linux passes the same 23 tests on identical source files. The compiler cache reports 226 hits and zero errors.

## Initial route checks on 16 December 2026

Three [route tests](../../../backends/foundation_sandbox/tests/deploy/workload_authority.rs) pass on macOS for #1881.
The first response contains provider error 1042. A second response carries an application error with the same status.
The publisher retries only the provider response. Cancellation and timeout remove the unselected candidate.
The [operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#deploy-and-remove-the-workload) links the previous hosted response.
[Task 05](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md#hosted-ownership-check-for-issues-2167-1784-and-1881) also requires two hosted owners.
Issue #1881 reopens for the ordinary named deployment check with #1784 and #2167.

## Windows R2 verification on 16 December 2026

Dark Tower runs the [database checks](../../../backends/foundation_db/tests/blob_contract_tests.rs) on Windows Server 2022 at `6d6b4671c`.
All 23 tests pass with none ignored. The independent read test and the loopback test both pass.
The compiler cache reports 394 requests, 202 hits and zero errors.

## Windows WireGuard verification on 16 December 2026

Dark Tower runs Windows Server 2022 at revision `c032311c1`.
All 52 portable tests pass with default features disabled.
The default build reports 24 diagnostics for Unix socket and file descriptor interfaces. No default tests run. Issue #529 remains open.
Only `web-sys` uses the compiler directly with a response file because the expanded command exceeds the Windows limit.
The compiler cache records 218 hits and zero errors for the other crates. The guest returns to its stopped state.

## Local token isolation on 16 December 2026

On macOS at `640170dce`, four local Worker instances use separate synthetic credentials.
All four matching requests succeed. The Workers reject all 12 requests for a different plane.
The [personal plane guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md) requires a different token for each plane.
Issue #2462 remains open. These local checks do not verify Cloudflare account permissions or hosted Access.

The account check reads the Workers subdomain. That response cannot confirm permission for every deployment operation.
The [creation plan](features/05-cloud-hosts/plan.md) requires verification before any change to the account.

## Cloudflare permission checks on 16 December 2026

The [permission checks](features/05-cloud-hosts/plan.md#permission-checks-on-16-december-2026) use the existing credentials.
The provider reports the operation, resource and numeric error when available.
The client checks known resources before upload and retains confirmed deployment identifiers in partial failure reports.
The [operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#correct-a-permission-error) explains the corrective action.
On macOS, 76 default provider tests and 32 tests with reduced features pass.
All 23 focused sandbox deployment and project tests pass with simulated provider responses.
These checks do not establish live account permissions or recovery after a restart.
The owner approves [persistent progress](features/05-cloud-hosts/plan.md#resume-provisioning-for-one-host) and [receipt history](features/04-project-deployment/plan.md#permanent-receipt-history-for-issue-2578).

## Permanent receipt history on 16 December 2026

The [receipt plan](features/04-project-deployment/plan.md#permanent-receipt-history-for-issue-2578) covers issue #2578.
The [native host](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md) reserves each identifier in the selected host repository.
The [Cloudflare Worker](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#read-a-workload-receipt) uses a storage transaction in the selected object.
Both hosts separate the read-only `WorkloadStatus` request from `WorkloadActivate`.
The native macOS test removes the final status record after a deployment stops. It reopens the host and reads the same inactive result twice.
The host rejects another owner and a repeated activation. The test observes one launch.

On macOS, 15 native tests and 15 Cloudflare workload tests pass. The Worker WebAssembly check passes.
The local Worker test verifies one winner for concurrent reservations and rejects use after a failed upload.
The Kiri container test preserves the original deployment after a disconnect and after a caller deadline.
The Worker rejects a second activation. Two status reads after Stop return the same inactive deployment.
The tests use local resources. They do not deploy to a hosted Cloudflare account.
The macOS program replacement test passes. Two programs use one sandbox. Only the current receipt reports ready. Repeated lookups run no commands.
Dark Tower Linux passes strict lint and the grouped 18-test run. It covers failed activation, expiry, restart and program replacement.

## WireGuard transport checks on 16 December 2026

The [WireGuard guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-connect-over-wireguard.md) describes the saved host and encrypted response checks.
All five tests pass on macOS and Dark Tower Linux. The host accepts saved credentials after the original 120-second invitation expires.
The client receives a final Create response that arrives before it registers its wake callback.
A silent connection reaches the 30-second deadline. Neither test reproduces the intermittent timeout.
Issues #1794 and #1808 remain open. These tests use local peers.

## Workload cancellation watchdog on 16 December 2026

The original macOS parallel run exits with status 101. The same binary passes all 17 tests with one test thread.
The two cancellation tests now wait for the shared test pool before starting the watchdog.
All 17 tests pass in parallel in 36.87 seconds. The watchdog still allows 30 seconds per test.
The [WireGuard guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-connect-over-wireguard.md) also records both platform checks.

## Docker push verification on 16 December 2026

The Docker client reads each progress item and keeps the confirmed manifest digest for #2615.
The client rejects a missing result, a different tag, conflicting results and a later daemon failure.
On macOS, 12 stream tests and 10 image tests pass. Regeneration produces the same Docker source files.
The tests use simulated responses. They do not publish an image.

## Personal provisioning recovery on 16 December 2026

The [personal Worker guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md) describes how to retry a denied operation.
Direct creation and personal project creation use separate repositories for the verified account, owner and plane.
The operator saves each confirmed step separately from the last verified release.
A retry checks saved resource identifiers and stops on a mismatch or an uncertain provider change.
A protected reservation disables both public and preview addresses. The client verifies Access before enabling the protected address.
The client checks the owner and exact deployment identifier before confirming registration.
Existing registered application deployments retain their separate workflow.

On macOS, both provider configurations pass 37 adapter tests and 22 deployment tests each.
The generated client checks explicit rollout failures for #2609. It still accepts result-only reads.
The sandbox passes 55 deployment tests. Strict lint passes for the provider and the sandbox test target.
The Access test denies application creation and reopens the repository in a new client context.
The client reuses the Worker upload and creates the application. It saves the identifier before a simulated read denial.
The release stays unverified. Issue #2462 remains open for hosted creation, sign-in and recovery.

## Router and WireGuard checks on 16 December 2026

On macOS and Dark Tower Linux, 36 contract tests and nine readiness and WireGuard checks pass.
The router exposes exactly 28 methods. The test for #2616 sends one request to WorkloadStatus and verifies unary dispatch.
The replay for #2618 uses one operator build across fresh processes and the original 120-second expiry.
The progress stream delivers two events in order without waking itself. Issues #1794 and #1808 remain open.

## Personal Worker preparation on 19 December 2026

The owner approves two new personal Workers under #2636. Both previous deployments remain unchanged.
The [deployment plan](features/05-cloud-hosts/plan.md#two-new-personal-workers-for-issue-2636) keeps their storage separate.
Both private upload packages pass offline checks on the Mac. Each project has its own empty client registry.
Kiri cannot inspect the required local Linux image. Dark Tower does not answer the connection request.
No provider write occurs. Verify the guest image before provisioning or requesting another sign-in.

## Private Python services and hosted setup on 19 December 2026

Kiri now reads the guest image. The local [private service check](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#private-services) passes with both owners in one account.
The extra case uses the local test edit. Issue #2649 tracks cleanup of the remaining containers.
The first new Worker exists with its public and preview addresses disabled.
Issue #2650 blocks verification of the bootstrap deployment. Preserve the saved receipt and retry after verification.
The second deployment waits for the first recovery check.

## Bootstrap recovery for #2650

The Mac passes 40 provider tests and 20 sandbox preset tests.
The live retry verifies the saved upload without another upload. The project records the Access application and its policy.
Issue #2652 blocks the image check. The first registration remains incomplete. The second project waits.

## Image confirmation for #2652

All 18 preset engine tests pass on the Mac. Strict package Clippy passes. Issue #2653 tracks a dependency warning.
The first live project passes the image check. The container namespace read fails before sign-in.

## Namespace verification for #2655

The Mac passes all 42 container tests. The generator check and formatting pass.
The first project records a pending container operation before the namespace read fails. No matching application appears.
The owner approves the recovery plan for #2656. The second project passes the initial checks.

## Container recovery for #2656 and #2657

Both projects stop during namespace reads before the operator sends a container creation request.
The operator now verifies the pending application, deployment, namespace and image. It records recovery before creation.
The Mac passes two command tests, 22 preset tests, four pagination tests and seven existing deployment tracking tests.
Provider tests cover missing applications, conflicting evidence, failed reads and uncertain writes. Strict provider Clippy passes.
Live recovery and both client registrations remain open.

## Live recovery and Python verification on 19 December 2026

Both projects pass recovery on macOS. Each operator records one confirmation and keeps the original receipts.
Both owners register and list workloads with separate clients. Both new Workers remain available.
The [provisioning guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md) describes recovery and registration.

The [named deployment check](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md) uses one Python service name.
Each client receives a distinct response. Each client rejects the other alias. The second Worker denies an anonymous list request.
The second service stays available when the first stops. Both lists are empty after cleanup.
The live check excludes signed cross-owner requests and publication of JavaScript, WebAssembly and Rust workloads.

## Cross-owner sign-in check

The Mac uses a separate client for the [cross-owner check](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md).
The browser callback times out after 600 seconds. The client saves no registration. Both original registrations remain intact.
Issue #2666 tracks ordinary deployment without a separate publication service.
JavaScript, split WebAssembly, and Rust still need hosted verification through the existing local Deployer.
[Feature 05 publication plan](features/05-cloud-hosts/plan.md#personal-deployment-through-the-existing-control-plane)

## Access email delivery check on 20 December 2026

A read-only policy check confirms that the second project permits its owner's exact email address.
The first project's exact-email allow policy excludes that address.
On macOS, the second owner receives a code and completes sign-in with a fresh private client.
The operator saves the temporary registration. The check removes that client directory and preserves both permanent registrations.
The owner reports no code for the first project. Cloudflare enforces delivery with each application’s Access policy.
The owner accepts policy verification and permitted-owner sign-in for hosted acceptance.
The hosted check sends no signed cross-owner request. The local signed fixture remains the Worker authorization check.
[Access email delivery check](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-access-email-delivery)

## Named Worker deployment on 20 December 2026

The [Rust Worker guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md) and the deployment example select version 0.4.0 for issue #2693.
The version matches the local deployment crate. The three hosted formats still need verification under #2666.

## Build repair for issue #2695

The workspace uses syn 2.0.119 for compatibility with the macros and the code generator.
Seven named client tests pass on macOS with the locked dependencies. The Worker build reaches the sandbox crate.

## Local publication for named Workers on 20 December 2026

The [native deployment guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md) covers local publication and cleanup for #2666.
The control plane reserves the script and checks its address. The native client uses the local Deployer and verifies the provider result.
The optional service keeps its own tests. Ordinary deployments require no publisher credential.

Eight native client tests and fourteen provider profile tests pass on macOS.
The native test uses a simulated provider for two owners. The actual Wrangler build retains a separate WebAssembly module.
The locked Worker build and [local authorization check](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-worker-publication-authorization-locally) pass.
The check covers interrupted receipts, replacement, active selection protection and cleanup.
Issue #2697 covers the WebAssembly stream repair. Issue #2700 covers pending receipt recovery.
The full native suite stalls in the external root filesystem download test. The focused checks do not establish full suite success.
Both hosted sessions require renewal before the live four-format run. Issue #2694 tracks the separate administrator operation.

## Rust Worker isolation on 20 December 2026

The [operating guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md) records successful local JavaScript, WebAssembly and Rust preparation.
Two optimized Rust builds with matching package names and versions return distinct responses on macOS.
Issue #2705 covers the difference between the shared test output and the normal isolated snapshots.
The hosted check still needs fresh owner sessions.

## Pending Worker stop protection

The [local Worker check](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-worker-publication-authorization-locally) rejects stop and kill for a pending upload.
The release Worker and the original Access check pass on macOS. The service contract checks both cleanup methods.
The native suite passes 201 tests with four network tests excluded before the additional client cleanup changes.

## Client cleanup verification

The [operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md) explains how to retry stop after incomplete provider cleanup.
The client protects the selected receipt during cleanup and skips Worker cleanup for Python containers.
On macOS, 202 native integration tests pass. The run excludes four external network tests. Sandbox lint passes with warnings denied.
The dependency lint warning remains under #1257. Hosted verification remains open under #2666.

## Saved host routing for issue #2720

The [Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/50643818391/job/156269800105) passes 507 tests and fails one routing test.
The corrected fixture reports each registered owner and checks rejection of a different owner. Both routing tests pass on macOS with the same feature set.
The [Linux rerun](https://github.com/ewe-studios/ewe_platform/actions/runs/50649758604) verifies the corrected routing tests. Issue #2720 is closed.
The [named deployment guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md) describes the separate host checks.

## Operation history control plane

The control plane records the authenticated caller and complete plane identity.
Native and Cloudflare stores retain separate event sequences for the client and the control plane.
The control plane saves each task change before it confirms the new sequence.
Deployment records link verified receipts and selections. Recovery claims require the expected revision.
A cancel claim can retire only its recorded inactive candidate.
On macOS, the 42 control plane contract tests pass. The locked WebAssembly build check passes.
The tests confirm event replay, claim exclusion, exact workload scope, and cancellation scope.
The [local Worker fixture](../../../infrastructure/sandbox_worker/test/task-history.mjs) preserves receipt history across a runtime restart.
A different authenticated subject sees no tasks.
Two concurrent cancellation requests produce one claim. Only the recorded inactive candidate can pass cleanup.
The [recovery guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md) covers the operator workflow.
The [task plan](../../../.workbenches/sandbox-agent-closure/tasks/08-operation-history/task.md) defines the verification and remaining operations.

## Hosted publication check on 20 December 2026

Both owners renew their Access sessions on macOS and list workloads through separate saved registries.
The supported update activates a new Worker version on each original project.
Both projects preserve their owner binding, Durable Object namespaces, public addresses and disabled previews.

The [paired fixture](../../../backends/foundation_sandbox/examples/cf-sandbox-demo/test/named-workload-formats.sh) uses the ordinary preview operator and local Deployer.
For each format, both projects deploy the same workload name.

| Format | First project response | Second project response |
| --- | --- | --- |
| Python | `cloudflare-project-a-python` | `cloudflare-project-b-python` |
| JavaScript | `cloudflare-project-a-js` | `cloudflare-project-b-js` |
| JavaScript with separate WebAssembly | `cloudflare-project-a-js-wasm-41` | `cloudflare-project-b-js-wasm-42` |
| Rust | `cloudflare-project-a-rust` | `cloudflare-project-b-rust` |

Python repeats deployment with the same identifier. The second project serves after the first workload stops.
A temporary Access error interrupts the first paired Rust check. Both saved aliases authenticate again.
The first Rust service remains active. The operator restores only the second Rust service and completes the paired check.
Both projects list no workloads after cleanup. The named cleanup commands report no pending test receipts.
Provider readback returns HTTP status 404 for all ten exact Worker candidates from the individual, paired and resumed runs.
Both control planes and owner registrations stay in place.

This completes the hosted named workload proof for [#2666](https://github.com/ewe-studios/ewe_platform/issues/2666).
See the [four-format guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects).
The [personal agent proof](../83-agent-rpc-serving-system/progress.md#hosted-personal-agent-prerequisites-on-20-december-2026) remains separate.


## Shared remote operation history

Registered hosts record control-plane events for create, list, fetch, command
execution, command results, stop, and kill. A run records its create, command,
and stop under one task. Cloudflare records ordinary Worker cleanup claims and
acknowledgments. A cleanup acknowledgment confirms the receipt ledger change.
The client records the separate provider result.

On macOS, the native integration check verifies synchronized results and
rejects duplicate or mismatched requests. The locked WebAssembly build and
local Worker check verify list counts, cleanup acknowledgments, caller scope,
and receipt history across restart. No hosted provider writes are needed for
these checks.

The existing image build service retains its own receipts for explicit
connections. Project registration, provisioning, and builds use local
history and their existing journals. Commands with absent receipts or private
inputs require their original workflow.
[Task recovery guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md)


## Native image build task recovery

An explicit image build connection saves client and control plane events under
the host identity and verified caller. The original receipt identifies the
accepted build. Resume and retry read that receipt. Cancellation checks the
accepted input before it sends a cancellation request.

The macOS fixture verifies the commands on a Unix socket. A separate bearer
listener verifies caller isolation. The native listener passes the verified
state store into each request. The listener sets the local caller only on the
owner-only Unix socket.
[Listener issue](https://github.com/ewe-studios/ewe_platform/issues/2746)
[Input issue](https://github.com/ewe-studios/ewe_platform/issues/2748)
[Image build guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-build-images-on-a-sandbox-host.md)

The image command fixtures use a private task registry. The focused macOS
listener and local archive checks pass. The control-only build, Worker check,
and sandbox lint also pass.
[Fixture issue](https://github.com/ewe-studios/ewe_platform/issues/2749)

## Named workload capability advertisement on 20 December 2026

The authenticated probe reports the named Linux program runtime and the accepted Worker formats for its project.
Worker publication capability requires the verified personal binding and exact project origin.
Program capability requires a configured runtime. The client still sends the exact authenticated preflight before it builds.
The client checks the route and the built format again before it sends artifact bytes.

The local Worker fixture verifies a Worker-only project, a mixed project, and an invalid publication origin.
The probe requires authentication. The fixture makes no provider calls.
All 13 native workload-client tests pass on Apple Silicon macOS.
They cover the older probe, denied preflight, Worker-only refusal, changed formats, and changed host identity.
Seven message checks and 18 Cloudflare workload checks also pass.
Strict native sandbox lint passes for the workload delivery test profile.
The release Worker build passes. Strict Worker lint passes with default features and with the entry feature alone.
The new advertisement has local verification.

[Issue #1784](https://github.com/ewe-studios/ewe_platform/issues/1784) · [Operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-named-workload-capabilities-locally)


## Task history timing and tool versions

The task detail shows separate client and control plane timing. The summary
uses the saved event sequence. The control plane records a request deadline
when the runtime provides one. A retry records the time that its writer
accepts the claim. New events report the running sandbox build version.
Worker compilation retains the verified build tool version in build evidence.

Older history records preserve the original event shape and timestamps. The
preview operator and control plane use the same task metadata format. Local
provisioning and recovery continue to use their existing journals.

On `b701efb0d`, 19 focused tests pass on macOS and 19 pass on Linux in Kiri.
Strict sandbox Clippy and the locked WebAssembly (Wasm) check pass on macOS.
The native test checks an observed deadline. The restart test retains the
original retry timestamp as the clock advances.
[Task recovery guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md)


## Hosted list task history on 20 December 2026

Both approved Cloudflare projects run the Worker built from `b701efb0d`.
The protected update keeps the original Worker identity, namespaces, container, image, Access application, policy, and address.
Both prior versions remain available for rollback. Both owners use their saved registrations.
The Apple silicon Mac operator uses the same revision. The preview package checks pass with network access disabled.

On each project, a normal list returns zero workloads and creates one completed task.
The saved client and control plane records agree on the task identifier and result.
Each task has four client events and two control plane events.
Both writers report their observed timing and running build version.
A repeat read advances only the client revision, from 10 to 11 on each project.
Both event sequences, the remote revision, and the single server list result stay the same.
No temporary Worker, container, or workload is created. The task records remain available.

This verifies hosted list synchronization. The 21 December checks verify interrupted publication, recovery, cancellation, and same-client recovery contention. Independent-client hosted claim contention remains separate.
[Hosted list history guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md#check-hosted-list-history)


## Specification 100 acceptance on 20 December 2026

This review supersedes the 15 December acceptance table. It uses master `f1a744278` and the recorded proof revisions.
The [requirements](requirements.md) and [owner story](../../../.workbenches/sandbox-agent-closure/stories/04-deploy-to-a-named-host/STORY.md) define the current scope.

| Feature | Verified evidence | Remaining evidence |
| --- | --- | --- |
| [01 Operator and target](features/01-operator-and-target/feature.md) | A clean Mac and staged Linux operator select Docker and Firecracker on Dark Tower. Both guests answer and stop. The Windows Server virtual machine verifies packaged remote Docker management. [Driver checks](#driver-selection-and-staged-release-images) · [Windows client proof](#native-windows-package-and-client-verification) | The latest signed Mac package has a local proof. Current public Windows installation and a physical Windows client remain open. [Release gate](../77-foundation-platform-sandbox/progress.md#local-version-0011-package-verification-on-20-december-2026) |
| [02 Host registration](features/02-host-registration/feature.md) | A signed Mac client enrolls on Dark Tower and reconnects from a fresh process after invitation expiry. Revocation denies one device and preserves the other. [Native proof](#native-macos-wireguard-connection) · [Enrollment guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-connect-over-wireguard.md) | The outside-network attempt has no matching Tower ingress. A verified gateway route and authenticated offsite request are still needed. [Offsite record](#offsite-wireguard-acceptance-status) · [Intermittent timeout](https://github.com/ewe-studios/ewe_platform/issues/1794) |
| [03 Named routing](features/03-named-routing/feature.md) | Two Dark Tower listeners verify unique routing, ambiguous names, qualified replies and duplicate rejection. Native tests verify saved routes and complete owner keys. Both hosted owners use their own saved aliases. [Native review](#acceptance-review-on-15-december-2026) · [Linux rerun](#saved-host-routing-for-issue-2720) · [Hosted proof](#hosted-publication-check-on-20-december-2026) | Physical Windows client coverage remains with Feature 01. |
| [04 Project deployment](features/04-project-deployment/feature.md) | A separate Mac client sends Python and boots an explicit disk and kernel on Dark Tower. Receiver tests cover paired staging, rejected input, interrupted transfer, and replacement. [Transfer checks](#remote-workload-transfer) · [Paired staging](#paired-native-transfer-verification-on-16-december-2026) · [Local first-route readiness and response preservation](#local-owner-and-readiness-checks) | — |
| [05 Cloud hosts](features/05-cloud-hosts/feature.md) | Two approved Access owners provision independent planes and use saved aliases. Each deploys the same workload name in four formats. Replies differ, one service survives the other's stop, and exact candidates are absent after cleanup. Format advertisement passes locally. Workerd verifies central client routing with simulated planes. [Central client check](#central-worker-client-contract) · [Recovery](#live-recovery-and-python-verification-on-19-december-2026) · [Four formats](#hosted-publication-check-on-20-december-2026) · [Capability advertisement](#named-workload-capability-advertisement-on-20-december-2026) | The complete local owner matrix and paired hosted owner workflows pass. [Identity acceptance](#owner-identity-acceptance-review-on-21-december-2026) · [Saved-alias update](#hosted-alias-only-project-update-on-21-december-2026) · [Identity issue](https://github.com/ewe-studios/ewe_platform/issues/2462) |
| [06 Presets](features/06-presets/feature.md) | Dark Tower runs the native named agent preset and the ordinary Cloudflare Worker preset. The version 6 publisher verifies the complete signed input set. A separate hosted agent proof verifies two isolated model histories and teardown. [Cloudflare preset](#live-cloudflare-named-preset-on-master-3f39418f3-2026-12-12) · [Version 6 publication](../77-foundation-platform-sandbox/progress.md#linux-version-6-installation-on-16-december-2026) · [Paired agents](../83-agent-rpc-serving-system/progress.md#hosted-positive-agent-check-on-20-december-2026) | The release catalog issue is closed. [Catalog issue](https://github.com/ewe-studios/ewe_platform/issues/2076) |
| [07 Address reporter](features/07-address-reporter/feature.md) | Dark Tower verifies changes, retry, restart, destination replacement and the Linux router address query. The address-only gateway exchange has a real receipt. [Router source](#linux-router-address-discovery) · [Reporter checks](#acceptance-review-on-15-december-2026) | Public address reporting does not establish offsite management reachability. |
| [08 Cross-platform WireGuard](features/08-cross-platform-wireguard/feature.md) | The feature plan defers implementation. Feature 02 supplies the native enrollment proof. | Physical Android and iOS routing, browser relay, and private Cloudflare transport remain deferred. |

### Cross-feature gates

Dark Tower proves the Linux guest paths and the Mac client proves local enrollment and saved routing.
The outside-network sequence in the requirements still needs a successful packet and authenticated request receipt.
The saved Mac credential survives a local restart. That result does not establish router forwarding.
[Cross-feature requirements](requirements.md#acceptance-across-features) · [Offsite record](#offsite-wireguard-acceptance-status)

The personal Cloudflare checks use the account-first owner and plane key.
Local storage tests use four keys and reopen separate state for the same guest name and file.
They cover one owner with two plane names, two owners with one name, and one owner and name in two accounts.
Local token and Access fixtures reject obsolete or foreign identity data. Keep obsolete evidence unavailable and unchanged.
Local container checks exercise both image classes. The provider fixture verifies generated configuration for the product image.
The sandbox-only Worker has local build and runtime checks. The paired hosted proof uses the standard protected project Worker.
The hosted checks cover two owners in one account, saved-alias workload commands, protected update, and successful provisioning recovery.
The complete creation matrix and token replay checks use local fixtures. The hosted proof uses one account.
The owner excludes signed cross-owner checks from hosted acceptance. The local authorization tests cover rejection.
The recorded hosted Task 08 revision supplies the creation command's email from the verified receipt.
The new local revision path verifies the saved alias and requires a current owner registration before provider writes.
The protected update with only the alias passes on both existing projects on 21 December. [Readback](#hosted-alias-only-project-update-on-21-december-2026).
Ordinary workload commands already use the saved alias.
[Saved-alias update issue](https://github.com/ewe-studios/ewe_platform/issues/2763) · [Storage checks](#worker-storage-verification) · [Local token checks](#local-token-isolation-on-16-december-2026) · [Hosted Access policy check](#access-email-delivery-check-on-20-december-2026)

On both existing Workers, `b701efb0d` verifies ordinary List history on a matching Mac operator.
The repeat read advances only the client revision. Both event sequences and the remote revision stay the same.
The list test preserves both projects and creates no temporary resources. The hosted recovery check on 21 December verifies an interrupted publication and recovery claim.
[Hosted history record](#hosted-list-task-history-on-20-december-2026) · [Recovery guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md#check-hosted-list-history)


### Local owner and readiness checks

On Apple silicon macOS, 31 focused native checks pass. The committed Access fixture also passes against the matching Worker build.
The fixtures check the complete identity, wrong credentials, old keys, and storage reopen.
Three additional native checks verify account overrides, mixed old and current records, and rejected owner registrations.
The local alias revision check rejects an unknown alias, a conflicting account or plane, and an unreadable credential before provider changes.
The separate local Worker check rejects a foreign issuer and audience.
The protected provisioning fixture retries an initial status 404, checks the verified challenge, and stops at the existing deadline.
The ordinary route fixture retries the observed provider errors and returns the application's own status 404.
A route that does not become ready reaches its deadline. The prior service remains selected.
The fixture verifies cleanup of the inactive candidate. No live provider resource is created.
[Publication fixture](../../../infrastructure/sandbox_worker/test/local-worker-publication.mjs) · [Named workload guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-worker-publication-authorization-locally)


### Central Worker client contract

The local client fixture supplies separate SQL databases for host records and credentials.
A recording transport verifies both registrations and dispatches creation only to the selected alias.
The fixture checks the saved route and removes it with Stop.
The injected client fixture and database storage contract both pass on Apple silicon macOS.
The test-only WebAssembly client also runs in Workerd on Apple silicon macOS.
Its host and credential stores use separate tables in one Durable Object SQLite database.
It registers both aliases, launches only on the selected plane, and removes the exact saved route.
An indexed insert reports two changes before the fix. The corrected adapter reports one.
The row-count fixture also checks a zero-row update and multiple-row inserts and updates.
This run completes the local central Worker runtime check in Feature 05.
The transport and guest are simulated. The test makes no hosted request.
Strict lint passes for the native database test profile and the WebAssembly Worker host storage profile.
[Workerd fixture](../../../infrastructure/sandbox_worker/test/central-client-worker.mjs) · [Affected-row fix](https://github.com/ewe-studios/ewe_platform/issues/2770) · [Central client guide](../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-the-central-worker-client-contract-locally) · [Runtime issue](https://github.com/ewe-studios/ewe_platform/issues/2766)


### Hosted alias-only project update on 21 December 2026

Both approved owner projects accept their existing saved sessions on an Apple silicon Mac.
Build the operator and Worker from `ebcc2d45f`. Both prepared Worker bundles pass a network-disabled Wrangler dry run.
Before each update, the provider confirms the full version 2 identity and the currently active deployment.
The previous version remains available for rollback. Kiri confirms the configured Docker socket.
Use the original project root and the saved host alias.

```sh
ewe_sandbox create cloudflare --host edge --with-cf-access --project-root "$PROJECT"
ewe_sandbox list --host edge
```

Both protected updates return success. The command supplies neither the plane name nor the owner email.
Both projects report a new active version and deployment. The previous active version remains readable.
The Worker tag, namespace bindings, exposure, container, image, Access application, and exact owner policy stay the same.
The saved registrations still work. Both authenticated lists are empty.
No new browser sign-in, project, or temporary workload is needed for this update.
[Protected update guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md) · [Saved-alias issue](https://github.com/ewe-studios/ewe_platform/issues/2763)


### Hosted task recovery on 21 December 2026

The Mac operator uses preview revision `ebcc2d45f`. The project uses its saved owner registration.
The two temporary workloads use different names and a synthetic JavaScript response.
A controlled client interruption follows the durable event that confirms provider publication.
The first attempt records five client events and two control plane events. The remote state is Waiting.
Resume initially returns Unauthorized after it obtains a recovery claim.
The control plane requires the workload name to authorize the Select step.
Its pending receipt status omits that name even when the saved receipt identifier and owner agree.
The corrected Worker returns the name only for an active receipt with its exact verified identifier.
A foreign or unbound receipt cannot supply task authority.
The local Workerd check fails before the fix and passes after it. All 16 native workload tests pass.
[Workload receipt issue](https://github.com/ewe-studios/ewe_platform/issues/2791) · [Worker runtime fixture](../../../infrastructure/sandbox_worker/test/task-history.mjs)

The first receipt approaches its admission deadline while the corrected Worker builds.
The operator waits for the provider write to settle and uses the exact saved receipt for explicit cleanup.
A repeat cleanup finds no candidate. The exact provider script settings request returns status 404.
The first project's authenticated list is empty.

The corrected Worker uses the same project, owner registration, and existing bindings.
The second disposable task is interrupted after its first confirmed provider publication.
The client is Running and the control plane is Waiting, with five and two events.
Run the original supported recovery commands using that task identifier.

```sh
ewe_sandbox tasks show "$TASK_ID" --host edge
ewe_sandbox tasks resume "$TASK_ID" --host edge
ewe_sandbox tasks show "$TASK_ID" --host edge
ewe_sandbox deploy fetch --host edge --name "$WORKLOAD" /
ewe_sandbox stop --host edge --name "$WORKLOAD"
ewe_sandbox deploy cleanup --host edge --name "$WORKLOAD"
ewe_sandbox list --host edge
```

Both writers reach Completed. The client retains nine events and the control plane retains five events.
Two client observations identify the same verified publication. One control plane Select event confirms selection.
The recovery claim is released. The service returns the exact synthetic text.
A repeat read preserves both event streams and the remote revision 16. The client revision advances from 26 to 27.
Stop and Cleanup remove the exact selected workload. The authenticated list is empty.
The exact provider script settings request returns status 404.
The earlier interrupted task remains in history. The second task also remains in history.
The hosted check covers recovery after a confirmed upload. Additional disposable tasks below verify cancellation and same-client contention.
The local fixture rejects the wrong claim without changing the remote recovery state.
Both approved control planes receive the tested Worker fix through their saved aliases.
Both keep their previous Worker versions, exact resource identities, and owner policies. Both authenticated lists are empty.
Strict lint passes for the full native operator with Cloudflare and the locked WebAssembly Worker.
The separate minimal native Cloudflare lint warning is tracked under [#2798](https://github.com/ewe-studios/ewe_platform/issues/2798).
[Recovery guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md) · [Typed error follow-up](https://github.com/ewe-studios/ewe_platform/issues/2794)


### Hosted cancellation and same-client task contention

A third disposable workload has one confirmed provider publication when the client stops.
The client is Running and the control plane is Waiting, with five and two events.
Run `ewe_sandbox tasks cancel "$TASK_ID" --host edge` against the verified saved registration.
Both writers reach Canceled, with eleven client events and five control plane events.
Earlier events remain unchanged. The claim is released. No Select event occurs.
The exact script returns provider status 404. The named cleanup finds no candidate.

A fourth disposable workload verifies two competing resume commands on the same Mac and saved client registry.
Run the two supported resume commands at the same time for its interrupted task.
One command returns success. The other reports that another process holds the task write lock.
Both writers complete with nine client events and five control plane events.
The control plane records one accepted recovery claim and one completed selection.
Fetch returns the expected synthetic response. Stop and Cleanup remove the selected workload.
The authenticated lists for both original protected projects are empty.
All four exact temporary provider scripts return status 404. The owner projects remain available.
The local Workerd regression separately verifies competing control plane claims.
A hosted race from independent client registries needs a second authorized registration for the same owner.
[Recovery guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md#check-hosted-cancellation-and-contention)


### Owner identity acceptance review on 21 December 2026

The approved Feature 05 plan defines the owner identity contract. It requires the complete identity matrix.
It specifies two hosted owners for ordinary Worker publication. That paired hosted proof passes.
The full identity matrix uses local account, registry, storage and transport fixtures.
The current plan does not require a second hosted account or live foreign-token replay.
The owner requires obsolete keys to stay unavailable. The earlier issue text describes a superseded migration approach.

| Requirement | Verified evidence |
| --- | --- |
| Versioned account, owner and plane key | The [identity test](../../../backends/foundation_sandbox/tests/host_client/mod.rs) checks field order, normalization and persisted values. The [storage test](../../../backends/foundation_sandbox/tests/cloudflare/storage.rs) reopens four independent namespaces with identical guest and file names. |
| Default account, one-command override and email on creation | The [command checks](../../../backends/foundation_sandbox/tests/cli/entry.rs) verify both authentication modes, account override, missing email, and saved alias conflicts. |
| Provider permissions and identity before mutation | The [provider tests](../../../backends/foundation_sandbox/tests/deploy/preset_engine.rs) verify mismatched identities, occupied resources, verified Access app and policy, and resumable creation. The approved permission plan permits an operation when an advance check is unavailable. |
| Existing registration, saved alias and credential scope | The [file registry checks](../../../backends/foundation_sandbox/tests/host_client/files.rs) verify account/endpoint token isolation, saved aliases, and restart with unrelated records. Both hosted owner aliases update without email or a new login. |
| Access identity and resource | The [Managed OAuth tests](../../../backends/foundation_sandbox/tests/managed_oauth/mod.rs) check discovery resource and issuer. The local Access fixtures check foreign issuer, audience, subject and bound host identity. |
| Token mode and replay | Four local Workers accept their own token and reject all 12 foreign-plane combinations. The paired hosted Access test verifies separate protected owner workflows. |
| Owner preservation and invitations | The grant and receipt tests retain the original owner, policy restrictions and state. The earlier live second-client invitation verifies independent sign-in. Both current hosted revisions retain owner, Worker tag, namespaces, image and Access policy. |
| Obsolete, incomplete or conflicting identities | The current registry tests reject obsolete paths before reading the credential or sending a request. Current, local and unrelated remote records remain usable. |
| Recovery and concurrent writes | The creation reservation fixtures verify a single owner-scoped reservation. The hosted recovery check verifies one publication and selection, cancellation and same-client contention. The local Workerd test verifies competing control plane claims. |

The earlier Mac run passes 31 focused native checks and the matching Access fixture.
The native database contract and central Worker runtime checks also pass.
No extra provider resources are necessary to accept the local identity matrix.
The earlier live invitation and the current paired owner workflows supply the hosted checks.
The owner excludes live cross-owner requests. Local fixtures check authorization failures.
[Approved identity plan](features/05-cloud-hosts/plan.md#personal-host-identity-on-the-client-and-cloudflare) · [Permission plan](features/05-cloud-hosts/plan.md#permission-checks-on-16-december-2026) · [Hosted update](#hosted-alias-only-project-update-on-21-december-2026) · [Issue #2462](https://github.com/ewe-studios/ewe_platform/issues/2462)


## Current scope closure on 21 December 2026

The owner closes the current scope for Features 01 through 07.
The owner transfers two external acceptance checks to the [External verification workbench](../../../.workbenches/sandbox-external-verification/WORKBENCH.md).
The [20 December review](#specification-100-acceptance-on-20-december-2026) retains the original acceptance criteria and evidence.

| Feature | Current scope result |
| --- | --- |
| 01 Operator and target | Native driver selection and remote guest execution pass. The published Windows 0.0.10 package signature and checksum pass on the Mac. Physical Windows installation and operation remain pending in the external workbench. |
| 02 Host registration | Native enrollment, restart, and selective revocation pass. The authenticated outside-network reconnect remains pending in the external workbench. |
| 03 Named routing | Native routing and paired hosted aliases pass. The transferred Windows check covers physical client execution. |
| 04 Project deployment | Native directory, bundle, explicit guest, transfer, and route readiness checks pass. |
| 05 Cloud hosts | Four hosted deployment formats, two owner projects, saved-alias updates, recovery, cancellation, and local owner matrix pass. |
| 06 Presets | Native and Cloudflare presets pass. The signed version 6 catalog is published. |
| 07 Address reporter | Address reporting, retry, restart, destination replacement, and router discovery pass. The transferred reconnect check covers external reachability. |
| 08 Cross-platform WireGuard | Implementation and verification remain deferred. |

The local control plane test verifies competing recovery claims.
The hosted test verifies simultaneous recovery on one client registry.
A further hosted test with independent registries requires a second authorized registration for the same owner.
That additional test is optional for this scope.

The external workbench retains the original physical Windows and outside-network acceptance conditions.
No physical Windows execution or authenticated outside-network reconnect is claimed in this closure.
