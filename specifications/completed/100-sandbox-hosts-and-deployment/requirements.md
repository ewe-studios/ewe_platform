# Named sandbox hosts and project deployment

**Status:** Current scope closes on 21 December 2026 for Features 01 through 07. The owner transfers two external checks to the [External verification workbench](../../../.workbenches/sandbox-external-verification/WORKBENCH.md). Feature 08 remains deferred. [Current acceptance record](progress.md#current-scope-closure-on-21-december-2026).

## Terms

| Term | Meaning |
|---|---|
| Client | The program or library caller that sends sandbox requests. |
| Host | A named registration for one control plane. A host can represent a cloud deployment. |
| Control plane | The service that authorizes requests and manages sandboxes for a host. |
| Driver | The mechanism the host uses to run a workload, such as Docker or Firecracker. |
| Slave | The process in a sandbox that starts and controls programs. |
| Invitation | An enrollment credential issued by a host. |
| Artifact | A program bundle, guest filesystem, or kernel with a declared purpose. |
| Preset | A versioned recipe and configuration template consumed by the ordinary deployment operation. |

## Structure

```mermaid
flowchart LR
    C[Sandbox client] --> L[foundation_sandbox]
    W[Central Cloudflare Worker] --> L
    L --> R[Injected host registry and credential store]
    L --> T[Control plane client]
    T --> D[Dark Tower control plane]
    T --> E[Cloudflare control plane]
    D --> S[Linux sandbox and slave]
    E --> K[Worker or container workload]
```

A client selects a host. The host selects a compatible driver and manages each sandbox.
A client needs a local control plane only when it manages local sandboxes.
A virtual private server can run its own control plane. A cloud service can also call another control plane.

## Features

1. [Install and select a host and driver](features/01-operator-and-target/feature.md)
2. [Register hosts and pair a device](features/02-host-registration/feature.md)
3. [Route commands by sandbox name](features/03-named-routing/feature.md)
4. [Deploy a project or built artifact](features/04-project-deployment/feature.md)
5. [Register cloud deployments](features/05-cloud-hosts/feature.md)
6. [Deploy a versioned preset](features/06-presets/feature.md)
7. [Report a changing public address](features/07-address-reporter/feature.md)
8. [Control a host through WireGuard from different clients](features/08-cross-platform-wireguard/feature.md) — deferred until current work closes.

[Example Sandboxfiles and host planning](deployment-examples.md)

## Library contract

Expose registration, lookup, creation, deployment, execution, and stop through public async Rust interfaces in `foundation_sandbox`.
The operator binary parses commands and calls these interfaces. A Worker can call the same interfaces.
Inject the registry, credential store, host transport, build service, and deployment provider.
Use the `foundation_nativeapis` virtual filesystem (VFS) for sandbox file operations.
This includes configuration files, credential files, private logs, project inputs, and staged artifacts.
The client and host each receive their own VFS.
Sandbox code uses the existing database and key-value traits and types from `foundation_db`.
Implement sandbox-specific storage behavior in `foundation_sandbox`.
Extend `foundation_nativeapis` when a required filesystem operation is missing.
Sandbox interfaces can express domain operations, such as registering a host or reserving a sandbox name.
Keep credentials in the credential store. Registry records hold credential references.
Store the sandbox identifier with its name and host identity. Host adapters publish supported workloads, artifact formats, architectures, and drivers.
Reuse the existing deployment provider and project plans for infrastructure changes.

### Deployment storage contract

Each service or host type uses a `DeploymentManager` to select stores for its verified deployment identity.
The manager exposes `get_cloudflare_store`, `get_local_store`, and `get_remote_store` where those providers apply.
Each `DeploymentStoreProvider` has an associated typed `Key` and returns one paired repository and virtual filesystem (VFS).
The key carries the verified identity. For Cloudflare, it uses the account-first key defined below.
The repository and VFS use the same key and remain isolated from other identities.
The client and control plane use the same provider contract. They use separate data stores.
Define the generic provider and paired-store contract in `foundation_storage`.
Keep deployment operations out of that generic contract.
Prefer reusable capabilities from `foundation_db` and `foundation_nativeapis`, and reuse `foundation_vfs` traits.
Extend those crates when a reusable capability is missing.
Sandbox and AgentRPC adapters wrap those capabilities to implement the `foundation_storage` interfaces.
Keep the core backend-neutral. Do not require a concrete backend or create a dependency cycle.
Apply the same isolation tests to each adapter.
Provider-owned configuration selects storage roots. Callers cannot choose arbitrary roots.
Do not fall back to a global store or another identity's store.
Store secrets through the existing scoped credential store. Discovery keeps only a local alias and verified identity.
Each host type's deployment manager coordinates its paired repository and VFS.
That manager chooses whether files are staged first or streamed directly.
It owns operation order, recovery, and cleanup for its host type.
The generic pairing contract defines no universal deployment workflow.
On a personal Cloudflare plane, Sandbox and the agent service use the same verified control-plane key.
The account identifier, normalized owner email and plane name select the storage scope, in that order.
Each service keeps its own repository and virtual filesystem.
Deployment names, sandbox identifiers, agent instances and session identifiers select data inside that scope.
A restart reopens the existing records. It does not create a new identity.
Other hosts retain their existing identity rules.

```mermaid
flowchart LR
    M[DeploymentManager] --> C[get_cloudflare_store]
    M --> L[get_local_store]
    M --> R[get_remote_store]
    C --> P[DeploymentStoreProvider]
    L --> P
    R --> P
    P --> I[Typed verified identity key]
    I --> S[One isolated repository and VFS]
```

Each provider returns one isolated repository and VFS for the selected identity.

Give each Cloudflare plane a separate logical repository by default.
A provider may share physical storage only when it enforces identity isolation for every read and write.
Do not add a Durable Object or service for this contract.
Keep domain records, such as guest names and identifiers, inside the existing repository model.
The same relative path and record name under different identities must not expose or replace each other's data.
A restart reopens the store with the same verified key and finds the same records.
It must never create an empty global store or switch to another key.

See the [deployment storage plan](deployment-storage.md) and the [owner story](../../../.workbenches/sandbox-agent-closure/stories/04-deploy-to-a-named-host/STORY.md).

### Cloudflare personal control-plane identity

Identify a plane with the versioned, length-prefixed tuple `(Cloudflare account identifier, normalized owner email, control-plane name)`, in that order.
Each plane has one immutable owner. One owner can have several planes, and different owners can use the same plane name.
The same owner and plane name in different accounts are separate identities. Keep separate state and credentials for every tuple.
Never use a plane name, local alias, or two-field legacy key as the identity key.

Require `--email` when creating a personal control plane, in both token and Access modes.
This includes direct Cloudflare provisioning and project apply when they create the plane.
Keep Access optional. Token mode records immutable owner metadata and uses a plane-specific token.
Use `CLOUDFLARE_ACCOUNT_ID` by default. Optional `--account-id` overrides it for that command only.
Verify selected credentials can access the account and perform required operations. Fail on missing or ambiguous account, denial, plan conflict, or mismatch.
When creation selects Access, require the authenticated subject to match the normalized owner email.
Before saving credentials or marking the plane ready, verify the owner, plane, expected host, issuer, application audience, and resource.

Registration of an existing plane authenticates to the selected endpoint and reads its owner binding.
Later operations use a saved client-local host alias and the complete account-owner-plane tuple.
They do not ask for owner email again. Reject ambiguous aliases and mismatched pairs before transmission.
The server rejects direct replay at another plane. Never change the owner through a flag, grantee email, or signed-in user.
Keep invitation identity separate from ownership. Keep Cloudflare provider management credentials out of the plane.
Require the complete current key in token and Access modes. Resolve a saved alias only through a verified current registration.
Reject incomplete, ambiguous, obsolete or mismatched identities before opening plane storage or credentials or sending a command.
Never discover a plane by alias alone. Remove old key readers, writers, fallback searches, migrations and compatibility branches.
Do not adopt, rewrite or delete old records or rename existing provider resources.

## Example session

Any supported client can run these proposed commands after installation and enrollment.
The workload form of `deploy` reads project and artifact paths on the client.
It streams the workload to the registered control plane through the public library.
The client and host can have separate filesystems and different processor architectures.
The selected driver determines which guest artifacts the host can boot.

```bash
ewe_sandbox install
ewe_sandbox create --host darktower --name build
ewe_sandbox exec --name build -- uname -m
ewe_sandbox deploy --host darktower --name web .
ewe_sandbox deploy --name web ./builds/web.tar.gz
ewe_sandbox deploy --host darktower --name web-v2 --rootfs ./builds/guest.ext4 --kernel ./builds/amd64/vmlinux
ewe_sandbox deploy --host edge --name assistant --preset agent_rpc
```

## Delivery order

First expose host registration and named routing through the library and operator.
Follow the [remote workload delivery plan](features/04-project-deployment/plan.md). Use Dark Tower for the first remote guest test.
Then verify the same library contract against Cloudflare and the versioned preset.
Keep driver-specific checks for Docker, Firecracker, libkrun, and the supported cloud workload types.

## Acceptance across features

Pair the Mac at home. Create named build and web sandboxes on Dark Tower.
Run a Linux build in one. Request the Python service identity from the Mac.
The owner transfers the following outside-network check to the [External verification workbench](../../../.workbenches/sandbox-external-verification/WORKBENCH.md).
Restart the client and move the Mac to an outside network. Reach both existing sandboxes with the saved enrollment.
Repeat the service request using a built guest disk and explicit kernel.
Record the actual host, driver, architecture, artifact digest, and returned response.
Check name collisions and incompatible workloads before sending commands or artifact bytes.

Verify that one owner can create separate `dev` and `prod` planes in one account.
Verify that another owner can create a separate plane named `dev` in that account.
Verify that the same owner and plane name stay separate across two accounts.
Verify that later registration and deployment use saved host aliases without repeating owner email.
Reject wrong account-owner-plane tuples in token and Access modes. Reject direct replay at the wrong plane.
Verify configured-account defaulting and the command-only `--account-id` override without changing the environment.
Verify that invitations preserve ownership. Reject every obsolete key, even after a successful sign-in.

## Decisions to record during delivery

- Choose release naming and migration for the operator, standalone slave, installer, and existing scripts.
- Choose the invitation format, expiry default, and device-key or address restriction syntax.
- Define service publication syntax and how a client obtains a reachable address for each transport.
- Define replacement and rollback for a running workload, especially when a deployment changes the guest kernel.
- Select the first published base versions and architectures. Verify each release asset through a clean build and guest boot.
- Select the updater manifest fields and supported address discovery methods. A direct WireGuard deployment needs a reachable endpoint.
- Specify additional cloud providers after validating their transport, lifecycle, and supported workloads.

[Workbench story](../../../.workbenches/sandbox-agent-closure/stories/04-deploy-to-a-named-host/STORY.md)
