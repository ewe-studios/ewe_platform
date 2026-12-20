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
The native client prepares the modules. The control plane never runs Wrangler or Cargo.

### Personal deployment through the existing control plane

On 20 December 2026, the owner directs implementation of [issue #2666](https://github.com/ewe-studios/ewe_platform/issues/2666) under this design.
Replace the publisher dependency in the initial checks, activation, replacement and cleanup.
Verify the signed owner checks locally. Cloudflare controls email delivery.
Use the sequence below for all three Worker formats. Preserve the Python container workflow.

This revision replaces the separate publication service requirement.
Keep the service source and its tests. Exclude it from normal builds for deployment and from provisioning.
Do not add a publisher Worker, Durable Object, container, or listener.
Remove the required publisher address and publisher credential from the ordinary path.
Keep the existing Python container workflow unchanged.

Share the publication rules in a Rust library that the native client and the control plane can call.
Use the existing Deployer for provider operations. Keep compilation and provider credentials on the native side.
Use the existing control plane to manage the authenticated request and its deployment state.

- Resolve the saved alias to one verified account, owner and plane before selecting the caller’s credential.
- Check the saved endpoint, application, account, and owner together. Reject ambiguous or conflicting records before transmission.
- Never follow a redirect with a credential. Reject a mismatched reply before changing local state.
- Accept an authenticated owner at that owner's control plane. Derive caller identity from the verified session. Read plane ownership from the verified binding.
- Treat a target email as a selector. Never use that text as evidence of authority.
- An administrator can target an owner only through an authorized administrator operation for that account and project.
- Keep the administrator identity distinct from the target owner. Never borrow another owner's session.
- Use the same rules for different Cloudflare accounts and for owners who share one account.
- Bind the request to the project, owner, caller, workload name, provider script, module digests, and receipt.
- Resolve the provider destination from the trusted project configuration. Reject a conflicting destination before upload.
- Use the caller's existing local provider authorization for upload, replacement, and removal.
- Never send a Cloudflare management credential to the control plane or the workload.
- Check the expected resource and its readiness before selecting it. Reject arbitrary client routes and stale receipts.
- On failure, retain the previous workload. Remove only the matching candidate through the Deployer.
- Keep incomplete cleanup visible for an authorized retry after interruption.

The control plane manages each request. The local Deployer publishes only the approved workload.

```mermaid
sequenceDiagram
    participant C as Native client
    participant W as Owner control plane
    participant D as Local Deployer
    participant P as Cloudflare
    C->>C: Check the selected owner and saved session
    C->>W: Request deployment for the selected project
    W->>W: Verify caller and reserve the scoped request
    W-->>C: Return the bound receipt and expected destination
    C->>C: Check identity, destination and module digests
    C->>D: Publish the approved bundle
    D->>P: Upload using local authorization
    P-->>D: Return the provider result
    D-->>C: Return the checked result
    C->>W: Complete the matching request
    W->>W: Verify the bound candidate and readiness
    W-->>C: Return the selected service
```

## Verification

Use the ordinary command and saved host in every acceptance case.
Deploy a Python service to a container host, fetch its response, repeat, and stop it.
Keep a second project in the same account independent.
Reject a Linux program on a Worker-only host without starting upload.
Exercise a canceled upload, a changed digest, a foreign receipt, and a failed replacement.
Deploy plain JavaScript and JavaScript with a separate WebAssembly module.
Deploy a supported Rust Worker through the native selector.
Verify each first response through the ordinary named host command.
Run all three Worker formats for two owners with identical workload names.
Check that normal routing sends zero requests with one owner's credential to another owner's endpoint.
Use a separate negative test to confirm rejection of a foreign credential.
Test a wrong owner reply, an ambiguous account, a forged route, and an unauthorized administrator request.
Test a permitted administrator request and verify the selected owner retains the workload.
Verify no publisher service or publisher credential exists in either deployment.
Verify that the existing control plane still serves the old workloads.
Tie each automated or manual check to its corresponding operator guide.

### Retained service tests

Keep the existing streaming transport, cancellation, and isolation tests for the library service adapter.
Do not start this service for a named deployment. Do not require a service address in a project plan.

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
    Client[Native client] --> Worker[Personal control plane Worker]
    Client -. optional sign-in .-> Access[Cloudflare Access]
    Worker --> Object[Durable Object for the selected type]
    Object --> Container[Container with a slave]
```

The diagram shows the path for a container sandbox.

1. Accept `ewe_sandbox create cloudflare --name alice` for personal provisioning.
2. Require `--email alice@example.com` when this command creates a personal plane, with or without Access.
3. Resolve the account from `CLOUDFLARE_ACCOUNT_ID`. Allow `--account-id ID` to override it for this command only.
4. Verify account access. Check each permission that the current credentials can show before the first change. Follow the [permission checks](#permission-checks-on-16-december-2026).
5. Save the versioned, length-prefixed identity `(Cloudflare account identifier, normalized owner email, control-plane name)` in that order.
6. Use separate credentials and state for each account-owner-plane identity. Never change the environment or silently choose another account.
7. Use the public deployment library and the project plan. Keep application topology in the project.
8. Create an isolated deployment, registry, and bindings.
9. With `--with-cf-access`, preserve the existing exact-email policy and Managed OAuth checks. Verify the authenticated subject, owner, plane, expected host, issuer, audience, and resource before saving credentials or marking the plane ready.
10. In token mode, keep the owner metadata and use credentials scoped to this plane.
11. On retry, reuse the recorded deployment. Preserve the current Access policy on redeploy.
12. Register the verified endpoint in the calling client's host registry. Another client can register the same endpoint separately and read its authenticated owner binding.

For an existing protected Worker revision, use `ewe_sandbox create cloudflare --host work-dev --with-cf-access`.
Resolve the full personal identity from the saved owner registration and verify its current endpoint before provider changes.
Keep the account, plane, policy, and storage. A missing or conflicting registration stops the revision.
The project directory still supplies the prepared bundle and deployment journal. The update uses the saved session.
[Saved-alias project revision](https://github.com/ewe-studios/ewe_platform/issues/2763)

For a container inside an existing deployment, retain `create cloudflare container`.
After registration, `ewe_sandbox create --host alice --name web` addresses Alice's control plane.
Neither operation provisions another personal Worker. The deployment email applies to the Worker.

The Rust client discovers the Managed OAuth authorization endpoints and requests a token for the registered resource.
It opens the system browser and receives the authorization code through a local callback.
Use the existing credential store for tokens. Refresh the session under the provider's policy.
With `--with-cf-access`, the Worker accepts only identity verified by Access for its application.
Without the flag, the Worker accepts the control-plane token. Ignore caller-supplied identity headers.
Access remains optional and does not change the account-owner-plane identity.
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

## Approved Cloudflare Access and grant coordination

Cloudflare Access is opt-in with `--with-cf-access`.
The default Cloudflare deployment makes zero Access management requests.
Without the flag, the control-plane token controls access.
The client does not coordinate who is allowed.
The flag changes access policy and sign-in only. It does not change the owner identity.
Creation requires `--email` in both modes. Use the configured account by default or a command-only `--account-id` override.
The identity key is the versioned, length-prefixed tuple `(Cloudflare account identifier, normalized owner email, control-plane name)`.
Registration authenticates to an existing plane and reads its owner binding. Later commands resolve the saved host alias without asking for owner email again.
Keep account deployment credentials separate from client sign-in credentials.

The public library returns typed errors. The command prints the failed operation and a recovery step.
Distinguish missing credentials, rejected credentials, account mismatch, and missing Access permissions when the provider identifies the cause.
For an ambiguous denial, name the rejected operation and account selection check.
Registration distinguishes an unreachable Worker, a sign-in timeout, an Access policy denial, and an expired sign-in credential.
Keep credentials, callback addresses with query parameters, and authorization headers out of messages.

### Acceptance examples

- Given a Cloudflare deployment and no `--with-cf-access`, provisioning makes zero Access management requests.
- Given a Cloudflare deployment and no `--with-cf-access`, the control-plane token rejects a request without the token.
- Given a personal Worker with Access and no valid session, its client cannot manage sandboxes.
- Given `--with-cf-access` and a signed-in invited user, a grant request is denied and the policy remains unchanged.
- Given Access returns the wrong owner, plane, host, issuer, audience, or resource, save no credential and mark no plane ready.
- Given insufficient Access permissions, provisioning identifies the rejected Access operation and explains how to update the account token.
- Given an existing protected deployment, a failed update preserves its policy and its working route.
- Given an existing host, registration authenticates to its endpoint and reads the owner binding.
- Given `CLOUDFLARE_ACCOUNT_ID`, creation uses that account unless the command supplies `--account-id`.
- Given an explicit `--account-id`, creation verifies access to that account and changes no environment setting.
- Given a missing or ambiguous account, known denial, plan conflict, or identity mismatch, creation fails before mutation.
- Given identical owner and plane names in different accounts, storage and credentials remain separate.
- Given any obsolete key, reject it even when the caller authenticates to the same endpoint.
- Given a valid current alias, resolve only its verified binding. Never search a previous location on a miss.

### Register a Cloudflare host

Use `ewe_sandbox cloudflare add NAME --endpoint URL` as a short form of `ewe_sandbox hosts add cloudflare NAME --endpoint URL`.
Both commands accept the same registration options and call the same public library operation.
Without `--with-cf-access`, registration reads the control-plane token from `--token-file`.
With `--with-cf-access`, registration uses the Access sign-in flow.
Both commands save the same host record and return the same errors.
Test both forms against the same registration fixture.

### Renew a Cloudflare Access credential

Use `ewe_sandbox cloudflare refresh --host NAME` to renew the saved sign-in for one registered host.
The public library loads the host registration and exchanges its saved refresh token with the registered issuer.
Store the new credentials together after a successful exchange. Keep the existing registration on failure.
If the issuer requires a new sign-in, explain how to sign in again.
A bearer-token registration stays valid. Enroll through Access only when the user sets `--with-cf-access`.
If the host uses Access but has no saved refresh credential, return an error that asks the user to sign in again.
Verify that both failures return a nonzero exit status and preserve stored credentials.
The command must never print a credential or change an account deployment token.

Verify that renewal allows the next sandbox list request.
Verify that a failed renewal preserves the saved host and leaves other hosts unchanged.

### Grant access to one registered Worker

Use `ewe_sandbox cloudflare grant --host NAME --email EMAIL`.
Resolve the registered host to its account, Access application, and managed allow policy.
The Worker verifies the signed-in owner. Its credential can read this application and administer only its managed policy.
Reject the request before changing the policy if the owner's sign-in or the application identity fails verification.
Add the exact email to the managed allow policy. Preserve existing users, restrictions, and other policies.
Repeat grants succeed without duplicate entries. Prevent concurrent grants from discarding existing entries.
Read back the policy after mutation. Report success only when the selected policy includes the email.
The command calls the public library operation. It never requests or prints the invited user's sign-in token.

Verify that the new user can sign in to the selected Worker through an independent client profile.
Verify that the original user retains access and another Worker's policy remains unchanged.

### Remove obsolete Cloudflare identity paths

The owner requires removal. Implementation of this revision awaits explicit approval.
Use this source inventory at `355ef9bc0`. Paths start in `backends/foundation_sandbox` unless specified.

| Source | Required change |
| --- | --- |
| `src/shared/personal_host.rs` | Replace the two-field constructor, decoder and `ewe-sandbox-personal-host-v1` digest. Accept only the current three fields and version. |
| `src/project_deploy/files/personal.rs` | Remove optional receipt ownership, `ewe-sandbox-personal-token-v1`, and the Access-only email restriction. Use the same full identity for reservations, paths and bindings. |
| `src/host_client/personal_access.rs` | Remove the name-only registration search, credential transfer and previous credential deletion. Keep authenticated enrollment, renewal and grants. |
| `src/host_client/{operations,files,database}.rs` | Delete `migrate_personal_host` and personal fallback lookups. Scope indexes, routes and credential references by the verified current identity. Preserve other host types. |
| `src/cloudflare/grants.rs`, `src/shared/cloudflare/personal_grants.rs`, repository path `infrastructure/sandbox_worker/src/access.rs` | Require the account in the bound identity. Preserve authentication checks and separate the invited caller from the owner. |
| `tests/host_client/{contract,files,mod}.rs`, `tests/cli/entry.rs`, `tests/cloudflare/personal_grants.rs` | Remove successful adoption cases, including `migration_contract` and `migration_checks_the_old_worker_and_preserves_the_route`. Use current identities for successful tests. |

Search production code for both old digest labels, the migration method, optional personal keys and name-only lookups.
Require zero obsolete personal paths. Use invalid input bytes only for negative tests. Keep no old encoder or decoder for tests.
Instrument discovery, store opens, credential access and outgoing commands. Exercise each rejection in both authentication modes.
Allow only current registration lookup during saved alias resolution. Verify zero old path probes and zero downstream calls on rejection.
Compare existing files and database records before and after rejection. Preserve user data and unrelated hosts.
Keep Durable Object class migrations and non-Cloudflare enrollment behavior unchanged.
See [Feature 05 rejection cases](feature.md) and [the storage contract](../../deployment-storage.md).

### Personal host identity on the client and Cloudflare

The full identity is `(Cloudflare account identifier, normalized owner email, control-plane name)`.
Encode each field with a byte length in a new versioned format, in that exact order.
Use Secure Hash Algorithm 256 (SHA-256) on that encoding for local directory names.
Store and compare the full identity before reuse, update, or deletion.
Bind each identity to one Worker and its sandbox resources within the selected account.
Reject an occupied path or provider name when its full identity differs. Preserve the existing resource.
Reserve each full identity atomically. Repeated creation returns the same owned Worker.
Require the complete current key in token and Access modes. Resolve a saved alias only through a verified current registration.
Reject incomplete, ambiguous, obsolete or mismatched identities before opening plane storage or credentials or sending a command.
Never discover a plane by alias alone. Remove old key readers, writers, fallback searches, migrations and compatibility branches.
Do not adopt, rewrite or delete old records or rename existing provider resources.
An explicit guest grant does not transfer deployment ownership.

Verify Alice's `dev` and `prod` planes in one account and Bob's `dev` plane in that account.
Verify that Alice can also create `dev` in another account with separate state and credentials.
Verify that different accounts, owners, and planes cannot select or overwrite each other's resources.
Verify same-key retries, concurrent creation, and a digest collision without cross-owner changes.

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

## Permission checks on 16 December 2026

The owner approves this behavior for registration and deployment.
Verify the host and the selected account with the credentials available for that operation.
Check permissions before changes when the service supports that check.
Do not require token policy access. Keep management credentials off the control plane.

```mermaid
flowchart TD
    A[Check account and host identity] --> B{Valid identity?}
    B -->|No| E[Stop and report the cause]
    B -->|Yes| C{Permission check}
    C -->|Denied| E
    C -->|Allowed or unavailable| D[Request the operation]
    D -->|Denied| F[Report the operation and recovery state]
    D -->|Success| G[Continue]
```

Only an unavailable permission check permits the operation to proceed without advance permission evidence.

- Given an explicit denial, stop before the next change. Do not treat a network failure as permission.
- Given valid credentials without policy access, attempt the requested operation when no separate check exists.
- Given a provider denial, report the account, plane, operation and affected resource when available.
- Name a missing permission only when the provider identifies it. Explain the corrective action and retry.
- Preserve the original error and report cleanup failures. Never include secrets in the error.
- Preserve existing resources. Remove only resources that the current attempt can prove it owns and can safely remove.
- Keep recovery records for incomplete work. Do not mark a failed deployment ready.

## Resume provisioning for one host

On 16 December 2026, the owner approves persistent deployment progress in the existing storage for the selected host.
Use the host's verified `foundation_storage` repository. Keep records separate for each account, owner and plane.
The client uses its host-specific repository before the new control plane can accept connections.
The host keeps its own ticket history. Never copy provider credentials into host records.

```mermaid
flowchart TD
    A[Open the verified host record] --> B[Check ownership of saved resources]
    B -->|Mismatch or uncertainty| C[Stop and report the cause]
    B -->|Verified| D[Perform the next incomplete step]
    D -->|Confirmed| E[Save the result before another change]
    E -->|More work| B
    E -->|Access and identity verified| F[Mark ready]
    D -->|Denied| G[Keep progress and report corrective action]
    G -->|Retry| A
```

A retry checks each saved resource before it continues.

- Save each confirmed resource identifier and step before the next change. Preserve the last verified deployment separately.
- For a failed write, stop. Report known identifiers, the original failure and any cleanup failure.
- Never infer ownership from a resource name. Never overwrite a foreign resource.
- Keep a protected endpoint unavailable until Access and the owner binding pass verification.
- Reopen after a failed Access or container operation. Resume only the missing step after checking ownership.
- Test interrupted writes, repeated attempts, mismatched identities and isolated hosts with simulated provider responses.

## Two new personal Workers for issue #2636

The owner approves both new deployments on 19 December 2026.
Keep both earlier Workers, storage, credentials and policies unchanged. This operation has no visual interface changes.

1. Verify the selected account, owner and logical name against each approved project record.
2. Derive each new provider name from the current version 2 identity. Stop on a conflict.
3. Provision each new Worker with separate storage and owner access. Keep private receipts outside Git.
4. Verify the protected endpoint and both identity fields. Register each owner in a separate client directory.
5. Verify each owner's workload list. Run the two-project deployment checks with distinct responses.
6. Verify that one owner cannot change the other deployment. Remove only test workloads from this run.
7. Keep both new Workers for future use. Record any missing publication service or container prerequisite.

## Proposed recovery for issue #2656

The owner approves recovery of the first project on 19 December 2026.
The namespace read failed before the operator sent a creation request.
The subsequent provider check found no matching application. Absence alone cannot prove that a write never occurred.
This command-line change needs no screenshots or design assets.

1. Keep the existing journal and all confirmed receipts. Preserve both earlier deployments.
2. Distinguish failed preliminary reads from uncertain writes. Keep automatic retries blocked for uncertain writes.
3. Require explicit confirmation of the failed preliminary read for the affected pending step.
4. Verify the original account, owner, plane, plan, Worker, deployment, image and namespace again.
5. Stop on any existing application, conflicting receipt, failed read or ambiguous result.
6. Record the recovery before resuming the normal creation path. Keep the original evidence.
7. Test read failure, recovery, conflicting application, identity mismatch, interrupted writes and ordinary retries.
8. Update the provisioning guide. Verify both approved projects with separate clients on the Mac.
