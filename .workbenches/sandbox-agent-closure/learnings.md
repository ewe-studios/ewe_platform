# Verification findings

## Specification 92 scope on 21 December 2026

The owner confirms that Feature 15 retains all 17 original issues. Sixteen are closed. Issue #447 stays open.
A new high-severity defect needs demonstrated impact on sandbox or agent serving to enter this feature.
Unrelated desktop and mobile work stays outside the scope, including unrelated `foundation_ui` defects.
Feature 11 still requires the successful full master run.
[Closure scope](WORKBENCH.md#current-scope-on-21-december-2026)

## Recovery checks on 21 December 2026

A pending receipt must supply its verified workload name before the control plane can authorize activation.
Two commands on one client share a write lock. Separate clients require independent registrations to test the server claim.
[Recovery results](progress.md#hosted-cancellation-and-simultaneous-recovery)

## Nested lock files on 21 December 2026

The linked operator and Cloudflare example use separate lock files.
A direct dependency change requires each affected lock file to record the new dependency.
The hosted Windows guest verifies the startup command. The physical Windows client requires a separate check.

## Local product and database checks on 20 December 2026

A missing file produces a typed error when the client reads the stream.
Opening the stream alone cannot verify isolation.
The [product guide](../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-isolation-in-a-cloudflare-sandbox-product-image) verifies distinct files and cleanup.
Workerd counts index writes when it reports storage writes.
The [central client test](../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-the-central-worker-client-contract-locally) verifies changed rows and routing.

## Evidence boundaries on 20 December 2026

The signed Mac candidate verifies the repaired installer on Apple Silicon.
It gives no installation result for Windows or Linux.
Both hosted owners run separate workloads and preserve separate histories.
The [task recovery guide](../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md) describes the hosted read check.
A repeated read preserves both event lists. Interrupted uploads have separate local tests.

## Closure evidence on 15 December 2026

GitHub confirms that 14 issue rows changed from open to closed. No tracked row changed to open.
The register contains 238 issues. Its 70 open issues exclude the separate personal owner issue #2462.
A closed agent lifecycle issue can still have a separate hosted acceptance gate.
The approved cancellation cases still need a complete set of controlled test receipts.
[Issue inventory](../../.agentbench/sandbox-agent-closure/workers/issue_inventory.md) · [Lifecycle evidence](../../.agentbench/sandbox-agent-closure/workers/agent_lifecycle.md)

A version 3 rehearsal verifies installation and guest startup for its staged artifacts.
Version 6 requires same-revision private inputs and a signed catalog.
The focused preset tests use simulated commands.
[Preset catalog evidence](../../.agentbench/sandbox-agent-closure/workers/preset_catalog.md)

Local named routing and signed publication verify separate owners in the fixtures.
Hosted acceptance requires two approved users to sign in through the account's Access configuration.
The last recorded preflight returned HTTP 403. The account had no configured identity provider in that readback.
[Named workload evidence](../../.agentbench/sandbox-agent-closure/workers/named_workloads.md)

The integration locks and master locks select different authentication and cryptography versions.
The integration lock review can confirm the package selection. The master audit must confirm the target advisory result.
[Dependency evidence](../../.agentbench/sandbox-agent-closure/workers/dependency_status.md)

## Sandbox checkout and delivery on 15 December 2026

Local branch `sandbox-workstream` matches the checkout directory name.
Its upstream, `origin/integration/sandbox-agent-closure`, provides the head branch for [pull request #2492](https://github.com/ewe-studios/ewe_platform/pull/2492).
The restart check verifies both names.
Use `git push origin HEAD:refs/heads/integration/sandbox-agent-closure` to select the pull request branch explicitly.

## Task 06 preset archives for #2076

The pattern `agent-rpc-*.tar.gz` also selects `agent-rpc-worker.tar.gz`.
The catalog job downloads that archive separately. A second link to the same name fails.
Select each disk by driver and architecture. Use the same selection during assembly and verification.
A successful manual package run can omit the private image references. It cannot prove complete preset production.

## Task 04 local Cloudflare acceptance

Read List after the client drops the accepted response and before it retries.
A retry can prove identity reuse. The separate List call shows the owner can find the pending operation.
Check the container inventory by the run identifier after disposal.
Workerd 4.170.0 can insert a hash before the fixture name. A filter that expects the short prefix misses those names.
The fallback checks the full run name, container role and image before removal.
Two tests verify both Workerd name formats and reject resources from other runs.
A process number can repeat. A random suffix separates the image tags, guest names and proxy names for each run.
The Kiri fixture confirms cleanup of the run inventory. [#2329](https://github.com/ewe-studios/ewe_platform/issues/2329)
The pinned macOS WebAssembly linker needs its installed LLVM library in the library search path.
A test-local linker launcher sets that path without changing the Rust installation or shared compiler cache.

## Task 06 sandbox dependency review

The Cloudflare Worker and demo each resolve packages from their own lock file.
Each lock needs the `serde_json` update to clear the three reports in [#2437](https://github.com/ewe-studios/ewe_platform/issues/2437).
The package index and master can select different authentication versions.
Record the source revision and dependency versions for every [#2317](https://github.com/ewe-studios/ewe_platform/issues/2317) audit.
Verify the integrated source before using a release audit to close an issue.

## Task 01 private runtime inventory

The runtime descriptor must be included in the signed checksum manifest.
Each dependency path must name one direct file under the private runtime directory.
Open dependencies in dependency-first order and retain their handles beside libkrun.
The external library override remains separate from this inventory.

An unsupported firmware ABI means that a release cannot run on this host.
Release selection must skip that package and continue to the latest compatible release.
Install and runtime loading must still reject that ABI.
The first fixture run exposed this distinction with ABI 999.
Issue [#2305](https://github.com/ewe-studios/ewe_platform/issues/2305) records the regression and its fix.

The package smoke binary does not enable test release endpoints.
The signed loopback fixture needs a test build with a release tag and embedded guest.
The first fixture run lacked both inputs and failed before guest preparation.
The corrected build passed install, diagnosis, boot, upgrade, rollback, repair, and shared dependency checks.
The fixture docstring alone did not meet the user guide requirement.
Link the dedicated operator guide from the fixture, guide index, and local workflow guide.

## Release signing and preset production

The tag workflow stages package assets before it signs them.
The publish command checks the local signature and remote asset digests before it promotes a draft.
The release fixtures cover a failed signature, a failed upload, a retry, and repeated publication.
They do not prove access to the real signing key or a public release.

The release workflow has producer jobs for native disks and the Worker image.
The version 6 preset bundle also needs the approved private registry inputs.
The current sandbox-only run builds both native disk architectures but skips private version 6 inputs.
Its version 3 catalog and local guest boot do not satisfy the version 6 catalog gate.
Keep #2076 open until one source revision produces and verifies every version 6 preset input.

## Cloudflare image push gate on 14 December 2026

The prior Cloudflare build used Wrangler's `--push` path in the package job.
That path mixed an unprivileged image build with registry publication.
The release now saves the built image as a short-retention workflow artifact.
A separate tag-only job receives a temporary login after owner review.
The new GitHub environment must use a tag policy, not a branch policy.
Readback first showed a branch policy, so I replaced it with a tag policy.
The final readback shows `agent_sandbox-v*`, required owner review, and no admin bypass.
One owner-approved local staging upload later succeeded. It used the short-lived push-only registry credential and recorded the registry digest in the progress record.
No hosted image push or Worker deployment ran.
The manual current-source release run skips the private version 6 preset inputs.
Keep #2076 open until the stable-tag producer and catalog pass with the approved registry inputs.

## Nested Cargo workspace lockfiles

A nested Cargo workspace has its own lockfile and patch table. A patch in the root workspace does not apply to it.
The linked Firecracker product enables the sandbox image feature. Its nested lock therefore needs the disk builder packages and a local `ext4-view` patch.
Without that patch, Cargo resolves the registry release and drops the signed timestamp fix for #2218.
Regenerate the nested lock after changing the nested manifest, then check it with `cargo metadata --locked`.
See [issue 2006](https://github.com/ewe-studios/ewe_platform/issues/2006).

## Model secret reference migration

The sandbox preset reads the guest manifest before it starts the service.
It now uses the same model secret parser as the native service and the Cloudflare Worker.
The Worker caches each key by reference kind and binding name.
A deployment has one source per name. If two references disagree about that source, the plan returns an error. [#2262](https://github.com/ewe-studios/ewe_platform/issues/2262)

## Worker instance table migration

The Worker created the delivery column and then tried to add it again.
The development WebAssembly glue printed the SQLite exception. The fixture still passed because the code ignored the SQL result.
The Worker now reads the column names and reports read, decode, and write failures.
The index database has a separate migration. [#2264](https://github.com/ewe-studios/ewe_platform/issues/2264) · [#2197](https://github.com/ewe-studios/ewe_platform/issues/2197)

## Worker index schema selection

The old index migration treated a failed column name decode as a missing column.
That could select a migration for a different layout. The Worker now reports the error before it issues any schema changes.
The tests pass a bad row after valid names for each layout discriminator. [#2197](https://github.com/ewe-studios/ewe_platform/issues/2197)

## Worker create failure handling

A transport failure can occur after the object accepts creation.
The Worker releases the claim only after a confirmed rejection. It reports a failed release with the rejection cause.
Separate attempts can share the same clock value. A unique token identifies the original claim.
The Worker reports an invalid count or timestamp in the reply before it changes the confirmed metadata.

## Shell execution context

Windows Command Prompt parses a shell script as command text.
The standard Windows argument rules escape the script's quotes.
PowerShell then prints the script as a string. It exits before the deadline.
The native runner now gives Command Prompt a raw script with one outer quote pair.
The injected runner can inspect the original script on every platform.
The runtime deadline test observes both child starts before it allows the timer to finish.
[Windows command rules](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmd) · [Rust raw argument API](https://doc.rust-lang.org/std/os/windows/process/trait.CommandExt.html#tymethod.raw_arg)

The tool manager passes the execution context to each tool call.
The shell starts through the shared native task runner. A separate cancellation signal belongs to each command.
A deadline stops the command tree and waits for cleanup. Dropping the tool future also signals cancellation.
The native task dependency preserves the single-threaded deterministic simulation profile.
The first dispatch change used only the executor context. A session test showed that this omitted its process service.
The agent loop now passes session services with the executor clock. A session abort drops the running tool and cancels its process.

## Follow-up checks on 14 December 2026

The curated queue has 198 issue records. It has 76 open issues and 122 closed issues. Follow-ups #2196 through #2204, #2218, #2226, #2228, and #2273 through #2279 belong to `agent_specs`, `tower_checks`, and `host_specs`.

Tower's saved #2195 receipts confirm 16 passing invalid-listener trials. The patched guest and standalone checks pass. Hosted run `49116859306` passes the repaired standalone diagnostic assertion, both Firecracker guest cases, and all 454 tests. Release rehearsal `49106191533` passes the protected-home boot. The Android audit failure came from an unguarded binding-provider test module. The provider itself is already gated to `multi` and WebAssembly. Applying the same gate to the test module preserves binding coverage for those supported targets and removes it from native profiles without the API. The exact local Android Clippy profile, three Worker REST tests, and three multi-feature binding tests pass. The audit run still has queued jobs.

The first local Android build could not find the linked `llama.cpp` submodule. After restoring the pinned gitlink, the C++ build required pinned `sccache` from `mise exec`. The assigned worktree target and Cargo cache worked without overrides. The `foundation_ai_agentrpc` WebAssembly Worker package also passes its check with the provider test gate in place.

The Tower minimal and libkrun Clippy logs pass. The integration worktree now passes both exact #2132 profiles with `-D warnings`. The image importer passes 15 tests, and the registry passes 7. The narrow feature gates require `native-lan` for private listener JSON helpers and `images` for the importer staging helper. Keep #2132 open until hosted checks finish.

The approved #191 tool runner changes the `foundation_tasks` feature boundary. Re-run the full workspace lock check after integration. It passes with the root, nested sandbox, and Worker lockfiles updated.

Dark Tower passes the focused Cloudflare zones check at `511340bb8` and master `f8b59f815`. Both generated hashes match, and the typed DNS patch remains. Wider Clippy checks remain separate.


The release build compiles the runner. Task 01 requires the installer to download verified binaries for the host platform.
Moving the source package checks runtime independence. A clean first install needs a separate download check.

[Task 01](tasks/01-private-libkrun/task.md) replaces the proposed loader environment change for [issue 1828](https://github.com/ewe-studios/ewe_platform/issues/1828).
The owner requires direct loading from the private infrastructure directory.
The owner approves a static-first runner for each target that passes link and boot checks.
macOS still uses system frameworks. A packaged fallback supplies libkrun and its private dependencies.
The runtime inventory records static mode, the runner, and the firmware.
Every remaining dynamic dependency resolves inside `~/.config/ewe_sandbox/infra/`.
The install and runner do not use `LD_LIBRARY_PATH` or `DYLD_LIBRARY_PATH`.

The Windows release binary is named `agent_sandbox.exe`.
Windows local install needs a configured execution host. Its libkrun doctor reports the platform limit.
Keep these capability checks separate from the Linux and macOS private library checks.

### Task 01 candidate checks

The static libkrun runner passed install, reuse, relocation, firmware repair, doctor, and guest boot on Dark Tower Linux and Apple M5.
Both platforms loaded firmware from the private installation without loader environment variables.
The Windows Server 2022 evidence still covers only the public version 0.0.9 baseline.
Keep Task 01 open until the candidate runs on Windows and the results are recorded.

Check individual test steps when a workflow permits a credential skip.
The December 6 live key management workflow succeeds while the live test step skips.
[Workflow evidence](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909)

The first Firecracker example uses the pinned test-suite guest artifacts.
It compares each file chunk with the expected bytes during the transfer.
The Mac cross-check with the default features needs a Linux C compiler for the transport dependency.
The hosted Linux job builds those features and runs the guest.

The current example formats an ext4 image from a directory that starts empty.
The image command uses the local image store and does not launch a guest during formatting.
The image verifier reads the Python program, certificate path, and service source from the ext4 image.

The command-line program shared shutdown logic between run and exec.
A successful exec stopped the sandbox before a second command could use it.
The run command now owns sandbox shutdown. The exec command owns only its process.
[Issue 1571](https://github.com/ewe-studios/ewe_platform/issues/1571)

The first two-guest run boots both guests and verifies DNS and public HTTPS.
It reaches the host port check, where the relay drops the first write during the guest TCP handshake.
The foreground CLI streams then expire while the services wait for requests.
The next proof checks each service inside its guest before testing host port forwarding.
[Issue 1578](https://github.com/ewe-studios/ewe_platform/issues/1578)

The clean run builds both artifacts again and passes the same runtime checks from the new download.
The two native kernel builds have the same 256-bit Secure Hash Algorithm (SHA-256) digest.
[Clean runtime proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/job/146644561054)

The Amazon emulator filters both pull requests and master pushes.
The Google emulator filters pull requests to master and platform/release.
It runs every push to those branches.
Both test builds use the shared signer through the authentication crate.

The failed product stream request times out at the default five-second response-header limit.
The Worker finishes container creation before it sends response headers.
The earlier hosted proof records a successful cold create in 23.8 seconds.
That proof also records the first command exceeding five seconds.
Use separate boot and call budgets from the Worker configuration.
[Earlier hosted proof](https://github.com/ewe-studios/ewe_platform/pull/1144)

## Feature 12. Detached producer flush

Normal batch completion stores outcomes for live callers.
The detached flush guard used a separate write path.
A caller cancelled before detach could still get a stored outcome after the leader dropped.
The baseline retained three outcomes when two live callers remained.
The guard now checks the live tickets before it stores a detach error.

The Google Cloud key service separates destruction scheduling from permanent deletion.
A scheduled version cannot encrypt or decrypt.
The provider verifies the destruction state of each owned version.
The test ring and key metadata remain in the project.
[Key version states](https://docs.cloud.google.com/kms/docs/key-states)

## Sandbox package feature powerset

Cargo Hack builds the complete feature combination list in memory before it runs the first check.
The sandbox package has 38 features at master, so the unrestricted powerset needs about 2^38 combinations.
A run in the CI image with a 16 GB memory cap ends with an out-of-memory kill.
Docker records `OOMKilled=true` and exit code 137. The hosted runner reports signal 9.
The `powerset-depth` setting bounds the list. Depth one checks each feature alone.
A bound also excludes the all-features run, because that run enables more features than the bound.
[Issue 1561](https://github.com/ewe-studios/ewe_platform/issues/1561)

Master also failed the sandbox Clippy step before the powerset ran.
Ten narrow profiles failed on unused imports, dead helpers, a long test function, and lint style rules.
Issues #1971, #1972, #1973, #1974, #1978 and #1979 record the lints.
The fixes gate helpers on the profiles that use them and annotate the rest.
The `cli` feature is not a standalone build: it omits the command roles.
The `native-lan` and `native-wireguard` features compile alone.
Their transport helpers are gated on the operator CLI role that reads them (#1980).
The powerset excludes only `cli`; the `operator-cli` profile checks the transport features with the roles.


## Runtime ownership after Firecracker preparation

Firecracker preparation installs upstream source under `infrastructure/firecracker`.
The first-party time guard then reports 25 upstream reads with the original scanner.
The guard excludes this exact path and still checks the linked host source.
The prepared checkout passes with 17 allowlisted reads and zero violations.
The integration test checks both submodule states and rejects a first-party direct read.
[Issue 2174](https://github.com/ewe-studios/ewe_platform/issues/2174)

### Live key service test selection

Cargo returns success for both an empty exact test filter and a test that skips in its body.
The selector checks the listed test name before execution and requires a completion line afterward.
The tests only enable live work when the selector sets an explicit provider value.
The shared helper runs cleanup once after a successful deployment, including after a test panic.
When deployment fails, the typed provider keeps responsibility for partial cleanup.

[#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) · [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133)

### Emulator authentication coverage

The localgcp Key Management Service (KMS) emulator omits additional authenticated data (AAD) in its symmetric handlers.
The envelope regression checks application authentication and emulator cleanup.
Use the live service check to verify rejection by Google Cloud KMS.

[Issue 1117](https://github.com/ewe-studios/ewe_platform/issues/1117) · [Upstream release](https://github.com/slokam-ai/localgcp/releases/tag/v0.6.0) · [Symmetric handlers](https://github.com/slokam-ai/localgcp/blob/851a7e08bb0981b207139131c8207f1bd10cd5b2/internal/kms/service.go#L157-L190)

## Sandbox strict profile repair

The image directory helper already uses an injected context identifier. Keep it when applying older profile fixes.
The registry test already names the decoded byte count `uncompressed_bytes`.
The remaining Clippy failures came from an unconditional test pool module, unpack stage reports without `testing`, and an empty assertion.
Feature gates must follow test callers so supported command, staging, and image profiles keep their helpers.

## Version 6 agent preset production

The optimized Arm64 agent build takes about 25 minutes on the assigned Linux lane.
The release profile produces a 32 MiB binary. The local Ubuntu image keeps that exact binary.
The 384 MiB disk passes `e2fsck` and contains a regular executable with mode 0755.
Extracting the agent from the disk gives the same SHA-256 digest as the release binary.

The disk script changes into its temporary build directory before it runs the operator.
Pass an absolute operator path to the script. A relative path points into the temporary directory and fails.
Create the release output directory before copying the binary into it.
The failed copy did not affect the successful Cargo build.

The release draft needs remote readback after upload.
GitHub asset digests and the uploaded checksum sidecars matched all 36 staged files.
Do not treat package checks or local disk checks as a completed version 6 catalog proof.
The catalog still needs a successful hosted producer run with approved private registry destinations.
### Retry ownership after key service cleanup

The typed Google Cloud provider keeps its state when a version request fails.
It still tries the other recorded version.
Replay checks the current state and skips a version already scheduled for destruction.
The live test drops its temporary directory on failure and loses that record.
The Amazon Web Services (AWS) test provider also stops at its first failed key.

[#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) · [#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) · [#2279](https://github.com/ewe-studios/ewe_platform/issues/2279)

### AWS key deletion state

The AWS model and the application programming interface (API) reference give different invalid-state status codes.
The provider requires the exact modeled error name with either documented status.
A read of the same owned key must confirm pending deletion before cleanup can record success.
The provider keeps both key identifiers. Separate flags record confirmed deletion.

[#2279](https://github.com/ewe-studios/ewe_platform/issues/2279) · [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Private live key recovery state

A temporary directory can allow group and other access under the default file-creation mask.
Set mode 0700 on Unix and write each state file with the owner-only creator.
Windows uses the protected file access list. The test does not depend on the directory's inherited access list.
The original provider state contains resource ownership and cleanup progress.
The state stores no provider credential. Dropping the live proof retains those files.
Hosted storage lasts only for the runner lifetime.

[#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) · [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Unconfirmed AWS creation

An unconfirmed CreateKey response leaves a recorded phase.
The request has no idempotency token.
Cleanup uses only the resource identifiers that a successful response confirms.
Later cleanup can complete known keys and still report the unconfirmed creation.
A failed record write also triggers cleanup of the known resources in memory.

[Issue 2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Key service credential boundary

The native host resolves environment and file references only when it loads the selected key service.
The configuration description can run without reading the credential.
The request backend refuses absent, empty, or invalid credentials before a key service request.
A metadata source must be selected explicitly. A failed supplied source never selects metadata.

[Issue 1484](https://github.com/ewe-studios/ewe_platform/issues/1484)

### Authentication package test dependencies

Cargo resolves versioned test dependencies when it prepares a registry package.
Two cloud key test fixtures have no registry release.
A path-only test dependency keeps each fixture available to workspace tests.
Cargo leaves those path-only entries out of the registry manifest.
The registry archive keeps the same authentication implementation.

The provider rejects an invalid processor count before it checks the root.
Set a valid processor limit on the test driver when testing a root error.


### Context package version

The published Context version does not contain the host environment builders.
Core uses the local code in workspace tests.
Use the same Context version for packages that exchange environment data.
Verify the published dependency path with Cargo before the release.

### Template package verification

The published UI traits version 0.0.7 does not export the template text check.
The test workspace uses the newer local source.
Verify the normalized package against registry dependencies to find this difference.
Release internationalization, UI traits, and the template in dependency order.

### Core types in registry packages

Rust treats the same type from two package versions as two types.
Registry verification detects mixed Core versions at the Reactor call boundary.
Use consistent Core and Context pins for packages that exchange scheduler data.

Reactor and Native APIs exchange the Core readiness waker.
A Reactor release must use the same Core version as its Native APIs consumer.
The registry package check reproduced the type mismatch before the version change.

The Native APIs default package build does not use its file system feature.
Tasks activates that feature and passes Context into the file metadata constructors.
A consumer package build verifies this additional Context type boundary.

An explicit parent rustup toolchain becomes an environment override.
That override takes priority over the repository toolchain file in the child.
Remove the override only from the fixture's child command.

The WireGuard archive builds with the existing network transport package.
Use the actual consumer compile result to choose version changes.
The seeded network proof runs without access to a host tunnel device.

## Sandbox producer and lock checks after merged #2291

The first Linux preset run failed before compilation because the runner image did not provide `protoc`.
Install the pinned compiler from `mise.lock` before the native package jobs start.
The full lockfile verifier can fail in an unrelated nested workspace.
The current failure is the Foundation UI Component Explorer web lockfile.
Four locked metadata checks still verify the root and the three Sandbox consumer workspaces.
The Firecracker product uses the versioned ext4-view workspace dependency. A second local path patch is stale.

ConnectRPC sends a Prost descriptor from its build script to the generator.
The published generator previously used Prost 0.12 while the workspace used 0.14.
Verify the dependent build script against the public generator archive.

### Registry network type boundaries

HTTP, the I/O gate, and ConnectRPC exchange connection and readiness types.
They must resolve the same network transport and Core package versions.
Generated clients pass a prepared request to helpers that Deployment re-exports.
The old helpers still serve consumers of NetIO 0.0.20.
Their new registry version accepts the types from NetIO 0.0.21.

Authentication and Database exchange Context at storage entry points.
The authorization adapter exchanges transport headers, extensions, and connection context.
Cargo can compile each workspace crate while the registry graph has incompatible type versions.
Verify consumer packages in the same group before publishing a new dependency version.

The Tasks runner accepts Context as a public type.
When that Context version changes, release a new minor version of Tasks.
Verify an independent consumer with the same Context version.

The version 4 document migration changed a public catalog behavior.
The strict reader needs a separate version range.
Check older registry fixtures with both versions before publishing.

The Docker client returns its public network transport type.
The platform uses the same type for image import.
Use separate version ranges when the public transport type changes.

### Public dependency types and version ranges

Cargo permits patch upgrades within the same 0.x minor version.
An unchanged function name can still receive a different public dependency type.
Check an old registry consumer before publishing a coordinated dependency update.
Use the next minor version when the dependency type changes.
Run the old fixture with the old range and the new fixture with the new range.

## Task 03 Firecracker recovery on 14 December 2026

A saved endpoint and a live process number do not establish ownership.
The monitor must own both local sockets and report the saved sandbox identifier.
The manager already checks guest readiness through the restored connection.
Normal direct launches request termination when the parent exits.
The recovery path applies only if the host preserves the monitor.

The live restart fixture disables termination on parent exit for its direct monitors.
The replacement operator checks a different file marker in each original guest.
The existing Sandbox E2E workflow requires a runner with Kernel-based Virtual Machine (KVM) support.

### Task 06, decision 26, 14 December 2026

The linked operator uses its own lock. Its Firecracker dependency selects the patched `serde_json` 1.0.157.
The upstream lock selects 1.0.151. Check both before changing the source pin.

Both product locks reject a direct `crypto-bigint` 0.7.12 update.
The curve dependency requires 0.5. A compatible update to `jwt-simple` 0.12.17 keeps that requirement.

The authentication and proxy crates use P-256 types internally.
The project can update these edges without changing the public signing-key types.

The keychain API can decrypt the existing passphrase format with `age` 0.13.0.
Moving the keychain dependency removes its path to the old curve family.

## Hosted #1580 recovery proof on 15 December 2026

The named Firecracker recovery test passes in hosted run 49331097441, job 151800186990.
The job uses `EWE_SANDBOX_E2E_REQUIRED=1`, the packaged Linux guest, and Firecracker.
The full Firecracker suite reports 461 passed and 0 failed.
The separate Cloudflare job also completed successfully. This hosted receipt covers the operator-exit recovery test.
It does not prove version 6 catalog generation because the run did not supply private registry inputs.

The native test uses the Dark Tower local network address from the configured Secure Shell helper.
The EweStore mount has space even when the home filesystem is full.
A scoped process check finds no Firecracker monitor in the test lane after the run.

## Release integrity issue #2102

The release workflow stages assets while the Sandbox release remains a draft.
It signs and verifies the envelope before it promotes the draft.
The focused release-tools test preserves draft state on signature and upload failures, then resumes the same draft.
The signing-script fixture passes 9 cases with synthetic keys.
No real signing key or public release is needed to test this state transition.

## Task 01 shared libkrun on Dark Tower

The real Linux shared libkrun uses the Linux system runtimes and loads verified private firmware.
A signed test library adds the private sibling that the real library does not need.
The checks separate successful hardware boot from private transitive dependency resolution.
The same operator and active runtime generation serve diagnosis and guest launch without loader search variables.

## Version 6 installer fixture finding on 15 December 2026

The embedded installer fixture starts a nonblocking accept loop. Accepted sockets inherit that mode.
Set each accepted stream to blocking mode before reading the HTTP request. Otherwise the read can return `WouldBlock` and the fixture reports a download timeout.
The focused regression and full release installer suite pass with this setup.
These fixture checks do not replace a real source-matched version 6 producer run.

## Commit a published guest before operator exit

A process identifier can be reused. A socket path can also be replaced.
Check the helper socket identity, both monitor socket owners, and the guest process tree before reattachment.
The helper promotes the private startup identity only after the manager saves the ready record.
If the acknowledgement is lost after promotion, the helper keeps the service active.
The operator sends its remaining time budget before the child reads the launch configuration.
A partial request uses the same deadline for the length field and request body.
The writable image lease stays in the helper until the guest processes exit.
The first hosted fixture failed before guest boot because `Unjailed` validation needs an explicit Firecracker driver.
With the unlinked test host, `HostDefault` selects the direct launch path. The retry uses that mode and tests the real process parent behavior.
The next attempt selected the driver but its manager lacked a `GuestNetworkConfig`, so host networking failed before boot.
Configure the published fixture with the default network and read the Firecracker monitor PID from `network-owner.json`.
The third attempt reached guest boot, but its readiness file preceded the detached service bind.
Wait for both guest listeners to answer before announcing readiness. Keep an unexpected guest identity fatal.

The fourth hosted attempt passes the named recovery test at source `dc27cde5182d2467da1f211872ab5bf4d7ffb612`.
The guest now confirms each expected reply before the helper announces readiness.
The host retries empty or failed probes only during startup.
An unexpected non-empty identity remains fatal. The hosted log confirms both guests reattach after operator exit.

### Authentication integration for issue 2317

Cargo checks the interface runtime test dependency even when it selects only the authentication package.
The runtime requires version 0.0.19. Cargo rejects the local 0.0.20 package until both versions change together.
The isolated integration check confirms that the existing one-line update from `0c58bb8e7` resolves this conflict.

## Recovery after an interrupted upload

A missing client response leaves the provider outcome unknown. Recovery must verify the candidate before it repeats a write.
[Task 08](tasks/08-operation-history/task.md) connects operation history to this recovery decision.

## Separate checks for deployment and recovery

An authenticated workload list confirms access to the control plane.
The provider can still fail during the account check before an update.
Record each check separately. Keep a saved registration when a browser callback times out.


## Acceptance scope on 21 December 2026

The owner accepts four real local key service tests from 28 November for specification 92 Feature 00.
The optional hosted test remains available. It does not block this feature.
Features 11 and 15 remain open.
The owner transfers physical Windows installation and authenticated outside-network verification to the [pending external verification workbench](../sandbox-external-verification/WORKBENCH.md).
Specification 100 closes its current scope for Features 01 through 07. Feature 08 remains deferred.
