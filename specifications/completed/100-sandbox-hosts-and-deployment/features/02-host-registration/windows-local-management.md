# Same-account local management on Windows

GitHub issue [#1861](https://github.com/ewe-studios/ewe_platform/issues/1861) tracks native Windows local management.
This plan covers the local listener that accompanies the network listener.
The product keeps the current Windows endpoint behavior until the native acceptance tests pass.

## Transport

Use a local duplex named pipe in byte mode.
Add a Windows stream adapter to the existing Hypertext Transfer Protocol (HTTP) and ConnectRPC control path.
Keep the network listener, credential checks, and routing unchanged.
Do not use Foundation's message-mode interprocess communication (IPC) handshake as an HTTP stream.
Reuse Foundation's security descriptor and handle ownership routines where their contracts match.

Derive the pipe name from the serving Windows account and the canonical configuration root.
Use a protected discretionary access control list (DACL) with the account's security identifier (SID).
Reject remote pipe clients, and use specific access rights.
The client requests identification-only security quality of service.
Verify the expected server account before sending a request.
Use the connected handle to check the pipe owner account.
Fail closed if the server identity cannot be checked.
This protects against another standard account. Administrators retain their normal Windows privileges.
Claim the first pipe instance exclusively. Fail if another process owns that name.
Keep one server instance open during handoff to the next accepted connection.
Cancel pending operations when the listener stops.

## Discovery

Publish the endpoint in the existing versioned discovery record after the pipe binds.
Use the account-owned configuration directory and atomically publish the record.
Remove only the record owned by that listener.
A stale record must not permit access to a pipe controlled by another account.
A bare List command selects the live verified pipe when the configured host is local.

## Verification

The Windows Server 2025 fixture tests a real duplex pipe across two local account tokens.
It checks byte exchange, denies the other account, and checks that a duplicate listener fails.
The fixture creates and removes one temporary local account on a disposable native runner.
It provides evidence for the Windows primitives.

Before changing the public default, test the installed operator with the full management request path.
Verify bare List, another-account denial, a competing start, restart after stale discovery, and stop.
Verify that the authenticated network listener continues to serve while the local listener runs.
Record the native Windows version and the actual response for each case.

## Native result

The test passed on Windows Server 2025 build `10.0.26100.0` for commit `4749fcc0c`.
The owner exchanged bytes in both directions. The second account received access denied.
The duplicate first bind also received access denied. The fixture removed the temporary account.
The installed-operator checks remain open.
[Native Windows test job](https://github.com/ewe-studios/ewe_platform/actions/runs/48533473920/job/149110755250)

## Approved product implementation

Use one typed local pipe name for each Windows account and canonical configuration root.
Expose that type from Foundation's native file and process boundary.
Reject remote paths and separators in any serialized short name.
Set the pipe security descriptor owner to the exact serving account.
The client checks that owner on the connected pipe handle before it sends bytes.
Request read control to inspect the descriptor without changing it.
Use the connected handle, so process identifier reuse cannot affect this owner check.
If the account cannot be verified, close the connection and return an error.
Use narrow client access rights and identification-only security quality of service.

Use overlapped Windows operations for accept, read, and write.
Connect the owned pipe handles to the existing client connector and server acceptor.
Reuse the Hypertext Transfer Protocol and ConnectRPC server and do not add a second control protocol.
Maintain at least one pipe instance until listener shutdown.
Keep each operation buffer alive until Windows reports completion, including after cancellation.
Close rejected handles and cancel pending operations during shutdown.

Use the normal local command and discovery on Windows.
Derive the name from the local configuration root without a new command-line flag.
Publish a versioned typed pipe endpoint after the primary and local listeners bind.
The local client checks the expected local root and account before it uses a published pipe name.
Keep the network listener's authentication and address selection unchanged.

### Acceptance

Use one native Windows audit for both the transport and standalone command tests.
Use a private configuration directory and an ephemeral loopback network address.
A disposable hosted runner may create one temporary test account with a distinct security identifier.
Normal developer tests do not create accounts.
Verify bare List, the simultaneously active authenticated network listener, and denial before request bytes cross the pipe.
Verify a competing server cannot replace the existing endpoint.
Verify stop and restart, including stale discovery and cancellation with an active or pending connection.
Verify the temporary account and private configuration state are removed.

### Product acceptance result

Windows Server 2025 verified the four local management tests at commit `7c76f4cd4`.
The test copied the built operator into a private command directory and used fresh settings.
Bare List worked with a private pipe only and with an authenticated network listener.
A competing listener failed. A tampered record failed. A fresh start replaced a stale record.
The access test denied the second account and rejected a foreign-owned pipe before sending request bytes.
The stream test cancelled pending operations and reclaimed the name.
A sandbox created through the private pipe appeared through the authenticated network listener.
The temporary accounts and test directories were removed.
[Native Windows test job](https://github.com/ewe-studios/ewe_platform/actions/runs/48552676618/job/149178674883)
