---
feature: "22. Deploy the sandbox control plane to Cloudflare"
status: "implemented and verified"
crates: ["foundation_sandbox", "foundation_deployment_cloudflare", "foundation_deployment_docker"]
---

# Deploy the sandbox control plane to Cloudflare

The owner approves implementation after the current workers finish their assignments.
Reuse the existing integration checkout and pull request.

## Operator outcome

An operator installs the released sandbox command and deploys a control plane into their own Cloudflare account.
The command verifies the service and prints the address and command for creating the first sandbox.

## Glossary

- The control plane accepts authenticated requests and manages sandboxes.
- A Worker receives requests at the deployed address.
- A Durable Object manages a sandbox and its associated container.
- The deployment credential allows changes to resources in the selected Cloudflare account.
- The sandbox token authorizes calls to the deployed control plane.

## Command

This example uses the existing Cloudflare account and credential environment variables.
The operator supplies the sandbox token in a protected file.

```sh
agent_sandbox deploy cloudflare --worker-main build/index.js \
  --guest-image ewe-sandbox-worker:local --token-file "$HOME/.ewe-sandbox-client/worker-token"
```

Build the Worker bundle and prepare the Linux AMD64 guest image from the selected revision.
The command reads the image from Docker Engine and publishes it with a tag derived from its identifier.

Read the account from `CLOUDFLARE_ACCOUNT_ID` and the deployment credential from `CLOUDFLARE_API_TOKEN`.
Use the protected file for the Worker secret `SANDBOX_TOKEN` and the authenticated service check.
Keep credential values out of arguments, output, and logs.
The success output includes the deployment identifier, the verified address, and a usable create command.
Include any required image selector in that command.

## Deployment flow

```mermaid
sequenceDiagram
    actor Operator
    participant CLI as agent_sandbox
    participant Provider as FoundationCloudflareDeployer
    participant Account as Cloudflare account
    Operator->>CLI: deploy cloudflare
    CLI->>Provider: Apply the sandbox Worker plan
    Provider->>Account: Publish image, Worker, bindings, migrations, and secret
    Account-->>Provider: Deployment identifier and address
    CLI->>Account: List sandboxes using the sandbox token
    CLI-->>Operator: Verified address and create command
```

The credential used to publish the Worker stays on the deployment host.

## Implementation

1. Register a typed deployment command through the existing sandbox task system.
2. Use [the sandbox plan](../../../../../backends/cloudflare/deployment/src/deploy/plan.rs) as the source of resource names and bindings.
3. Supply the generated Cloudflare client, image builder, command runner, and secret store to the [Rust deployer](../../../../../backends/cloudflare/deployment/src/deploy/foundation.rs).
   Use [`foundation_deployment_docker`](../../../../../backends/foundation_deployment_docker) for Docker Engine operations in the injected image builder.
   Check Engine availability and registry access on the deployment host.
4. Audit the real adapters for first deployment, Worker module upload, container image publication, secret creation, and account routing.
5. Supply compatible Worker and guest image inputs for the released command. Document how the release provides or retrieves them.
6. Check inputs and credentials before modifying account resources. Identify missing prerequisites by name.
7. Preserve the existing deployment on failures before promotion. Report any resources already created when a step fails.
8. Verify the returned address with an authenticated sandbox list request. Distinguish a failed check from a failed deployment.
9. Document the required account permissions, token setup, first deployment, repeat deployment, and preview cleanup.

## Acceptance scenarios

```gherkin
Scenario: Install into a fresh account environment
  Given an authorized account with Cloudflare Containers enabled
  And the released command with its documented prerequisites
  When the operator runs deploy cloudflare
  Then the Rust deployer provisions the sandbox control plane
  And an authenticated list request succeeds at the returned address
  And a request with an incorrect sandbox token fails
  And the printed create command starts a guest that accepts exec and stop

Scenario: Repeat a deployment
  Given a control plane deployed by the command
  When the operator repeats the command with the same account and deployment inputs
  Then the existing deployment receives the update
  And the account contains one intended sandbox service

Scenario: Reject an invalid deployment credential
  When the account rejects the deployment credential
  Then the command reports the failed step and returns a failure status
  And the output contains neither credential
```

Run deterministic adapter tests and a real deployment using an isolated preview name.
Record the revision and redacted results for deploy, list, create, exec, and stop.
Remove preview resources and verify their absence before marking the feature complete.


## Persistent demo and deployment acceptance

[The interactive Cloudflare demo](../../../../../backends/foundation_sandbox/examples/cf-sandbox-demo/README.md) stays available for operators.
The page creates additional sandbox instances.
The primary model path uses a selected Durable Object, a container, its slave, and an agent service backed by local `llama.cpp` inference.
[Issue #1276](https://github.com/ewe-studios/ewe_platform/issues/1276) tracks that model path.

[The Rust acceptance test](../../../../../backends/foundation_sandbox/examples/cf-sandbox-demo/test/rust-deploy.sh) deploys a separate, randomly named service.
It checks both credentials, creates a container via the sandbox command, runs a command, and stops the sandbox.
It checks the repeat deployment and deletes its own resources.
Set `EWE_DEMO_PROBE_KVM=1` to record the `/dev/kvm` device before stop.

Keep the KVM observation in the test diagnostics.
Nested sandboxes are dropped (2026-12-12). Do not use a nested Firecracker proof.
[Feature 11](../11-nested-sandboxes/feature.md) keeps its history.

## Project-owned deployment tasks

The owner approves this refactor. The sandbox deployment worker owns implementation and verification.

The application owns its resource choices and migration history.
The Cloudflare provider applies the caller's typed deployment plan and credentials.
The sandbox library supplies reusable sandbox operations.
The standard sandbox command deploys the standalone sandbox control plane.

Place the interactive demo recipe in `examples/cf-sandbox-demo/src/tasks/deploy.rs`.
Register the recipe through `foundation_tasks`.
Expose a native task runner in the example.
Keep the deployment task and its host dependencies outside the deployed Worker binary.

From the demo directory, the operator runs:

```sh
cargo run -- tasks deploy --help
cargo run -- tasks deploy
```

The task accepts deployment settings and reads credentials from the operator's selected source.
It selects the demo Worker, container, bindings, secrets, routes, and Durable Object migrations.
Preserve the deployed application's migration history during upgrades.
Keep demo settings out of generic provider defaults and the standalone control plane.
Keep command parsing and output in the runner. Expose the typed task for direct calls.

Verify task discovery, credential selection, and deployment of the interactive example.
Verify a second project can supply a different plan through the same provider.
Verify that the standalone control plane still deploys and accepts authenticated requests.


## Approved project deployment task

The owner approves a native project task for the persistent example.
Run it from `examples/cf-sandbox-demo` with `cargo run -- tasks deploy`.
The task takes the prepared Worker bundle, the prepared Linux container image, and authorized deployment credentials.

Define the typed project plan in `src/tasks/deploy.rs`.
The example owns its Worker name, bundle, Durable Object bindings, migrations, model configuration, and secret declarations.
Supply secret values separately from the plan through the provider's secret store.
Keep the interactive page and the native model route in this example plan.
The typed wrapper calls `FoundationCloudflareDeployer`. It reuses the generated Cloudflare provider and the existing Docker Engine image publisher.

Keep the standalone `agent_sandbox deploy cloudflare` operation usable with its existing protocol-only plan.
The standalone command does not use the example crate or its model configuration.
The WebAssembly Worker build keeps the native task and its provider dependencies out of its target.

```gherkin
Scenario: Deploy the example through its own task
  Given a prepared demo Worker bundle and Linux container image
  And credentials authorized for a disposable preview in the account
  When the operator runs cargo run -- tasks deploy for that preview
  Then the Rust provider deploys the example plan
  And the preview serves its interactive page and selected sandbox route
  And teardown removes only the preview resources

Scenario: Deploy a standalone sandbox control plane
  Given a prepared standalone Worker bundle and guest image
  When the operator uses agent_sandbox deploy cloudflare
  Then the Rust provider deploys the independent sandbox plan
  And the plan has no demo model configuration
```

Test both typed plans. Check task help, native compilation, and the Worker release build.
Use an isolated deployment for verification and record the exact source revision and cleanup.
