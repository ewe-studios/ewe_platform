# Register a cloud control plane

**Status:** Approved for implementation. Acceptance is pending.

## Contract

Register an existing endpoint with `ewe_sandbox hosts add cloudflare edge --endpoint <url> --token-file <path>`.
Each registration identifies one deployment. Independent deployments can share an account.
Project deployment tasks provision the Worker, Durable Objects, and container bindings through the existing provider.
A registry trait lets a local client or central cloud control plane manage registrations.
A Worker-only deployment advertises its supported Worker formats. A container deployment can advertise native Linux programs.
A hosted control plane can use authenticated web transport. Its provider determines where it can start workloads.

Registration records an existing deployment and checks its identity. Provisioning creates or updates infrastructure through the project's deployment task.
The same account can own multiple named hosts with different plans.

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
