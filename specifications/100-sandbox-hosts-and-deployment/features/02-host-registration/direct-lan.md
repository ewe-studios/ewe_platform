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
