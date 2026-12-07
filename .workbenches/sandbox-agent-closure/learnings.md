# Verification findings

Check individual test steps when a workflow permits a credential skip.
The December 6 live key management workflow succeeds while the live test step skips.
[Workflow evidence](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909)

The Firecracker example uses the pinned guest artifacts from the sandbox test suite.
The example compares each file chunk with the expected bytes during the transfer.
The Mac cross-check with the default features needs a Linux C compiler for the transport dependency.
The hosted Linux job builds those features and runs the guest.

The Amazon emulator filters both pull requests and master pushes.
The Google emulator filters pull requests to master and platform/release.
It runs every push to those branches.
Both test builds use the shared signer through the authentication crate.

The failed product stream request times out at the default five-second response-header limit.
The Worker finishes container creation before it sends response headers.
The earlier hosted proof records a successful cold create in 23.8 seconds.
That proof also records the first command exceeding five seconds.
Use separate boot and call budgets from the Worker configuration.
[Earlier hosted proof](https://github.com/ewe-studios/ewe_platform/pull/1144)

## Sandbox package feature checks

Cargo Hack builds the complete feature list in memory before it starts a check.
A Linux test with the sandbox's feature names records an out-of-memory kill.
A one-feature depth limit finishes under the same memory limit.
[Issue 1561](https://github.com/ewe-studios/ewe_platform/issues/1561)

An individual Firecracker application programming interface (API) flag can be selected without default features.
The parent Firecracker feature enables all generated API groups and compiles their code together.

The Docker and testing profile also compiled helpers with Cloudflare-only callers.
The helper gates now follow their callers.
The deterministic retry tests still run with the testing feature.
[Issue 1573](https://github.com/ewe-studios/ewe_platform/issues/1573)
