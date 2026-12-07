# Feature 14. Secure calls from the native client

**Status** — The owner approves implementation on December 7.

## Glossary

| Term | Meaning |
| --- | --- |
| HTTP/2 | Hypertext Transfer Protocol version 2. It carries requests and responses. |
| TLS | Transport Layer Security. It protects data and verifies the server identity. |
| ALPN | Application-Layer Protocol Negotiation. The client and server select a protocol during the TLS handshake. |
| h2 | The ALPN identifier for HTTP/2. |
| Trust root | A certificate that the client trusts when it checks the server certificate. |

## Outcome

A native client sends a request to a secure HTTP/2 service and receives its answer.
The operator can still use a cleartext connection for local services.

## Connection design

```mermaid
flowchart LR
    A[Native client] --> B{Endpoint scheme}
    B -->|http| C[Cleartext connection]
    B -->|https| D[TLS connection]
    D --> E[Verify certificate and server name]
    E --> F[Require h2]
    F --> G[HTTP/2 request]
    C --> G
```

The secure connection verifies the server and selects h2 before it sends the request.

## Worker brief

1. Exercise the existing native client against a local secure server.
2. Record the observed result before changing the transport.
3. Add optional TLS support to the native client transport.
4. Read the server name and trust configuration through the caller context.
5. Require certificate verification and h2 negotiation on secure connections.
6. Return distinct typed errors for certificate failure and protocol negotiation failure.
7. Preserve the existing cleartext connection and default slave build.
8. Keep the existing asynchronous connection deadlines and stream processing.

The client work belongs in `foundation_connectrpc`.
Use the existing transport support in `foundation_netio` where applicable.
The Cloud Run deployment and slave listener checks belong to feature 07.

## Acceptance scenarios

| Given | When | Then |
| --- | --- | --- |
| A trusted local server selects h2 | The client makes one secure call | The client receives the expected answer. |
| The client distrusts the server certificate | The client connects | The caller receives a typed certificate error. |
| A local cleartext server supports HTTP/2 | The client makes one cleartext call | The client receives the expected answer. |
| A trusted secure server omits h2 | The client connects | The caller receives a typed protocol error that names h2. |

## Verification and delivery

Register each scenario under the crate's `tests/` directory.
Run the existing suite with the default transport configuration.

```sh
cargo test -p foundation_connectrpc --profile uat --features testing
```

Run the same suite with the new secure transport feature enabled.
Record the exact feature name, commands, and results in the change.
A second worker checks the four scenarios through the public client interface.
The owner approves this plan before implementation starts.

[Original feature](../../../../../specifications/92-sandbox-and-agent-rpc-closure/features/14-tls-h2-client/feature.md) · [Owner directions](https://github.com/ewe-studios/ewe_platform/issues/1223)
