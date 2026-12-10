---
feature: "A TLS HTTP/2 client for the agent RPC"
status: "complete"
priority: "medium"
model: "sonnet"
phase: "2"
depends_on: ["05-connectrpc-auth-layering"]
crates: ["foundation_connectrpc", "foundation_http", "foundation_netio"]
---

# Feature 14: The client reaches a TLS HTTP/2 endpoint

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Application-Layer Protocol Negotiation (ALPN); Hypertext Transfer Protocol
Secure (HTTPS); HTTP version 2 (HTTP/2); HTTP version 2 over cleartext (h2c); remote procedure
call (RPC); Transport Layer Security (TLS).

## 1. Goal

`foundation_connectrpc`'s `H2Transport` speaks h2c only (#1223). A Cloud Run service serves
HTTPS with ALPN `h2`, so the client cannot reach it. This blocks feature 07, the Google Cloud
Run demo.

## 2. Behaviour the tests must prove

| # | Scenario | Given | When | Then |
|---|---|---|---|---|
| B1 | A TLS call succeeds | a local server with a test certificate | the client sends a unary call over `h2` | the answer arrives |
| B2 | A wrong certificate fails typed | the same server with a bad certificate | the client connects | a typed TLS error, not a panic |
| B3 | h2c still works | a cleartext h2 server | the client connects | the answer arrives |
| B4 | ALPN is required | a TLS server without `h2` | the client connects | a typed protocol error names `h2` |

## 3. Work

| Task | Work |
|---|---|
| T1 | Add a TLS mode to `H2Transport`'s configuration: a server name and a trust root from `Ctx`. |
| T2 | Set ALPN to `h2`; refuse a connection that does not negotiate it. |
| T3 | Keep h2c for local and in-container calls. |
| T4 | Prove with a local TLS server and a test certificate; the live Cloud Run proof follows in feature 07. |

## 4. Tests, drivers and oracles

| Test | Kind | Driver | Oracle |
|---|---|---|---|
| B1, B3 | integration | a local h2 and HTTPS server | expected outcome |
| B2, B4 | fault | a bad certificate, a missing ALPN | typed error |

## 5. Verify

```bash
cargo test -p foundation_connectrpc --profile uat --features testing
```

## 6. Done when

- The client reaches a TLS `h2` endpoint and keeps h2c.
- The fault cases answer typed errors.
- #1223 closes, and feature 07 can start.

## Direct TLS implementation plan

Keep the existing cleartext TCP and Unix socket modes.
Add an explicit native TLS mode to the existing HTTP/2 transport.
The standalone static slave keeps its current dependency graph.

The caller supplies an HTTP/2 TLS endpoint through the injected context.
The endpoint specifies the expected server name and trust roots.
It can include a resolved address for the requested authority.
The TCP address selects the route. The expected name controls certificate verification.
A TLS transport rejects a cleartext request or a different authority before the dial.

Reuse the Foundation NetIO Rustls connector and the current nonblocking HTTP/2 pump.
After the TCP dial, complete the TLS handshake before sending the HTTP/2 preface.
Request HTTP/2 with Application-Layer Protocol Negotiation (ALPN).
Reject a missing or different negotiated protocol.
Return a typed connection error for certificate failure and a protocol error for ALPN failure.
Do not fall back to cleartext or HTTP/1.1.
Use the current connect and handshake settings and the injected clock.
A cancelled call closes the connection during any handshake stage.

```mermaid
flowchart LR
    A[Validate TLS endpoint] --> B[Dial TCP]
    B --> C[Verify certificate and negotiate HTTP/2]
    C --> D[Exchange HTTP/2 settings]
    D --> E[Stream the call]
```

The transport checks TLS before it sends any HTTP/2 request.

Use a local TLS server and fixture certificates.
Check a valid response, an incorrect trust root, and a name mismatch.
Check missing HTTP/2 negotiation and verify that the server receives no application request.
Keep the cleartext dial, stream, cancellation, deadline, and Unix socket tests.
Verify the TLS-enabled native tests and the lightweight build without TLS.
