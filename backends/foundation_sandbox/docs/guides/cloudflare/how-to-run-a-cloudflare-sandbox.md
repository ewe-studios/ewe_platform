# How to run a Cloudflare container sandbox

Use a deployed Worker control plane that offers a Linux container.
Get its real Hypertext Transfer Protocol Secure (HTTPS) endpoint and a private sandbox caller token file.
Use a compatible preview operator for the target subcommand in this guide.

The caller token authorizes sandbox requests. Cloudflare account credentials authorize provisioning.
See [Provision the Worker](../../../../../infrastructure/sandbox_worker/README.md#deploy) to set up the service.

## Client terminal

Replace the example endpoint and token file. Use the image name configured by the deployment.

```sh
worker=https://sandbox.example.com
token="$HOME/config/ewe_sandbox/trust/worker-token"
id=$(ewe_sandbox create cloudflare container --connect "$worker" \
  --token-file "$token" --image sandbox)
ewe_sandbox exec --connect "$worker" --token-file "$token" "$id" -- /bin/echo hello
ewe_sandbox stop --connect "$worker" --token-file "$token" "$id"
```

The guest prints `hello`. The stop ends the container sandbox.
The product-image check reads `/proc/1/cmdline` to confirm the sandbox guest starts as process 1.
Keep the caller token out of command arguments and logs.
If you provisioned a disposable deployment, remove its Worker and container application after the test.

The model demo limits the error text it reads from a failed control request.
The local Workerd check verifies a bounded diagnostic when the control response stays open.

The demo deploy task accepts `EWE_DEMO_NAME` for a separate Worker and container application.
Its temporary configuration also uses the named Worker address for agent calls.

For agent turns, use the [Cloudflare model demo](../../../examples/cf-sandbox-demo/README.md).
For separate custom workloads, use the [Cloudflare project example](../../../examples/cf-sandbox-project/README.md).
See the [Cloudflare acceptance record](../README.md#cloudflare) for deployment and local test coverage.

## Check isolation in a Cloudflare Sandbox product image

Use a compatible preview operator, a control plane configured with the product image, and a private caller token file.
See the [product image setup](../../../../../docs/sandbox-cloudflare-product.md). Use the endpoint, token file and image name from that setup.
On the client, set `worker` and `token` as above. Run these commands.

```sh
first=$(ewe_sandbox create cloudflare container --connect "$worker" --token-file "$token" --image sandbox)
ewe_sandbox exec --connect "$worker" --token-file "$token" "$first" -- /bin/sh -c 'printf kept > /tmp/ewe-product-proof'
second=$(ewe_sandbox create cloudflare container --connect "$worker" --token-file "$token" --image sandbox)
ewe_sandbox exec --connect "$worker" --token-file "$token" "$second" -- /usr/bin/test ! -e /tmp/ewe-product-proof
ewe_sandbox exec --connect "$worker" --token-file "$token" "$first" -- /bin/cat /tmp/ewe-product-proof
ewe_sandbox stop --connect "$worker" --token-file "$token" "$second"
ewe_sandbox stop --connect "$worker" --token-file "$token" "$first"
```

The identifiers differ. The second sandbox has no proof file. The first still prints `kept` after the second starts.
Stop both identifiers if an earlier command fails.
The signed local 0.0.11 preview runs these commands on Apple Silicon macOS with Kiri and Wrangler 4.170.0.
Both stops succeed and the fixture leaves no containers.
[Local signed package](../release/how-to-install-staged-release-artifacts.md#install-the-local-signed-version-0011-package)

On an Apple Silicon Mac, set up [Kiri](../../../../../docs/build-storage.md#local-mac-containers).
Use the repository toolchain and pinned Wrangler. Run the registered product test from the repository root.

```sh
EWE_SANDBOX_E2E_REQUIRED=1 bash infrastructure/sandbox_worker/test/product.sh
```

The script builds the product image and starts local Workers. It stops those Workers when it exits.
The Rust test stops both sandboxes and checks that neither identifier resolves.
A successful isolation check prints `Verified separate product sandbox files and stopped both sandboxes.`
The script also checks the original shim, the guest process, raw requests and the image without a guest.
Kiri on Apple Silicon macOS with Wrangler 4.170.0 passes seven live product checks and the missing-guest fault.
[Verification record](../../../../../specifications/completed/77-foundation-platform-sandbox/progress.md#registered-product-suite-in-kiri) · [Registered product test](../../../../../infrastructure/sandbox_worker/test/product.sh)

## Check two pinned container classes

A class fixes the image that its containers run. A digest identifies the exact image manifest.
Ask your Worker host administrator for the endpoint, both pinned image references and both expected service replies.
The [Worker configuration guide](../../../../../infrastructure/sandbox_worker/README.md#use-two-pinned-container-images) shows the required bindings.

On your client, use the commands above for each image. Pass the same Worker endpoint and the class image reference to `--image`.
Run the service check in each sandbox and compare its reply with the expected value.
Stop both sandboxes with `ewe_sandbox stop` as shown above.

The [local check](../../../../../infrastructure/sandbox_worker/test/container-classes.mjs) needs Node.js, Wrangler, Kiri and a local Linux container image that contains the sandbox guest.
From the repository root, set `EWE_WRANGLER_BIN` to Wrangler's entry file and `EWE_WORKER_MODULE_DIR` to the built Worker module directory.
Set `EWE_CLASS_FIXTURE_BASE` to the local image tag. Set up [the Kiri client](../../../../../docs/build-storage.md#local-mac-containers).
Run `node infrastructure/sandbox_worker/test/container-classes.mjs`. The check uses two different manifests and reads each reply through the same Worker.
After the check, Kiri must show zero containers and image tags for this fixture run.
The fixture adds a random suffix to each process number. A repeated process number cannot select an earlier run.
The fixture removes only its own request proxies. It preserves the shared proxy image.
Run the [cleanup regression](../../../../../infrastructure/sandbox_worker/test/container-class-cleanup.test.mjs) with Node.js to check both Workerd name formats without containers.

## Create progress and disconnects

Create streams progress until the sandbox is ready.
On a registered endpoint, an accepted Create continues after the client disconnects.
A client that sends a Create request directly can supply a 16-digit lowercase hexadecimal `Idempotency-Key`.
Retry with the same owner, key and request. The Worker uses the same sandbox identifier.

If the Durable Object restarts, a ready sandbox stays available. Its retry returns the ready identifier.
If the launch was interrupted, the Worker releases its resources and saves the failure before the retry completes.
An explicit owner cancellation completes after the Worker releases the resources.
Run the usual `ewe_sandbox stop` command when you finish with a ready sandbox.

A caller can keep ownership of the request with the `X-Ewe-Caller-Owned-Create: 1` header.
A disconnect cancels a pending caller-owned Create.
`SANDBOX_IDLE_TIMEOUT_SECONDS` sets the idle budget. The default is 600 seconds.

The local macOS restart checks retain fixture storage and drop the earlier host task.
Run `cargo test --offline -p foundation_sandbox --features cloudflare,testing --test mod cloudflare::accepted_create::`.

## Check the command deadline and sandbox lifetime

Use the preview operator and a sandbox from the client steps above.
The Worker operator sets `SANDBOX_STREAM_MAX_DURATION_SECONDS`. The default is one hour.
A command that reaches this limit returns `deadline_exceeded`. The guest removes the original process.
Run another command with `ewe_sandbox exec`. When it succeeds, stop the sandbox with `ewe_sandbox stop`.

The Create remote procedure call accepts `ttl` in milliseconds. An omitted value leaves the sandbox without a fixed lifetime.
The Worker uses the earlier of the idle and lifetime deadlines. Restarting the Worker preserves the saved lifetime deadline.
After expiry, Get returns `not_found` and List omits the sandbox.

The Apple Silicon macOS check uses local Workerd and a Linux guest under Kiri.
It checks the deadline response, process removal, and cleanup after a Worker restart.
See the [verification record](../../../../../specifications/completed/77-foundation-platform-sandbox/progress.md#local-worker-command-deadline-and-lifetime).

## Register a host protected by Cloudflare Access

Enable Managed Open Authorization (OAuth) and allow the loopback redirect for the Access application.
Use the exact Hypertext Transfer Protocol Secure (HTTPS) resource address from the application.

```sh
ewe_sandbox hosts add cloudflare personal --endpoint https://personal.example.com --with-cf-access
ewe_sandbox list --host personal
```

The operator opens the default browser on Linux, macOS, and Windows.
Sign in with an account that the Access policy permits.
After the browser returns to the operator, the operator verifies the control plane and saves a private credential.
Later named commands renew an expired grant when the provider permits it.
If the provider revokes the grant, repeat the registration command with the same name and address.
The operator accepts the replacement grant only if the verified host identity still matches.

Without `--with-cf-access`, the command uses the control-plane bearer credential from `--token-file PATH`.
The name after `hosts add cloudflare` is your local alias. It can differ from the Worker plane name.
A current Worker returns its verified account, owner, and plane to the client. Use the same alias for later commands.
Use a preview build that includes the current identity format on both the client and Worker.

See [Cloudflare Managed OAuth](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/http-apps/managed-oauth/).

### Reopen a personal deployment

On the client machine, open a new terminal after registration.
Run `ewe_sandbox list --host personal` again.
The same alias selects the saved account, owner email and control plane.
Check that the list shows the same sandbox identifiers if the workloads remain active.
The sandbox and agent services reopen separate records and files for that plane.
An identity mismatch stops the operation. Do not edit the stored identity.
This check creates no new resources.

The local Worker tests on macOS verify storage after restart and reject a different identity.
They do not verify live Cloudflare access.
See the [storage results](../../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#worker-storage-verification).

### Update an existing container

Build the changed guest image and run the same project deployment command with its new tag.
The provider starts a rolling update on the existing container application.
It waits for Cloudflare to report the requested image, instance size, and a healthy instance.
If the command stops, run it again with the same image.
It resumes a matching update. A conflicting update returns an error and keeps its current owner.

If the Docker image push fails, read the reported stage and failure category.
An interrupted or timed out layer commit reports a retryable error.
The message contains no signed upload address or registry credential.

The Cloudflare scheduler must first distribute a newly published image.
The default placement deadline is ten minutes. The default polling interval is two seconds.
A project can configure both values with `SandboxLimits::with_cloudflare_placement`.
Placement logs report scheduling, starting, healthy, and failed instance counts.
The guest boot timeout applies after placement.

## Interactive terminals

The stock Worker supports ordinary commands. Use the client commands above for that workflow.
It has no pseudo-terminal (PTY) provider. The operator has no interactive terminal flag for this host.

A custom host can supply a `TerminalProvider` to `TerminalSession::open`.
Use a running container, a command, nonzero rows and columns, and a disconnect policy.
Write input with `write`, change the dimensions with `resize`, and read `next_event` until exit.
With `Terminate`, a disconnect ends the process. With `Continue`, the provider retains the process and streams.
Release retained sessions on the provider when they finish. Stop the sandbox with the client command above.
Without a provider, opening a terminal returns `UnsupportedCapability` for `pty` before the command starts.

## Private services

On the client, use a preview operator and an Access host that runs the [example program](../hosts/how-to-deploy-a-remote-workload.md).
The example registers the host as `edge` and deploys the service as `verified`.
Sign in as the owner. Read the private service through the host.

```sh
ewe_sandbox deploy fetch --host edge --name verified /version
```

Expect `cloudflare-project-a-python`. The host selects the saved service port.
An anonymous request or a different user cannot read the private reply.
After the check, run `ewe_sandbox stop --host edge --name verified` as the owner.
The native check uses an in-memory service on macOS.
The [local Worker check](../../../../../infrastructure/sandbox_worker/test/access-workload.mjs) uses a service staged into a real guest.
Set the Worker module and Wrangler paths as shown in the class check.
Set `EWE_PRIVATE_SERVICE_FIXTURE_IMAGE` to a local Linux AMD64 image with Python and a guest executable that supports workload startup.
Run `node infrastructure/sandbox_worker/test/access-workload.mjs` from the repository root with Kiri configured.
The Worker starts the staged Python program, probes port 8021, and selects the workload.
The program returns a reply for this run only after it receives the readiness probe.
The fixture uses two local projects and test assertions.
Both projects activate the same name and return different service replies.
The name lookup selects the current sandbox in each project.
On macOS with Kiri, both owners also receive their exact reply through the authenticated `ContainerService/Fetch` remote procedure call (RPC).
Anonymous requests and requests from another subject or project fail for both RPC paths.
Each owner also uses its own identity with the other project's sandbox identifier.
Both RPC paths return an error with no service bytes.
A direct Hypertext Transfer Protocol (HTTP) request to the same service path returns status 404.
The fixture stops both temporary workloads after the check.

The check passes on 19 December 2026 on Apple silicon macOS with Kiri and Wrangler 4.156.2.
A local test change adds a second case with two owners in one account.
Both owners use the same workload name. Each owner receives the correct Python reply through both service paths.
The Worker rejects anonymous requests and requests from the other owner.
Each workload stays active after the Worker denies a stop request.

Kiri lists seven stopped guests and eight running proxies after this run.
Compare the new container names with the exact names in the test log.
Stop only the matching proxies. Remove only the new containers that match the log.
The final container and image lists match the original lists. See issue #2649.

### Check a rejected upload

On the Mac, use the preview Worker module and Wrangler from the class check.
The [local upload check](../../../../../infrastructure/sandbox_worker/test/access-workload.mjs) runs without a guest image.
Leave `EWE_PRIVATE_SERVICE_FIXTURE_IMAGE` unset for this check. Run from the repository root.

```sh
node infrastructure/sandbox_worker/test/access-workload.mjs
```

Expect one error and no receipt for each oversized part, incorrect digest or incomplete upload.
The next upload uses the same name and a valid 64 kibibyte part. Expect one receipt.
The local check disposes of the Worker. It does not start a workload or create cloud resources.
This check passed on Apple silicon with the release Worker module.
On Dark Tower Linux, all 13 [workload checks](../../../tests/cloudflare/workload.rs) pass with simulated storage.
The service removes rejected parts and receipts. An interrupted upload cannot activate and expires at the cleanup alarm.
The same storage accepts a valid replacement after cleanup.

For a deployment, correct the file and follow the [remote workload guide](../hosts/how-to-deploy-a-remote-workload.md).
Use the new receipt for that upload. A status lookup must never start a second deployment.

### Read a workload receipt

Use the same authenticated control plane session that uploaded the workload.
Send the original receipt to the `WorkloadStatus` remote procedure call (RPC).
A pending result permits one activation before expiry. An activating result means the host accepted it.
A ready result includes the selected deployment identifier.
After Stop, the same request returns the saved result as inactive. It does not start the workload.
The host rejects another `WorkloadActivate` request with the same receipt.
A different user cannot read the result.

Run the local [Worker check](../../../../../infrastructure/sandbox_worker/test/access-workload.mjs) on the Mac.
It checks status with the original owner. It also verifies cleanup and rejects a forced identifier collision.
Use Kiri to include the program activation and Stop checks.

### Check activation after the client disconnects

Use the Mac, Kiri, and the local Worker check above.
The check stages a program that waits four seconds before it starts listening.
It reads acceptance, closes the response stream, and finds the original deployment by name.
The authenticated owner also reads the completed result with the original receipt.
The service returns the same startup marker before and after the receipt readback.
After the stop, the same receipt returns the saved result and the name stays available.
A second activation uses a two-second Connect deadline for the observer.
The client reads acceptance and then receives a `deadline_exceeded` response.
The host continues within its configured execution limit and selects the original receipt.
The same startup marker and post-stop readback checks pass for this activation.
Both checks passed on Apple silicon with Kiri, Wrangler 4.170.0, and the release Worker build.

The same local check sends `Stop` and `Kill` in separate runs after acceptance and before selection.
Each command waits for that activation to finish, then removes the workload.
Both commands succeed on the Mac with Kiri. The name has no selected workload after each command.

The [offline receipt checks](../../../tests/cloudflare/workload.rs) reopen the same simulated storage on macOS.
A new handler rejects a second request to activate the same upload during startup or after a failure.
Only the original caller in the original project can read the saved result.
These checks use local storage. They do not restart a hosted Worker.

## Filesystem snapshots

Use a preview library host with two sandbox handles. The source guest needs the tape archive utility (`tar`).
The destination guest needs the unpack operation and permission to set file owners.
Create an empty directory on the fresh guest first.
Pause application writes while you export the source directory.
On the host, pass the stream from `export_snapshot` with `SnapshotKind::Filesystem` to `restore_snapshot`.
Wait for completion before you use the restored files. Discard a partial destination if the operation fails.
Compare the files, owners, groups and permissions in the destination guest.
Stop both disposable sandboxes with the client commands above.
A runtime snapshot would also save running processes. The provider returns `UnsupportedCapability` for that request.
The operator has no Cloudflare snapshot subcommand.

## Outbound destinations

A custom host needs a provider that intercepts all guest traffic and blocks direct internet access.
Configure `CloudflareConfig::with_outbound` with the allowed secure origins.
An origin includes the scheme, host and port. For example, `https://service.example` uses port 443.
The default redirect budget is zero. Use `with_redirects` to permit checked redirects.
The provider must disable automatic redirects and check every destination before sending the request.

The stock Worker cannot enforce this policy. A request for restricted host networking returns `UnsupportedCapability` before startup.
Keep networking disabled when the workload needs no outbound traffic.
A failed capability check creates no container. Stop successful disposable runs with the client command above.

## Bucket backups

Use the filesystem snapshot prerequisites above. The Worker host needs a private Cloudflare R2 object bucket.
Bind the bucket to the host only. Keep its credentials outside the guest.
Wrap the binding in `WorkerBackupBucket` and pass it to `DirectoryBackup::save` with the verified owner and source handle.
Save the returned `BackupRecord` in trusted host storage. Never accept a backup record from a client.
After a restart, use `DirectoryBackup::reopen` with that record and the same bucket.

Use `restore` with the verified owner, a fresh sandbox handle and an empty destination directory.
Expect the same file contents, numeric owners and permissions. Another owner cannot restore or remove the backup.
If the digest check fails, discard the partial destination.
Use `remove` as the owner to delete the backup parts. Delete the saved record after successful cleanup.
Stop disposable sandboxes with the client command above.
The library supports object backups. The operator does not mount a bucket as a guest directory.


## Recover an accepted Create response

Use a preview Worker that supports an accepted creation key.
Send the Connect remote procedure call (RPC) `Create` request to the Worker host.
For a retriable operation, set `Idempotency-Key` to a new 16-digit lower-case hexadecimal value.
Keep that value and the request bytes until the result is known.
The Worker generates a key for a request without one.

When the connection closes after the acceptance event, send the same request and key again.
The Worker returns the same sandbox identity and continues its launch.
A different request or container class with the same key returns an error.
Read the sandbox identity from the `x-ewe-sandbox-id` response header.
Use the existing `Kill` operation with that identity to cancel an incomplete launch.
Use the existing `Stop` operation to remove the completed sandbox.
Set `x-ewe-caller-owned-create` to `1` when the launch must stop if the caller disconnects.
Omit the retry key for a caller-owned launch.

The [local container class check](../../../../../infrastructure/sandbox_worker/test/container-classes.mjs)
closes the first response, retries the same alternate class, and rejects a different class.
