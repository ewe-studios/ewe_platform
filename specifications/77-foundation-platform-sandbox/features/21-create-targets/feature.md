---
feature: "21. Select a sandbox target at creation"
status: "approved for existing execution drivers"
---

# Select the execution target

## User story

An operator selects the platform when creating a sandbox.
The connection address identifies the control plane. The target selects the driver on that control plane.

## Command contract

Preserve existing commands with an explicit driver and clients that omit the driver.
Add these target forms for existing execution drivers.

```text
agent_sandbox create firecracker [options]
agent_sandbox create libkrun [options]
agent_sandbox create docker [options]
agent_sandbox create nested --parent <SANDBOX_ID> [options]
agent_sandbox create cloudflare container [options]
```

Use the same connection, authentication, image, kernel, and network options as the current command.
Use the existing control plane and return the sandbox identifier after successful creation.
Reject a conflicting target and driver before sending the request.
Require the selected driver. Report an unavailable driver without starting another driver.
The nested target requires the identifier of an existing nested host.
Help must distinguish the control plane address from the requested execution target.

## Cloudflare

The deployed Worker receives the authenticated request.
A Durable Object manages the selected sandbox. Its container runs the Linux slave.
The deployed sandbox service registers and reports only `cloudflare-container`.
An Agent RPC service in a Durable Object or Worker isolate handles agent calls.
It supplies no Linux command execution target. The names `worker`, `do-only`,
and `do` remain reserved for an agreed mapping.

## Acceptance

```gherkin
Scenario: Select a Cloudflare container
  Given a deployed control plane with its container image and a valid token
  When the operator creates a sandbox with the cloudflare container target
  Then its container starts the slave
  And the returned sandbox identifier supports exec and stop

Scenario: Reject an unavailable target
  Given a control plane without the requested driver
  When the operator names that target
  Then the command reports the unavailable driver
  And the control plane starts no substitute sandbox

Scenario: Preserve existing callers
  When a caller uses the existing create command and driver option
  Then the command retains its connection, authentication, and creation behavior
```
