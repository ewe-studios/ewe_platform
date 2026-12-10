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
Use the connected handle to check the server process and account.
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
