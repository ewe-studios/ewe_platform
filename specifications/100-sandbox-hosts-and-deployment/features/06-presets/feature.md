# Deploy agent_rpc with the ordinary deployment path

**Status:** Approved for implementation. Acceptance is pending.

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
