# Feature: Durable Streams hosts, worker runtime, and unified client

## Glossary

| Term | Definition |
| --- | --- |
| Cross-Origin Resource Sharing (CORS) | A browser security header mechanism that permits cross-origin stream requests. |
| Durable stream | An append-only, ordered byte or JSON log identified by a unique stream name and resumable by offset. |
| Edge router | A front-door routing layer that maps each stream name deterministically to a singleton, per-stream, or sharded host instance. |
| Entity Tag (ETag) | A version identifier returned with a stream read so callers can perform conditional cache checks. |
| Long-poll | A live stream read that parks until new data arrives or a configured timeout elapses. |
| Server-Sent Events (SSE) | A one-way streaming protocol that pushes live data and control frames to stream readers. |
| Time To Live (TTL) | A sliding expiration duration in seconds after which an idle stream expires. |

## Context

### Unified stream host semantics

Durable Streams hosts expose one consistent stream protocol across native servers, browser clients, and edge worker hosts.
Every stream endpoint shares the same stream namespace so a stream created through one surface (REST, WebSocket, or RPC) resolves the exact same stream name and is immediately visible to all other surfaces on the same host.
All host surfaces enforce the same protocol rules:
- Health checks report host readiness and active storage backend.
- Creating a stream supports content type, optional Time To Live (TTL) or absolute expiration, initial closed state, and forking from an existing stream offset; replaying an identical creation is idempotent, while a fresh creation returns the stream location.
- Appending to a stream enforces monotonic sequence ordering, producer epoch fencing, idempotent duplicate detection, and body size caps; appending to a closed stream fails cleanly.
- Catch-up reads return ordered data (framing JSON streams as arrays and concatenating raw bytes for non-JSON streams) along with the next offset, up-to-date flag, closed flag, and Entity Tag (ETag) for conditional cache validation.
- Live reads support both event-driven long-poll (parking until new data arrives or timeout without busy-spinning) and Server-Sent Events (SSE) emitting incremental data frames (base64-encoded for binary content types) and control frames.
- Head requests return stream metadata without a body; delete requests remove the stream so later lookups report not found.
- Cross-origin preflight requests return allowed methods and exposed stream headers.

### Multi-backend storage and edge routing

Native hosts can run against in-memory storage, local filesystem storage, relational database storage, object storage, or caller-supplied custom storage backends, and shut down cleanly when stopped.
Edge worker hosts can run backed by embedded actor storage (with optional cold-tier object storage flushed and vacuumed on scheduled alarms) or serverless database storage.
An edge router maps incoming stream requests deterministically to a singleton instance, a dedicated per-stream instance, or a deterministic hash-sharded instance while handling health checks and RPC paths cleanly.

### Unified stream client

Callers use one consistent stream client builder across native, browser, and edge worker environments to configure base URLs, default headers, dynamic per-attempt headers, retry policies, timeouts, and custom or platform-default transports, supporting create, append, head, catch-up read, and live SSE reads.

## Scope

### Entities

- **Stream host**: a native or edge worker runtime serving Durable Streams over REST, WebSocket, and RPC against one shared stream service.
- **Edge router**: a deterministic routing policy mapping stream names to singleton, per-stream, or sharded actor instances.
- **Stream client**: a unified client interface supporting create, append, head, catch-up read, and live streaming across native and edge environments.

### Verbs

- Create, append, close, read (catch-up, long-poll, SSE), inspect (head), fork, and delete durable streams.
- Route stream requests deterministically across singleton, per-stream, or sharded edge instances.
- Flush and vacuum cold-tier stream blocks on scheduled actor maintenance alarms.
- Start and cleanly shut down a multi-protocol native stream host.

## Laws

### Invariants

- Every stream created through REST, WebSocket, or RPC on the same host resolves the exact same stream name and is immediately visible across all surfaces.
- Shutting down a native stream host signals all listeners to stop cleanly.
- Edge routing maps any given stream name deterministically to the same target instance name.
- Every fresh stream creation returns the stream's location header and maps every store error consistently to its canonical status and error kind.

### Must have

- All body size caps, SSE response bounds, queue depths, and timeouts must live on configuration structs with documented defaults rather than hard-coded constants.
- Every stream host must enforce body size limits incrementally without buffering unbounded request or live response bodies in memory.

### Must do

- Reuse existing stream protocol parsers, status mappers, and transport adapters rather than duplicating wire codecs.
- Park every live stream wait, long-poll, and notification wait on event-driven readiness callbacks rather than busy-spinning or unnecessary polling timers.

### Must not

- Initialize global worker thread pools or read global system clocks or global randomness inside stream host library code.
- Allow a non-increasing stream sequence number, an oversized request body, or a post-close append to mutate stream state.

## Scenarios

```gherkin
Feature: Durable Streams hosts, worker runtime, and unified client

  Rule: Every stream host enforces Durable Streams protocol semantics consistently

    Scenario: Create, append, read, head, and delete a stream through the shared HTTP adapter
      Given a stream host adapter over in-memory storage with route prefix "/v1/streams"
      When a caller creates stream "events" with JSON content type
      And appends a JSON record with sequence "0001"
      And reads "events" from the start
      Then creation succeeds with next offset and location "/v1/streams/events"
      And append succeeds with an advanced next offset
      And read returns a JSON array, an ETag, and up-to-date status
      And reading with a matching ETag returns not modified
      And head returns empty body with the matching next offset
      And deleting the stream succeeds and a later head reports not found

    Scenario: Stream host enforces sequence ordering, closed streams, and body size limits
      Given a stream host adapter with a 64-byte maximum body size
      When a caller appends with a non-increasing sequence number
      Then the host rejects the append as a sequence conflict
      When a caller sends a 65-byte body
      Then the host rejects the request as payload too large
      When a caller closes the stream and appends again
      Then the post-close append is rejected as closed with the closed indicator set

    Scenario: Stream host serves SSE and long-poll live responses
      Given a stream host adapter with an open binary stream containing one chunk
      When a caller requests live SSE streaming from the start
      Then the host responds with an event stream using base64 encoding
      And the response emits a data frame followed by a control frame

  Rule: A multi-protocol native host exposes REST, WebSocket, and RPC over one shared stream store

    Scenario: Native stream host serves REST, WebSocket, and RPC against one store
      Given a native stream host started on loopback with in-memory storage, WebSocket enabled, and RPC enabled
      When an HTTP client creates stream "orders" and appends "hello"
      And an RPC client reads "orders" from the start
      And a WebSocket client appends " world" to "orders"
      Then the HTTP client reads "hello world" with up-to-date status
      And shutting down the host handle stops the listener cleanly

    Scenario: Native stream host persists streams on local filesystem storage
      Given a temporary directory and a native stream host configured with filesystem storage
      When a client creates a stream and appends bytes
      Then the host persists stream data under that directory and serves reads accurately

  Rule: The unified stream client works consistently across native and edge targets

    Scenario: Unified stream client performs full stream lifecycle against a native host
      Given a running native stream host on loopback
      When a caller builds a stream client targeting the host streams URL
      Then create, append, head, catch-up read, and SSE read succeed through the unified client
```
