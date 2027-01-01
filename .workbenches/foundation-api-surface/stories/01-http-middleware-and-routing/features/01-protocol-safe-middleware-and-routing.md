# Feature: Protocol-safe Hypertext Transfer Protocol (HTTP) middleware and routing

## Context

`foundation_http` executes application handlers across five transports: HTTP version 1.1 (H1), HTTP version 2 (H2), HTTP version 3 (H3), Cloudflare Workers (CF), and browser WebAssembly (WASM).
Handlers write directly to transport sinks, stream Server-Sent Events (SSE), or upgrade connections to WebSocket (WS).
A middleware contract must never require buffering an entire response body in memory before headers go out.

The three-hook `HttpMiddleware` model runs `on_request` before dispatch, `on_response_head` after the handler sets response status and headers, and `on_response_complete` after the response finishes.
A middleware that transforms response bytes returns a streaming `BodyTransform` from `on_response_head` instead of collecting the body.
Before `on_request` runs, the router extracts parameterized path segments into `RouteParams` and stores them inside request extensions.
Every time-dependent measurement in middleware uses the clock injected through the execution context.

## Scenarios

```gherkin
Feature: Protocol-safe HTTP middleware and routing

  Rule: Every HTTP transport executes HttpMiddleware hooks in deterministic order without breaking upgrades or streaming

    Scenario: Request, response head, and completion hooks execute in registration and reverse order across H1, H2, H3, CF, and Web
      Given an HTTP application on H1, H2, H3, CF, or Web with Middleware A followed by Middleware B
      When a client sends a request to a matching handler that streams a response body
      Then on_request executes for Middleware A then Middleware B before the handler runs
      And on_response_head executes for Middleware B then Middleware A before body bytes write to the transport
      And on_response_complete executes for Middleware B then Middleware A with the final status, byte count, and elapsed duration

    Scenario: Short-circuiting in on_request skips downstream middleware and the handler while running upstream completion hooks
      Given an HTTP application with Middleware A followed by blocking Middleware B and a handler
      When a client sends a request and Middleware B returns a short-circuit response in on_request
      Then the handler never executes
      And on_response_head and on_response_complete still run for Middleware A on the short-circuit response

    Scenario: Protocol upgrades and streaming responses pass through three-hook middleware without full-body buffering
      Given an HTTP application with logging and header middleware wrapping a streaming or upgrade handler
      When a client opens an SSE stream or upgrades to WebSocket
      Then response head hooks apply before the head flushes
      And chunks stream immediately without waiting for stream completion
      And on_response_complete runs only after the stream ends

    Scenario: Legacy synchronous RequestMiddleware continues to run through the HttpMiddleware adapter
      Given an HTTP application with a synchronous RequestMiddleware registered alongside an async HttpMiddleware
      When a client sends a request
      Then the legacy middleware runs in registration order during on_request

  Rule: Route matching preserves RouteParams inside request extensions before middleware and handler execution

    Scenario: Parameterized route segments are readable from req.extensions in both middleware and handlers
      Given a route registered at /orgs/{org_id}/items/{item_id}
      When a client requests /orgs/acme/items/99
      Then req.extensions contains RouteParams with org_id equal to acme and item_id equal to 99
      And both on_request middleware and the route handler read those exact parameters

    Scenario: Wildcard and unmatched routes handle RouteParams safely
      Given a route registered at /files/{*rest} and an unmatched path /missing
      When a client requests /files/docs/readme.md and another client requests /missing
      Then /files/docs/readme.md populates RouteParams with rest equal to docs/readme.md
      And /missing returns 404 Not Found without stale RouteParams

  Rule: CorsMiddleware sets Cross-Origin Resource Sharing (CORS) headers on preflight and normal responses

    Scenario: Allowed origin receives CORS headers on both preflight OPTIONS and normal handler responses
      Given CorsMiddleware configured with allowed origin https://app.example.test and allowed credentials
      When a client sends a preflight OPTIONS request and a normal GET request with Origin https://app.example.test
      Then the preflight response returns 204 No Content with Access-Control-Allow-Origin equal to https://app.example.test
      And on_response_head attaches Access-Control-Allow-Origin, Vary Origin, and Access-Control-Allow-Credentials to the GET handler response

    Scenario: Disallowed origin receives no Access-Control-Allow-Origin header
      Given CorsMiddleware configured with allowed origin https://app.example.test
      When a client sends a request with Origin https://untrusted.example.test
      Then the response contains no Access-Control-Allow-Origin header

  Rule: CompressionMiddleware negotiates encoding and compresses response chunks incrementally

    Scenario: Eligible compressible responses stream through gzip or brotli BodyTransform without full buffering
      Given CompressionMiddleware enabled for text/plain and application/json
      When a client sends a request with Accept-Encoding br, gzip and the handler emits a multi-chunk JSON body above the minimum size threshold
      Then on_response_head selects br, sets Content-Encoding br, removes Content-Length, and sets Vary Accept-Encoding
      And each chunk compresses incrementally through BodyTransform and finishes cleanly on end-of-stream

    Scenario: Pre-encoded responses, SSE streams, and unsupported encodings bypass compression
      Given CompressionMiddleware enabled on an HTTP application
      When a handler already sets Content-Encoding or returns text/event-stream, or the client sends Accept-Encoding identity
      Then CompressionMiddleware attaches no BodyTransform and leaves the response bytes untouched

  Rule: LoggerMiddleware logs final status and clock-measured duration in on_response_complete

    Scenario: LoggerMiddleware records request start and logs response status, byte count, and duration
      Given LoggerMiddleware using an injected simulated clock
      When a request takes 25 milliseconds in the handler and returns status 201 with 64 bytes
      Then on_response_complete logs method, path, status 201, 64 bytes, and 25 milliseconds duration

  Rule: CsrfMiddleware protects unsafe state-changing requests while permitting safe methods

    Scenario: Safe methods receive a Cross-Site Request Forgery (CSRF) token cookie and pass without a request header
      Given CsrfMiddleware configured with cookie and header names
      When a client sends a GET request without an existing CSRF token
      Then the request reaches the handler and the response sets the CSRF cookie

    Scenario: Unsafe POST without matching CSRF header or trusted Origin is rejected with 403 Forbidden
      Given CsrfMiddleware configured for double-submit cookie and origin checks
      When a client sends an invalid POST without a matching CSRF header and a valid POST with matching cookie, header, and same-origin
      Then CsrfMiddleware short-circuits the invalid POST in on_request with 403 Forbidden
      And the valid POST succeeds through the handler

  Rule: Static file and asset handlers support Entity Tag (ETag) conditional requests and byte Range serving

    Scenario: Static handler returns ETag and answers matching If-None-Match with 304 Not Modified
      Given a static file or embedded asset handler serving a known file
      When a client sends GET and then repeats GET with If-None-Match matching the returned ETag
      Then the first response includes an ETag header and Accept-Ranges bytes
      And the conditional GET responds with 304 Not Modified and an empty body

    Scenario: Static handler serves valid byte ranges with 206 Partial Content and rejects out-of-bounds ranges with 416
      Given a static file or embedded asset of 1000 bytes
      When a client sends GET with Range bytes=100-199 and GET with Range bytes=2000-3000
      Then the valid range returns 206 Partial Content, Content-Range bytes 100-199/1000, and the exact 100-byte slice
      And the out-of-bounds range returns 416 Range Not Satisfiable and Content-Range bytes */1000
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Match route with params | Behaviour | An incoming HTTP request arrives at a transport server. | Matches the route segment tree and inserts extracted `RouteParams` into `req.extensions` before running middleware. |
| Run request hooks | Behaviour | An application dispatches a request through `HttpMiddleware`. | Calls `on_request` in registration order; halts and returns response if any middleware short-circuits. |
| Wrap response head | Behaviour | A handler or short-circuit produces response status and headers. | Calls `on_response_head` in reverse order and chains any returned `BodyTransform` filters. |
| Stream body transform | Entity | Response body chunks flow toward the transport sink. | Passes each chunk through active `BodyTransform` stages and finalizes trailers or compression frames at end-of-stream. |
| Complete middleware | Behaviour | The response finishes sending or fails with a transport error. | Calls `on_response_complete` in reverse order with final `ResponseSummary` (status, bytes sent, duration). |
| Serve conditional or ranged static asset | Behaviour | A client requests a static file or embedded asset. | Checks `If-None-Match` for `304 Not Modified`, parses `Range` for `206 Partial Content` or `416 Range Not Satisfiable`, or streams the full resource with `ETag`. |

## Scope

This feature covers `foundation_http` shared middleware traits, router parameter propagation, native H1/H2/H3 middleware wiring, WASM CF/Web middleware wiring, CORS, streaming compression, status/duration logging, CSRF protection, and ETag/Range static handling.
ConnectRPC transport pools and interceptors, MCP auto-registration, and OpenAPI generation are outside this feature.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| RouteParams | Key-value map of matched route parameter names to decoded path strings, stored in `req.extensions` once per matched dispatch. | `foundation_http` router |
| ResponseHead | Response status code and mutable header map inspected before body bytes reach the wire. | Transport dispatcher and `HttpMiddleware` |
| ResponseSummary | Final status code, total body bytes written, and elapsed duration measured from the context clock. | Transport dispatcher |
| CsrfConfig | Configurable cookie name, header name, safe methods, exempt paths, and trusted origins. | Application configuration |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | `on_request` executes in registration order; `on_response_head` and `on_response_complete` execute in reverse registration order. |
| L2 | Authority | `on_response_head` completes before any response body chunk writes to the transport sink, and never buffers the whole body unless a specific middleware explicitly asks to transform bytes incrementally. |
| L3 | Linkage | Whenever a route with path parameters matches, `RouteParams` sits in `req.extensions` before the first `on_request` hook executes. |
| L4 | Bound | Streaming `CompressionMiddleware` skips responses with existing `Content-Encoding`, `text/event-stream`, or sizes below configured `min_size`, and honors configured `max_size` limits without unbounded memory allocation. |
| L5 | Authority | Every timing calculation in `LoggerMiddleware` and `ResponseSummary` reads the injected context clock, never global system time. |
| L6 | Ordering | `CsrfMiddleware` blocks unsafe methods lacking matching token or trusted origin in `on_request` before any handler runs. |
| L7 | Linkage | Static `If-None-Match` evaluation runs before `Range` slicing so matching validators always yield `304 Not Modified` with an empty body. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | All five transports (`Serve`, `H2Serve`, `H3Serve`, `CfServe`, `WebServe`) invoke the same `HttpMiddleware` lifecycle. |
| I2 | `RequestMiddleware` implementations remain usable through a compatibility adapter without changing caller registrations. |
| I3 | Streaming responses and WebSocket upgrades flush headers after `on_response_head` without hanging on completion. |
| I4 | `ETag`, `304 Not Modified`, `206 Partial Content`, and `416 Range Not Satisfiable` responses match across filesystem and embedded static handlers. |
