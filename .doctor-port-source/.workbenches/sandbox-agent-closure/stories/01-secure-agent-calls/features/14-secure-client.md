# Feature 14. Secure calls from the native client

## Context

A caller uses the native client to make a remote procedure call (RPC).
Transport Layer Security (TLS) checks the secure service identity.
Hypertext Transfer Protocol version 2 (HTTP/2) carries the call.
Application-Layer Protocol Negotiation (ALPN) selects `h2` for HTTP/2 over TLS.
A trust root is a certificate the client uses to verify the server.
A local server can use `h2c`, which means HTTP/2 over cleartext.

This is a review draft of the four existing outcomes. The earlier plan approval applies to implementation.
[Story](../STORY.md) · [Original feature](../../../../../specifications/92-sandbox-and-agent-rpc-closure/features/14-tls-h2-client/feature.md) · [Owner directions](https://github.com/ewe-studios/ewe_platform/issues/1223#issuecomment-7232944761)

## Scenarios

```gherkin
Feature: Call a secure service from the native client

  Rule: A trusted secure service can answer an HTTP/2 call

    Scenario: A trusted secure server returns the answer
      Given the client trusts the local server certificate
      And the server selects h2 during the secure handshake
      When the caller sends one request
      Then the caller receives the expected answer

  Rule: A certificate failure gives a typed error

    Scenario: The client refuses an untrusted certificate
      Given the local secure server presents an untrusted certificate
      When the caller connects
      Then the caller receives a typed certificate error

  Rule: The client can still call a local cleartext service

    Scenario: The cleartext server returns the answer
      Given a local cleartext server supports HTTP/2
      When the caller sends one request
      Then the caller receives the expected answer

  Rule: A secure service must select h2

    Scenario: A secure server does not select HTTP/2
      Given the client trusts the local server certificate
      And the server does not select h2
      When the caller connects
      Then the caller receives a typed protocol error that names h2
```

## Verbs

| Action | Caller action | Result |
| --- | --- | --- |
| Make a secure call | Send a request to the configured secure address | The request reaches the verified HTTP/2 service or returns a typed connection error. |
| Make a cleartext call | Send a request to the configured local cleartext address | The cleartext service can return an HTTP/2 answer. |

## Scope

The native client connection belongs to `foundation_connectrpc`.
The transport uses the caller's configured server name and certificate trust.
It uses the existing asynchronous connection deadline and stream processing.
The local cleartext connection and default slave build keep their existing behaviour.
Feature 07 owns the Cloud Run demonstration and slave listener checks.

## Laws

| Law | Outcome | Statement |
| --- | --- | --- |
| L1 | B1 | A trusted local server that selects `h2` can return the answer. |
| L2 | B2 | A certificate failure returns a typed certificate error. |
| L3 | B3 | A local cleartext HTTP/2 server can still return the answer. |
| L4 | B4 | A secure connection without `h2` returns a typed protocol error that names `h2`. |

## Invariants

- A secure request follows certificate verification and successful `h2` negotiation.
- Certificate rejection and protocol rejection remain distinct results for the caller.

```mermaid
flowchart LR
    A[Native caller] --> B{Service address}
    B -->|Cleartext| C[HTTP/2 call]
    B -->|Secure| D[Verify server certificate]
    D --> E[Require h2 during negotiation]
    E --> C
```

A secure request follows certificate verification and protocol selection.

## Verification

| Outcome | Public client test |
| --- | --- |
| B1 | `trusted_server_returns_the_reply` |
| B2 | `untrusted_certificate_has_a_typed_error` |
| B3 | `cleartext_h2_returns_the_reply` |
| B4 | `missing_alpn_has_a_typed_protocol_error` |

```sh
cargo test -p foundation_connectrpc --profile uat --features testing
cargo test -p foundation_connectrpc --profile uat --features testing,h2-tls --test h2_tls_tests
```

The secure transport branch records 16 passing focused tests. Its default suite passes 279 tests before the address retry repair.
Its record leaves the final full default and secure reruns pending.
[Focused verification record](https://github.com/ewe-studios/ewe_platform/blob/b96bd5f13ba2bbc8a45547f378b19b31b85a85e3/.workbenches/sandbox-agent-closure/progress.md#feature-14-secure-native-client)

## Code layout

The native transport lives in `backends/foundation_connectrpc/src/native/transport/`.
The public client checks use local listeners in the crate's `tests/` directory.
[Existing client checks](https://github.com/ewe-studios/ewe_platform/blob/b96bd5f13ba2bbc8a45547f378b19b31b85a85e3/backends/foundation_connectrpc/tests/h2_tls/mod.rs)

## Implementation record

Issue 1223 contains the implementation directions. The four cases above define this client's observable outcomes.
The separate proof includes the existing cleartext connection and the two typed failure paths.
The rewritten story and feature remain under review. No specification lock records approval of this rewrite.
