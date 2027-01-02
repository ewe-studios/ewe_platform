# Fundamentals 01 — Middleware pipeline

This document describes the Hypertext Transfer Protocol (HTTP) middleware pipeline and route parameter extraction in `foundation_http`.

## Glossary

- **Cross-Origin Resource Sharing (CORS)**: HTTP headers that control browser access from another origin.
- **Cross-Site Request Forgery (CSRF)**: An attack where another site tricks a browser into sending an authenticated request.
- **Hypertext Transfer Protocol (HTTP)**: The request-response protocol that `foundation_http` serves over HTTP/1.1, HTTP/2, HTTP/3, Cloudflare Workers, and browser WebAssembly (Wasm).
- **Route parameters (`RouteParams`)**: Named path segments extracted from a matched route pattern and stored in request extensions.

---

## 1. The `HttpMiddleware` trait

`HttpMiddleware` is protocol-safe and asynchronous. It works across HTTP/1.1, HTTP/2, HTTP/3, Cloudflare Workers, and Wasm without buffering response bodies or breaking `101 Switching Protocols` upgrades.

```rust
pub trait HttpMiddleware: Send + Sync + 'static {
    fn on_request<'a>(
        &'a self,
        ctx: &'a Ctx,
        req: &'a mut SimpleIncomingRequest,
    ) -> BoxFuture<'a, RequestAction> { ... }

    fn on_response_head(
        &self,
        ctx: &Ctx,
        req: &RequestMeta,
        head: &mut ResponseHead,
    ) -> BodyTransform { ... }

    fn on_response_complete(&self, ctx: &Ctx, summary: &ResponseSummary) { ... }
}
```

Each hook has a single responsibility:

1. `on_request` runs before route dispatch. It returns `RequestAction::Continue`, `RequestAction::ShortCircuit(SimpleOutgoingResponse)`, or `RequestAction::Interim(SimpleOutgoingResponse)`.
2. `on_response_head` inspects or changes `ResponseHead` (`status` and `headers`) before the server writes the body. It returns `BodyTransform::Passthrough` or `BodyTransform::Wrap(Box<dyn StreamingBodyEncoder + Send>)`.
3. `on_response_complete` receives `ResponseSummary` (`status`, `bytes_written`, `elapsed_ms`, and `error`) after the response finishes.

### Backward compatibility with `RequestMiddleware`

Any type that implements the synchronous `RequestMiddleware` trait automatically implements `HttpMiddleware` through a blanket implementation. Existing synchronous middleware works with `HttpApp::middleware` without code changes.

---

## 2. Route parameters (`RouteParams`)

When the router matches a dynamic path such as `/users/:user_id/posts/:post_id`, the dispatcher inserts `RouteParams` into `req.extensions` (and into the forked `Ctx` on HTTP/2 and HTTP/3).

```rust
let params = req
    .extensions
    .as_ref()
    .and_then(|ext| ext.get::<RouteParams>())
    .cloned()
    .unwrap_or_default();

let user_id: u64 = params.parse("user_id")?;
let post_id: Option<&str> = params.get("post_id");
```

`RouteParams::parse` returns `ParamError::Missing` when a key is absent and `ParamError::Parse` when type conversion fails.

---

## 3. Built-in middleware

### `CorsMiddleware`

- Answers `OPTIONS` preflight requests in `on_request` with `200 OK` or `403 Forbidden`.
- Injects `Access-Control-Allow-Origin`, `Access-Control-Allow-Credentials`, `Access-Control-Expose-Headers`, and `Vary: Origin` in `on_response_head`.
- Leaves `101 Switching Protocols` responses untouched.

### `CompressionMiddleware`

- Checks `Accept-Encoding`, response status, `Content-Type`, existing `Content-Encoding`, and configured size bounds in `on_response_head`.
- Skips `1xx`/`101`, `204`, `304`, and `HEAD` responses.
- Sets `Content-Encoding` and `Vary: Accept-Encoding`, removes `Content-Length`, and returns `BodyTransform::Wrap` with a streaming `gzip`, `deflate`, or optional `brotli` encoder.

### `LoggerMiddleware`

- Logs incoming request arrival in `on_request` at the configured `LogLevel`.
- Logs final `status`, `bytes_written`, `elapsed_ms`, and `error` in `on_response_complete` through `tracing::info!`.

### `CsrfMiddleware`

- Inspects `Sec-Fetch-Site` and `Origin` headers in `on_request`.
- Protects state-changing methods (`POST`, `PUT`, `PATCH`, `DELETE`) by default.
- Protects `GET` and `HEAD` requests when configured with `CsrfConfig::strict()` or `protect_get_requests(true)`.
- Supports an origin allowlist (`with_allowed_origin`) and path exemptions (`with_exempt_path`).

### `AuthMiddleware` and `BodyLimitMiddleware`

- `AuthMiddleware` verifies credentials and exempts configured public paths.
- `BodyLimitMiddleware` rejects oversized requests with `413 Payload Too Large`.
- Both implement `RequestMiddleware` and run through the `HttpMiddleware` blanket implementation.

---

## 4. Building a middleware pipeline

```rust
let mut app = HttpApp::new_serve();
app.middleware(LoggerMiddleware::info())
    .middleware(CorsMiddleware::new(
        CorsConfig::restrictive()
            .with_origin("https://app.example.com")
            .with_credentials(),
    ))
    .middleware(CsrfMiddleware::new(
        CsrfConfig::strict().with_allowed_origin("https://app.example.com"),
    ))
    .middleware(CompressionMiddleware::defaults())
    .route::<UsersHandler>(SimpleMethod::GET, "/users/:id");
```

Middleware executes `on_request` in registration order. Response hooks (`on_response_head` and `on_response_complete`) run in reverse registration order.
