---
status: completed
completed: 2027-01-01
---

# Protocol-safe Hypertext Transfer Protocol (HTTP) middleware and routing

## Product goals

- `../../GOAL.md`

## Context

`foundation_http` serves Hypertext Transfer Protocol (HTTP) traffic across five transports: HTTP version 1.1 (H1), HTTP version 2 (H2), HTTP version 3 (H3), Cloudflare Workers (CF), and browser WebAssembly (WASM).
Handlers on each transport own their underlying protocol sink or stream, such as a raw Transmission Control Protocol (TCP) socket, an H2 frame pipe, an H3 request stream, a CF connection, or a Web connection.
Because handlers stream responses and upgrade connections directly on those sinks, buffering a complete response structure in memory breaks streaming, Server-Sent Events (SSE), and protocol upgrades.

A protocol-safe asynchronous middleware pipeline solves this problem with three hooks: request inspection (`on_request`), response head wrapping (`on_response_head`), and completion observation (`on_response_complete`).
Response body transformations use a streaming `BodyTransform` returned from `on_response_head`.
Route parameters matched by the router travel inside request extensions so every handler reads them without re-parsing the Uniform Resource Locator (URL) path.
Built-in middleware and static handlers then deliver working Cross-Origin Resource Sharing (CORS) response headers, streaming compression, status and duration logging, Cross-Site Request Forgery (CSRF) protection, Entity Tag (ETag) conditional responses (`304 Not Modified`), and byte-range responses.

## Rust runtime

Valtron (`#[valtron::test]`)

## Owner's outcome

As a service author, I want protocol-safe asynchronous HTTP middleware, preserved route parameters, working CORS response headers, streaming response compression, status and duration request logging, CSRF protection, and ETag conditional and byte-range static serving across H1, H2, H3, CF, and browser WASM.

## Start

An `HttpApp` receives incoming HTTP requests on H1, H2, H3, CF, or browser WASM with configured middleware and routes.
The request has not yet run through the middleware chain or reached the matched handler.

## Behaviours

- B1: Every registered `HttpMiddleware` runs `on_request` in registration order before route dispatch, and can mutate the request, emit an interim response, or short-circuit with a response.
- B2: When a route matches a parameterized path, the router stores the extracted `RouteParams` inside request extensions before invoking `on_request` or the handler.
- B3: After a handler produces a response status and headers, each `HttpMiddleware` runs `on_response_head` in reverse registration order and may attach a streaming `BodyTransform`.
- B4: Response body bytes stream chunk by chunk through active `BodyTransform` filters without buffering the full response in memory.
- B5: After the response stream finishes or fails, each `HttpMiddleware` runs `on_response_complete` in reverse registration order with the final status, byte count, and elapsed duration from the injected clock.
- B6: `CorsMiddleware` validates allowed origins, handles preflight `OPTIONS` requests, and attaches CORS headers to normal handler responses in `on_response_head`.
- B7: `CompressionMiddleware` negotiates encoding from `Accept-Encoding`, updates response headers in `on_response_head`, and compresses response chunks incrementally through a streaming `BodyTransform`.
- B8: `LoggerMiddleware` records the request start timestamp and logs the method, path, client address, response status, and duration in `on_response_complete`.
- B9: `CsrfMiddleware` enforces double-submit token and origin checks on unsafe state-changing methods while allowing safe methods and exempt paths.
- B10: Static file and asset handlers compute an ETag, return `304 Not Modified` when `If-None-Match` matches, advertise `Accept-Ranges: bytes`, and serve valid `Range` requests with `206 Partial Content` or invalid ranges with `416 Range Not Satisfiable`.

## Examples

### Example: Stream a compressed Cross-Origin Resource Sharing response with route parameters and logging

A browser sends a cross-origin `GET` request for `/items/42` with an `Accept-Encoding: gzip` header.
The router extracts `id = 42` into `RouteParams` inside request extensions before middleware runs.
`LoggerMiddleware` records the start time from the injected context clock, and `CorsMiddleware` validates the origin.
The handler reads `id = 42` from `RouteParams` and streams a response head and body chunks.
In `on_response_head`, `CompressionMiddleware` sets `Content-Encoding: gzip` and attaches a streaming gzip `BodyTransform`, while `CorsMiddleware` adds `Access-Control-Allow-Origin`.
Each body chunk compresses on the fly as it flows to the transport sink, and `LoggerMiddleware` logs status `200`, bytes written, and elapsed duration in `on_response_complete`.

#### Narratives

1. The router matches `/items/42` and attaches `RouteParams` with `id = 42` to request extensions.
2. Middleware runs `on_request` in order, recording the start timestamp and checking origin rules.
3. The handler reads `id = 42` and writes the response head and body chunks.
4. Middleware runs `on_response_head` in reverse order, attaching CORS headers and a streaming compression transform.
5. Chunks flow through the compression transform to the transport without full-body buffering.
6. Middleware runs `on_response_complete` with final status, byte count, and clock-measured duration.

#### Activities

- Match route and preserve parameters: router extracts path parameters into request extensions before middleware runs.
- Run three-hook middleware lifecycle: transports invoke `on_request`, `on_response_head`, and `on_response_complete` in order and reverse order.
- Transform response streams: `CompressionMiddleware` and `CorsMiddleware` update headers and stream transformed bytes without full buffering.

### Example: Serve a cached or partial static asset and block a forged unsafe request

A client sends a `GET` request for a static asset with `If-None-Match` matching the current ETag, and the handler returns `304 Not Modified` with an empty body.
Another client requests `Range: bytes=0-99` on the same asset and receives `206 Partial Content` with `Content-Range` and the requested slice.
A third client submits a `POST` request without a matching Cross-Site Request Forgery (CSRF) token, and `CsrfMiddleware` short-circuits with `403 Forbidden` before the handler runs.

#### Narratives

1. A client requests a static resource with a matching `If-None-Match` header and receives `304 Not Modified`.
2. A client requests a valid byte range and receives `206 Partial Content` with `Content-Range`.
3. A client sends a `POST` request missing the required CSRF token or origin match.
4. `CsrfMiddleware` short-circuits in `on_request` with `403 Forbidden` and skips the handler.

#### Activities

- Conditional and ranged static serving: static handlers emit `ETag` and `Accept-Ranges` headers and answer `304`, `206`, or `416`.
- Enforce CSRF protection: `CsrfMiddleware` rejects unsafe requests with missing or mismatched tokens or origins.

## Entities and aggregates

- **HttpMiddleware**: Asynchronous three-hook middleware contract shared across H1, H2, H3, CF, and browser WASM transports.
- **RouteParams**: Typed map of matched path parameter names and values stored inside request extensions.
- **BodyTransform**: Streaming byte filter attached during `on_response_head` that transforms outbound chunks and flushes trailers on end-of-stream.
- **ResponseSummary**: Completion record holding final HTTP status, total response bytes written, and elapsed duration.

## End

Every `foundation_http` transport runs the same three-hook asynchronous middleware contract without breaking streaming, SSE, or protocol upgrades.
Handlers receive matched `RouteParams` in request extensions.
CORS, streaming compression, logging, CSRF protection, and ETag/Range static responses behave consistently across all supported targets.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-protocol-safe-middleware-and-routing | after-feature | Executable specification, unit tests, and transport checks pass for Feature 01. |
| 02 | 02-story-verification | after-story | Full story checks pass on required hosts. |

## Authority and boundaries

This story owns `HttpMiddleware`, `RouteParams` preservation, `CorsMiddleware`, streaming `CompressionMiddleware`, `LoggerMiddleware`, `CsrfMiddleware`, and ETag/`304`/Range support on static handlers in `foundation_http`.
It leaves Connect Remote Procedure Call (ConnectRPC) interceptors, Model Context Protocol (MCP) route metadata, OpenAPI code generation, and OpenTelemetry export to later stories.
