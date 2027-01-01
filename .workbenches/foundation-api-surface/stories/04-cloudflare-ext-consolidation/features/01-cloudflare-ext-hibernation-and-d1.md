# Feature: Consolidate Cloudflare Extensions, Hibernation, and D1 Sessions

## Context

`foundation_cloudflare_ext` is a crate that groups hand-written Cloudflare Workers and Durable Object (DO) capabilities behind Cargo feature flags.
The seven feature packs are `hibernation`, `d1-sessions`, `ai`, `sandbox`, `secrets`, `durables`, and `signalr`.
`HibernatingWsHub` manages WebSocket (WS) connections inside a hibernating Durable Object using typed socket attachments.
A socket attachment (`serialize_attachment` and `deserialize_attachment`) stores per-connection state on the Cloudflare runtime so the object can sleep.
An auto-response rule (`set_auto_response`) lets the Cloudflare edge answer fixed frames such as `"ping"` with `"pong"` without waking the isolate.
`ConnectWsAttachment` is the attachment payload for Connect Remote Procedure Call (ConnectRPC) streams over a hibernating WebSocket.
`D1SessionMiddleware` wraps Hypertext Transfer Protocol (HTTP) requests with a D1 session from `D1Database` and propagates the session bookmark header.
`D1DatabaseSession::batch` runs a list of SQL statements as one atomic transaction inside a D1 session.
The 43 auto-generated `backends/cloudflare/*` crates remain untouched.

## Scenarios

```gherkin
Feature: Consolidate Cloudflare extensions, hibernation, and D1 sessions

  Rule: Feature flags isolate each Cloudflare capability pack without modifying generated crates

    Scenario: Enabling one feature pack exposes only that capability
      Given a Cloudflare Worker crate depends on foundation_cloudflare_ext with only one feature enabled
      When the crate builds with that single feature
      Then only the selected feature pack compiles and exports its symbols
      And the 43 auto-generated cloudflare crates stay unchanged

    Scenario: Enabling all seven feature packs compiles cleanly together
      Given a Cloudflare Worker crate enables hibernation, d1-sessions, ai, sandbox, secrets, durables, and signalr
      When the crate builds across all feature combinations
      Then all seven packs compile together without symbol conflicts

  Rule: Hibernating WebSocket hub preserves typed attachments across sleep and wake

    Scenario: Hub serializes and restores typed socket attachment on wake
      Given a hibernating WebSocket hub is ready for a connection
      When the hub accepts a socket with a typed attachment and the object wakes from sleep
      Then deserializing the socket attachment returns the exact typed attachment

    Scenario: Hub rejects an attachment that exceeds the configured byte limit
      Given a hibernating WebSocket hub with a configured maximum attachment size
      When a caller serializes an attachment larger than that limit
      Then the hub rejects the attachment with a size limit error
      And the socket keeps its previous valid attachment

    Scenario: Hub reports a typed error on corrupt attachment bytes
      Given a socket holds corrupt attachment bytes
      When the hub deserializes the socket attachment on wake
      Then the hub returns a typed attachment decode error without panicking

  Rule: Hibernating WebSocket hub configures automatic edge responses

    Scenario: Hub configures auto-response request and response pair
      Given a hibernating WebSocket hub is active on a Durable Object state
      When the hub calls set_auto_response with a ping request and pong response
      Then the Durable Object state records the automatic response pair
      And matching incoming frames receive the configured reply without waking the handler

  Rule: ConnectRPC WebSocket attachment tracks active streams across hibernation

    Scenario: ConnectWsAttachment survives hibernation round-trip
      Given an active ConnectRPC WebSocket connection with two open stream identifiers
      When the hub serializes ConnectWsAttachment before sleep and deserializes it after wake
      Then the restored ConnectWsAttachment preserves the connection identifier and both stream identifiers

  Rule: D1 session middleware propagates sequential bookmarks across requests

    Scenario: First write without a bookmark returns a new session bookmark header
      Given an HTTP app with D1SessionMiddleware and a ready D1 database binding
      When a client sends a request without a bookmark header
      Then the middleware injects a D1DatabaseSession into the request context
      And the response includes the updated bookmark header from the session

    Scenario: Follow-up request resumes the D1 session from the supplied bookmark
      Given a client holds a valid D1 session bookmark from an earlier write
      When the client sends a read request with that bookmark header
      Then D1SessionMiddleware opens the D1DatabaseSession with that exact bookmark
      And the handler reads data through that consistent session

    Scenario: D1 session middleware passes through when no D1 binding exists
      Given an HTTP app with D1SessionMiddleware and no D1 binding in the environment
      When a client sends a request
      Then the request reaches the handler without error
      And no bookmark header is added to the response

  Rule: D1DatabaseSession batch executes statements atomically inside a session

    Scenario: Session batch executes all statements and advances the bookmark
      Given an open D1DatabaseSession inside the request context
      When the handler runs two prepared statements through D1DatabaseSession::batch
      Then both statements execute in one atomic transaction
      And the session reports an updated bookmark token

    Scenario: Failed statement in a batch rolls back the entire batch
      Given an open D1DatabaseSession with one valid statement and one failing statement
      When the handler runs both statements through D1DatabaseSession::batch
      Then the batch fails with a database error
      And neither statement commits to D1
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Select feature pack | Entity | A crate enables a Cargo feature on `foundation_cloudflare_ext`. | Exposes only the requested Durable Object or middleware pack. |
| Accept hibernating socket | Behaviour | A client upgrades an HTTP request to WebSocket. | Accepts the socket and serializes its initial attachment. |
| Serialize attachment | Entity | A handler updates per-socket state. | Validates byte size and stores the encoded payload on the socket. |
| Deserialize attachment | Entity | Cloudflare wakes the Durable Object for a socket event. | Reads and decodes the typed attachment from the socket. |
| Set auto-response | Entity | A Durable Object configures an automatic edge reply. | Registers a request-response pair on the Durable Object state. |
| Open D1 session | Behaviour | An HTTP request enters `D1SessionMiddleware`. | Reads the bookmark header, opens `D1DatabaseSession`, and inserts it into context. |
| Run session batch | Entity | A handler submits statements to `D1DatabaseSession::batch`. | Executes all statements atomically and updates the session bookmark. |
| Propagate bookmark | Behaviour | The handler finishes producing a response head. | Reads the session bookmark and sets the configured response header. |

## Scope

Inside:
- `foundation_cloudflare_ext` crate with feature flags `hibernation`, `d1-sessions`, `ai`, `sandbox`, `secrets`, `durables`, and `signalr`.
- `HibernatingWsHub<A>` with `serialize_attachment`, `deserialize_attachment`, and `set_auto_response`.
- `ConnectWsAttachment` for ConnectRPC WebSocket hibernation.
- `D1SessionMiddleware` and `D1DatabaseSession::batch` integration.

Outside:
- Modifying any of the 43 auto-generated `backends/cloudflare/*` crates.
- Implementing the low-level ConnectRPC frame parser (owned by Story 02).
- Implementing the three-hook async `HttpMiddleware` trait itself (owned by Story 01).

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| `HibernationConfig` | Holds `max_attachment_bytes` (default 2048 bytes) and optional initial auto-response pair. | Application host |
| `ConnectWsAttachment` | Holds `connection_id`, `active_streams`, and custom `metadata`. Must fit within `max_attachment_bytes`. | ConnectRPC WebSocket hub |
| `D1SessionConfig` | Holds `binding_name` (default `"DB"`), `bookmark_header` (default `"X-D1-Bookmark"`), and `default_constraint` (default `"first-unconstrained"`). | Application host |
| `D1BatchResult` | Holds per-statement execution results and the post-batch bookmark token. | D1 session runtime |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | A serialized socket attachment never exceeds `max_attachment_bytes`. |
| L2 | Atomicity | A rejected attachment serialization leaves the previous attachment unchanged. |
| L3 | Inverse | Serializing and deserializing a valid attachment returns an equal value. |
| L4 | Linkage | A request with a bookmark header opens `D1DatabaseSession` with that exact bookmark. |
| L5 | Ordering | `D1SessionMiddleware` inserts the session into context before the handler runs and writes the response bookmark header before the response body streams. |
| L6 | Atomicity | A failed `D1DatabaseSession::batch` commits zero statements. |
| L7 | Conservation | Consolidating packs into `foundation_cloudflare_ext` leaves all 43 `backends/cloudflare/*` crates unchanged. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Enabling any subset of the seven feature packs compiles without requiring the other packs. |
| I2 | Corrupt or oversized socket attachments return typed errors and never panic the Worker isolate. |
| I3 | A response header carries the latest session bookmark when a D1 session handled the request. |
| I4 | The 43 auto-generated `backends/cloudflare/*` crates have zero diff. |
