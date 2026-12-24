# Deployment storage plan

## Goal

Keep each verified deployment identity's records and files separate.
Reopen the same records after a client or control-plane restart.
Use one storage contract for local, Cloudflare, and remote deployments.

## Terms

| Term | Meaning |
|---|---|
| Deployment identity | The verified provider account, owner, and control-plane name. |
| Repository | The existing typed store for deployment and sandbox records. |
| Virtual filesystem (VFS) | The injected view of files that belongs to one identity. |
| Provider | The component that selects and opens storage for one identity. |

The Cloudflare identity key uses the versioned, length-prefixed fields `(account, normalized owner email, control-plane name)` in that order.

Require the complete current key in token and Access modes. Resolve a saved alias only through a verified current registration.
Reject incomplete, ambiguous, obsolete or mismatched identities before opening plane storage or credentials or sending a command.
Never discover a plane by alias alone. Remove old key readers, writers, fallback searches, migrations and compatibility branches.
Do not adopt, rewrite or delete old records or rename existing provider resources.
Registration first authenticates to the specified endpoint and reads its current owner binding.
Registration never adopts previous records. A missing current store cannot trigger an old path lookup.
This rule covers personal Cloudflare identities only. Other host types retain their identity and authentication rules.
[Removal inventory and verification](features/05-cloud-hosts/plan.md#remove-obsolete-cloudflare-identity-paths)

## Contract

Each service or host type uses a `DeploymentManager` to select stores for its verified identity.
Its applicable provider selections include:

```rust
get_cloudflare_store(...)
get_local_store(...)
get_remote_store(...)
```

Each `DeploymentStoreProvider` declares an associated typed `Key`.
The provider uses that key to return a paired repository and VFS.
Both parts belong to the same verified identity.
The generic contract lives in `foundation_storage`.
Its core remains independent of concrete storage backends.
It defines provider and paired-store contracts, not host lifecycle operations.
[Task 07 records the approved Rust signatures](../../../.workbenches/sandbox-agent-closure/tasks/07-deployment-storage/task.md#approved-rust-contract).

The client and control plane use the same provider contract.
They open separate data stores for their roles.
The client stores its registrations, routes, and credential references locally.
The control plane stores its own deployment and guest records.
Neither side opens the other side's filesystem.

On a personal Cloudflare plane, Sandbox and the agent service use the same verified control-plane key.
The account identifier, normalized owner email and plane name select the storage scope, in that order.
Each service keeps its own repository and virtual filesystem.
Deployment names, sandbox identifiers, agent instances and session identifiers select data inside that scope.
A restart reopens the existing records. It does not create a new identity.
Other hosts retain their existing identity rules.

```mermaid
flowchart TD
    P[Verified personal control plane] --> S[Sandbox repository and files]
    P --> A[Agent service repository and files]
    S --> D[Deployments and artifacts]
    A --> I[Instances and sessions]
```

The same verified identity selects separate resources for each service.

Prefer reusable capabilities from `foundation_db` and `foundation_nativeapis`.
Reuse `foundation_vfs` traits. Extend these crates when a reusable capability is missing.
Sandbox and AgentRPC adapters wrap those capabilities to implement `foundation_storage` interfaces.
Use a custom service adapter only when an existing capability does not fit.
Keep the generic core backend-neutral. Do not require a concrete backend or create a dependency cycle.
Apply the same identity isolation tests to every adapter.
Provider configuration selects storage roots. Callers do not pass roots.
The provider fails when the selected identity cannot open its store.
It never falls back to a global store, another identity, or an arbitrary caller path.

Store secrets only through the existing credential store with the full identity scope.
Discovery records the local alias and verified identity only.
Discovery does not store or return secrets.

Give each Cloudflare plane a separate logical repository by default.
A provider can share physical storage only if every operation enforces identity isolation.
Do not add a new Durable Object or service.
Use the existing deployment and sandbox objects where the provider needs them.

## Store selection

```mermaid
flowchart TD
    A[Caller selects a saved alias] --> B[Resolve verified identity]
    B --> C[DeploymentManager selects provider]
    C --> D[Provider validates typed key]
    D --> E[Open paired repository and VFS]
    E --> F[Use existing domain keys for records]
    E --> G[Use scoped credential references]
```

The alias resolves to one verified identity before the provider opens storage.

The repository holds typed records. The VFS holds files for the same identity.
Existing domain keys continue to identify guests, names, and artifacts inside that identity.
The provider keeps the identity boundary outside caller-controlled paths.

```mermaid
flowchart LR
    SA[Sandbox managers and adapters] --> FS[foundation_storage interfaces]
    AA[AgentRPC managers and adapters] --> FS
    SA --> DB[foundation_db capabilities]
    SA --> NV[foundation_nativeapis capabilities]
    SA --> VF[foundation_vfs traits]
    AA --> DB
    AA --> NV
    AA --> VF
```

The service managers and adapters depend on the generic contract and existing capabilities.
The generic contract does not depend on a service or concrete backend.

Each host type's deployment manager coordinates its paired repository and VFS.
That manager chooses whether to stage files first or stream them directly.
It owns operation order, recovery, and cleanup for its host type.
The generic pairing contract does not define one deployment workflow.

## Isolation examples

### Same path and name under different identities

Assume Alice owns `dev` and Bob owns `dev` in account `A`.
Both planes save `projects/web/config.toml` and a guest named `web`.
Each plane reads only its own file and guest record.
Writing Alice's file cannot change Bob's file.

Alice also owns `dev` in account `B`.
That plane has a third repository and VFS, even though its owner and plane name match account `A`.

### Restart

Alice restarts the client and selects the saved alias for account `A`, owner Alice, plane `dev`.
The manager resolves the same typed key and opens Alice's existing client store.
The control plane independently reopens its store with the same verified identity.
Both sides find their own existing records. Neither side uses a default store.

### Same deployment, separate guests

One plane can hold guests named `web` and `build`.
Existing domain keys keep their guest records distinct inside that plane's repository.
The paired VFS remains scoped to the plane. Guest-specific files use the existing guest identifiers and storage rules.

## Acceptance

```gherkin
Scenario: Keep equal names separate by owner
  Given Alice and Bob each own a plane named dev in account A
  And both planes store projects/web/config.toml and a guest named web
  When either owner reads or updates that path and guest
  Then only that owner's repository and VFS change

Scenario: Keep equal names separate by account
  Given Alice owns dev in accounts A and B
  And each plane stores the same path and guest name
  When Alice selects either saved alias
  Then the selected account's data is returned without data from the other account

Scenario: Reopen one identity after restart
  Given Alice has saved a file and guest in account A, plane dev
  When the client and control plane restart
  And Alice selects the saved alias
  Then each side reopens its existing store for the verified identity
  And neither side falls back to a global or different store

Scenario: Reject an unresolved identity
  Given a saved alias has no verified provider identity
  When the manager requests a store
  Then the provider returns an error before reading or writing data

Scenario: Stream a large project artifact through selected adapters
  Given the host manager selects adapters that support streaming
  And the project artifact exceeds the configured transfer bound
  When the manager deploys the project
  Then the selected adapters consume bounded chunks without buffering the whole artifact
  And the manager follows that host type's recovery and cleanup rules
```

## Boundaries left for a later plan

Task 07 defines the approved Rust signatures for the core contract.
The host type's manager owns its staging or streaming choice and lifecycle rules.
Do not claim that every adapter streams. Verify bounded streaming for selected streaming adapters.

## Native host migration on 16 December 2026

The owner approves the native migration and removal of path-only access.
This change applies to native sandbox storage. Personal Cloudflare identity rules stay unchanged.
The existing native host identity selects one record directory and one cache directory.
A binding is a saved association between that identity and both directories.

```mermaid
flowchart TD
    A[Resolve local host identity] --> B[Check both configured roots]
    B --> C{Binding state}
    C -->|Both empty and new| D[Bind both roots]
    C -->|Existing unbound data| E[Show identity and canonical paths]
    E --> F[Operator confirms both paths once]
    F --> D
    C -->|Complete| G[Verify identity and both roles]
    D --> G
    C -->|Mismatch or damage| H[Reject access]
    G --> I[Open records and workload files together]
```

The manager verifies the host and both directories before recovery starts.

- Use the configured local registry for the native identity. Check any supplied listener identity against it.
- Use the same selection for local commands, service startup, restore, staging and cleanup.
- Bind fresh empty roots automatically. Do not infer ownership from existing contents or a path alone.
- For unbound existing data, show the host identity and both resolved directories before the operator confirms the migration.
- Preserve records, cache files, credentials and restart policy. Do not move data.
- Serialize initialization. Reject missing, corrupt, swapped or foreign bindings before use.
- Permit a retry of an interrupted migration only for the same verified identity and roots.
- Never replace a conflicting binding or open an unverified path as a fallback.
- Test new installation, migration, retry, concurrent initialization, restart, rejection and preserved files.
- Document the upgrade command and recovery steps. Verify the operator and smaller supported builds.

## Preserve enrolled clients during native migration

The owner approves migration for all native installations on 16 December 2026.
The registry identity selects records and workload files. The enrollment identity identifies the host to clients that already trust it.
The operator preserves both identities when they differ.

```mermaid
flowchart TD
    A[Read configured registry and enrollment records] --> B{Existing enrollment}
    B -->|Absent| C[Use the normal native upgrade]
    B -->|Present| D[Show both identities and both directories]
    D --> E[Operator confirms the exact association]
    E --> F[Save the bound pair and the enrollment identity]
    F --> G[Open storage under the registry identity]
    F --> H[Keep the existing identity for enrolled clients]
```

The operator verifies the complete association before it resumes service.

- If an unbound installation has only an enrollment identity, use that identity for the new registry record after confirmation.
- When both identities exist and differ, require explicit confirmation of the additional enrollment identity.
- Recheck the identities and both canonical directories under the binding lock before writing.
- Retain existing certificates, trust files, owner records, cache entries and authenticated invitations.
- Never use the enrollment identity as an alternate lookup key for a different store.
- Reject a changed or missing expected enrollment identity, changed directory, or incomplete binding before access.
- Never reconstruct a lost identity for an already bound installation.
- Verify interrupted migration, repeat confirmation, restart, foreign identity rejection and continued access by existing enrolled clients.
- Keep personal Cloudflare identity selection unchanged.
