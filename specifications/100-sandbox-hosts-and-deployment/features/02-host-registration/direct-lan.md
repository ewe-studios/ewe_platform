# Register a native host on the local network

Status: The owner approves implementation.

A local area network (LAN) connects the Mac and Dark Tower.
Transport Layer Security (TLS) authenticates the server and encrypts the connection.
Hypertext Transfer Protocol Secure (HTTPS) carries sandbox requests over TLS.

Dark Tower runs the native control plane as a background service.
The service reads its secret and certificate key from private files.
The service retains its host identity after a restart.
The operator transfers the secret and certificate trust information through the existing administrative connection.

The Mac registers a native HTTPS endpoint as `dark-tower`.
The registration command accepts a token file and a certificate authority file.
The client checks the server certificate before it sends the secret.
An authenticated probe returns the persistent host identity.
The registry stores the endpoint, identity, trust configuration, and a private credential reference.

The public sandbox library owns the native listener, registration, and reconnect operations.
The command supplies files and calls those operations.
Use the existing network library for TLS.
Bind the service to the selected LAN address.
Inspect the firewall and limit any required opening to the Mac and selected port.

## Acceptance

Given the native service runs on Dark Tower,
when the Mac provides an incorrect secret or an untrusted certificate,
then registration fails and the registry saves no host.

Given the Mac registers Dark Tower with its correct secret,
when the operator creates a named Docker sandbox,
then a second client process executes a command by name and receives the expected guest output.

When the operator stops the sandbox,
then Docker removes its container and the control plane remains available.

## Enroll with one signed secret

The owner requests the existing signed enrollment flow for native sandbox hosts.
Mutual Transport Layer Security (mTLS) lets each side verify the other side's certificate.
Use the shared enrollment and trust components from specifications 83 and 87.
Use managed mTLS by default for native network listeners and native host registration.
The default mode creates and manages certificates for the operator.
Keep operator-supplied server certificates and bearer tokens as a supported, explicit option.
Keep the existing registration command and saved registrations usable in that mode.
A failed managed enrollment returns an error. It cannot select bearer authentication.
The operator guide presents managed enrollment first.

1. The server creates and stores its identity on first use.
2. The operator issues a time-limited enrollment string for the intended host.
3. The Mac reads the string from standard input and verifies the intended server before enrollment.
4. The Mac creates its private key locally and obtains a client certificate through enrollment.
5. The registry saves the verified host and a private credential reference.
6. Each later process connects with the saved device identity.

Given an empty Mac registry and only the enrollment string,
when the Mac registers Dark Tower and restarts the client,
then the Mac can create, execute, and stop a named Docker sandbox over mTLS.

Given an expired or altered enrollment string,
when the Mac attempts registration,
then the client reports failure and saves no usable host.

Given a client without an enrolled certificate,
when it requests a protected operation on the mutual authentication listener,
then the service denies access.

Record the exact client build, server build, admission checks, guest output, and cleanup.
Keep enrollment strings and private keys out of the evidence.

Given an operator explicitly configures a server certificate, private key, and token,
when a client registers with the existing certificate authority and token options,
then the client can run a named sandbox through the existing service.

Given an existing registration for that service,
when the operator upgrades the client,
then the saved registration still authenticates with its configured credentials.

## Route and authentication

The host registration keeps the network route separate from the sandbox credential.
A direct route and a WireGuard tunnel each support both authentication modes.
The client verifies the registered server identity on either route.
The server applies the same access checks on either route.

### Scenario: Reuse enrollment through WireGuard

Given the Mac has enrolled with Dark Tower over a direct connection,
when the Mac reaches the same service through a configured WireGuard tunnel,
then a new client process can run a named sandbox command with the saved identity.

## Start a host with an address, port, and driver

Use `ewe_sandbox serve --address 0.0.0.0 --port 7070 --driver docker` for a network listener.
Use `--driver firecracker` on a host that supports Firecracker.
The address selects the local interfaces. The port selects the listening port.
A wildcard listener accepts connections on all matching local interfaces.
An invitation names a reachable host address that matches the server certificate.
The operator can specify the advertised endpoint on a host with several routes.
The operator can keep the existing socket and driver preference options.

Given a host with one usable network address,
when the operator starts a managed wildcard listener,
then a second machine can enroll and execute a command through its reachable address.

Given a host with several possible addresses,
when the service cannot determine the advertised endpoint,
then it explains how to supply that endpoint explicitly.

Given a network listener with a single selected driver,
when the client creates a sandbox without a driver argument,
then the service uses the selected driver.

## Secure registration by default

Use `ewe_sandbox hosts add dark-tower` to enroll the native host from a signed invitation on standard input.
Keep the explicit certificate and token mode encrypted.
Reject a plaintext network endpoint before sending credentials or saving a host.
Preserve existing registrations and the existing explicit registration syntax.
Omitting the transport word changes only command parsing.

## Select a secure transport after enrollment

Mutual Transport Layer Security (mTLS) authenticates the enrolled client and the registered server.
Hypertext Transfer Protocol (HTTP) carries the sandbox calls.
The enrollment connection provides an authenticated starting point.
Each peer reports its supported secure transports over the authenticated connection.
Each advertised endpoint must authenticate the same registered host.
The client router selects from the shared capabilities and available routes.
Prefer HTTP/3 over QUIC, then HTTP/2 over TLS, then HTTP/1.1 over TLS by default.
This preference does not assert that one protocol is fastest on every network.
Preserve client certificate requirements and server verification on every managed connection.
The explicit bearer mode retains its configured trust and authorization requirements.

A bounded connection attempt can fall back when the network blocks a transport or the peer cannot negotiate it.
An invalid certificate, changed identity, or authorization rejection stops the operation.
Select the connection before submitting a command that can change state.
If delivery becomes uncertain after submission, report that outcome unless the operation supports safe replay.

```gherkin
Scenario: Select a shared secure transport
  Given an enrolled client and host advertise all three secure transports
  When the client connects and executes a named command
  Then the peers select HTTP/3 when it is reachable
  And the client verifies the registered host and presents its enrolled identity

Scenario: Use an available secure transport
  Given the route blocks QUIC and both peers support HTTP/2
  When the client connects
  Then the command uses HTTP/2 with mutual authentication
  When only HTTP/1.1 over TLS is available
  Then the command succeeds with the same registered identity

Scenario: Reject an identity failure
  Given a candidate endpoint presents an unexpected certificate
  When the client connects
  Then the client reports the authentication failure and sends no command

Scenario: Prevent duplicate execution
  Given the host may have received a create request before the connection failed
  When the router considers another connection
  Then it cannot submit a duplicate create without a verified replay guarantee
```

## Local and network listeners

A bare `ewe_sandbox serve` opens the private local socket on supported platforms.
A requested network listener opens that socket as well by default.
Both `--listen tcp:ADDRESS` and `--address` with `--port` use this rule.
Use `--listen unix:PATH` for one explicit socket or `--socket PATH` beside a network listener.
Use `--no-socket` to disable the socket. Reject a configuration with no supported listener.
Windows currently rejects Unix sockets. It uses the configured authenticated network listener.
[Issue #1861](https://github.com/ewe-studios/ewe_platform/issues/1861) tracks Windows local transport support.

All listeners share one manager, guest set and shutdown signal.
Preserve the established local account and network TLS identities.
Complete all binds before publication. Release newly bound sockets and network ports if any bind fails.
An occupied live socket or any unrelated file causes startup to fail.
Only remove a stale socket if its path still refers to that socket.
Use a distinct configuration directory and socket for a second control plane that publishes discovery.
A second control plane can use `--no-socket` with its own directory.

### Discover the running local server

The server and client resolve the same configuration directory.
After every bind succeeds, atomically publish a versioned list of management endpoints in `.server.json`.
Each entry records a concrete dial address, transport type, authentication mode and credential reference when needed.
Record the actual bound port. Keep the bind address separate when it differs from the dial address.
A wildcard is a bind address only. Exclude enrollment-only endpoints.
Inventory legacy TCP and WireGuard management as explicit-only.
For those entries, keep the existing explicit credential and route selection.
The private file contains no credentials or invitations.
On shutdown remove only the record that belongs to that server instance.

A bare local command chooses the private socket, then an authorized network endpoint if there is no socket.
Use `--local-transport socket` or `--local-transport https` for a specific local endpoint.
The selected entry keeps its authentication policy.
Explicit connection and named host arguments keep their behavior.
When `.server.json` is absent, read the legacy `.server` managed record.
When both records are absent, try the configured default local socket on a supported platform.
Report invalid, stale or unauthorized records with their location and the diagnostic log path.

Managed HTTPS uses the local client certificate under `ssl/default`.
An explicit certificate and bearer listener uses one already authorized saved profile for the same origin and host identity.
The client reads its credential through the private registry. Reject missing or ambiguous authorization.
Keep local sandbox routes and remote invitation enrollment intact.

Given a server has a private socket and an authenticated network listener,
when one client changes sandbox state through one endpoint,
then another client sees the same state through the other endpoint.
When the socket is disabled, a bare command selects the authorized network endpoint.
Verify both network flag forms, explicit selection, custom sockets and `--no-socket`.
Verify bind rollback, stale discovery and socket contention between two servers.
Verify the configured Windows transport and an equivalent isolated Dark Tower service.

## Diagnose a failed local request

Write a private control plane log at `logs/server.log` under the resolved sandbox configuration directory.
Every native `serve` invocation opens this file by default, including foreground and background services.
Open the log before listener setup. Record startup failures as well as request failures.
Append across restarts. Keep file logging active when a service manager also captures console output.
If the server cannot open the log, report the attempted path and operating system error on standard error.
Verify an induced failure from a separate client by reading the file without consulting the service journal.
Record listener startup, accepted operations, sandbox names and identifiers, driver stages, timeouts, and cleanup outcomes.
Exclude credentials, invitation contents, private keys, command arguments, and guest output from the control plane log.
Apply a configurable size and retention limit.
For a failed local request, show the selected endpoint and the applicable diagnostic location.
Distinguish connection failures from driver startup failures when the evidence permits.

Given a custom sandbox directory and a running local listener,
when a named guest fails during startup,
then the user can identify the failing stage and request in that directory's log.

## List registered sandbox hosts

Run `ewe_sandbox hosts` to list all registered hosts.
On native systems, also list the running local control plane under the reserved name `local`.
The public library reads the injected host registry and local discovery service.
The command displays the host name, endpoint, and known transport details.
Show the Unix socket path or network address, including the port.
Distinguish the network carrier, application protocol, and security mode when known.
A saved endpoint does not prove a negotiated protocol or a live connection.
Show registered remote hosts even when they are unreachable. Keep credentials private.
Send the existing read-only authenticated Probe to registered hosts when listing them.
Use the saved route and verify the registered host identity before reporting it as reachable.
Probe hosts concurrently with a configurable concurrency limit and a common command deadline.
Start with a configurable two-second total probe budget.
Show `registered (ping failed)` when an attempted probe fails or times out.
Keep the detailed failure reason in diagnostics.
Mark unattempted hosts as unchecked if the deadline expires. Keep every registration in the output.
A failed probe cannot change registrations or block successful rows.
Test a responding host, a silent host, and a host that rejects the saved credential in one listing.
Assert the exact status `registered (ping failed)` for both unsuccessful probes.

Use the same local resolution order as list and create.
Probe the local endpoint before reporting it as running.
A stale record cannot hide other registered hosts.
A running local host appears even when the registry has no remote entries.

Given the user has two registered remote hosts and a running local socket,
when the user runs `ewe_sandbox hosts`,
then the command displays both saved hosts and the local socket path.

Given the local control plane listens on an encrypted network endpoint,
when the user runs `ewe_sandbox hosts`,
then the local row identifies its reachable endpoint and verified transport details.

### Control plane and slave log levels

The control plane and slave each default to DEBUG.
Use `ewe_sandbox serve --log-level trace` to enable TRACE for the control plane.
Use `ewe_sandbox serve --slave-log-level trace` for slaves started by this control plane.
Use `ewe_sandbox slave --log-level trace` for a separately started slave.
Accept upper and lower case level names.
Expose both settings through the public library. Use the shared logging implementation.
TRACE records operation stages, elapsed times, deadlines, and cleanup.
Exclude secrets and workload payloads at every level. Keep diagnostic output separate from guest command output.

Given default settings, the log contains DEBUG events and excludes TRACE events.
When the operator enables TRACE for only one role, the other role retains its configured level.
Verify TRACE on both sides of a failed create and inspect the resulting log files.
