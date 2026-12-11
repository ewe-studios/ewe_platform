# Ordinary deployment on a named Cloudflare host

## Scope

Feature 05 adds Cloudflare to the ordinary deployment path.
[Feature contract](feature.md) · [Issue #1784](https://github.com/ewe-studios/ewe_platform/issues/1784)
The command is `ewe_sandbox deploy --host edge --name web .`.
The client and its public library use the same host resolution and deployment operations.
Register an existing endpoint separately from project provisioning.

## Early checks

Resolve the saved host and refresh its verified identity.
Read the Sandboxfile with the client file system.
Classify a Linux program or one of the two Worker recipe selectors.
Ask the registered endpoint which formats it supports before any upload.
For a Linux program, check the architecture and container support.
A Worker-only target denies a Linux program before staging.
Return an error when the host identity, saved route, or capability changes.

## Project image and program compatibility

The project provisions its container image in its own deployment plan.
The project Dockerfile selects a pinned base and checks that its runtime interpreter is available.
The project records the base and available interpreter names for its registered control plane.
The program has a separate directory and Sandboxfile.
Its Sandboxfile declares the required base and the interpreter that starts the program.
Use the existing base reference representation, including the image digest when the recipe pins it.
The client reads these requirements before it packages or sends program bytes.
The registered project rejects an incompatible base or interpreter before upload.
The stage receiver checks the same claims before consuming artifact bytes.
Activation compares the staged Sandboxfile with its declared runtime requirements.
The negative proof observes zero uploads and an unchanged running workload.

## Program streams

The Worker authenticates the call before it reads the first envelope.
Use the project index for preflight and name selection.
A separate deployment receipt uses one existing Sandbox Durable Object (DO).
That object stores the upload and runs activation.
Keep unary calls in their existing handlers.
Use the existing typed remote procedure call (RPC) messages for staging and activation.
Keep transport, per-frame, total byte, file count, path, and deadline limits in configuration.
Each stored chunk fits the deployment's configured object storage limit.
Read and hash one chunk at a time. Check total length and the expected checksum before issuing a receipt.

Bind the receipt to the authorized deployment, caller identity, name, and archive digest.
Use the existing foundation_db storage contract over the deployment's Durable Object storage.
The default archive limit is 16 MiB with a maximum of 512 stored parts.
The default receipt lifetime is 10 minutes. The deployment may set lower values.
Expire incomplete or canceled uploads. Delete verified chunks after completion or expiry.
A retry can resume or reuse the verified receipt within its owner and deadline.
Reject a changed receipt, caller, or sandbox name.
A repeated identical deployment keeps its active identifier.

Use the existing Cloudflare container driver and the slave's typed unpack stream.
Prepare the guest and start the requested command before changing its name binding.
The index updates the selected name under a short storage check.
A competing or failed activation leaves the current ready guest available.
Stop and remove the abandoned container. Expire anything a disconnected request leaves behind.
Use the saved host session to relay the published service response as a stream.

## Worker publication

Use `FROM ewe/Cloudflare:<crate-version>` for a supported native Rust Worker.
The native client or a configured build service runs the pinned Rust build.
Use the existing native build and prepared Worker publication operation.
Use `FROM Cloudflare/wrangler:<wrangler-version>` for a JavaScript Worker.
The native client or a configured build service stages the declared input files.
It runs that exact Wrangler version for a dry-run bundle.
Use the existing prepared bundle parser to retain module names, types, and allowed bindings.
Keep the pinned WebAssembly module as a separate module.
Record the Sandboxfile identity, selected tool version, and digests of the prepared modules.
Verify the bundle and module digests during staging for both selectors.
The Cloudflare Worker activates prepared modules. It does not run Wrangler or Cargo.

Resolve the saved endpoint to the registered project and deployment plan.
Authorize the scoped control-plane caller against that project and workload name.
Inject a publication authority for each project.
Use the existing native Rust provider and its generated Cloudflare operations.
The standalone Worker delegates to the registered authority.
The authority can run in a project-controlled Cloudflare Container or a remote native service.
The project must configure the authority before a Worker-only endpoint accepts a Worker upload.
A missing authority or unsupported workload format fails preflight.
The provider resolves its project credential reference inside its own environment.
Constrain the provider account, script namespace, bindings, and route to the registered plan.
Keep provider credentials outside the CLI, request body, and diagnostics.
Keep the control plane and other named workloads available when publication fails or retries.
Return the authorized workload endpoint and save the route through the same deployment library.

```mermaid
sequenceDiagram
    participant C as Client
    participant W as Registered Worker
    participant S as Deployment storage
    participant A as Authorized runtime or publisher
    C->>W: Authenticate and check format and name
    C->>W: Stream bounded typed chunks
    W->>S: Store verified chunks and issue receipt
    C->>W: Activate the owned receipt
    W->>A: Start or publish within the registered project
    A-->>W: Report readiness
    W-->>C: Return the workload endpoint
```

The registered Worker owns authentication and routes verified input to the selected authority.

## Verification

Use the ordinary command and saved host in every acceptance case.
Deploy a Python service to a container host, fetch its response, repeat, and stop it.
Keep a second project in the same account independent.
Reject a Linux program on a Worker-only host without starting upload.
Exercise a canceled upload, a changed digest, a foreign receipt, and a failed replacement.
Deploy plain JavaScript and JavaScript with a separate WebAssembly module.
Deploy a supported Rust Worker through the native selector.
Verify distinct project authority and receive an expected response from each workload.
Verify that the existing control plane still serves the old workloads.
Tie each automated or manual check to its corresponding operator guide.

# Run a client-streaming publication in the active Worker request

The ordinary CLI receives a deadline while the Worker publishes a prepared bundle.
The measured authority received Publish and Cleanup together after ten seconds.
The authority responded within 547 milliseconds. Both provider prefixes were empty after cleanup.
The response budget does not account for time spent before the streamed request reaches the authority.

## Proposed implementation

- Keep the generated publication client and its existing request and response formats.
- In the Worker H1 transport, start Fetch through the currently active request.
- Keep the existing bounded request sink and asynchronous ReadableStream.
- Drive the client-stream protocol reader and writer while its operation sends and receives messages.
- Reuse the existing cancellation signal. Drop owned operations on deadline or caller exit.
- Keep fixed-body requests and native transport behavior.

## Verification

Use real Workerd and a native typed ConnectRPC protocol fixture.
Send enough messages to exceed the bounded request queue, then verify the unary typed response and terminal status.
Run two requests independently. Cancel one while sending and verify its authority receives no successful commit.
Run the existing fixed-body stream and native client-stream checks.
Run the ordinary paired CLI against the approved disposable hosted provider.
Verify distinct replies, rejection of an unapproved replacement, and provider removal of both test scopes.

## Preserve the selected Worker when replacement is interrupted

Pass the incoming cancellation signal to the workload Durable Object.
Use the received remote procedure call deadline when the runtime does not relay the disconnect.
After publication settles, check cancellation and that deadline before selection.
Clean the canceled receipt and keep the previous selected workload.
If selection already succeeded, keep the selected receipt available for retry.
Exercise a late publication response after the caller deadline.
Verify that cleanup applies to the canceled receipt and the old service still responds.

## Approved personal Worker provisioning

The project deploys one control plane Worker for one person.
The project plan declares Durable Object classes, bindings, migrations, and any container image.
The control plane selects a bound class for each supported deployment type.
Cloudflare starts the named Durable Object instance when the control plane first uses it.
An instance can manage a container that runs a slave.

```mermaid
flowchart LR
    Client[Native client] --> Access[Cloudflare Access]
    Access --> Worker[Personal control plane Worker]
    Worker --> Object[Durable Object for the selected type]
    Object --> Container[Container with a slave]
```

The diagram shows the path for a container sandbox.

1. Accept `ewe_sandbox create cloudflare --name alice --email alice@example.com` for personal provisioning.
2. Require the email for this operation. Keep existing project provisioning and sandbox creation available.
3. Use the public deployment library and the project plan. Keep application topology in the project.
4. Create an isolated deployment, registry, and bindings. Attach an exact-email allow policy covering production and preview traffic.
5. Enable Managed OAuth for the Access application. Configure an allowed local callback for the native client.
6. Fail closed during provisioning. Confirm Access coverage before reporting success or registering the host as ready.
7. On retry, reuse the recorded deployment. Preserve the current Access policy on redeploy.
8. Register the verified endpoint in the calling client's host registry. Another client can register the same endpoint separately.

For a container inside an existing deployment, retain `create cloudflare container`.
After registration, `ewe_sandbox create --host alice --name web` addresses Alice's control plane.
Neither operation provisions another personal Worker. The deployment email applies to the Worker.

The Rust client discovers the Managed OAuth authorization endpoints and requests a token for the registered resource.
It opens the system browser and receives the authorization code through a local callback.
Use the existing credential store for tokens. Refresh the session under the provider's policy.
The Worker accepts only identity verified by Access for its application. Ignore caller-supplied identity headers.
Keep any upstream service credential private to its deployment. Public clients need no account management credential.

```gherkin
Scenario: Operate a personal control plane from a native client
  Given Alice and Bob have distinct personal deployments in one account
  When Alice signs in from her Mac and creates web and build
  Then her control plane routes both sandboxes through its configured bindings
  And both sandboxes share the same personal Worker
  And Alice can list and stop them with her saved session
  And Bob cannot access Alice's production or preview endpoints
  And anonymous requests cannot access either deployment
  And each deployment can use the name web independently
```

Verify session renewal, expired grants, wrong application tokens, and interrupted provisioning.
Verify that the native client needs no cloudflared executable or separate caller token.
[Managed OAuth](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/http-apps/managed-oauth/)

### Managed OAuth client platforms

The shared Rust client handles discovery, public-client registration, authorization, and renewal.
It takes an injected Hypertext Transfer Protocol (HTTP) client, browser redirect adapter, clock, and random source.
The named host client uses its injected credential store.
The native store saves grants in private files and serializes renewal for each credential.

Linux, macOS, and Windows open the default browser and listen on a temporary loopback socket.
A mobile or web client supplies its own browser redirect and credential storage.
The shared protocol does not open a system browser or read a local file.

```gherkin
Scenario: A native client registers an Access-protected host
  Given the host allows the loopback redirect and the account can sign in
  When the operator registers the host without a token file
  Then the system browser completes the authorization
  And the client verifies the resource and authenticated host identity
  And the next connection uses the saved grant or renews it when it expires

Scenario: Another client supplies a redirect adapter
  Given the provider allows the client's redirect address
  When the shared client receives the browser response through that adapter
  Then it rejects an unexpected resource, redirect, or state
```

Run the portable contract test on each supported build profile.
Check the native adapters on all three operating systems.
Record live sign-in evidence for each platform that completes the provider flow.

## Proposed Cloudflare Access options

Cloudflare Access remains the default for personal Worker deployments.
Add `--no-cloudflare-access` to Cloudflare provisioning and registration.
Direct mode uses the existing control-plane bearer token over a secure connection.
Provisioning installs the secret before it exposes management operations.
Registration accepts the matching private token file.
Keep the account deployment token separate from the control-plane token.
Direct mode needs neither an Access team nor an email address.
Repeat deployment preserves the selected mode. Reject a mode change that could remove an existing policy.
An Access error must never select direct mode automatically.

The public library returns typed errors. The command prints the failed operation and a recovery step.
Distinguish missing credentials, rejected credentials, account mismatch, and missing Access permissions when the provider identifies the cause.
For an ambiguous denial, name the rejected operation and account selection check.
Registration distinguishes an unreachable Worker, a sign-in timeout, an Access policy denial, and a rejected control-plane token.
Keep credentials, callback addresses with query parameters, and authorization headers out of messages.

### Acceptance examples

- Given insufficient Access permissions, provisioning identifies the rejected Access operation and explains how to update the account token.
- Given a restricted account token, direct deployment makes zero Access management requests.
- Given a direct deployment, the registered client can list sandboxes with the correct control-plane token.
- Given a missing or incorrect control-plane token, the Worker rejects the request.
- Given an existing protected deployment, a failed update preserves its policy and its working route.
- Given an existing host, registration uses only its endpoint and client credential.

### Renew a Cloudflare Access credential

Use `ewe_sandbox cloudflare refresh --host NAME` to renew the saved sign-in for one registered host.
The public library loads the host registration and exchanges its saved refresh token with the registered issuer.
Store the new credentials together after a successful exchange. Keep the existing registration on failure.
If the issuer requires a new sign-in, explain how to sign in again.
For a host with a private bearer token, explain how to replace that token.
The command must never print a credential or change an account deployment token.

Verify that renewal allows the next sandbox list request.
Verify that a failed renewal preserves the saved host and leaves other hosts unchanged.

### Grant access to one registered Worker

Use `ewe_sandbox cloudflare grant --host NAME --email EMAIL`.
Resolve the registered host to its account, Access application, and managed allow policy.
Require an administrator credential for that account. A sandbox user's session alone cannot grant access.
Fail before mutation if the host uses direct authentication or the application ownership is unclear.
Add the exact email to the managed allow policy. Preserve existing users, restrictions, and other policies.
Repeat grants succeed without duplicate entries. Prevent concurrent grants from discarding existing entries.
Read back the policy after mutation. Report success only when the selected policy includes the email.
The command calls the public library operation. It never requests or prints the invited user's sign-in token.

Verify that the new user can sign in to the selected Worker through an independent client profile.
Verify that the original user retains access and another Worker's policy remains unchanged.

## Approved Cloudflare Access and grant coordination

Require Cloudflare Access for personal Worker provisioning and registration.
Remove the proposed direct mode. Existing direct registrations must enroll through Access before use.
Keep account deployment credentials separate from client sign-in credentials.

The public library returns typed errors. The command prints the failed operation and a recovery step.
Distinguish missing credentials, rejected credentials, account mismatch, and missing Access permissions when the provider identifies the cause.
For an ambiguous denial, name the rejected operation and account selection check.
Registration distinguishes an unreachable Worker, a sign-in timeout, an Access policy denial, and an expired sign-in credential.
Keep credentials, callback addresses with query parameters, and authorization headers out of messages.

### Acceptance examples

- Given insufficient Access permissions, provisioning identifies the rejected Access operation and explains how to update the account token.
- Given an existing protected deployment, a failed update preserves its policy and its working route.
- Given an existing host, registration uses only its endpoint and client credential.

### Register a Cloudflare host

Use `ewe_sandbox cloudflare add NAME --endpoint URL` as a short form of `ewe_sandbox hosts add cloudflare NAME --endpoint URL`.
Both commands accept the same registration options and call the same public library operation.
Both commands save the same host record and return the same errors.
Test both forms against the same registration fixture.

### Renew a Cloudflare Access credential

Use `ewe_sandbox cloudflare refresh --host NAME` to renew the saved sign-in for one registered host.
The public library loads the host registration and exchanges its saved refresh token with the registered issuer.
Store the new credentials together after a successful exchange. Keep the existing registration on failure.
If the issuer requires a new sign-in, explain how to sign in again.
If a legacy registration uses a private bearer token, explain how to enroll through Access.
If the host uses Access but has no saved refresh credential, return an error that asks the user to sign in again.
Verify that both failures return a nonzero exit status and preserve stored credentials.
The command must never print a credential or change an account deployment token.

Verify that renewal allows the next sandbox list request.
Verify that a failed renewal preserves the saved host and leaves other hosts unchanged.

### Grant access to one registered Worker

Use `ewe_sandbox cloudflare grant --host NAME --email EMAIL`.
Resolve the registered host to its account, Access application, and managed allow policy.
Require an administrator credential for that account. A sandbox user's session alone cannot grant access.
Fail before mutation if the host uses direct authentication or the application ownership is unclear.
Add the exact email to the managed allow policy. Preserve existing users, restrictions, and other policies.
Repeat grants succeed without duplicate entries. Prevent concurrent grants from discarding existing entries.
Read back the policy after mutation. Report success only when the selected policy includes the email.
The command calls the public library operation. It never requests or prints the invited user's sign-in token.

Verify that the new user can sign in to the selected Worker through an independent client profile.
Verify that the original user retains access and another Worker's policy remains unchanged.

### Personal host identity on the client and Cloudflare

A personal host key contains the registered host name and the verified owner email.
Here, the host name is the registration name, such as `personal`.
Both sides use the same versioned encoding with a byte length for each field.
Use Secure Hash Algorithm 256 (SHA-256) on that encoding.
The native client stores each personal host record and credential reference under a directory named for the digest.
Within the selected Cloudflare account, bind that key to one Worker and its sandbox resources.
Store the full key with the record. Compare it before reuse, update, or deletion.
Reject an occupied path or provider name if ownership differs. Preserve the existing record.
Reserve each key atomically. Repeated provisioning of the same key returns the same owned Worker.
An existing name-only record needs verified ownership before migration.
An explicit guest grant does not transfer deployment ownership.

Verify two owners using the same host name, account, and client configuration directory.
Each owner creates a sandbox with the same name and receives only their own sandbox from their personal host.
Verify that concurrent provisioning cannot overwrite either registration.
Inject a digest collision and verify that neither side changes the other owner's resources.

### Explicit invitations and credential renewal

An owner can explicitly invite another email to their Worker.
The invitation keeps the original owner and Worker identity.
Under that host's grant directory, store a map keyed by grantee email.
Each grant updates only the selected entry. Repeat grants preserve other entries.
Store permission records separately from private client tokens.
Each client profile scopes its credential reference to the verified sign-in identity and the immutable Access application identity.
Renewal resolves the selected host and signed-in email to exactly one credential.
Replace that credential atomically after checking the issuer and application.
If the host selection is ambiguous, ask the caller to select the intended registration before renewal.
Route grant requests from every client through the selected Worker.
Use one durable coordinator per managed Access policy within that Worker.
Verify the caller has grant authority for this Worker before accepting a change.
An invitation alone does not authorize the grantee to change permissions.
Serialize the complete read, update, and verification sequence for requests to the same policy.
Keep unrelated Workers independent. Never expose provider credentials to a grantee.
Persist pending operations and reconcile the provider state after an interrupted update.
A retry must preserve other grants and restrictions.
Report success only after provider readback confirms the change.
This guarantee covers grant requests routed through the coordinator.
Independent dashboard edits bypass the coordinator.

Verify that Alex can own one Worker and accept an invitation to another.
Refresh Alex's session for the invited Worker. Verify that Alex's personal session and the owner's session still work.
Verify that simultaneous invitations retain both new entries in storage and in the remote policy.

### Supply host storage and credential storage independently

Each host application supplies its host registry and its credential store.
The native command selects the virtual filesystem implementations at startup.
A database-backed application can select a database registry and a separate protected credential store.
Host records contain opaque credential references. Only the credential store handles private credential data.
Registration, sign-in, renewal, and credential removal use the supplied interfaces throughout.
The credential interface supports storage, lookup, conditional replacement, and removal.
Renewal preserves the credential scope for the signed-in identity and the Access application.
A failed or stale update must preserve the last valid credential.
Keep provider sign-in and token exchange separate from persistence.
Verify sign-in and renewal with a replacement credential backend and no native filesystem.
Run the same credential lifecycle checks with native file storage.
