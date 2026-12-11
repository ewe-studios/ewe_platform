# Call a secure agent service from the native client

## Context

A caller enters the address of a remote agent service and sends one request from the native client.
When the service is trusted and supports the expected protocol, the caller sees its answer.
If the server fails either check, the caller sees which check failed.
The caller can still use a cleartext address for a local service.

The native client sends the request as a remote procedure call (RPC) from a host process.
The operator configures the service address and the certificate trust used for that connection.
Transport Layer Security (TLS) protects the connection and lets the client verify the server.
Hypertext Transfer Protocol version 2 (HTTP/2) carries the request and answer.
Application-Layer Protocol Negotiation (ALPN) selects the protocol during the TLS handshake.
The identifier `h2` selects HTTP/2 over TLS. The term `h2c` means HTTP/2 over cleartext.

This is a review draft. The owner requested this rewrite. The recorded implementation approval predates this draft.

## Product goals

The caller needs a secure connection to a remote agent service before the Cloud Run demonstration can use it.
Local services still need their existing cleartext connection.
The workbench records the dependency. The workbench has no dedicated `GOAL.md` in this branch.
[Workbench closure order](../../WORKBENCH.md#closure-order) · [Original closure requirements](../../../../specifications/92-sandbox-and-agent-rpc-closure/requirements.md)

## Owner's outcome

The caller sends a request to a secure agent service and receives its answer after the client verifies the server.
The caller still reaches a local cleartext service.
When a secure connection fails, the caller can distinguish certificate rejection from missing HTTP/2 negotiation.
[Owner directions](https://github.com/ewe-studios/ewe_platform/issues/1223#issuecomment-7232944761)

## Start

The caller has a local or remote service address. A secure service has a TLS endpoint.
The caller has the trust configuration for that endpoint.

## Behaviours

| Outcome | What the caller sees | Trace |
| --- | --- | --- |
| B1 | A trusted secure server selects HTTP/2. The caller receives the answer. | [Trusted secure call](features/14-secure-client.md#scenarios) |
| B2 | A server certificate fails verification. The caller receives a typed certificate error. | [Certificate rejection](features/14-secure-client.md#scenarios) |
| B3 | A local cleartext HTTP/2 server returns the answer. | [Cleartext call](features/14-secure-client.md#scenarios) |
| B4 | The secure handshake does not select HTTP/2. A typed protocol error names `h2`. | [Protocol rejection](features/14-secure-client.md#scenarios) |

## Examples

These cases come from the original feature and the owner's directions in issue 1223.
They express the recorded outcomes in order.

| Case | Activity | Events in order |
| --- | --- | --- |
| B1 | Call a secure service | The caller selects a trusted endpoint. The service selects `h2`. One request returns its answer. |
| B2 | Diagnose failed server verification | The caller connects. Certificate verification fails. The caller receives a typed certificate error. |
| B3 | Call a local service | The caller selects a cleartext service. One HTTP/2 request returns its answer. |
| B4 | Diagnose failed protocol negotiation | The caller connects to a trusted TLS server. The handshake does not select `h2`. The caller receives a typed protocol error. |

## End

The caller has the answer or can identify why the secure connection failed.
The same client still serves the existing cleartext use case.

## Checks

| Order | Check | Trigger | Evidence |
| --- | --- | --- | --- |
| 01 | Trace the story to the original outcomes | During writing | The feature maps B1 through B4 to its scenarios and recorded tests. |
| 02 | Verify the connection results | After feature | Run the public native client against the local test services in the feature verification. |
| 03 | Record the specification lock | After feature | Lock the reviewed specification after explicit owner acceptance of the final story, scenarios, and executable checks. |

## Authority and boundaries

Feature 14 owns the client connection and its observable result.
The separate Cloud Run demonstration and slave listener changes retain their existing scope.
The review draft has no specification lock. The prior implementation approval does not lock this rewritten record.

[Feature 14](features/14-secure-client.md)
