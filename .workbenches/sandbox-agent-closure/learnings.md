# Verification findings

Check individual test steps when a workflow permits a credential skip.
The December 6 live key management workflow succeeds while the live test step skips.
[Workflow evidence](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909)

## Feature 14. Secure client baseline

The original Hypertext Transfer Protocol version 2 (HTTP/2) client sends a cleartext preface to a secure endpoint.
A local Transport Layer Security (TLS) server rejects it with `InvalidContentType`.
The public unary call returns `Unavailable` and reports a closed handshake.

An explicit cancel signal did not stop a unary call before the response headers arrive.
The existing call deadline stops that wait.
[Issue 1564](https://github.com/ewe-studios/ewe_platform/issues/1564)

The December 2 consolidation closes the earlier client issue.
The baseline test still reproduces the client failure on the feature branch.
[Issue 1223](https://github.com/ewe-studios/ewe_platform/issues/1223) · [Pull request 1510](https://github.com/ewe-studios/ewe_platform/pull/1510)

A refused connection can arrive after the socket starts a nonblocking dial.
Retry the next resolved address under the same deadline.
Stop address retries when the connection starts server verification.
[Issue 1568](https://github.com/ewe-studios/ewe_platform/issues/1568)

On macOS, a bound socket that never starts listening can leave a dial pending.
After a listener closes, the dial reports connection refused.
The address retry test checks the refusal before it starts the secure call.

The host string used for name resolution omits brackets from Internet Protocol version 6 (IPv6) literals.
The dial address and request authority use the existing host display format to include the brackets.
[Issue 1577](https://github.com/ewe-studios/ewe_platform/issues/1577)
