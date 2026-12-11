# Install the operator and select a target

**Status:** Approved for implementation. Acceptance is pending.

## Contract

Use `ewe_sandbox` as the operator name. The download script installs the released executable.
The `install` command detects the local platform and prepares its supported tools.
`--host` selects the control plane. `--driver` selects a runtime on that host.
A host supplies its default driver when the caller omits the driver.

Install the latest release with the published shell installer. The proposed guide has two steps:

```bash
curl -fsSL "$INSTALLER_URL" | bash -s -- --download-only
ewe_sandbox install
```

The release guide must supply a working installer address. An explicitly requested release tag overrides the default.
Reserve `local` for the machine running the client. A registry entry cannot override it. Use `--host local` for this machine. Use `--driver docker` to select Docker on the chosen host.

## Acceptance

```gherkin
Scenario: Install once and create remotely
  Given a Mac with the released operator and a registered Dark Tower host
  When the operator runs ewe_sandbox create --host darktower --name build
  Then Dark Tower starts the sandbox using its configured default driver
  And the client records the host and sandbox identifier

Scenario: Choose Docker on a named host
  When the operator creates a sandbox with --host darktower --driver docker
  Then the Docker driver runs on Dark Tower
```

[Specification](../../requirements.md)

## Default storage and guest discovery

The owner selects `$HOME/config/ewe_sandbox` as the default sandbox directory.
The installer and operator use the same path resolver.
Keep the registry, credentials, durable state, and downloaded tools under that directory by default.
Keep explicit directory and guest executable overrides available.
Preserve access to existing host registrations and credentials during upgrade.
The runtime selects the installed guest for the required architecture.

Given a clean home directory and an installed operator,
when the user installs the runtime and starts a Docker sandbox,
then the runtime locates its guest without shell exports or architecture commands.

Given a saved host from an earlier installation,
when an operator upgrades and selects that host,
then the client uses the existing identity and credential.

Given an explicit path override,
when the operator installs or runs a sandbox,
then it uses the configured path for that resource.

[Driver selection and release images](drivers-and-release-images.md)

## Show create progress and detect a stalled operation

The client must receive progress during artifact preparation, before the guest starts.
Show the current artifact, completed bytes, and total bytes when the total is known.
Report meaningful later stages, including verification, guest boot, and readiness.
Send progress to standard error. Keep the sandbox identifier on standard output.

Every control plane uses the ConnectRPC server stream for create, including local socket connections.
Open the stream and report acceptance before long preparation begins.
The control plane host is the environment that runs the server.
The native server can run on a machine or inside a Docker container.
The Cloudflare Worker and its Durable Objects provide the Cloudflare control plane.
Each host implementation delivers live progress over the same client stream.
The selected workload driver supplies the stages and measurements it can observe.
The control plane adds its own acceptance, routing, waiting, and terminal events to the driver events.
Both sources belong to the same create operation. The client consumes one ConnectRPC stream.
A test client must observe an intermediate event before the host reports readiness.
The host uses a transport supported by both peers. Event semantics stay the same across transports.
Verify native handling on a machine and inside Docker. Verify Cloudflare handling on a deployed Worker.
During an opaque provider wait, send a heartbeat with the current stage and elapsed wait.
Separate connection establishment, stream silence, and operation progress.
A valid heartbeat resets the stream silence timer.
Increasing byte counts or a confirmed stage transition also reset the operation progress timer.
Use configurable stage budgets for opaque waits. A heartbeat alone cannot bypass a stage budget or explicit caller deadline.
Emit one terminal success or failure for each completed operation on a connected stream.
Verify native cold downloads and delayed cloud readiness through the real client stream.

The Cloudflare Durable Object drives create and launch from its own request.
The request sends each progress event to the Connect remote procedure call (RPC) response as work advances.
Keep the response in the Durable Object that opened it.
The Worker forwards the same response.
Flush the record before the terminal result and cancel unfinished work when the stream closes.
The cloud test delays container readiness and checks that the client sees progress during the delay.
Test an active wait, a silent connection, and a responsive server with stalled work separately.
Honor explicit caller deadlines and cancellation.
On a stall, report the sandbox name, last stage, last byte count, and time since progress.
Use the injected clock to test frequent progress, a stalled stream, and a fixed caller deadline.
Verify on a cold cache that the first progress reaches the client during the download.
