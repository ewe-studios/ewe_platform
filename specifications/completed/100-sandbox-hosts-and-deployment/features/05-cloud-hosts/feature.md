# Register a cloud control plane

**Status:** Approved personal identity and named workloads run on Cloudflare. The [local Workerd check](../../progress.md#central-worker-client-contract) verifies central client routing with simulated planes. The [identity acceptance review](../../progress.md#owner-identity-acceptance-review-on-21-december-2026) verifies the complete owner matrix with local fixtures and two hosted owner projects. [Current acceptance record](../../progress.md#specification-100-acceptance-on-20-december-2026).

Cloud host state follows the shared [deployment storage plan](../../deployment-storage.md).
Each plane gets a separate logical repository by default, scoped by the full verified identity.

## Contract

Register an existing endpoint with `ewe_sandbox hosts add cloudflare edge --endpoint <url> --token-file <path>`.
Each registration identifies one deployment. Independent deployments can share an account.
Project deployment tasks provision the Worker, Durable Objects, and container bindings through the existing provider.
A registry trait lets a local client or central cloud control plane manage registrations.
A Worker-only deployment advertises its supported Worker formats. A container deployment can advertise native Linux programs.
A hosted control plane can use authenticated web transport. Its provider determines where it can start workloads.

Registration records an existing deployment and checks its identity. Provisioning creates or updates infrastructure through the project's deployment task.
The same account can own multiple named hosts with different plans.

## Immutable control-plane owner

One Cloudflare account can contain many personal control planes. Each plane has exactly one immutable owner email.
Use the versioned, length-prefixed identity `(Cloudflare account identifier, normalized owner email, control-plane name)` in that order.
Never use a local host alias as provider identity. Separate accounts can use the same owner and plane name.
Keep separate state and credentials for each plane. One owner can own `dev` and `prod` planes.
Different owners can each own a plane named `dev`.

Require `--email` for any initial provisioning operation that creates a personal plane.
This includes direct Cloudflare provisioning and project apply when that operation creates the plane.
Require it in token mode and Access mode. Access remains optional.
Use `CLOUDFLARE_ACCOUNT_ID` as the default account. Optional `--account-id` overrides it for this command only.
Verify account access. Check available permissions during registration and deployment.
Follow the [permission checks](plan.md#permission-checks-on-16-december-2026) when the provider cannot verify a permission in advance.
Fail on a missing or ambiguous account, denied operation, plan conflict, or identity mismatch.
Token mode records the owner email and authenticates with credentials scoped separately to that plane.
Access mode must verify the authenticated subject matches the normalized creation email.
Before saving credentials or marking the plane ready, verify the immutable owner, expected plane and host, issuer, application audience, and resource.

Register an existing plane by authenticating to it and reading its immutable owner binding.
Do not ask for owner email again during registration, deployment, redeployment, list, stop, cleanup, or refresh.
Save the plane under a client-local `--host` alias. Use that alias for later commands.
Never select a plane by name, prompt for owner email, or fall back to a first matching record.
The client rejects a wrong account-owner-plane identity before transmission. The server rejects direct replay at another plane.
An invitation email identifies a grantee. It never changes the plane owner.
Provider management credentials remain local to the Deployer and never enter the control plane.
Require the complete current key in token and Access modes. Resolve a saved alias only through a verified current registration.
Reject incomplete, ambiguous, obsolete or mismatched identities before opening plane storage or credentials or sending a command.
Never discover a plane by alias alone. Remove old key readers, writers, fallback searches, migrations and compatibility branches.
Do not adopt, rewrite or delete old records or rename existing provider resources.

### Container image variants

A Cloudflare project owns one deployment plan.
The plan names a standard Alpine image and a Cloudflare Sandbox product image.
The selected name determines which container image the deployment uses.
Generate Wrangler configuration from the plan when the project needs it.
Preserve the existing bindings and the Durable Object migration order in both generated forms.
Verify the plan and generated configuration for each image variant.

Cloudflare can own its own control plane and manage its own slaves through its Durable Objects.
For a Worker target, the Sandboxfile selects a Worker-compatible base or module bundle.
The provider validates modules, entry point, and bindings against the project deployment plan.
For a container target, the Sandboxfile selects a container-compatible base and the existing plan supplies its container binding.
The native selector is `FROM ewe/Cloudflare:<crate-version>`. Pin the foundation_deployment_cloudflare version.
Use the native Worker build and direct publication path for a supported Rust Worker.
The Wrangler selector is `FROM Cloudflare/wrangler:<wrangler-version>`. ADD stages the declared project files.
Wrangler reads the staged project configuration to find the entry module, compatibility date, and module rules.
Use Wrangler bundling through its dry-run output. Keep the target endpoint and deployment credentials outside the build.
Run `wrangler deploy --dry-run --containers-rollout none --outfile <file>` in the staged project.
Wrangler writes the container names and class names. The deployment plan selects each image.
The Rust deployer prepares and rolls out the selected image.
Define a prepared-module input for the Rust deployer before using this path to publish a bundle.
Preserve module names, types, bytes, and allowed bindings. Publish to the named workload.
Verify one JavaScript Worker and one JavaScript Worker importing WebAssembly through the same deployment command.

### Cloudflare Worker crates

A Durable Object (DO) keeps state for one class instance.
Move the reusable sandbox container and index classes to `foundation_sandbox::cloudflare`.
Use its existing Cloudflare feature.
Keep the agent Durable Object and its state in the `foundation_ai_agentrpc` Worker host.
The deployable `infrastructure/sandbox_worker` crate owns fetch routing, exports, bindings, and deployment files.
Preserve existing deployed class names, stored data, and migration history.

```mermaid
flowchart LR
    F[Sandbox Worker fetch and class exports]
    F --> S[Sandbox library container and index objects]
    F --> A[Agent crate Worker object and state]
```

The deployable Worker links the reusable classes that its configuration enables.

## Acceptance

```gherkin
Scenario: Deploy to an existing Cloudflare container host
  Given edge identifies an existing Cloudflare deployment with container support
  When the developer runs ewe_sandbox deploy --host edge --name web .
  Then the registered control plane starts the compatible Python project
  And a separate deployment in that account keeps its own sandboxes

Scenario: Select either image in the project deployment plan
  Given the plan names the standard Alpine image and the Cloudflare Sandbox product image
  When the project generates Wrangler configuration for each image
  Then each output selects its requested container image
  And both outputs retain the plan bindings and Durable Object migrations

Scenario: Run the sandbox-only Worker
  Given a Worker build with the sandbox classes and no agent crate dependency
  When the developer deploys a Python service to its registered container host
  Then the reported endpoint returns the expected Python response
  And the Worker serves the sandbox index

Scenario: Reject a native workload on a Worker-only host
  Given the registered host supports only Worker workloads
  When the caller supplies a native Linux executable
  Then the client explains the mismatch before upload

Scenario: Use the registry from a central Worker
  Given the Worker supplies its registry and credential store to foundation_sandbox
  When it registers a remote host and requests creation
  Then the selected remote control plane receives the request

Scenario: Keep owner identity separate across personal control planes
  Given Alice creates `dev` and `prod` in one Cloudflare account
  And Bob creates another plane named `dev` in that account
  When the client saves each verified plane under a local host alias
  Then Alice's planes keep separate state and credentials
  And Bob's plane stays separate from Alice's `dev` plane
  And a later command uses the saved alias without asking for owner email
  And the key keeps account, normalized owner email, and plane name in that order

Scenario: Keep identical owner and plane names separate across accounts
  Given Alice owns a `dev` plane in two Cloudflare accounts
  When each command selects its configured or explicit account
  Then each plane has separate state and credentials
  And the client rejects credentials for the other account before transmission

Scenario: Require owner email only when a plane is created
  Given a command creates a personal Cloudflare control plane
  When the owner chooses token authentication
  Then the command requires `--email` and saves it as immutable owner metadata
  And the command uses a token scoped to that control plane
  When the owner also selects `--with-cf-access`
  Then creation verifies the authenticated subject matches that email
  And the command checks plane, expected host, issuer, audience, and resource before saving credentials

Scenario: Register an existing plane without changing its owner
  Given an existing control plane returns its authenticated owner binding
  When another client registers it under a local alias
  Then the client saves the returned owner and plane identity
  And it does not request owner email again
  And Access remains optional for token-authenticated planes

Scenario: Select an account for plane creation
  Given `CLOUDFLARE_ACCOUNT_ID` selects the default account
  When the owner supplies `--account-id` for one creation command
  Then the command verifies access and required operations on that account
  And it does not change the environment or later command defaults
  And it fails before creating resources when account selection is missing or ambiguous

Scenario: Reject a wrong account-owner-plane identity
  Given the registry contains Alice's `dev` plane and Bob's `dev` plane
  When a client selects credentials for one plane and targets the other
  Then the client rejects the pair before transmission
  And the other plane rejects a direct replay

Scenario Outline: Reject obsolete personal plane identities in both authentication modes
  Given a saved selector supplies <identity>
  And the caller has valid credentials
  When the client resolves the selector in token or Access mode
  Then the client rejects it before opening any plane store or credential or sending a command
  And it does not search old locations, migrate records or change provider resources

  Examples:
    | identity                             |
    | an alias without a verified binding  |
    | a name and owner without an account  |
    | an account, project and name only    |
    | a key without a plane name           |
    | a complete tuple with an old version |
    | two conflicting current bindings     |

Scenario: Keep unrelated records intact
  Given an old personal registration and a current registration share a plane name
  And the client also has a local host and a remote host
  When the client restarts and selects the verified current alias
  Then only the current plane receives its authenticated command
  And the local and remote hosts remain usable
  And the previous data, credentials and resources remain unchanged

Scenario: Keep an invited user separate from the owner
  Given Alice owns a control plane and invites Bob to its Access application
  When Bob signs in and uses the granted operations
  Then the owner binding remains Alice and the same control plane
  And Bob's email remains a grantee identity
```

[Specification](../../requirements.md)

## Worker bundle acceptance

```gherkin
Scenario: Publish JavaScript from a Sandboxfile
  Given edge supports Worker modules and the recipe selects a pinned Wrangler version
  When the developer deploys the project to web on edge
  Then the reported endpoint returns the JavaScript handler's expected response

Scenario: Preserve an imported WebAssembly module
  Given the JavaScript handler imports a compiled WebAssembly function
  When the developer deploys the project with the same recipe
  Then the endpoint returns a value computed by that function
  And the existing control plane still serves other sandboxes
```

```gherkin
Scenario: Publish a Rust Worker through the Ewe selector
  Given the recipe selects a supported foundation_deployment_cloudflare version
  When the developer deploys the Rust Worker project to edge
  Then the native path builds its modules and publishes through the Rust deployer
  And the returned endpoint answers the expected request without invoking Wrangler
```
