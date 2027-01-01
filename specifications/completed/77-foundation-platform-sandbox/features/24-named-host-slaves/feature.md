---
feature: "24. Manage named host slaves"
status: "implemented and verified"
---

# Manage named host slaves

A host slave runs programs with its operating system user's permissions.
A control plane routes commands to a named slave. A name identifies one slave within one control plane.
The owner approves both local creation and registration of existing slaves.

## Operator commands

Start an external slave with its own name, address, and credential.
Supply each reachable address and credential to the control plane.
The control plane authenticates its connection and reads the name from the slave.
Keep control-plane caller credentials separate from slave credentials.

```sh
agent_sandbox slave --name builder --listen "$SLAVE_ADDRESS" --token-file "$SLAVE_TOKEN_FILE"
agent_sandbox serve --listen "$CONTROL_ADDRESS" \
  --slave "address=$SLAVE_A_ADDRESS,token-file=$SLAVE_A_TOKEN_FILE" \
  --slave "address=$SLAVE_B_ADDRESS,token-file=$SLAVE_B_TOKEN_FILE"
```

Alternatively, ask the control plane to start a new slave on its own host.
Use a configured control endpoint for these commands.

```sh
agent_sandbox create --driver host --name local-builder
agent_sandbox exec --name local-builder -- /bin/hostname
agent_sandbox exec --name builder -- /bin/hostname
```

## Library behavior

Expose host creation, registration, discovery, name lookup, and execution through foundation_sandbox.
The command parses arguments and calls those library operations.
Reuse the slave protocol, streaming output, exit status, and existing sandbox identifiers.
Preserve existing callers and older slave protocol clients.
Reserve names atomically and reject duplicate names without replacing an existing route.
Authenticate remote connections before trusting reported names or sending work.
Protect remote credentials in transit. Keep secret values out of arguments, persisted records, and logs.
Keep ownership of locally launched processes distinct from connections to external slaves.
Recover safely from interrupted creation, connection loss, and control-plane restart.
Never redirect execution to a different slave when a named slave disconnects.

```mermaid
flowchart LR
    Client --> Control
    Control -->|creates| Local[Named local slave]
    Control -->|authenticates and discovers| External[Named external slave]
```

The same control plane routes execution to either named slave.

## Acceptance

```gherkin
Scenario: Run programs on named slaves
  Given two existing slaves with distinct names and credentials
  When the control plane connects to both configured addresses
  Then execution by name reaches only the requested slave
  And no create operation is necessary for either external slave

Scenario: Create a slave on the host
  When the operator creates a host sandbox with an unused name
  Then the control plane starts a new local slave
  And execution by name returns its output and exit status
  And stopping it cleans up the owned process and socket

Scenario: Protect name ownership
  When concurrent callers request the same name
  Then at most one succeeds
  And a failed launch leaves no process or stale name reservation
  And a connection with an invalid credential cannot register a name
```

Verify unavailable names, interrupted connections, restart behavior, and existing identifier-based execution.
Exercise both workflows through the real command on Linux.
Publish operator examples with the release that supports them.

## Operator example publication

The two operator workflows have one guide each:

- [Register an existing named host slave](../../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-register-a-named-host-slave.md).
- [Create a named host slave on the control-plane host](../../../../../backends/foundation_sandbox/docs/guides/local/how-to-create-a-named-host-slave.md).

The sandbox guide index links both guides.
The guides state the prerequisites, the machine for each step, the shortest commands, the
expected results, and the cleanup.
The option definitions in `src/cli/sandbox.rs` and `src/cli/slave.rs` match the guides.
`tests/named_slaves/mod.rs` and the hosted Linux run
[48121319231](https://github.com/ewe-studios/ewe_platform/actions/runs/48121319231) verify the
commands on Linux.

The release workflow adds both guides to `sandbox-named-host-slave-examples.tar.gz`.
It verifies the archive members and enters the archive and checksum in the signed inventory.
The [signed 0.0.10 release](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10) lists the archive and its checksum.
