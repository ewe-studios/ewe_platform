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
