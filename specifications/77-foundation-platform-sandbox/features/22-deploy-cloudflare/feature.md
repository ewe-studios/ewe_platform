---
feature: "22. Deploy the sandbox control plane to Cloudflare"
status: "implementation in progress"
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
2. Use [the sandbox plan](../../../../backends/cloudflare/deployment/src/deploy/plan.rs) as the source of resource names and bindings.
3. Supply the generated Cloudflare client, image builder, command runner, and secret store to the [Rust deployer](../../../../backends/cloudflare/deployment/src/deploy/foundation.rs).
   Use [`foundation_deployment_docker`](../../../../backends/foundation_deployment_docker) for Docker Engine operations in the injected image builder.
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

[The interactive Cloudflare demo](../../../../examples/cf-sandbox-demo/README.md) stays available for operators.
The page creates additional sandbox instances.
The primary model path uses a selected Durable Object, a container, its slave, and an agent service backed by local `llama.cpp` inference.
[Issue #1276](https://github.com/ewe-studios/ewe_platform/issues/1276) tracks that model path.

[The Rust acceptance test](../../../../examples/cf-sandbox-demo/test/rust-deploy.sh) deploys a separate, randomly named service.
It checks both credentials, creates a container via the sandbox command, runs a command, and stops the sandbox.
It checks the repeat deployment and deletes its own resources.
Set `EWE_DEMO_PROBE_KVM=1` to record the device and the slave's `can_control` value before stop.

Keep the KVM observation in the test diagnostics.
Use the separate Linux Docker example for the nested Firecracker proof.
[Feature 11, Cloudflare](../11-nested-sandboxes/feature.md#66-cloudflare)
