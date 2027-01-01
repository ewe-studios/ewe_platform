# Deploy a workload to a named host

Use matching preview builds of `ewe_sandbox` on the client and the Linux host.
[Enroll the Linux host](how-to-enroll-a-linux-host.md) and save it as `baremetal`.
The client checks the host architecture before it prepares the upload.


## Deploy a program to a registered Cloudflare project

Use matching preview builds of the client, Worker, and Linux guest command.
Public release v0.0.8 does not include the named program deploy or runtime manifest options.
The project administrator builds and publishes the container image once.
The client uploads program files to that prepared runtime.
A program deployment does not build or select a new container image.

### Prepare the project runtime

Follow the [control plane provisioning guide](../../../../../docs/sandbox.md#deploy-a-cloudflare-control-plane).
Build the [sandbox Worker and Linux guest command](../../../../../infrastructure/sandbox_worker/README.md)
from the same preview revision as the client. In a provisioning directory, put
the Linux AMD64 guest command at `agent_sandbox` and write this `Dockerfile`.

```dockerfile
FROM docker.io/library/python@sha256:5d6f524024bca435ef0e1202bdc601fa883718491fc0a53bd139d08aeef2d419
RUN command -v python3 && python3 --version
COPY agent_sandbox /usr/local/bin/agent_sandbox
RUN chmod 0755 /usr/local/bin/agent_sandbox && mkdir -p /workspace
EXPOSE 1024
CMD ["/usr/local/bin/agent_sandbox", "slave", "--listen", "tcp:0.0.0.0:1024"]
```

Write `program-runtime.json` in the same provisioning directory.

```json
{
  "base": {
    "Oci": "docker.io/library/python@sha256:5d6f524024bca435ef0e1202bdc601fa883718491fc0a53bd139d08aeef2d419"
  },
  "entries": ["python3"]
}
```

Use the deployment credentials described in the provisioning guide.
Build the image and give the runtime manifest to the project provisioning command.

```sh
docker build --platform linux/amd64 -t ewe-python-project:local .
ewe_sandbox deploy cloudflare --name ewe-python-project --email alice@example.com \
  --worker-main /path/to/sandbox_worker/build/index.js \
  --guest-image ewe-python-project:local \
  --token-file /path/to/private/control-token \
  --program-runtime ./program-runtime.json
```

The deployment command publishes the prepared container and records its base and approved commands.
The command reserves the Worker name before the upload. A competing creation stops before it publishes an image or script.
After a failure, the command checks its new Worker by identifier and releases it only if it has no deployment.
If the name is occupied, check the account with its administrator. Do not delete a Worker by name.
The creation email binds the owner to the plane. The command verifies that identity through the bearer control plane.
Set `CLOUDFLARE_ACCOUNT_ID` for the deployment account. Use `--account-id ID` to override it for this creation.
Use the returned address and the private bearer file for direct commands.
To use a local alias, register that same address and token file on your client.

```sh
ewe_sandbox cloudflare add edge --endpoint https://YOUR-WORKER.YOUR-SUBDOMAIN.workers.dev --token-file /path/to/private/control-token
ewe_sandbox list --host edge
```

Use a client and Worker build that support the current account, owner, and plane identity.

### Register an Access control plane

Use a [personal Cloudflare Worker](../cloudflare/how-to-provision-a-personal-cloudflare-worker.md) with an approved owner.
Register its HTTPS endpoint on the client and complete the browser sign-in.

```sh
ewe_sandbox hosts add cloudflare edge \
  --endpoint https://edge.example.com --with-cf-access
```

Use a Worker preview built with the [verified workload identity change](https://github.com/ewe-studios/ewe_platform/issues/2167).
Sign in as the owner in the personal Worker configuration. A refreshed session keeps the same workload owner.
Run the commands below on the client that holds this Access session.

For two-owner validation, use two approved identities and separate personal Worker projects.
Use separate client registries and browser profiles. Deploy the same name with a distinct response in each project.
Verify each client rejects the other project’s alias. Check the exact-email allow policy for each project.
Use the local signed fixture to verify the Worker rejects a foreign caller.
Stop both workloads, verify both saved lists are empty, and remove the disposable projects.
The provider operator verifies that the test Workers, container applications, and Access policies are gone.

Create `my-app/` separately from the provisioning directory. Put this `Sandboxfile` in it.

```dockerfile
FROM oci:docker.io/library/python@sha256:5d6f524024bca435ef0e1202bdc601fa883718491fc0a53bd139d08aeef2d419
CMD ["python3", "service.py"]
EXPOSE 8021
```

Put this content in `my-app/service.py`.

```python
from http.server import BaseHTTPRequestHandler, HTTPServer

class App(BaseHTTPRequestHandler):
    def do_HEAD(self):
        self.send_response(204)
        self.end_headers()

    def do_GET(self):
        if self.path == "/version":
            self.send_response(200)
            self.end_headers()
            self.wfile.write(b"cloudflare-project-a-python")
        else:
            self.send_response(404)
            self.end_headers()
            self.wfile.write(b"not found")

HTTPServer(("0.0.0.0", 8021), App).serve_forever()
```

The program listens on `0.0.0.0:8021` inside the container.
It returns a Hypertext Transfer Protocol (HTTP) response before deployment selects the name.

```sh
ewe_sandbox deploy --host edge --name verified --timeout 180 ./my-app
ewe_sandbox deploy fetch --host edge --name verified /version
ewe_sandbox deploy --host edge --name verified --timeout 180 ./my-app
ewe_sandbox stop --host edge --name verified
ewe_sandbox list --host edge
```

Both deploy commands return the same sandbox identifier when the project files stay the same.
The fetch command uses the saved control-plane session and returns `cloudflare-project-a-python`.
The last list has no row for the stopped sandbox.
Keep the token file private. Remove local credentials for a disposable endpoint after the test.
The preflight rejects a different base digest or an unapproved startup command before upload.
The active name continues to serve its previous program after a rejection.
Hosted Worker module publication through the local Deployer remains pending.

### Check Access email delivery

Use the Mac with the preview operator. Ask the provider operator to check the application's exact-email allow policy.
Use the project that lists the test owner's email. Create a private client directory for this check.
Set `plane` and `endpoint` to the permitted project's logical name and protected address before you run the command.

```sh
(
  umask 077
  client_dir=$(mktemp -d) || exit 1
  printf 'Temporary client directory: %s\n' "$client_dir"
  EWE_SANDBOX_CONFIG_DIR="$client_dir" EWE_SANDBOX_REGISTRY_DIR="$client_dir/registry" \
    ewe_sandbox hosts add cloudflare "$plane" --endpoint "$endpoint" --with-cf-access
)
```

Enter the permitted owner's email in the browser. Enter the received code in the same prompt.
Expect the command to complete registration. Remove the temporary client directory and its saved sign-in after the check.
Keep both permanent client directories and Access policies in place.

Cloudflare sends codes only to addresses that an Access policy allows. The browser shows the same delivery message for blocked addresses.
An owner outside the policy cannot complete this email sign-in or send a signed request through it.
A callback timeout alone does not establish an Access denial. [Cloudflare one-time code behavior](https://developers.cloudflare.com/cloudflare-one/integrations/identity-providers/one-time-pin/)

The 20 December 2026 check verifies sign-in for the permitted owner on the second project on macOS.
The operator saves the temporary registration. The check removes that client directory and keeps both permanent registrations.

## Deploy a project directory

Put a `Sandboxfile` and the files it uses in the same project directory.
Use a base image that the host can open. Declare the startup command with
`CMD`. Give the command an argument list in JSON format.

```sh
ewe_sandbox deploy --host baremetal --name my-app ./my-app
ewe_sandbox exec --host baremetal --name my-app -- /bin/sh -c 'uname -m'
ewe_sandbox stop --host baremetal --name my-app
```

Use the name again to select the same deployment. If more than one saved host
has that name, pass `--host` to select one. A new name with no saved route
uses the local host if you omit `--host`.

The command reports verification, kernel download progress, and activation status on standard error.
The result appears after the host makes the workload ready.
To limit transfer and activation to a fixed time, give the limit in seconds.

```sh
ewe_sandbox deploy --host baremetal --name my-app --timeout 300 ./my-app
```

A heartbeat shows that the host is connected during preparation.
A download that stops making progress ends with an error.

For a project with a `Kernelfile`, provide compatible guest build outputs or
run the command from a Linux client with the configured image and kernel
builders. You can also build on another machine and transfer the prebuilt files.

### Deploy after a local image build

You can deploy the same project directory after `ewe_sandbox image build` writes its output.
For a program deployment, the client skips the portable export in the root `builds/` directory.
It includes your other files in that directory. Use the explicit disk and kernel options to send a guest.

### Use the staged Python base

For the release preview, install the staged catalog on a Linux Firecracker builder.
[Install the staged release artifacts](../release/how-to-install-staged-release-artifacts.md)
Use this line in the project's `Sandboxfile`.

```Dockerfile
FROM image:ewe/python:3.12.16
```

The image supplies Python 3.12.16 on AMD64 and Arm64.
An image build records the selected base disk checksum in `builds/guest.json`.
Use the program deployment command with the same project directory and a compatible named host.

## Read the published service

Set `EXPOSE` to the port that the program uses inside the guest.
Start the service on an address reachable from the guest network.
Use Firecracker on the enrolled host for this preview workflow.

```sh
ewe_sandbox deploy --host baremetal --name my-app ./my-app
ewe_sandbox deploy fetch --host baremetal --name my-app /
ewe_sandbox stop --host baremetal --name my-app
```

Fetch sends a Hypertext Transfer Protocol (HTTP) GET through the saved host connection.
It writes the successful response body to standard output.
The guest listening port remains private to the host and guest.

## Deploy prebuilt files

For a prebuilt program archive, place `Sandboxfile`, the program files, and
`manifest.json` at the archive root. Set the JSON field `arch` to
`"x86_64"` or `"aarch64"`. Use a gzip-compressed tar archive.

```sh
ewe_sandbox deploy --host baremetal --name my-app ./my-app.tar.gz
```

For a prebuilt guest, use an ext4 root disk and a matching Linux kernel.
Use the guest's `Sandboxfile`. An adjacent portable build record supplies
additional checks when available.

```sh
ewe_sandbox deploy --host baremetal --name my-guest \
  --rootfs ./guest.ext4 --kernel ./vmlinux --file ./Sandboxfile
ewe_sandbox exec --host baremetal --name my-guest -- /bin/sh -c 'uname -r; cat /etc/alpine-release'
ewe_sandbox stop --host baremetal --name my-guest
ewe_sandbox list --host baremetal
```

All inputs are paths on the client. The host stages and verifies the uploaded
bytes in its own filesystem. For this workflow, a host must have a compatible
driver and permission to start it.

Rust applications can call the [async deploy operation](../../../src/native/workload.rs).
Provide the client input filesystem and private staging filesystem to this call.

## Check an activation after the client stops waiting

After the native host accepts activation of a verified upload, it can finish without the original connection.
The client timeout stops the wait. The host enforces its own execution and artifact idle limits.
If the host deadline expires before publication starts, the host rejects the candidate.
The host completes a publication already in progress and reports its actual result to a connected client.
The client can also disconnect before the host accepts activation. An interrupted upload does not start activation.

Reconnect to the same registered native host and run this command.

```sh
ewe_sandbox list --host baremetal
```

Look for a ready entry with the workload name. Record its sandbox identifier.
For a replacement, compare the identifier with the one from before the deployment.
If the host lists the previous identifier or no entry, the new activation is not confirmed.
The host accepts each upload receipt once. Use the list to check success after a lost response.
Stop the workload by its listed identifier when you finish.

```sh
ewe_sandbox stop --host baremetal <sandbox-id>
```

The [native activation tests](../../../tests/serve/create_progress.rs) pass on Apple Silicon macOS.
They cover a lost connection and a caller deadline through a native socket.
The fresh client verifies the name, sandbox identifier, and deployment digest in its list response.
A second client cannot reuse the receipt during startup or after activation fails.
Each test counts one attempt. After failure, start a new upload to try again.

The restart check runs on macOS and Linux with a simulated guest driver.
It starts a second host process with the same identity and storage directories.
The second process rejects the original receipt before the next upload.
A new upload receives a different receipt and starts successfully.

### Read a native upload receipt

Use matching preview client and host builds with the native receipt status method.
A client that saves a stage receipt can call `SandboxRpcClient::workload_status` on the same host.
Use the same authenticated identity that staged the upload.
The method reports whether the receipt is pending, expired, activating, failed, ready, or inactive.
After a successful activation, it reports the exact sandbox identifier. It never starts a workload.
An unclaimed receipt expires when the listener restarts. A used receipt cannot start another activation.
After an interruption, the host checks the saved guest identifier against its deployment records.
If an interrupted request did not publish a guest, the host reports failure.
The command-line procedure above uses `ewe_sandbox list` after a lost response.

The [native receipt test](../../../tests/serve/workload_staging.rs) uses a simulated guest driver.
It checks repeated owner reads, foreign rejection, and a stopped workload after listener restart.
It also checks recovery when the host saved the guest selection without a final receipt response.
On macOS, the test also replaces one program with another in the same guest.
The first receipt reports inactive. The second reports ready. Neither lookup runs a command.
The [repository test](../../../tests/native_storage/mod.rs) checks concurrent reservation and storage reopen.

## Replace a named workload

Run the same command with the same name and the new input.
An identical guest upload keeps the active sandbox identifier.
A changed guest disk creates a new identifier after the guest and its published service are ready.
A failed activation preserves the previous service.

```sh
ewe_sandbox deploy --host baremetal --name my-app ./my-app
ewe_sandbox deploy fetch --host baremetal --name my-app /
```

## Verification

The [virtual filesystem test](../../../tests/workload_client/mod.rs) checks transfer
between separate client and host roots through the public deployment operation.
It compares staged guest bytes with their original digests. It also checks an
incompatible target, a corrupt upload, and an incomplete upload.

A service that starts the native listener can set its upload filesystem with
`NativeWorkloads::with_staging`. Program archives stream from that filesystem.
A guest disk and kernel get native paths only when the driver needs them.

The [native listener test](../../../tests/serve/workload_staging.rs) sends an upload to an in-memory host filesystem.
It checks the staged digests and verifies that native files appear during activation.
It also checks cleanup after an interrupted upload and a failed driver launch.

The [paired native staging test](../../../tests/project_deploy/storage.rs)
uses separate client and host storage directories for one verified identity.
It uploads a compressed bundle larger than one mebibyte in 32-kibibyte chunks.
The receiver writes each chunk before it requests the next one.
The test checks cleanup after a complete upload and an interrupted upload.
It passes on Apple Silicon macOS and on Dark Tower Linux.

The paired storage rejection check uses a valid archive larger than the configured host limit.
The host rejects the archive before it reads the body or creates a staging directory.
Both stores retain their saved deployment records and files after reopening.
The Windows checks on Dark Tower also verify owner-only access to the staging directory and its child files.
A second creation request leaves the existing directory unchanged.
Both paired transfer checks pass on Windows, including the 32-kilobyte chunk limit.
The rejection check passes on Apple Silicon macOS and Dark Tower Linux.

A physical Firecracker check on Dark Tower used independent client and host
directories and a Linux release disk and kernel. It reported Linux 6.1.155
and Alpine 3.22.8. The client used managed Transport Layer Security (TLS) and a saved host name.
After stop, the isolated host list was empty.

A separate managed TLS run uploaded a Python guest with `EXPOSE`. Run this
command twice to repeat its service check. The response identifies Alpine 3.25.0.

```sh
ewe_sandbox deploy fetch --host f04-tower --name f04-fetch-python /os-release
```

Both response bodies matched. The guest stopped and the host list was empty.

A Python project directory passed the managed TLS check on Dark Tower.
The project sent its `Sandboxfile` and `server.py` from a separate client directory.
Two `deploy fetch` calls returned the text from the uploaded program.
The sandbox stopped and the host list was empty.

A separate physical preview used Firecracker 1.18.0 and the staged Python 3.12.16 base.
The client builds a local image and deploys that same directory twice to one name.
It deploys once more to a second name. Each upload contains 549 bytes.
Every service response includes text from an authored file under `builds/`.
The exported disk remains local. Both named guests stop, and the host list is empty.
The virtual filesystem test also checks complete and partial exports.

### Personal Cloudflare Access identity

The Apple Silicon check builds the Worker and verifies its stage endpoint in Miniflare.
Two separate fixture applications stage the same name with independently signed assertions.
Missing, malformed, expired, and foreign assertions fail. A supplied private header cannot change the owner.
Neither fixture can activate the other fixture's receipt. Both local Workers stop after the check.
Both approved owners sign in and register their personal Workers on macOS.
See the [live provisioning check](../cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-a-failed-container-read).
The live macOS check uses two isolated clients to deploy the same Python service name to their registered hosts.
Each client fetches `/version` and receives its own distinct reply.
Each client rejects the other host's unsaved alias.
An anonymous list request to the second host fails.
After the first client stops its workload, the second service still returns its own reply.
After cleanup, both workload lists are empty.
The first project’s exact-email allow policy excludes the second owner. That owner receives no code for the first project.
The same owner completes sign-in to the second project. Cloudflare enforces code delivery before the Worker receives a signed request.
The hosted check sends no signed cross-owner request. The local signed fixture verifies Worker authorization.

[Local Worker check](../../../../../infrastructure/sandbox_worker/README.md#verify-personal-workload-authority-locally)

### Check Worker publication authorization locally

Use the Mac with Node.js, Wrangler 4.170.0, and a release Worker build.
Build the Worker with `worker-build --release --no-opt` in `infrastructure/sandbox_worker`.
Set `EWE_WRANGLER_BIN` to the Wrangler JavaScript entry file.
Set `EWE_WORKER_MODULE_DIR` to the directory with the built Worker.
Run the check from the repository root.

```sh
node infrastructure/sandbox_worker/test/local-worker-publication.mjs
```

The check simulates the provider route. Use no provider account or credentials.
Expect a successful exit after it verifies receipt ownership, destination checks, and cleanup authorization.
The macOS check passes with Wrangler 4.170.0. It verifies that cleanup protects the selected Worker.
The route check retries only the recognized provider propagation responses.
The service fetch returns an application status 404 with its original body.
A pending replacement expires at its activation deadline. The current service stays selected.
The check then claims and acknowledges cleanup for the inactive candidate.
The check stops its local Worker on exit. [Publication fixture](../../../../../infrastructure/sandbox_worker/test/local-worker-publication.mjs)

### Check the central Worker client contract locally

On a Mac with the project Rust tools, run the client fixture from the repository root.
It uses separate Structured Query Language (SQL) databases for host records and private credentials.
The fixture supplies its own transport and two simulated control planes.

```sh
cargo test --locked --profile uat -p foundation_sandbox --no-default-features \
  --features testing,native-lan,deploy-cloudflare-cli,workload-delivery,host-registry-db-tests \
  --test mod injected_central_client_stores_select_the_registered_plane
```

The client verifies and registers both aliases. It then creates a named sandbox on the selected plane.
The test checks one launch on the selected plane and zero launches on the other plane.
The saved route carries the selected host and sandbox identifiers. Stop removes that route.
The fixture needs no provider account or live credentials.
The injected library contract check passes on Apple silicon macOS.
The Workerd fixture runs the same client contract with Durable Object SQLite storage.
It keeps host records and credentials in separate tables in a temporary database.
It uses scoped synthetic tokens and two simulated control planes.

On the Mac, use the configured Cargo storage, Node.js, `worker-build` 0.8.7, and Wrangler 4.170.0.
Open the repository root. Set `EWE_WRANGLER_BIN` to the local Wrangler executable.
Run the fixture in a temporary directory within the worktree.

```sh
(
  umask 077
  mkdir -p .tmp || exit 1
  fixture_dir=$(mktemp -d "$PWD/.tmp/central-worker.XXXXXX") || exit 1
  trap 'rmdir "$fixture_dir"' EXIT
  export EWE_CENTRAL_CLIENT_FIXTURE_ROOT="$fixture_dir"
  node infrastructure/sandbox_worker/test/central-client-worker.mjs
)
```

The fixture checks the same launch and route results inside Workerd.
It also checks the affected-row count for indexed inserts, a zero-row update, and a multiple-row update.
The runner blocks external requests and removes the temporary Worker and database on exit.
The Workerd check passes on Apple silicon macOS.
[Workerd fixture](../../../../../infrastructure/sandbox_worker/test/central-client-worker.mjs) · [Runtime issue](https://github.com/ewe-studios/ewe_platform/issues/2766) · [Affected-row issue](https://github.com/ewe-studios/ewe_platform/issues/2770)

### Two-machine preview

The client ran in a Linux AMD64 Ubuntu 24.04 container on an Apple Silicon Mac.
The Mac ran macOS 27.2.1 and OrbStack 2.2.5. The operator used the matched Arch Linux runtime.
Dark Tower ran Firecracker on Linux AMD64. The client used a saved host over managed TLS.

The directory upload sent 404 bytes. The first run timed out while preparing artifacts.
The retry used a completed default kernel cache entry from a successful preview.
The test verified the kernel digest before it copied that entry into the isolated cache.
The retry returned `F04 program from the Mac filesystem` through `deploy fetch`.
[Cold default-kernel timeout](https://github.com/ewe-studios/ewe_platform/issues/1753)

The explicit guest upload sent 28,850,034 bytes. The guest reported Linux 6.1.155 and Alpine 3.25.0.
The client rejected an incompatible Arm64 kernel before upload.
Both sandboxes stopped cleanly. Each host returned an empty list after stop.

The streamed activation retry uses the same two-machine layout with an empty kernel cache.
Dark Tower downloads and verifies the 44,279,576-byte default kernel.
The client receives download progress and a heartbeat after 209 seconds.
The authenticated service returns the expected response. Stop leaves an empty list.

### Native Apple Silicon package

The signed macOS package sends the same project and guest from the Mac filesystem.
Dark Tower uses an isolated host directory with the verified default kernel already cached.
The managed connection returns the expected project text and rejects an incompatible Arm64 kernel before upload.
The 28,850,034-byte guest reports Linux 6.1.155 and Alpine 3.25.0.
Both sandboxes stop. The host list is empty and the test listener closes.
A second native run starts with an empty default kernel cache.
Dark Tower downloads and verifies all 44,279,576 bytes of the pinned kernel.
The native client reports 624 download updates and a heartbeat at 199 seconds.
Both workloads pass again with the default deadlines. The list is empty and the test listener closes.
[Signed Apple Silicon package](https://github.com/ewe-studios/ewe_platform/actions/runs/48351773132/artifacts/16312461958)
