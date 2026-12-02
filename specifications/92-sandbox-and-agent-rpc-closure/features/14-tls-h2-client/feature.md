---
feature: "A TLS HTTP/2 client for the agent RPC"
status: "pending"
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
