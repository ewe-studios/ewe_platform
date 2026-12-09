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
