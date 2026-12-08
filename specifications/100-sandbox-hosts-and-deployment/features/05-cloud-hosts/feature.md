# Register a cloud control plane

**Status:** Proposed.

## Contract

Register an existing endpoint with `ewe_sandbox hosts add cloudflare edge --endpoint <url> --token-file <path>`.
Each registration identifies one deployment. Independent deployments can share an account.
Project deployment tasks provision the Worker, Durable Objects, and container bindings through the existing provider.
A registry trait lets a local client or central cloud control plane manage registrations.
A Worker-only deployment advertises its supported Worker formats. A container deployment can advertise native Linux programs.
A hosted control plane can use authenticated web transport. Its provider determines where it can start workloads.

Registration records an existing deployment and checks its identity. Provisioning creates or updates infrastructure through the project's deployment task.
The same account can own multiple named hosts with different plans.

Cloudflare can own its own control plane and manage its own slaves through its Durable Objects.
For a Worker target, the Sandboxfile selects a Worker-compatible base or module bundle.
The provider validates modules, entry point, and bindings against the project deployment plan.
For a container target, the Sandboxfile selects a container-compatible base and the existing plan supplies its container binding.
Review the exact FROM syntax and its mapping to Wrangler or the Rust deployer before implementation.

## Acceptance

```gherkin
Scenario: Deploy to an existing Cloudflare container host
  Given edge identifies an existing Cloudflare deployment with container support
  When the developer runs ewe_sandbox deploy --host edge --name web .
  Then the registered control plane starts the compatible Python project
  And a separate deployment in that account keeps its own sandboxes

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
