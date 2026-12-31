# foundation_email — Cross-Platform Transactional Email

## Glossary

| Term | Meaning |
| :--- | :--- |
| Amazon Web Services (`AWS`) | Cloud platform hosting Simple Email Service (`SES`) |
| Application Programming Interface (`API`) | Programmatic endpoint or crate interface |
| Hypertext Markup Language (`HTML`) | Markup format used for formatted email bodies |
| Hypertext Transfer Protocol (`HTTP`) | Network protocol used for outbound email requests |
| JavaScript Object Notation (`JSON`) | Structured text format used for provider payloads |
| Representational State Transfer (`REST`) | HTTP interface style used by Cloudflare and `AWS` email services |
| Signature Version 4 (`SigV4`) | Request signing protocol used to authenticate `AWS` calls |
| Simple Email Service (`SES`) | Transactional email service in `AWS` (version 2 `API`) |
| Uniform Resource Locator (`URL`) | Web address of a provider endpoint |
| WebAssembly (`Wasm`) | Portable binary target used by Cloudflare Workers |

---

## Overview

`foundation_email` defines one asynchronous [`EmailSender`](./src/sender.rs) trait and typed message models in [`types.rs`](./src/types.rs). It compiles on native servers and `Wasm` Workers.

Every provider reads wall-clock timestamps and message identifiers from the injected `foundation_context::Ctx` rather than global system clocks.

## Cargo features

| Feature | Default | Purpose | Source |
| :--- | :--- | :--- | :--- |
| `aws-ses` | Yes | Enables pure-Rust `SigV4` signing and `AwsSesEmailSender` | [Cargo.toml](./Cargo.toml) |
| `wasm` | No | Enables `Wasm` time and context bindings | [Cargo.toml](./Cargo.toml) |
| `wasm-cf-binding` | No | Enables `CloudflareBindingEmailSender` over Workers `send_email` | [Cargo.toml](./Cargo.toml) |

On `Wasm` targets, disable default features and enable `wasm` or `wasm-cf-binding`:

```toml
foundation_email = { path = "...", default-features = false, features = ["wasm", "wasm-cf-binding"] }
```

---

## Provider setup

### 1. Cloudflare Workers `send_email` binding

Use [`CloudflareBindingEmailSender`](./src/providers/cloudflare_binding.rs) inside a Cloudflare Worker when you configure a `send_email` binding in `wrangler.toml`.

```rust
use foundation_email::{CloudflareBindingEmailSender, EmailAddress, EmailMessage, EmailSender};

let binding = js_sys::Reflect::get(env.as_ref(), &wasm_bindgen::JsValue::from_str("SEND_EMAIL"))?;
let sender = CloudflareBindingEmailSender::new(binding);

let msg = EmailMessage::new(
    EmailAddress::new("noreply@example.com").with_name("Auth Service"),
    [EmailAddress::new("user@example.com")],
    "Sign in link",
)
.with_text("Use this link to sign in.");

let receipt = sender.send(&msg, &ctx).await?;
```

### 2. Cloudflare Email Sending REST API

Use [`CloudflareRestEmailSender`](./src/providers/cloudflare_rest.rs) on native servers or `Wasm` when sending through Cloudflare's HTTP endpoint (`/client/v4/accounts/{account_id}/email/sending/send`).

```rust
use foundation_email::{CloudflareRestEmailSender, EmailLimits};

let sender = CloudflareRestEmailSender::new(account_id, api_token, http_client)?
    .with_limits(EmailLimits::default());
```

Call `with_base_url(...)` to target a test server or custom HTTP origin. The client automatically attaches `Idempotency-Key` when `EmailMessage::idempotency_key` is set.

### 3. AWS SES v2 (`SigV4`)

Use [`AwsSesEmailSender`](./src/providers/aws_ses.rs) with [`AwsCredentials`](./src/providers/aws_ses.rs) on native or `Wasm` hosts. It signs requests to `/v2/email/outbound-emails` using pure-Rust `SigV4` through `foundation_infracore`.

```rust
use foundation_email::{AwsCredentials, AwsSesEmailSender, EmailLimits};

let creds = AwsCredentials::new(access_key_id, secret_access_key)?
    .with_session_token(session_token)?;

let sender = AwsSesEmailSender::new("us-east-1", creds, http_client)?
    .with_limits(EmailLimits::default());
```

Call `with_endpoint(...)` when testing against a local `SES` mock server.

### 4. Testing with `MemoryEmailSender`

Use [`MemoryEmailSender`](./src/providers/memory.rs) in unit and acceptance tests to inspect sent messages and inject failures.

```rust
use foundation_email::{EmailError, MemoryEmailSender};

let sender = MemoryEmailSender::new();
sender.fail_next(EmailError::Transport("simulated outage".to_string()));
// First send returns Err(EmailError::Transport(_)); subsequent valid sends succeed.
let recorded = sender.sent();
```

---

## Configuration limits (`EmailLimits`)

[`EmailMessage::validate`](./src/types.rs) checks every message against [`EmailLimits`](./src/types.rs) before sending.

| Field | Default | Basis |
| :--- | :--- | :--- |
| `max_recipients` | `50` | Matches Cloudflare Email Sending and `AWS` `SES` recipient caps |
| `max_subject_bytes` | `998` | Matches Request for Comments (`RFC`) 5322 line length limit |
| `max_body_bytes` | `10 * 1024 * 1024` (10 MiB) | Matches `AWS` `SES` `SendEmail` payload limit |
| `max_error_body_bytes` | `64 * 1024` (64 KiB) | Matches bounded error response reading |
| `request_timeout_ms` | `30_000` (30 s) | Matches standard outbound HTTP client timeout |

---

## Error handling

[`EmailError`](./src/error.rs) classifies failures without losing provider status details:

- `EmailError::InvalidMessage`: Empty address, missing recipient, header control characters (`\r`, `\n`, `\0`), or exceeded `EmailLimits`.
- `EmailError::InvalidConfig`: Invalid account identifier, empty token, invalid region, or malformed base URL.
- `EmailError::MissingContext`: `Ctx` lacks an injected clock or `IdSource`.
- `EmailError::Signing`: `SigV4` request signing failure or out-of-range clock timestamp.
- `EmailError::Transport`: Network failure or unreadable provider JSON response.
- `EmailError::ProviderRejected { status, body }`: Remote provider returned a non-2xx HTTP status or rejected delivery.
- `EmailError::WasmBinding`: Cloudflare `send_email` JavaScript binding missing, threw, or rejected its promise.
