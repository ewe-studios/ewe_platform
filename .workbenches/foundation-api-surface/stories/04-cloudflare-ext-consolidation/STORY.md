---
status: completed
completed: 2027-01-01
---

# Consolidate Cloudflare Extensions, Hibernation, and D1 Sessions

## Product goals

- `../../GOAL.md#what-we-want`

## Context

A Cloudflare Worker runs user code at the network edge.
A Durable Object (DO) is a stateful Cloudflare Worker unit with single-writer storage and WebSocket (WS) support.
Hibernation lets Cloudflare suspend an idle Durable Object in memory while keeping its WebSocket connections open.
When a WebSocket message arrives, Cloudflare wakes the Durable Object and restores socket attachments.
Cloudflare D1 is a serverless Structured Query Language (SQL) database at the edge.
A D1 session tracks a sequential bookmark token so reads observe prior writes across replicas.
The crate `foundation_cloudflare_ext` holds hand-written Durable Object and Cloudflare middleware packs behind feature flags.
The 43 auto-generated `backends/cloudflare/*` crates stay separate and untouched.

## Rust runtime

Valtron (`#[valtron::test]`).

## Owner's outcome

As a Cloudflare developer, I want one feature-gated `foundation_cloudflare_ext` crate with formalized hibernating WebSocket Durable Objects and D1 Sessions Application Programming Interface (API) bookmark propagation.

## Start

The workspace holds 43 auto-generated `backends/cloudflare/*` crates and several hand-written Durable Object integrations across separate crates.
The D1 bindings already expose `D1DatabaseSession`, and Connect Remote Procedure Call (ConnectRPC) needs durable WebSocket attachment survival.

## Behaviours

- B1: A caller enables only the needed Cloudflare Durable Object packs through Cargo feature flags on `foundation_cloudflare_ext`.
- B2: A hibernating WebSocket Durable Object stores and restores typed socket attachments across sleep and wake cycles.
- B3: A hibernating WebSocket Durable Object configures automatic ping-pong responses without waking the Durable Object isolate.
- B4: A ConnectRPC WebSocket session restores its connection and stream identifiers from `ConnectWsAttachment` after hibernation wake.
- B5: A Hypertext Transfer Protocol (HTTP) handler reads and updates a D1 session bookmark automatically through `D1SessionMiddleware`.
- B6: A D1 session executes an atomic statement batch through `D1DatabaseSession::batch` and updates the session bookmark.
- B7: The 43 auto-generated `backends/cloudflare/*` crates stay untouched when `foundation_cloudflare_ext` builds or changes.

## Examples

### Example: Hibernating WebSocket hub restores attachment after wake

A client opens a ConnectRPC WebSocket stream to a Durable Object.
The Durable Object serializes `ConnectWsAttachment` onto the socket and configures an automatic ping-pong response.
Cloudflare hibernates the idle Durable Object.
When the client sends a ping, Cloudflare replies without waking the object.
When the client sends an application frame, Cloudflare wakes the Durable Object, and the hub deserializes `ConnectWsAttachment` to resume the stream.

#### Narratives

1. A client opens a WebSocket connection to the Durable Object hub.
2. The hub serializes a typed attachment onto the accepted WebSocket.
3. The hub registers an automatic ping-pong response pair.
4. Cloudflare suspends the Durable Object during idle time.
5. An incoming ping receives the automatic pong without waking the object.
6. An incoming data frame wakes the Durable Object.
7. The hub deserializes the attachment and routes the frame to the active stream.

#### Activities

- Accept and configure: accept socket, serialize attachment, set auto-response.
- Hibernate and auto-reply: suspend object, answer ping at edge.
- Wake and resume: wake object, deserialize attachment, dispatch frame.

### Example: D1 session middleware propagates bookmark across requests

A client sends a write request without a bookmark header.
`D1SessionMiddleware` opens a primary-first D1 session, runs the handler, and returns the new `X-D1-Bookmark` header.
The client sends a follow-up read request with that bookmark header.
`D1SessionMiddleware` opens the D1 session at that bookmark so the read sees the write.

#### Narratives

1. A client sends a write request to a Worker protected by `D1SessionMiddleware`.
2. The middleware starts a D1 session and injects it into the request context.
3. The handler executes an atomic `D1DatabaseSession::batch` call.
4. The middleware reads the updated session bookmark and writes it to the response header.
5. The client sends a read request with that bookmark header.
6. The middleware resumes the D1 session from the supplied bookmark.

#### Activities

- Start session: read bookmark header, open `D1DatabaseSession`, insert into context.
- Run database batch: execute statements atomically inside session.
- Propagate bookmark: read latest bookmark, set response header.

### Example: Negative case — invalid attachment or oversized auto-response fails cleanly

A Durable Object receives an attachment larger than the Cloudflare limit or a corrupt attachment payload on wake.
The hub rejects the invalid serialization or returns a typed deserialization error instead of panicking the isolate.

#### Narratives

1. A caller passes an attachment that exceeds the configured byte limit or has corrupt bytes.
2. The hub rejects the operation with a typed error.
3. The Durable Object isolate stays healthy for other connected sockets.

#### Activities

- Validate attachment: check size limit and decode payload.
- Report error: return typed error without panicking.

## Entities and aggregates

| Entity or aggregate | Role |
| --- | --- |
| Feature pack | Selects one Cloudflare capability (`hibernation`, `d1-sessions`, `ai`, `sandbox`, `secrets`, `durables`, `signalr`). |
| Hibernating WebSocket hub | Owns connected sockets, typed attachments, and auto-response rules. |
| Socket attachment | Stores per-socket typed state across Durable Object hibernation. |
| ConnectRPC attachment | Tracks connection identifier and active stream identifiers for ConnectRPC over WebSocket. |
| D1 session middleware | Wraps request execution with a bookmark-tracked D1 session. |
| D1 session batch | Runs multiple SQL statements atomically inside one D1 session. |

## End

The platform provides one clean `foundation_cloudflare_ext` crate with feature-gated Durable Object packs, hibernating WebSocket support, and D1 session middleware.
All 43 auto-generated `backends/cloudflare/*` crates remain unchanged.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Every research note has the owner's approval. |
| 02 | 01-cloudflare-ext-hibernation-and-d1 | after-feature | Proves feature gating, hibernation attachments, auto-response, D1 session middleware, and untouched generated crates. |
| 03 | 10-stack-rust | after-story | Confirms Rust build, tests, and workspace lints pass. |

## Authority and boundaries

- `foundation_cloudflare_ext` owns the consolidated feature flags, `HibernatingWsHub<A>`, `ConnectWsAttachment`, and `D1SessionMiddleware`.
- `foundation_db` owns low-level `D1Database` and `D1DatabaseSession` wasm-bindgen bindings.
- `foundation_http` owns the `HttpMiddleware` trait and `CfHttpApp` request dispatch.
- `foundation_connectrpc` owns the ConnectRPC frame protocol and stream multiplexing.
- The 43 auto-generated `backends/cloudflare/*` crates stay outside this story's write scope.
