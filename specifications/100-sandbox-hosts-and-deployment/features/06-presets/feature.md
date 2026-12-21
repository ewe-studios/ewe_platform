# Deploy agent_rpc with the ordinary deployment path

**Status:** Native and Cloudflare agent preset checks pass. The signed version 6 catalog is published. [Current acceptance record](../../progress.md#specification-100-acceptance-on-20-december-2026).

## Contract

A preset supplies a versioned recipe and service manifest template. The caller supplies model configuration and a secret reference.
The deployment library processes the resolved recipe through its standard build, transfer, startup, and reporting operations.
Keep fixture programs in the demonstration. Keep service-specific configuration in its preset.

Keep `foundation_ai_agentrpc` as the Rust crate.
The `agent_rpc` preset packages the crate's `ai_agentrpc` service executable and its service manifest.

The crate's Worker host owns `AgentDo` and its stored agent state.
The agent-enabled sandbox Worker exports that class and keeps the existing binding and migrations.

Use `agent_rpc` as the preset identifier. Record the selected preset version with the deployment.
The recipe identifies its executable and manifest template. Resolve secret references on the authorized target.
The status report identifies the selected host, sandbox, preset version, and service endpoint.
Review version selection and pinning syntax before implementation.

## Acceptance

```gherkin
Scenario: Deploy the agent service
  Given a compatible registered host and a configured model credential reference
  When the developer runs ewe_sandbox deploy --host darktower --name assistant --preset agent_rpc
  Then the host starts the service with the selected model configuration
  And the service runs the packaged ai_agentrpc executable
  And the client receives a streamed response

Scenario: Stream from the agent-enabled Worker
  Given a separate registered Worker has the agent binding and its existing migrations
  When the developer sends an authorized agent service request
  Then the Worker streams the expected response
  And its existing sandbox and agent state remains available

Scenario: Add another preset
  Given a compatible program recipe and its configuration template
  When the developer registers and deploys that preset
  Then the existing deployment engine starts the program without service-specific changes
```

[Specification](../../requirements.md)

## Versioned agent service base

A project can start its Sandboxfile with `FROM ewe/agent-rpc:0.9.0`.
This version illustrates the naming contract. The release catalog lists available versions.
Resolve the same standard name for the selected target before any upload.
The preset and the Sandboxfile use the same resolver and deployment operations.

| Target | Selected artifact |
| --- | --- |
| Cloudflare | The existing tested agent deployment plan, Worker modules, and its compatible container image. |
| Firecracker | A compatible Linux guest filesystem and kernel for the selected guest architecture. |
| Docker | A versioned container image built from the project Dockerfile and published to the project Docker Hub account. |

The release producer generates one JavaScript Object Notation (JSON) catalog from the standard definitions in source.
Ship the same versioned catalog with the binary and as a verified GitHub release asset.
The installer obtains the matching catalog and caches it with the sandbox installation.
An offline client can use the embedded catalog to resolve names and identify missing artifacts.
Resolve an exact version, driver, architecture, artifact location, and digest.
Verify the selected artifact before use. Keep model credentials in the deployment account.

Given a project extends a published agent service base,
when the operator deploys on each supported target,
then the project receives a streamed agent reply using the selected catalog entry.
Verify publication by downloading release artifacts on clean hosts.

## Target namespaces

The catalog groups presets by target. See [Target namespaces](target-namespaces.md).
